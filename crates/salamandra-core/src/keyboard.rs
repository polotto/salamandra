//! Atalhos do teclado e tecla Hyper. Regra pura: recebe o nome da tecla e diz
//! o que fazer com ela. Quem observa o teclado é a infraestrutura.

use std::collections::BTreeSet;

use crate::custom::{parse_key, plan, Builtin, CustomAction, Modifier, Op};
use crate::events::Os;
use crate::Error;

pub const FORMAT: &str = "salamandra-keyboard";
pub const VERSION: u32 = 1;

/// Tecla física que vira o Hyper.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum HyperSource {
    #[default]
    CapsLock,
    RightCommand,
    RightOption,
}

#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct HyperKey {
    pub enabled: bool,
    pub source: HyperSource,
    /// Modificadores que o Hyper segura.
    pub modifiers: Vec<Modifier>,
}

impl Default for HyperKey {
    fn default() -> Self {
        Self {
            enabled: false,
            source: HyperSource::CapsLock,
            modifiers: vec![
                Modifier::Ctrl,
                Modifier::Shift,
                Modifier::Alt,
                Modifier::Cmd,
            ],
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct KeyBinding {
    /// Exige o Hyper segurado. `modifiers` são os apertados além dele; um
    /// atalho sem modificadores vale se nenhum outro combinar exatamente.
    pub hyper: bool,
    pub modifiers: Vec<Modifier>,
    /// Mesmo vocabulário de [`crate::custom::parse_key`].
    pub key: String,
    pub action: CustomAction,
}

#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct KeyboardConfig {
    pub format: String,
    pub version: u32,
    pub hyper: HyperKey,
    pub bindings: Vec<KeyBinding>,
}

impl Default for KeyboardConfig {
    fn default() -> Self {
        Self {
            format: FORMAT.into(),
            version: VERSION,
            hyper: HyperKey::default(),
            bindings: Vec::new(),
        }
    }
}

impl KeyboardConfig {
    pub fn validate(&self, os: Os) -> Result<(), Error> {
        let invalid = |msg: String| Err(Error::Invalid(msg));
        if self.format != FORMAT || self.version != VERSION {
            return invalid(format!(
                "arquivo de teclado inválido: esperado {FORMAT} v{VERSION}"
            ));
        }
        if self.hyper.enabled && self.hyper.modifiers.is_empty() {
            return invalid("o Hyper precisa de ao menos um modificador".into());
        }
        let mut seen = Vec::new();
        for b in &self.bindings {
            // Compara a tecla, não o texto: `esc` e `escape` são a mesma.
            let Some(key) = parse_key(&b.key) else {
                return invalid(format!("tecla desconhecida: {:?}", b.key));
            };
            if !b.hyper && b.modifiers.iter().all(|m| *m == Modifier::Shift) {
                return invalid(format!(
                    "{:?}: use o Hyper ou Ctrl, Alt ou Cmd, para a tecla continuar digitável",
                    b.key
                ));
            }
            if b.action == CustomAction::Hyper {
                return invalid(format!("{:?}: Hyper não é uma ação de tecla", b.key));
            }
            plan(&b.action, os).map_err(|e| Error::Invalid(format!("{:?}: {e}", b.key)))?;
            let id = (b.hyper, mask(&b.modifiers), key);
            if seen.contains(&id) {
                return invalid(format!("atalho repetido: {:?}", b.key));
            }
            seen.push(id);
        }
        Ok(())
    }
}

fn mask(modifiers: &[Modifier]) -> u8 {
    modifiers.iter().fold(0, |m, k| m | 1 << (*k as u8))
}

/// Repetição automática só faz sentido para volume e rolagem.
fn repeats(action: &CustomAction) -> bool {
    matches!(
        action,
        CustomAction::Builtin {
            name: Builtin::VolumeUp
                | Builtin::VolumeDown
                | Builtin::ScrollUp
                | Builtin::ScrollDown
                | Builtin::WindowWider
                | Builtin::WindowNarrower
                | Builtin::WindowTaller
                | Builtin::WindowShorter
        }
    )
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Decision {
    Pass,
    Swallow,
    /// Entrega a tecla com estes modificadores somados.
    Add(Vec<Modifier>),
    Run(Vec<Op>),
}

/// Estado das teclas enquanto o programa roda.
pub struct Keyboard {
    config: KeyboardConfig,
    os: Os,
    hyper_held: bool,
    swallowed: BTreeSet<String>,
}

impl Keyboard {
    pub fn new(config: KeyboardConfig, os: Os) -> Self {
        Self {
            config,
            os,
            hyper_held: false,
            swallowed: BTreeSet::new(),
        }
    }

    pub fn config(&self) -> &KeyboardConfig {
        &self.config
    }

    /// Troca a configuração sem perder as teclas que estão apertadas.
    pub fn replace(&mut self, config: KeyboardConfig) {
        self.config = config;
        if !self.config.hyper.enabled {
            self.hyper_held = false;
        }
    }

    /// Esquece as teclas apertadas: a escuta parou e solturas podem se perder.
    pub fn release_all(&mut self) {
        self.hyper_held = false;
        self.swallowed.clear();
    }

    /// A tecla do Hyper subiu ou desceu.
    pub fn hyper(&mut self, down: bool) {
        self.hyper_held = down && self.config.hyper.enabled;
    }

    /// `modifiers` são os que o usuário está segurando de verdade.
    pub fn key(&mut self, key: &str, modifiers: &[Modifier], down: bool, repeat: bool) -> Decision {
        if !down {
            if self.swallowed.remove(key) {
                return Decision::Swallow;
            }
            return self.unbound();
        }
        // Tecla que já foi entregue ao app não vira atalho no meio da repetição:
        // engolir a soltura deixaria a tecla presa.
        if repeat && !self.swallowed.contains(key) {
            return self.unbound();
        }
        let held = mask(modifiers);
        let pressed = parse_key(key);
        let mut candidates = self.config.bindings.iter().filter(|b| {
            pressed.is_some() && parse_key(&b.key) == pressed && b.hyper == self.hyper_held
        });
        let found = candidates
            .clone()
            .find(|b| mask(&b.modifiers) == held)
            .or_else(|| candidates.find(|b| b.hyper && b.modifiers.is_empty()));
        let Some(binding) = found else {
            // Soltou o Hyper antes da tecla do atalho: a repetição não vaza.
            if repeat {
                return Decision::Swallow;
            }
            return self.unbound();
        };
        self.swallowed.insert(key.to_string());
        if repeat && !repeats(&binding.action) {
            return Decision::Swallow;
        }
        plan(&binding.action, self.os).map_or(Decision::Swallow, Decision::Run)
    }

    fn unbound(&self) -> Decision {
        if self.hyper_held {
            Decision::Add(self.config.hyper.modifiers.clone())
        } else {
            Decision::Pass
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn builtin(name: Builtin) -> CustomAction {
        CustomAction::Builtin { name }
    }

    fn bind(hyper: bool, modifiers: &[Modifier], key: &str, action: CustomAction) -> KeyBinding {
        KeyBinding {
            hyper,
            modifiers: modifiers.to_vec(),
            key: key.into(),
            action,
        }
    }

    fn keyboard(bindings: Vec<KeyBinding>) -> Keyboard {
        let mut config = KeyboardConfig {
            bindings,
            ..KeyboardConfig::default()
        };
        config.hyper.enabled = true;
        Keyboard::new(config, Os::MacOs)
    }

    #[test]
    fn hyper_adds_its_modifiers_to_unbound_keys_only_while_held() {
        let mut k = keyboard(vec![]);
        assert_eq!(k.key("f", &[], true, false), Decision::Pass);
        k.hyper(true);
        assert!(matches!(k.key("f", &[], true, false), Decision::Add(m) if m.len() == 4));
        k.hyper(false);
        assert_eq!(k.key("f", &[], true, false), Decision::Pass);
    }

    #[test]
    fn a_bound_key_runs_and_its_release_is_swallowed_even_after_hyper() {
        let mut k = keyboard(vec![bind(true, &[], "t", builtin(Builtin::Mute))]);
        k.hyper(true);
        assert!(matches!(k.key("t", &[], true, false), Decision::Run(_)));
        k.hyper(false);
        assert_eq!(k.key("t", &[], false, false), Decision::Swallow);
        assert_eq!(k.key("t", &[], true, false), Decision::Pass);
    }

    #[test]
    fn a_key_already_typed_does_not_become_a_shortcut_while_repeating() {
        let mut k = keyboard(vec![bind(true, &[], "t", builtin(Builtin::VolumeUp))]);
        assert_eq!(k.key("t", &[], true, false), Decision::Pass);
        k.hyper(true);
        assert!(matches!(k.key("t", &[], true, true), Decision::Add(_)));
        assert!(matches!(k.key("t", &[], false, false), Decision::Add(_)));
    }

    #[test]
    fn aliases_name_the_same_key() {
        for (written, physical) in [("esc", "escape"), ("Return", "enter"), (" ", "space")] {
            let mut k = keyboard(vec![bind(true, &[], written, builtin(Builtin::Mute))]);
            k.hyper(true);
            assert!(
                matches!(k.key(physical, &[], true, false), Decision::Run(_)),
                "{written}"
            );
        }
    }

    #[test]
    fn releasing_hyper_first_does_not_leak_the_repeating_key() {
        let mut k = keyboard(vec![bind(true, &[], "t", builtin(Builtin::Mute))]);
        k.hyper(true);
        assert!(matches!(k.key("t", &[], true, false), Decision::Run(_)));
        k.hyper(false);
        assert_eq!(k.key("t", &[], true, true), Decision::Swallow);
        assert_eq!(k.key("t", &[], false, false), Decision::Swallow);
    }

    #[test]
    fn hyper_with_shift_can_do_something_else() {
        let mut k = keyboard(vec![
            bind(true, &[], "left", builtin(Builtin::Mute)),
            bind(
                true,
                &[Modifier::Shift],
                "left",
                builtin(Builtin::PlayPause),
            ),
        ]);
        k.hyper(true);
        assert_eq!(
            k.key("left", &[Modifier::Shift], true, false),
            Decision::Run(vec![Op::Media(crate::custom::MediaKey::PlayPause)])
        );
        k.key("left", &[], false, false);
        assert_eq!(
            k.key("left", &[], true, false),
            Decision::Run(vec![Op::Media(crate::custom::MediaKey::Mute)])
        );
    }

    #[test]
    fn only_volume_and_scroll_repeat() {
        let mut k = keyboard(vec![
            bind(true, &[], "m", builtin(Builtin::Mute)),
            bind(true, &[], "u", builtin(Builtin::VolumeUp)),
        ]);
        k.hyper(true);
        for key in ["m", "u"] {
            assert!(matches!(k.key(key, &[], true, false), Decision::Run(_)));
        }
        assert_eq!(k.key("m", &[], true, true), Decision::Swallow);
        assert!(matches!(k.key("u", &[], true, true), Decision::Run(_)));
    }

    #[test]
    fn a_shortcut_without_hyper_needs_the_exact_modifiers() {
        let mut k = keyboard(vec![bind(
            false,
            &[Modifier::Ctrl],
            "p",
            builtin(Builtin::PlayPause),
        )]);
        assert_eq!(k.key("p", &[], true, false), Decision::Pass);
        assert_eq!(
            k.key("p", &[Modifier::Ctrl, Modifier::Alt], true, false),
            Decision::Pass
        );
        assert!(matches!(
            k.key("p", &[Modifier::Ctrl], true, false),
            Decision::Run(_)
        ));
    }

    #[test]
    fn disabled_hyper_does_nothing() {
        let mut k = Keyboard::new(KeyboardConfig::default(), Os::MacOs);
        k.hyper(true);
        assert_eq!(k.key("a", &[], true, false), Decision::Pass);
    }

    #[test]
    fn validation_keeps_plain_keys_typable_and_refuses_duplicates() {
        let check = |bindings| keyboard(bindings).config.validate(Os::MacOs);
        let mute = || builtin(Builtin::Mute);
        assert!(check(vec![bind(true, &[], "a", mute())]).is_ok());
        assert!(check(vec![bind(false, &[], "a", mute())]).is_err());
        assert!(check(vec![bind(false, &[Modifier::Shift], "a", mute())]).is_err());
        assert!(check(vec![bind(true, &[], "banana", mute())]).is_err());
        assert!(check(vec![bind(true, &[], "a", CustomAction::Hyper)]).is_err());
        assert!(check(vec![
            bind(true, &[], "a", mute()),
            bind(true, &[], "A", mute())
        ])
        .is_err());
    }
}
