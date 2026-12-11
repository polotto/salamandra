//! Comandos do `salamandra`. Cada comando devolve o texto da resposta, para o
//! binário imprimir e para o servidor MCP reaproveitar.

use std::collections::BTreeMap;
use std::fmt::Write;

use salamandra_driver_redragon::buttons::{FireTarget, Modifiers, Shortcut, Special};
use salamandra_driver_redragon::defaults::factory_profile_for;
use salamandra_driver_redragon::{
    keys, macros, map, ButtonAction, DpiLevel, Error, LedMode, Mouse, PollingRate, Transport,
};
use salamandra_hid::HidTransport;

pub const USAGE: &str = "\
uso: salamandra <comando>

  --model <id>                         escolhe o modelo quando há mais de um mouse (ou SALAMANDRA_MODEL)
  devices                              lista os dispositivos conectados e o que cada um faz
  k500 interfaces                      diagnóstico: lista as interfaces HID do teclado e seus descritores
  k500 probe                           diagnóstico: testa a leitura de cada report do teclado
  k500 watch [segundos]                mostra, ao vivo, os bytes do perfil que mudam (só leitura)
  k500 led                             mostra o padrão de luz ativo e seus ajustes
  k500 led <padrão> [--speed 1-4] [--brightness 0-4] [--color 0-7]   GRAVA padrão, velocidade, brilho e cor (padrão 1 a 22; 7 = aleatória)
  k500 set-byte <índice> <hex>         GRAVA um byte do perfil (lê, troca 1 byte, regrava e confere)
  k500 restore <pasta>                 GRAVA de volta o perfil salvo por k500 dump
  k500 keys                            lista a função de cada tecla da matriz (só leitura)
  k500 remap <índice> <tecla>          GRAVA uma tecla da matriz (ex.: remap 1 f5 ou remap 1 media:play; tecla comum, modificador ou mídia)
  k500 restore-keys <pasta>            GRAVA de volta a matriz salva por k500 dump
  k500 macros                          mostra os 32 buffers de macro em bytes (só leitura)
  k500 macro-set <1-32> [--repeat N] <passos...>   GRAVA uma macro (passo: a = apertar e soltar, +a = apertar, -a = soltar, wait=MS = esperar depois do passo anterior)
  k500 macro-key <índice> <1-32> [count|held|press]   GRAVA numa tecla o disparo da macro (repetir N vezes; held = repete enquanto a tecla está apertada; press = liga e desliga a cada aperto)
  k500 restore-macros <pasta>          GRAVA de volta as páginas de macro salvas por k500 dump
  k500 dump <pasta>                    salva as páginas brutas (perfil, teclas e macros) em arquivos, só leitura
  k500 info                            lê (sem gravar) a assinatura e as páginas do teclado K500-B94
  show [perfil]                        mostra a configuração (todos os perfis sem argumento)
  profile <1-5>                        troca o perfil ativo
  led <perfil> <RRGGBB> [modo] [vel]   modo: steady, breathing, flash, off (M908 Impact: + rainbow, wave, alternating, reactive); vel 1-8
      [--brightness 1-3]
  dpi <perfil> <nível 1-5> <dpi>[x<dpiY>] [--off]
  dpi-active <perfil> <nível 1-5>
  rate <perfil> <125|250|500|1000>
  scroll <perfil> <linhas>             velocidade de rolagem
  button <perfil> <botão 1-20> <ação>
  macro <1-15> [clear | set <evento>...]
  reset <perfil | all>                 volta para o padrão de fábrica
  backup <arquivo.json>                salva a configuração inteira, com as macros
  restore <arquivo.json>               grava de volta um backup
  events                               mostra os avisos que o mouse envia (Ctrl+C para sair)

botões: 1 esquerdo, 2 direito, 3 meio, 4 tiro rápido, 5 DPI+, 6 DPI-,
        7-18 laterais 1-12, 19 roda para cima, 20 roda para baixo
ações: left, right, middle, back, forward, disabled, key:<tecla>,
       combo:<ctrl+shift+alt+meta>:<tecla>, media:<play|stop|prev|next|volup|voldown|mute>,
       macro:<1-15>[:repeat|:<vezes>], fire:<left|right|middle|tecla>:<vezes>:<ms>,
       special:<dpi-cycle|dpi-up|dpi-down|scroll-up|scroll-down|profile|rate-up|rate-down|led-mode>,
       shortcut:<cut|copy|paste|select-all|find|new|print|save|switch-window|close-window|
                 files|run|desktop|lock|home|back|forward|stop|refresh|search|favorites|mail>
macro: down:<tecla> up:<tecla> tap:<tecla> mdown:<left|right|middle> mup:<...> click:<...> delay:<ms>
       ex.: salamandra macro 3 set down:lmeta tap:v up:lmeta
tecla: a-z, 0-9, f1-f24, enter, esc, space, tab, lmeta (cmd/win), lshift, lalt, lctrl, kp_plus...
";

const MEDIA: [(&str, u8); 7] = [
    ("play", 0xCD),
    ("stop", 0xB7),
    ("prev", 0xB6),
    ("next", 0xB5),
    ("volup", 0xE9),
    ("voldown", 0xEA),
    ("mute", 0xE2),
];

const SPECIAL: [(&str, Special); 9] = [
    ("dpi-cycle", Special::DpiCycle),
    ("dpi-up", Special::DpiUp),
    ("dpi-down", Special::DpiDown),
    ("scroll-up", Special::ScrollUp),
    ("scroll-down", Special::ScrollDown),
    ("profile", Special::ProfileSwitch),
    ("rate-up", Special::RateUp),
    ("rate-down", Special::RateDown),
    ("led-mode", Special::LedModeSwitch),
];

const SHORTCUTS: [(&str, Shortcut); 22] = [
    ("cut", Shortcut::Cut),
    ("copy", Shortcut::Copy),
    ("paste", Shortcut::Paste),
    ("select-all", Shortcut::SelectAll),
    ("find", Shortcut::Find),
    ("new", Shortcut::New),
    ("print", Shortcut::Print),
    ("save", Shortcut::Save),
    ("switch-window", Shortcut::SwitchWindow),
    ("close-window", Shortcut::CloseWindow),
    ("files", Shortcut::OpenFileManager),
    ("run", Shortcut::Run),
    ("desktop", Shortcut::ShowDesktop),
    ("lock", Shortcut::Lock),
    ("home", Shortcut::BrowserHome),
    ("back", Shortcut::BrowserBack),
    ("forward", Shortcut::BrowserForward),
    ("stop", Shortcut::BrowserStop),
    ("refresh", Shortcut::BrowserRefresh),
    ("search", Shortcut::BrowserSearch),
    ("favorites", Shortcut::BrowserFavorites),
    ("mail", Shortcut::Mail),
];

/// Escreve uma linha na saída do comando (escrever em `String` não falha).
macro_rules! say {
    ($out:expr, $($arg:tt)*) => {{
        let _ = writeln!($out, $($arg)*);
    }};
}

fn invalid(msg: impl Into<String>) -> Error {
    Error::Invalid(msg.into())
}

fn profile_arg(s: &str) -> Result<usize, Error> {
    match s.parse::<usize>() {
        Ok(n @ 1..=5) => Ok(n - 1),
        _ => Err(invalid(format!("perfil inválido: {s}"))),
    }
}

fn number<T: std::str::FromStr>(s: &str, what: &str) -> Result<T, Error> {
    s.parse()
        .map_err(|_| invalid(format!("{what} inválido: {s}")))
}

fn key_arg(s: &str) -> Result<u8, Error> {
    keys::usage(s).ok_or_else(|| invalid(format!("tecla desconhecida: {s}")))
}

fn lookup<T: Copy>(table: &[(&str, T)], name: &str, what: &str) -> Result<T, Error> {
    table
        .iter()
        .find(|(n, _)| *n == name)
        .map(|(_, v)| *v)
        .ok_or_else(|| invalid(format!("{what} inválido: {name}")))
}

pub fn parse_action(s: &str) -> Result<ButtonAction, Error> {
    let parts: Vec<&str> = s.split(':').collect();
    Ok(match parts.as_slice() {
        ["left"] => ButtonAction::LeftClick,
        ["right"] => ButtonAction::RightClick,
        ["middle"] => ButtonAction::MiddleClick,
        ["back"] => ButtonAction::Back,
        ["forward"] => ButtonAction::Forward,
        ["disabled"] => ButtonAction::Disabled,
        ["key", k] => ButtonAction::Key(key_arg(k)?),
        ["combo", mods, k] => {
            let mut m = 0;
            for name in mods.split('+') {
                m |= match name {
                    "ctrl" => Modifiers::CTRL,
                    "shift" => Modifiers::SHIFT,
                    "alt" => Modifiers::ALT,
                    "meta" | "cmd" | "win" => Modifiers::META,
                    _ => return Err(invalid(format!("modificador inválido: {name}"))),
                };
            }
            ButtonAction::Combo {
                modifiers: Modifiers(m),
                key: key_arg(k)?,
            }
        }
        ["media", m] => ButtonAction::Media(lookup(&MEDIA, m, "mídia")?),
        ["special", sp] => ButtonAction::Special(lookup(&SPECIAL, sp, "função")?),
        ["shortcut", sc] => ButtonAction::Shortcut(lookup(&SHORTCUTS, sc, "atalho")?),
        ["macro", n, rest @ ..] => {
            let n: usize = number(n, "macro")?;
            if !(1..=map::MACRO_COUNT).contains(&n) {
                return Err(invalid(format!("macro deve ser 1 a {}", map::MACRO_COUNT)));
            }
            let index = (n - 1) as u8;
            match rest {
                [] => ButtonAction::Macro {
                    index,
                    repeat_while_held: false,
                    count: 1,
                },
                ["repeat"] => ButtonAction::Macro {
                    index,
                    repeat_while_held: true,
                    count: 1,
                },
                [times] => ButtonAction::Macro {
                    index,
                    repeat_while_held: false,
                    count: number(times, "repetição")?,
                },
                _ => return Err(invalid(format!("ação inválida: {s}"))),
            }
        }
        ["fire", target, times, ms] => {
            let target = match *target {
                "left" => FireTarget::Left,
                "right" => FireTarget::Right,
                "middle" => FireTarget::Middle,
                k => FireTarget::Key(key_arg(k)?),
            };
            ButtonAction::Fire {
                target,
                times: number(times, "vezes")?,
                delay_ms: number(ms, "atraso")?,
            }
        }
        _ => return Err(invalid(format!("ação inválida: {s}"))),
    })
}

pub fn describe(a: &ButtonAction) -> String {
    match a {
        ButtonAction::Disabled => "desabilitado".into(),
        ButtonAction::LeftClick => "clique esquerdo".into(),
        ButtonAction::RightClick => "clique direito".into(),
        ButtonAction::MiddleClick => "clique do meio".into(),
        ButtonAction::Back => "voltar".into(),
        ButtonAction::Forward => "avançar".into(),
        ButtonAction::Key(k) => format!("tecla {}", keys::name(*k)),
        ButtonAction::Combo { modifiers, key } => {
            let mut parts: Vec<String> = [
                (Modifiers::CTRL, "ctrl"),
                (Modifiers::SHIFT, "shift"),
                (Modifiers::ALT, "alt"),
                (Modifiers::META, "meta"),
            ]
            .iter()
            .filter(|(m, _)| modifiers.has(*m))
            .map(|(_, n)| n.to_string())
            .collect();
            parts.push(keys::name(*key));
            format!("combo {}", parts.join("+"))
        }
        ButtonAction::Media(u) => {
            format!(
                "mídia {}",
                MEDIA
                    .iter()
                    .find(|(_, v)| v == u)
                    .map_or_else(|| format!("0x{u:02x}"), |(n, _)| n.to_string())
            )
        }
        ButtonAction::Fire {
            target,
            times,
            delay_ms,
        } => {
            let t = match target {
                FireTarget::Left => "esquerdo".to_string(),
                FireTarget::Right => "direito".to_string(),
                FireTarget::Middle => "meio".to_string(),
                FireTarget::Key(k) => format!("tecla {}", keys::name(*k)),
            };
            format!("tiro rápido {t}, {times} vezes, {delay_ms} ms")
        }
        ButtonAction::Macro {
            index,
            repeat_while_held,
            count,
        } => {
            if *repeat_while_held {
                format!("macro {} (repete enquanto segura)", index + 1)
            } else {
                format!("macro {}, {count}x", index + 1)
            }
        }
        ButtonAction::Special(s) => format!(
            "função {}",
            SPECIAL.iter().find(|(_, v)| v == s).map_or("?", |(n, _)| n)
        ),
        ButtonAction::Shortcut(s) => format!(
            "atalho {}",
            SHORTCUTS
                .iter()
                .find(|(_, v)| v == s)
                .map_or("?", |(n, _)| n)
        ),
        ButtonAction::Raw(b) => {
            format!("código {:02x} {:02x} {:02x} {:02x}", b[0], b[1], b[2], b[3])
        }
    }
}

fn describe_led(mode: LedMode) -> String {
    match mode {
        LedMode::Off => "desligado".into(),
        LedMode::Steady => "fixo".into(),
        LedMode::Breathing { speed } => format!("respirar (vel {speed})"),
        LedMode::Flash { speed } => format!("piscar (vel {speed})"),
        LedMode::Cycle => "ciclo".into(),
        LedMode::Rainbow { speed } => format!("arco-íris (vel {speed})"),
        LedMode::Wave { speed } => format!("onda (vel {speed})"),
        LedMode::Alternating { speed } => format!("alternado (vel {speed})"),
        LedMode::Reactive { speed } => format!("reativo (vel {speed})"),
    }
}

fn show<T: Transport>(
    out: &mut String,
    mouse: &mut Mouse<T>,
    p: usize,
    active: usize,
) -> Result<(), Error> {
    let prof = mouse.profile(p)?;
    say!(
        out,
        "Perfil {}{}",
        p + 1,
        if p == active { " (ativo)" } else { "" }
    );
    say!(
        out,
        "  polling: {}",
        prof.polling_rate
            .map_or("?".into(), |r| format!("{} Hz", r.hertz()))
    );
    say!(out, "  rolagem: {} linha(s)", prof.scroll_speed);
    let [r, g, b] = prof.led.rgb;
    say!(
        out,
        "  LED: #{r:02X}{g:02X}{b:02X}, {}, brilho {}",
        describe_led(prof.led.mode),
        prof.led.brightness
    );
    for (i, l) in prof.dpi_levels.iter().enumerate() {
        let value = if l.x == l.y {
            l.x.to_string()
        } else {
            format!("{}x{}", l.x, l.y)
        };
        let mark = if i == prof.active_dpi_level { "*" } else { " " };
        say!(
            out,
            "  DPI {}{mark} {value}{}",
            i + 1,
            if l.enabled { "" } else { " (desligado)" }
        );
    }
    for &i in mouse.spec().buttons {
        say!(out, "  botão {:2}: {}", i + 1, describe(&prof.buttons[i]));
    }
    Ok(())
}

/// Lê o perfil, aplica `change` e grava só o que mudou.
fn edit<T: Transport>(
    mouse: &mut Mouse<T>,
    p: usize,
    change: impl FnOnce(&mut salamandra_driver_redragon::Profile) -> Result<(), Error>,
) -> Result<(), Error> {
    let old = mouse.profile(p)?;
    let mut new = old.clone();
    change(&mut new)?;
    mouse.update_profile(p, &old, &new)
}

/// Fica escutando os avisos do mouse e imprime cada um. Só volta com erro.
pub fn watch_events() -> Result<(), Error> {
    let t = HidTransport::open()?;
    println!("escutando o mouse (Ctrl+C para sair)");
    loop {
        if let Some(r) = t.read_event(1000)? {
            println!("{}", salamandra_driver_redragon::packet::hex(&r));
        }
    }
}

/// Abre o mouse e executa um comando, devolvendo o texto da resposta.
/// `events` não passa por aqui: é um fluxo sem fim (ver [`watch_events`]).
pub fn run(args: &[String]) -> Result<String, Error> {
    let env_model = std::env::var("SALAMANDRA_MODEL").ok();
    let (model, args) = match args {
        [flag, id, rest @ ..] if flag == "--model" => (Some(id.clone()), rest),
        _ => (None, args),
    };
    let Some(cmd) = args.first() else {
        return Ok(USAGE.to_string());
    };
    if cmd == "--help" || cmd == "-h" {
        return Ok(USAGE.to_string());
    }
    let a: Vec<&str> = args[1..].iter().map(String::as_str).collect();
    if cmd == "events" {
        return Err(invalid("events só funciona no terminal"));
    }
    if cmd == "k500" {
        return match a.as_slice() {
            ["info"] => k500_info(salamandra_hid::K500Transport::open()?),
            ["interfaces"] => {
                let lines = salamandra_hid::k500_interfaces()?;
                Ok(if lines.is_empty() {
                    "nenhuma interface do teclado\n".to_string()
                } else {
                    lines.join("\n") + "\n"
                })
            }
            ["macros"] => {
                let mut kb =
                    salamandra_driver_k500::Keyboard::new(salamandra_hid::K500Transport::open()?);
                let mut pages = Vec::new();
                for page in salamandra_driver_k500::page::MACROS {
                    pages.push(kb.read_macro_page(page)?);
                }
                let text = format_macros(&pages);
                Ok(if text.is_empty() {
                    "nenhuma macro gravada (ou a leitura veio zerada; tente de novo)\n".to_string()
                } else {
                    text
                })
            }
            ["probe"] => Ok(salamandra_hid::k500_probe()?.join("\n") + "\n"),
            ["watch"] | ["watch", _] => Err(invalid("k500 watch só funciona no terminal")),
            ["led", rest @ ..] => k500_led(salamandra_hid::K500Transport::open()?, rest),
            ["set-byte", index, value] => {
                let index: usize = index.parse().map_err(|_| invalid("índice inválido"))?;
                let value = u8::from_str_radix(value.trim_start_matches("0x"), 16)
                    .map_err(|_| invalid("valor inválido (use hexadecimal, ex.: 0c)"))?;
                let mut kb =
                    salamandra_driver_k500::Keyboard::new(salamandra_hid::K500Transport::open()?);
                let old = kb.set_profile_byte(index, value)?;
                Ok(format!(
                    "byte {index}: 0x{old:02x} -> 0x{value:02x} (conferido). Para voltar: k500 set-byte {index} {old:02x}\n"
                ))
            }
            ["restore", dir] => {
                let path = std::path::Path::new(dir).join("profile-b6.bin");
                let block = std::fs::read(&path).map_err(|e| Error::Io(e.to_string()))?;
                salamandra_driver_k500::check_profile_block(&block)?;
                let mut kb =
                    salamandra_driver_k500::Keyboard::new(salamandra_hid::K500Transport::open()?);
                if !kb.is_k500()? {
                    return Err(invalid("não é um K500-B94; nada foi gravado"));
                }
                kb.write_profile(salamandra_driver_k500::page::PROFILE, &block)?;
                let now = kb.read_profile(salamandra_driver_k500::page::PROFILE)?;
                Ok(if now == block {
                    "perfil restaurado e conferido\n".to_string()
                } else {
                    "gravado, mas a leitura difere do arquivo\n".to_string()
                })
            }
            ["keys"] => k500_keys(salamandra_hid::K500Transport::open()?),
            ["remap", index, key] => {
                k500_remap(salamandra_hid::K500Transport::open()?, index, key)
            }
            ["macro-set", n, rest @ ..] => {
                k500_macro_set(salamandra_hid::K500Transport::open()?, n, rest)
            }
            ["macro-key", index, n] => {
                k500_macro_key(salamandra_hid::K500Transport::open()?, index, n, "count")
            }
            ["macro-key", index, n, mode] => {
                k500_macro_key(salamandra_hid::K500Transport::open()?, index, n, mode)
            }
            ["restore-macros", dir] => {
                k500_restore_macros(salamandra_hid::K500Transport::open()?, dir)
            }
            ["restore-keys", dir] => {
                k500_restore_keys(salamandra_hid::K500Transport::open()?, dir)
            }
            ["dump", dir] => k500_dump(salamandra_hid::K500Transport::open()?, dir),
            _ => Err(invalid(
                "uso: salamandra k500 <info|led|interfaces|probe|watch|dump <pasta>|set-byte <i> <hex>|restore <pasta>>",
            )),
        };
    }
    if cmd == "devices" {
        return devices();
    }
    let mut mouse = salamandra_hid::open_model(model.as_deref().or(env_model.as_deref()))?;
    execute(&mut mouse, cmd, &a)
}

/// `k500 keys`: função de cada tecla da matriz, só leitura.
pub fn k500_keys<T: Transport>(transport: T) -> Result<String, Error> {
    use salamandra_driver_k500::{keys, page, Keyboard, KEY_SLOTS};
    let mut kb = Keyboard::new(transport);
    if !kb.is_k500()? {
        return Err(invalid("não é um K500-B94"));
    }
    let matrix = kb.read_keys(page::KEYS)?;
    let mut out = String::new();
    for index in 0..KEY_SLOTS {
        let entry = keys::resolve(&matrix, index)?;
        if entry != keys::Entry::Empty {
            say!(out, "{index:3}  {}", keys::describe(entry));
        }
    }
    Ok(out)
}

/// `k500 remap <índice> <tecla>`: troca uma tecla da matriz, com as proteções do driver.
pub fn k500_remap<T: Transport>(transport: T, index: &str, key: &str) -> Result<String, Error> {
    use salamandra_driver_k500::{keys, Keyboard};
    let index: usize = index.parse().map_err(|_| invalid("índice inválido"))?;
    // `media:play` troca por mídia; qualquer outro nome é uma tecla comum.
    let media = key.strip_prefix("media:").map(|n| {
        keys::parse_media(n)
            .ok_or_else(|| invalid("mídia desconhecida (play, stop, previous, next, volume-up...)"))
    });
    let new = match media {
        Some(usage) => keys::Entry::Media(usage?),
        None => keys::Entry::Key(keys::parse_usage(key)?),
    };
    let mut kb = Keyboard::new(transport);
    let before = kb.update_keys(|m| match new {
        keys::Entry::Media(u) => keys::with_media(m, index, u),
        keys::Entry::Key(u) => keys::with_key(m, index, u),
        _ => Err(invalid("tipo de tecla não suportado")),
    })?;
    let old = keys::resolve(&before, index)?;
    let old_name = keys::describe(old);
    let now = keys::describe(new);
    let undo = match old {
        keys::Entry::Key(u) | keys::Entry::Modifier(u) => format!(
            "k500 remap {index} {}",
            keys::usage_name(u).unwrap_or(&old_name)
        ),
        keys::Entry::Media(u) if keys::media_name(u).is_some() => {
            format!("k500 remap {index} {old_name}")
        }
        _ => "k500 restore-keys <pasta do dump>".to_string(),
    };
    Ok(format!(
        "tecla {index}: {old_name} -> {now} (conferido). Para voltar: {undo}\n"
    ))
}

/// `k500 restore-keys <pasta>`: grava de volta a matriz salva por `k500 dump`.
pub fn k500_restore_keys<T: Transport>(transport: T, dir: &str) -> Result<String, Error> {
    use salamandra_driver_k500::{keys, Keyboard};
    let path = std::path::Path::new(dir).join("keys-d4.bin");
    let matrix = std::fs::read(&path).map_err(|e| Error::Io(format!("{}: {e}", path.display())))?;
    keys::check_matrix_block(&matrix)?;
    Keyboard::new(transport).update_keys(|_| Ok(matrix.clone()))?;
    Ok("matriz restaurada e conferida\n".to_string())
}

/// Só leitura: assinatura, perfil e matriz de teclas do K500-B94.
pub fn k500_info<T: Transport>(transport: T) -> Result<String, Error> {
    use salamandra_driver_k500::{describe_signature, page, Keyboard};
    let mut kb = Keyboard::new(transport);
    let sig = kb.signature()?;
    let mut out = String::new();
    say!(out, "assinatura: {}", describe_signature(&sig));
    if !kb.is_k500()? {
        // O USB ID já é o do K500-B94; a assinatura diferente só é anotada.
        say!(
            out,
            "aviso: assinatura diferente da esperada; seguindo só com leitura"
        );
    }
    say!(
        out,
        "perfil (0x{:02x}): {}",
        page::PROFILE,
        salamandra_driver_redragon::packet::hex(&kb.read_profile(page::PROFILE)?)
    );
    let keys = kb.read_keys(page::KEYS)?;
    say!(
        out,
        "matriz de teclas (0x{:02x}): {} bytes, {} bytes não nulos",
        page::KEYS,
        keys.len(),
        keys.iter().filter(|b| **b != 0).count()
    );
    Ok(out)
}

/// `k500 led`: sem argumentos, só mostra; com padrão e/ou ajustes, grava (com as proteções do driver).
pub fn k500_led<T: Transport>(transport: T, args: &[&str]) -> Result<String, Error> {
    use salamandra_driver_k500::{led, page, Keyboard};
    let mut kb = Keyboard::new(transport);
    if !kb.is_k500()? {
        return Err(invalid("não é um K500-B94"));
    }
    let wants_change = !args.is_empty();
    let mut pattern: Option<u8> = None;
    let (mut speed, mut brightness, mut color) = (None, None, None);
    let mut it = args.iter();
    while let Some(arg) = it.next() {
        let number = |v: Option<&&str>| -> Result<u8, Error> {
            v.and_then(|v| v.parse().ok())
                .ok_or_else(|| invalid(format!("{arg} precisa de um número")))
        };
        match *arg {
            "--speed" => speed = Some(number(it.next())?),
            "--brightness" => brightness = Some(number(it.next())?),
            "--color" => color = Some(number(it.next())?),
            n if n.parse::<u8>().is_ok() && pattern.is_none() => pattern = n.parse().ok(),
            other => return Err(invalid(format!("argumento desconhecido: {other}"))),
        }
    }
    let before = if wants_change {
        kb.update_profile(|block| {
            let target = match pattern {
                Some(p) => p,
                None => led::pattern(block)?,
            };
            let mut out = led::with_pattern(block, target)?;
            if speed.is_some() || brightness.is_some() {
                out = led::with_speed_brightness(&out, target, speed, brightness)?;
            }
            if let Some(c) = color {
                out = led::with_color(&out, target, c)?;
            }
            Ok(out)
        })?
    } else {
        kb.read_profile(page::PROFILE)?
    };
    let now = if wants_change {
        kb.read_profile(page::PROFILE)?
    } else {
        before.clone()
    };
    let active = led::pattern(&now)?;
    let mut out = String::new();
    if wants_change {
        say!(
            out,
            "gravado e conferido. Para voltar: k500 led {} (padrão antes) ou k500 restore <pasta do dump>",
            led::pattern(&before)?
        );
    }
    let label = led::name(active).map_or(String::new(), |(_, pt)| format!(" ({pt})"));
    say!(out, "padrão ativo: {active}{label}");
    match (led::settings(&now, active), led::capabilities(active)) {
        (Ok(s), Some(c)) => {
            say!(
                out,
                "velocidade: {}{}  brilho: {}{}  cor: {}",
                s.speed,
                if c.speed {
                    ""
                } else {
                    " (este padrão não usa)"
                },
                s.brightness,
                if c.brightness {
                    ""
                } else {
                    " (este padrão não usa)"
                },
                if s.color == led::COLOR_RANDOM {
                    "aleatória".to_string()
                } else {
                    s.color.to_string()
                }
            );
        }
        _ => say!(out, "este padrão não tem ajustes no perfil"),
    }
    Ok(out)
}

/// Bytes que mudaram entre duas leituras: (índice, antes, depois).
pub fn changed_bytes(old: &[u8], new: &[u8]) -> Vec<(usize, u8, u8)> {
    old.iter()
        .zip(new)
        .enumerate()
        .filter(|(_, (a, b))| a != b)
        .map(|(i, (a, b))| (i, *a, *b))
        .collect()
}

/// Só leitura: lê o perfil do K500-B94 a cada 400 ms e imprime o que muda
/// (por exemplo, ao trocar o padrão de luz no teclado). Para com Ctrl+C ou
/// depois de `seconds` (padrão: 120).
pub fn k500_watch(seconds: Option<&str>) -> Result<(), Error> {
    use salamandra_driver_k500::{page, Keyboard};
    let limit = match seconds {
        Some(s) => s
            .parse::<u64>()
            .map_err(|_| invalid("segundos inválidos"))?,
        None => 120,
    };
    let mut kb = Keyboard::new(salamandra_hid::K500Transport::open()?);
    let mut last = kb.read_profile(page::PROFILE)?;
    println!(
        "observando o perfil (0x{:02x}) por {limit} s; mude algo no teclado (Ctrl+C para sair)",
        page::PROFILE
    );
    let started = std::time::Instant::now();
    while started.elapsed().as_secs() < limit {
        std::thread::sleep(std::time::Duration::from_millis(400));
        let now = kb.read_profile(page::PROFILE)?;
        for (i, before, after) in changed_bytes(&last, &now) {
            println!(
                "{:>6.1}s  byte {i:>3}: 0x{before:02x} -> 0x{after:02x}",
                started.elapsed().as_secs_f32()
            );
        }
        last = now;
    }
    Ok(())
}

/// Só leitura: grava as páginas brutas em `<pasta>/profile-b6.bin` e `keys-d4.bin`,
/// para comparar antes e depois de mudar algo no teclado.
pub fn k500_dump<T: Transport>(transport: T, dir: &str) -> Result<String, Error> {
    use salamandra_driver_k500::{page, Keyboard};
    let mut kb = Keyboard::new(transport);
    let profile = kb.read_profile(page::PROFILE)?;
    let keys = kb.read_keys(page::KEYS)?;
    std::fs::create_dir_all(dir).map_err(|e| Error::Io(e.to_string()))?;
    let mut out = String::new();
    let mut macro_pages = Vec::new();
    for page in page::MACROS {
        macro_pages.push((format!("macros-{page:02x}.bin"), kb.read_macro_page(page)?));
    }
    let mut files = vec![
        ("profile-b6.bin".to_string(), profile),
        ("keys-d4.bin".to_string(), keys),
    ];
    files.extend(macro_pages);
    // Nunca apaga um dump anterior: o uso é comparar antes e depois.
    for (name, _) in &files {
        let path = std::path::Path::new(dir).join(name);
        if path.exists() {
            return Err(invalid(format!(
                "{} já existe; use outra pasta",
                path.display()
            )));
        }
    }
    for (name, bytes) in &files {
        let path = std::path::Path::new(dir).join(name);
        std::fs::write(&path, bytes).map_err(|e| Error::Io(e.to_string()))?;
        say!(out, "{}: {} bytes", path.display(), bytes.len());
    }
    Ok(out)
}

/// Lista os 32 buffers: macro decodificada, ou os bytes quando o formato não é suportado.
pub fn format_macros(pages: &[Vec<u8>]) -> String {
    use salamandra_driver_k500::macros::{decode, BUFFER_LEN};
    let mut out = String::new();
    for (n, buf) in pages.iter().flat_map(|p| p.chunks(BUFFER_LEN)).enumerate() {
        if buf.iter().all(|b| *b == 0) {
            continue;
        }
        match decode(buf) {
            Ok(m) => {
                let steps: Vec<String> = m
                    .events
                    .iter()
                    .map(|e| {
                        let name = salamandra_driver_k500::keys::usage_name(e.key)
                            .map(str::to_string)
                            .unwrap_or_else(|| format!("0x{:02x}", e.key));
                        format!("{}{name}({}ms)", if e.down { '+' } else { '-' }, e.delay_ms)
                    })
                    .collect();
                say!(
                    out,
                    "macro {:2}: repetir {}  {}",
                    n + 1,
                    m.repeat,
                    steps.join(" ")
                );
            }
            Err(_) => {
                let hex: Vec<String> = buf.iter().take(24).map(|b| format!("{b:02x}")).collect();
                say!(
                    out,
                    "macro {:2}: formato não suportado: {} ...",
                    n + 1,
                    hex.join(" ")
                );
            }
        }
    }
    out
}

/// Passos de macro: `a` (apertar e soltar), `+a`, `-a`, `wait=MS` (espera do passo anterior).
fn parse_macro_steps(steps: &[&str]) -> Result<Vec<salamandra_driver_k500::macros::Event>, Error> {
    use salamandra_driver_k500::{keys, macros::Event};
    const DEFAULT_WAIT: u32 = 10;
    let mut events: Vec<Event> = Vec::new();
    for step in steps {
        if let Some(ms) = step.strip_prefix("wait=") {
            let ms: u32 = ms
                .parse()
                .map_err(|_| invalid("espera inválida (wait=MS)"))?;
            events
                .last_mut()
                .ok_or_else(|| invalid("wait= vem depois de um passo"))?
                .delay_ms = ms;
            continue;
        }
        let (down, up, name) = match (step.strip_prefix('+'), step.strip_prefix('-')) {
            (Some(name), _) => (true, false, name),
            (_, Some(name)) => (false, true, name),
            _ => (true, true, *step),
        };
        let key = keys::parse_usage(name)?;
        let ev = |down| Event {
            key,
            down,
            delay_ms: DEFAULT_WAIT,
        };
        if down {
            events.push(ev(true));
        }
        if up {
            events.push(ev(false));
        }
    }
    Ok(events)
}

/// `k500 macro-set <1-32> [--repeat N] <passos...>`: grava a macro no buffer.
pub fn k500_macro_set<T: Transport>(transport: T, n: &str, args: &[&str]) -> Result<String, Error> {
    use salamandra_driver_k500::{macros::Macro, Keyboard};
    let buffer = macro_number(n)?;
    let (repeat, steps) = match args {
        ["--repeat", count, rest @ ..] => (
            count
                .parse::<u16>()
                .map_err(|_| invalid("--repeat precisa de um número"))?,
            rest,
        ),
        rest => (1, rest),
    };
    if steps.is_empty() {
        return Err(invalid("faltam os passos da macro (ex.: ctrl+c ou a b c)"));
    }
    let events = parse_macro_steps(steps)?;
    let count = events.len();
    let mut kb = Keyboard::new(transport);
    kb.set_macro(buffer, &Macro { repeat, events })?;
    Ok(format!(
        "macro {n}: {count} eventos gravados e conferidos. Para voltar: k500 restore-macros <pasta do dump>\n"
    ))
}

fn macro_number(n: &str) -> Result<usize, Error> {
    let n: usize = n.parse().map_err(|_| invalid("número de macro inválido"))?;
    if !(1..=salamandra_driver_k500::macros::BUFFER_COUNT).contains(&n) {
        return Err(invalid("macro de 1 a 32"));
    }
    Ok(n - 1)
}

/// `k500 macro-key <índice> <1-32> [count|held|press]`: a tecla passa a disparar a macro.
pub fn k500_macro_key<T: Transport>(
    transport: T,
    index: &str,
    n: &str,
    mode: &str,
) -> Result<String, Error> {
    use salamandra_driver_k500::{keys, keys::MacroMode, Keyboard};
    let index: usize = index.parse().map_err(|_| invalid("índice inválido"))?;
    let buffer = macro_number(n)?;
    let mode = match mode {
        "count" => MacroMode::Count,
        "held" => MacroMode::UntilReleased,
        "press" => MacroMode::UntilPressed,
        _ => return Err(invalid("modo: count, held ou press")),
    };
    let mut kb = Keyboard::new(transport);
    let before = kb.update_keys(|m| keys::with_macro(m, index, buffer, mode))?;
    let old = keys::describe(keys::resolve(&before, index)?);
    let undo = if k500_remap_accepts(&old) {
        format!("k500 remap {index} {old}")
    } else {
        "k500 restore-keys <pasta do dump>".to_string()
    };
    Ok(format!(
        "tecla {index}: {old} -> macro:{n} (conferido). Para voltar: {undo}\n"
    ))
}

/// `true` se o `remap` aceita esse nome (tecla ou `media:nome`).
fn k500_remap_accepts(name: &str) -> bool {
    use salamandra_driver_k500::keys;
    match name.strip_prefix("media:") {
        Some(media) => keys::parse_media(media).is_some(),
        None => keys::parse_usage(name).is_ok(),
    }
}

/// `k500 restore-macros <pasta>`: grava de volta as páginas de macro salvas por `k500 dump`.
pub fn k500_restore_macros<T: Transport>(transport: T, dir: &str) -> Result<String, Error> {
    use salamandra_driver_k500::{page, Keyboard};
    let mut pages = Vec::new();
    for p in page::MACROS {
        let path = std::path::Path::new(dir).join(format!("macros-{p:02x}.bin"));
        let data =
            std::fs::read(&path).map_err(|e| Error::Io(format!("{}: {e}", path.display())))?;
        pages.push((p, data));
    }
    // Confere tudo antes de gravar: uma página ruim não deixa as outras pela metade.
    if let Some((p, _)) = pages
        .iter()
        .find(|(_, d)| d.len() != 1024 || d.iter().all(|b| *b == 0))
    {
        return Err(invalid(format!(
            "macros-{p:02x}.bin inválido (tamanho ou zerado); nada foi gravado"
        )));
    }
    let mut kb = Keyboard::new(transport);
    for (p, data) in &pages {
        kb.restore_macro_page(*p, data)?;
    }
    Ok("macros restauradas e conferidas\n".to_string())
}

/// Dispositivos conectados, de todos os drivers compilados.
fn devices() -> Result<String, Error> {
    let registry = salamandra_drivers::registry();
    Ok(format_devices(&salamandra_hid::connected_devices(
        &registry,
    )?))
}

fn format_devices(list: &[&salamandra_device::DeviceInfo]) -> String {
    if list.is_empty() {
        return "nenhum dispositivo suportado conectado\n".to_string();
    }
    let mut out = String::new();
    for d in list {
        let caps: Vec<&str> = d.capabilities.iter().map(|c| c.as_str()).collect();
        let _ = writeln!(
            out,
            "{} [{}] {:04x}:{:04x} {}: {}",
            d.model,
            d.kind.as_str(),
            d.vendor_id,
            d.product_id,
            d.name,
            caps.join(", ")
        );
    }
    out
}

/// Executa um comando num mouse já aberto (os testes usam um transporte falso).
pub fn execute<T: Transport>(mouse: &mut Mouse<T>, cmd: &str, a: &[&str]) -> Result<String, Error> {
    let writes = !matches!(cmd, "show" | "backup") && !(cmd == "macro" && a.len() == 1);
    let text = run_command(mouse, cmd, a)?;
    match mouse.spec().warning() {
        Some(w) if writes => Ok(format!("{w}\n{text}")),
        _ => Ok(text),
    }
}

fn run_command<T: Transport>(mouse: &mut Mouse<T>, cmd: &str, a: &[&str]) -> Result<String, Error> {
    let mut out = String::new();
    match (cmd, a) {
        ("show", rest) if rest.len() <= 1 => {
            let active = mouse.active_profile()?;
            let list: Vec<usize> = match rest.first() {
                Some(p) => vec![profile_arg(p)?],
                None => (0..map::PROFILE_COUNT).collect(),
            };
            let release = mouse.transport_mut().release();
            let spec = mouse.spec();
            say!(
                out,
                "Modelo: {} ({:04x}:{:04x}{})",
                spec.name,
                spec.vendor_id,
                spec.product_id,
                release.map_or(String::new(), |r| format!(", versão {r}"))
            );
            if let Some(w) = spec.warning() {
                say!(out, "{w}");
            }
            for p in list {
                show(&mut out, mouse, p, active)?;
            }
        }
        ("profile", [p]) => mouse.set_active_profile(profile_arg(p)?)?,
        ("led", [p, rest @ ..]) if !rest.is_empty() => {
            let p = profile_arg(p)?;
            let mut rest = rest.to_vec();
            let mut brightness = None;
            if let Some(i) = rest.iter().position(|x| *x == "--brightness") {
                brightness = Some(number::<u8>(
                    rest.get(i + 1).copied().unwrap_or(""),
                    "brilho",
                )?);
                rest.drain(i..(i + 2).min(rest.len()));
            }
            let hex = rest[0].trim_start_matches('#');
            let v = u32::from_str_radix(hex, 16)
                .ok()
                .filter(|_| hex.len() == 6)
                .ok_or_else(|| invalid(format!("cor inválida: {}", rest[0])))?;
            let speed: u8 = rest.get(2).map_or(Ok(4), |s| number(s, "velocidade"))?;
            let mode = match rest.get(1).copied().unwrap_or("steady") {
                "steady" => LedMode::Steady,
                "breathing" => LedMode::Breathing { speed },
                "flash" => LedMode::Flash { speed },
                "rainbow" => LedMode::Rainbow { speed },
                "wave" => LedMode::Wave { speed },
                "alternating" => LedMode::Alternating { speed },
                "reactive" => LedMode::Reactive { speed },
                "off" => LedMode::Off,
                m => return Err(invalid(format!("modo inválido: {m}"))),
            };
            edit(mouse, p, |prof| {
                prof.led.rgb = [(v >> 16) as u8, (v >> 8) as u8, v as u8];
                prof.led.mode = mode;
                if let Some(b) = brightness {
                    prof.led.brightness = b;
                }
                Ok(())
            })?;
        }
        ("dpi", [p, level, value, rest @ ..]) if rest.len() <= 1 => {
            let p = profile_arg(p)?;
            let i: usize = number(level, "nível")?;
            if !(1..=5).contains(&i) {
                return Err(invalid("nível deve ser 1 a 5"));
            }
            let xy: Vec<u32> = value
                .split('x')
                .map(|v| number(v, "DPI"))
                .collect::<Result<_, _>>()?;
            let mut l = match xy.as_slice() {
                [x] => DpiLevel::new(*x),
                [x, y] => DpiLevel::xy(*x, *y),
                _ => return Err(invalid(format!("DPI inválido: {value}"))),
            };
            l.enabled = rest.first() != Some(&"--off");
            edit(mouse, p, |prof| {
                prof.dpi_levels[i - 1] = l;
                Ok(())
            })?;
        }
        ("dpi-active", [p, level]) => {
            let i: usize = number(level, "nível")?;
            if !(1..=5).contains(&i) {
                return Err(invalid("nível deve ser 1 a 5"));
            }
            edit(mouse, profile_arg(p)?, |prof| {
                prof.active_dpi_level = i - 1;
                Ok(())
            })?;
        }
        ("rate", [p, hz]) => {
            let rate = PollingRate::from_hertz(number(hz, "taxa")?)
                .ok_or_else(|| invalid(format!("taxa inválida: {hz}")))?;
            edit(mouse, profile_arg(p)?, |prof| {
                prof.polling_rate = Some(rate);
                Ok(())
            })?;
        }
        ("scroll", [p, lines]) => {
            let lines: u8 = number(lines, "linhas")?;
            edit(mouse, profile_arg(p)?, |prof| {
                prof.scroll_speed = lines;
                Ok(())
            })?;
        }
        ("button", [p, b, action]) => {
            let b: usize = number(b, "botão")?;
            if b == 0 || !mouse.spec().buttons.contains(&(b - 1)) {
                let list: Vec<String> = mouse
                    .spec()
                    .buttons
                    .iter()
                    .map(|i| (i + 1).to_string())
                    .collect();
                return Err(invalid(format!(
                    "este modelo não tem o botão {b}. Botões: {}",
                    list.join(", ")
                )));
            }
            let action = parse_action(action)?;
            edit(mouse, profile_arg(p)?, |prof| {
                prof.buttons[b - 1] = action;
                Ok(())
            })?;
        }
        ("macro", [n, rest @ ..]) => {
            let n: usize = number(n, "macro")?;
            let slots = mouse.spec().macro_slots;
            if !(1..=slots).contains(&n) {
                return Err(invalid(format!("macro deve ser 1 a {slots}")));
            }
            match rest {
                [] => {
                    let events = mouse.macro_events(n - 1)?;
                    if events.is_empty() {
                        say!(out, "macro {n}: vazia");
                    } else {
                        say!(out, "macro {n}: {}", macros::format(&events));
                    }
                }
                ["clear"] => mouse.set_macro(n - 1, &[])?,
                ["set", events @ ..] if !events.is_empty() => {
                    mouse.set_macro(n - 1, &macros::parse(&events.join(" "))?)?
                }
                _ => return Err(invalid("uso: macro <número> [clear | set <evento>...]")),
            }
        }
        ("reset", [which]) => {
            let list: Vec<usize> = if *which == "all" {
                (0..map::PROFILE_COUNT).collect()
            } else {
                vec![profile_arg(which)?]
            };
            for p in list {
                let old = mouse.profile(p)?;
                let spec = mouse.spec();
                mouse.update_profile(p, &old, &factory_profile_for(spec, p))?;
            }
        }
        ("backup", [file]) => {
            let json = serde_json::to_string_pretty(&mouse.backup()?)
                .map_err(|e| invalid(e.to_string()))?;
            std::fs::write(file, json).map_err(|e| Error::Io(e.to_string()))?;
            say!(out, "backup salvo em {file}");
        }
        ("restore", [file]) => {
            let text = std::fs::read_to_string(file).map_err(|e| Error::Io(e.to_string()))?;
            let json: BTreeMap<String, String> =
                serde_json::from_str(&text).map_err(|_| invalid("arquivo de backup inválido"))?;
            mouse.restore(&json)?;
            say!(out, "backup restaurado");
        }
        _ => return Err(invalid("comando inválido. Veja: salamandra --help")),
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn show_prints_the_device_version_when_known() {
        let mut m = fake();
        let text = execute(&mut m, "show", &["1"]).unwrap();
        assert!(!text.contains("versão"), "{text}");
        m.transport_mut().release = Some(512);
        let text = execute(&mut m, "show", &["1"]).unwrap();
        assert!(
            text.lines().next().unwrap().contains(", versão 512)"),
            "{text}"
        );
    }

    #[test]
    fn parses_actions() {
        assert_eq!(parse_action("key:a").unwrap(), ButtonAction::Key(0x04));
        assert_eq!(
            parse_action("combo:ctrl+shift:f").unwrap(),
            ButtonAction::Combo {
                modifiers: Modifiers(Modifiers::CTRL | Modifiers::SHIFT),
                key: 0x09
            }
        );
        assert_eq!(
            parse_action("macro:3:repeat").unwrap(),
            ButtonAction::Macro {
                index: 2,
                repeat_while_held: true,
                count: 1
            }
        );
        assert_eq!(
            parse_action("macro:3:5").unwrap(),
            ButtonAction::Macro {
                index: 2,
                repeat_while_held: false,
                count: 5
            }
        );
        assert_eq!(
            parse_action("fire:a:5:50").unwrap(),
            ButtonAction::Fire {
                target: FireTarget::Key(0x04),
                times: 5,
                delay_ms: 50
            }
        );
        assert_eq!(
            parse_action("shortcut:copy").unwrap(),
            ButtonAction::Shortcut(Shortcut::Copy)
        );
        assert_eq!(
            parse_action("special:dpi-up").unwrap(),
            ButtonAction::Special(Special::DpiUp)
        );
        assert!(parse_action("macro:16").is_err());
        assert!(parse_action("nada").is_err());
    }

    #[test]
    fn every_shortcut_and_special_has_a_name() {
        assert_eq!(SHORTCUTS.len(), Shortcut::ALL.len());
        assert_eq!(SPECIAL.len(), Special::ALL.len());
    }

    fn fake() -> Mouse<salamandra_driver_redragon::fake::MemoryTransport> {
        let mut m = Mouse::new(salamandra_driver_redragon::fake::MemoryTransport::default());
        m.session_delay = std::time::Duration::ZERO;
        // Memória zerada não tem clique esquerdo e o Salamandra se recusa a gravar assim.
        execute(&mut m, "reset", &["all"]).unwrap();
        m.transport_mut().sent.clear();
        m
    }

    fn cobra() -> Mouse<salamandra_driver_redragon::fake::MemoryTransport> {
        let mut m = Mouse::with_spec(
            salamandra_driver_redragon::fake::MemoryTransport::default(),
            &salamandra_driver_redragon::spec::M711_COBRA,
        );
        m.session_delay = std::time::Duration::ZERO;
        execute(&mut m, "reset", &["all"]).unwrap();
        m.transport_mut().sent.clear();
        m
    }

    #[test]
    fn untested_model_warns_on_show_and_on_writes_only() {
        let mut m = cobra();
        let shown = cmd(&mut m, "show 1");
        assert!(shown.contains("Modelo: Redragon M711 Cobra (04d9:fc30)"));
        assert!(shown.contains("AVISO"));
        assert!(!shown.contains("botão  9"));
        assert!(shown.contains("botão 12"));
        let written = cmd(&mut m, "dpi 1 1 5200");
        assert!(written.starts_with("AVISO"));
        assert!(cmd(&mut m, "show 1").contains("5200"));
        assert!(!cmd(&mut m, "macro 1").contains("AVISO"));
        let mut tested = fake();
        assert!(!cmd(&mut tested, "show 1").contains("AVISO"));
        assert!(!cmd(&mut tested, "dpi 1 1 800").contains("AVISO"));
    }

    #[test]
    fn cobra_refuses_what_the_hardware_does_not_have() {
        let mut m = cobra();
        let try_cmd = |m: &mut Mouse<_>, line: &str| {
            let a: Vec<&str> = line.split_whitespace().collect();
            execute(m, a[0], &a[1..])
        };
        assert!(try_cmd(&mut m, "dpi 1 1 5100").is_err());
        assert!(try_cmd(&mut m, "dpi 1 1 12000").is_err());
        assert!(try_cmd(&mut m, "button 1 9 left").is_err());
        assert!(try_cmd(&mut m, "button 1 20 left").is_err());
        assert!(try_cmd(&mut m, "led 1 FF0000 rainbow 3").is_err());
        assert!(m.transport_mut().sent.iter().all(|p| p[1] != 0xF3));
    }

    #[test]
    fn impact_accepts_the_extra_led_modes() {
        let mut m = Mouse::with_spec(
            salamandra_driver_redragon::fake::MemoryTransport::default(),
            &salamandra_driver_redragon::spec::M908_IMPACT,
        );
        m.session_delay = std::time::Duration::ZERO;
        execute(&mut m, "reset", &["all"]).unwrap();
        for (mode, shown) in [
            ("rainbow", "arco-íris (vel 3)"),
            ("wave", "onda (vel 3)"),
            ("alternating", "alternado (vel 3)"),
            ("reactive", "reativo (vel 3)"),
        ] {
            let line = format!("led 1 FF0000 {mode} 3");
            let a: Vec<&str> = line.split_whitespace().collect();
            execute(&mut m, a[0], &a[1..]).unwrap();
            let out = execute(&mut m, "show", &["1"]).unwrap();
            assert!(out.contains(shown), "{mode}: {out}");
        }
    }

    fn cmd(m: &mut Mouse<salamandra_driver_redragon::fake::MemoryTransport>, line: &str) -> String {
        let a: Vec<&str> = line.split_whitespace().collect();
        execute(m, a[0], &a[1..]).unwrap()
    }

    #[test]
    fn led_dpi_and_button_show_up_in_show() {
        let mut m = fake();
        cmd(&mut m, "led 1 FF8800 breathing 3 --brightness 2");
        cmd(&mut m, "dpi 1 2 1600x800");
        cmd(&mut m, "button 1 5 shortcut:copy");
        cmd(&mut m, "rate 1 500");
        let out = cmd(&mut m, "show 1");
        assert!(out.contains("#FF8800, respirar (vel 3), brilho 2"), "{out}");
        assert!(out.contains("DPI 2  1600x800"), "{out}");
        assert!(out.contains("botão  5: atalho copy"), "{out}");
        assert!(out.contains("500 Hz"), "{out}");
    }

    #[test]
    fn profile_switch_and_reset() {
        let mut m = fake();
        cmd(&mut m, "profile 3");
        assert!(cmd(&mut m, "show 3").contains("Perfil 3 (ativo)"));
        cmd(&mut m, "reset 3");
        assert!(cmd(&mut m, "show 3").contains("DPI 1"));
    }

    #[test]
    fn macro_set_get_clear() {
        let mut m = fake();
        cmd(&mut m, "macro 2 set down:lmeta tap:v up:lmeta");
        assert!(cmd(&mut m, "macro 2").starts_with("macro 2: "));
        cmd(&mut m, "macro 2 clear");
        assert_eq!(cmd(&mut m, "macro 2"), "macro 2: vazia\n");
    }

    #[test]
    fn backup_and_restore_round_trip() {
        let mut m = fake();
        cmd(&mut m, "led 2 00FF00 steady");
        let file = std::env::temp_dir().join("salamandra-cli-test-backup.json");
        let path = file.to_str().unwrap();
        cmd(&mut m, &format!("backup {path}"));
        cmd(&mut m, "led 2 0000FF steady");
        cmd(&mut m, &format!("restore {path}"));
        assert!(cmd(&mut m, "show 2").contains("#00FF00"));
        let _ = std::fs::remove_file(file);
    }

    #[test]
    fn bad_input_is_an_error_not_a_write() {
        let mut m = fake();
        assert!(execute(&mut m, "led", &["9", "FF0000"]).is_err());
        assert!(execute(&mut m, "dpi", &["1", "1", "150"]).is_err());
        assert!(execute(&mut m, "bogus", &[]).is_err());
        // Leituras (`F2`) podem acontecer; escrita e sessão, nunca.
        let wrote = m
            .transport_mut()
            .sent
            .iter()
            .any(|p| p[1] == 0xF3 || p[1] == 0xF5);
        assert!(!wrote);
    }
}

#[cfg(test)]
mod device_tests {
    use super::*;

    #[test]
    fn lists_kind_ids_and_capabilities() {
        let registry = salamandra_drivers::registry();
        let k500 = registry.model("k500-b94").unwrap();
        let text = format_devices(&[k500]);
        assert!(text.starts_with("k500-b94 [keyboard] 258a:0049 "), "{text}");
        assert!(text.contains("per-key-led"));
        assert_eq!(
            format_devices(&[]),
            "nenhum dispositivo suportado conectado\n"
        );
    }
}

#[cfg(test)]
mod k500_tests {
    use super::*;

    struct Fake {
        last: Vec<u8>,
        signature: [u8; 6],
    }

    impl Transport for Fake {
        fn set_feature(&mut self, report: &[u8]) -> Result<(), Error> {
            self.last = report.to_vec();
            Ok(())
        }

        fn get_feature(&mut self, id: u8, size: usize) -> Result<Vec<u8>, Error> {
            let mut r = vec![0u8; size];
            r[0] = id;
            if id == 5 {
                r[1..7].copy_from_slice(&self.signature);
            } else {
                r[1] = self.last[1];
                r[8] = 0xAB;
            }
            Ok(r)
        }
    }

    #[test]
    fn info_reads_and_never_writes_data() {
        let fake = Fake {
            last: vec![],
            signature: [2, 0, 0, 0, 0, 28],
        };
        let text = k500_info(fake).unwrap();
        assert!(text.contains("perfil (0xb6): ab"), "{text}");
        assert!(
            text.contains("matriz de teclas (0xd4): 1024 bytes"),
            "{text}"
        );
    }

    #[test]
    fn dump_writes_both_pages() {
        let dir = std::env::temp_dir().join(format!("salamandra-dump-{}", std::process::id()));
        let fake = Fake {
            last: vec![],
            signature: [2, 0, 0, 0, 0, 28],
        };
        let text = k500_dump(fake, dir.to_str().unwrap()).unwrap();
        assert!(text.contains("keys-d4.bin: 1024 bytes"), "{text}");
        assert_eq!(
            std::fs::read(dir.join("profile-b6.bin")).unwrap().len(),
            136
        );
        assert_eq!(std::fs::read(dir.join("keys-d4.bin")).unwrap().len(), 1024);
        let again = Fake {
            last: vec![],
            signature: [2, 0, 0, 0, 0, 28],
        };
        let refused = k500_dump(again, dir.to_str().unwrap());
        std::fs::remove_dir_all(&dir).ok();
        assert!(refused.is_err(), "não pode sobrescrever o dump anterior");
    }

    /// Teclado de mentira que guarda a matriz: lê, grava e responde como o oficial espera.
    struct KeyFake {
        matrix: Vec<u8>,
        macros: std::collections::HashMap<u8, Vec<u8>>,
        pending: Vec<u8>,
        writes: usize,
    }

    impl KeyFake {
        fn new() -> Self {
            let mut matrix = vec![0u8; 1024];
            for i in 0..132 {
                matrix[i * 4 + 3] = 0x04 + (i % 20) as u8;
            }
            matrix[4 * 4..4 * 4 + 4].copy_from_slice(&[4, 0, 0, 0xEA]); // tecla 4 é mídia
            Self {
                matrix,
                macros: [0xDCu8, 0xE0, 0xE4, 0xE8]
                    .into_iter()
                    .map(|p| (p, vec![p | 1; 1024]))
                    .collect(),
                pending: vec![],
                writes: 0,
            }
        }
    }

    impl Transport for KeyFake {
        fn set_feature(&mut self, report: &[u8]) -> Result<(), Error> {
            match (report[0], report[1]) {
                (5, 0x81) => self.pending = [&[5u8][..], &[2, 0, 0, 0, 0, 28]].concat(),
                (5, 0x83) => {
                    let mut r = vec![0u8; 0x408];
                    r[0] = 6;
                    r[1] = 0x83;
                    self.pending = r;
                }
                (5, 0x84) => {
                    let mut r = vec![0u8; 0x408];
                    r[0] = 6;
                    r[1] = 0x84;
                    let data = self.macros.get(&report[2]).unwrap_or(&self.matrix);
                    r[8..8 + 1024].copy_from_slice(data);
                    self.pending = r;
                }
                (6, 0x05) => {
                    self.writes += 1;
                    self.macros.insert(report[2], report[8..8 + 1024].to_vec());
                }
                (6, 0x04) => {
                    self.writes += 1;
                    self.matrix = report[8..8 + 1024].to_vec();
                }
                _ => {}
            }
            Ok(())
        }

        fn get_feature(&mut self, _id: u8, size: usize) -> Result<Vec<u8>, Error> {
            let mut r = self.pending.clone();
            r.resize(size.max(r.len()), 0);
            Ok(r)
        }
    }

    /// Passa o mesmo teclado para vários comandos e depois o devolve.
    struct Shared(std::rc::Rc<std::cell::RefCell<KeyFake>>);

    impl Transport for Shared {
        fn set_feature(&mut self, report: &[u8]) -> Result<(), Error> {
            self.0.borrow_mut().set_feature(report)
        }
        fn get_feature(&mut self, id: u8, size: usize) -> Result<Vec<u8>, Error> {
            self.0.borrow_mut().get_feature(id, size)
        }
    }

    fn shared() -> (Shared, std::rc::Rc<std::cell::RefCell<KeyFake>>) {
        let kb = std::rc::Rc::new(std::cell::RefCell::new(KeyFake::new()));
        (Shared(kb.clone()), kb)
    }

    #[test]
    fn keys_lists_functions_and_never_writes() {
        let (t, kb) = shared();
        let text = k500_keys(t).unwrap();
        assert!(text.contains("  0  a"), "{text}");
        assert!(text.contains("media:volume-down"), "{text}");
        assert_eq!(kb.borrow().writes, 0);
    }

    #[test]
    fn remap_changes_one_key_and_says_how_to_undo() {
        let (t, kb) = shared();
        let text = k500_remap(t, "1", "f5").unwrap();
        assert!(text.contains("tecla 1: b -> f5"), "{text}");
        assert!(text.contains("Para voltar: k500 remap 1 b"), "{text}");
        assert_eq!(&kb.borrow().matrix[4..8], &[0, 0, 0, 0x3E]);
        assert_eq!(kb.borrow().writes, 1);
    }

    #[test]
    fn remap_assigns_media_and_says_how_to_undo() {
        let (t, kb) = shared();
        let text = k500_remap(t, "1", "media:play").unwrap();
        assert!(text.contains("tecla 1: b -> media:play"), "{text}");
        assert!(text.contains("Para voltar: k500 remap 1 b"), "{text}");
        assert_eq!(&kb.borrow().matrix[4..8], &[4, 0, 0x00, 0xCD]);
        let text = k500_remap(Shared(kb.clone()), "1", "b").unwrap();
        assert!(
            text.contains("Para voltar: k500 remap 1 media:play"),
            "{text}"
        );
    }

    #[test]
    fn macro_set_writes_one_buffer_and_macro_key_points_a_key_at_it() {
        let (t, _) = shared();
        let text = k500_macro_set(t, "9", &["--repeat", "2", "ctrl+a"]).unwrap_err();
        assert!(
            text.to_string().contains("tecla"),
            "ctrl+a não é um nome: {text}"
        );
        let (t, kb2) = shared();
        let text = k500_macro_set(
            t,
            "9",
            &["--repeat", "2", "+lctrl", "a", "wait=300", "-lctrl"],
        )
        .unwrap();
        assert!(
            text.contains("4 eventos") || text.contains("5 eventos"),
            "{text}"
        );
        let page = &kb2.borrow().macros[&0xE0];
        assert_eq!(&page[..4], &[0, 2, 10, 0xE0]);
        assert_eq!(kb2.borrow().writes, 1);
        let (t, kb3) = shared();
        let text = k500_macro_key(t, "1", "9", "held").unwrap();
        assert!(text.contains("tecla 1: b -> macro:9"), "{text}");
        assert_eq!(&kb3.borrow().matrix[4..8], &[0x10, 0, 4, 8]);
        // Volta com o remap indicado.
        let text = k500_remap(Shared(kb3.clone()), "1", "b").unwrap();
        assert!(text.contains("macro:9"), "{text}");
        assert_eq!(&kb3.borrow().matrix[4..8], &[0, 0, 0, 0x05]);
    }

    #[test]
    fn macros_listing_decodes_buffers_and_flags_unknown_formats() {
        let mut page = vec![0u8; 1024];
        page[..6].copy_from_slice(&[0, 1, 10, 0x0B, 0x8A, 0x0B]);
        page[0x80..0x88].copy_from_slice(&[0, 0x20, 2, 0x20, 0, 4, 0, 0x64]);
        let text = format_macros(&[page]);
        assert!(
            text.contains("macro  1: repetir 1  +h(10ms) -h(10ms)"),
            "{text}"
        );
        assert!(text.contains("macro  2: formato não suportado"), "{text}");
    }

    #[test]
    fn macro_key_undo_hint_only_when_remap_accepts_it() {
        let (t, kb) = shared();
        let text = k500_macro_key(t, "4", "1", "count").unwrap();
        assert!(
            text.contains("Para voltar: k500 remap 4 media:volume-down"),
            "{text}"
        );
        let text = k500_macro_key(Shared(kb.clone()), "4", "2", "count").unwrap();
        assert!(text.contains("restore-keys"), "{text}");
    }

    #[test]
    fn macro_commands_refuse_bad_input_without_writing() {
        for (n, steps) in [
            ("0", vec!["a"]),
            ("33", vec!["a"]),
            ("x", vec!["a"]),
            ("1", vec![]),
            ("1", vec!["banana"]),
            ("1", vec!["wait=5"]),
        ] {
            let (t, kb) = shared();
            assert!(k500_macro_set(t, n, &steps).is_err(), "{n} {steps:?}");
            assert_eq!(kb.borrow().writes, 0);
        }
        for (i, n, mode) in [
            ("1", "0", "count"),
            ("999", "1", "count"),
            ("1", "1", "x"),
            ("4", "1", "count"),
        ] {
            let (t, kb) = shared();
            let r = k500_macro_key(t, i, n, mode);
            // A tecla 4 é mídia e pode virar macro; as outras são entradas inválidas.
            if i == "4" {
                assert!(r.is_ok());
            } else {
                assert!(r.is_err(), "{i} {n} {mode}");
                assert_eq!(kb.borrow().writes, 0);
            }
        }
    }

    #[test]
    fn dump_saves_macro_pages_and_restore_macros_writes_them_back() {
        let dir = std::env::temp_dir().join(format!("salamandra-macros-{}", std::process::id()));
        let (t, kb) = shared();
        k500_dump(t, dir.to_str().unwrap()).unwrap();
        assert!(dir.join("macros-dc.bin").exists());
        let saved = kb.borrow().macros[&0xE4].clone();
        k500_macro_set(Shared(kb.clone()), "17", &["a"]).unwrap();
        assert_ne!(kb.borrow().macros[&0xE4], saved);
        k500_restore_macros(Shared(kb.clone()), dir.to_str().unwrap()).unwrap();
        assert_eq!(kb.borrow().macros[&0xE4], saved);
        std::fs::remove_dir_all(&dir).ok();
    }

    #[test]
    fn remap_refuses_bad_input_media_and_unknown_keys_without_writing() {
        for (index, key) in [
            ("999", "a"),
            ("x", "a"),
            ("1", "banana"),
            ("1", "media:nada"),
        ] {
            let (t, kb) = shared();
            assert!(k500_remap(t, index, key).is_err(), "{index} {key}");
            assert_eq!(kb.borrow().writes, 0, "{index} {key}");
        }
    }

    #[test]
    fn restore_keys_writes_the_saved_matrix_and_refuses_bad_files() {
        let dir = std::env::temp_dir().join(format!("salamandra-restore-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let (t, kb) = shared();
        let saved = kb.borrow().matrix.clone();
        k500_remap(t, "1", "f5").unwrap();
        std::fs::write(dir.join("keys-d4.bin"), &saved).unwrap();
        let (t, _) = (Shared(kb.clone()), ());
        assert!(k500_restore_keys(t, dir.to_str().unwrap())
            .unwrap()
            .contains("restaurada"));
        assert_eq!(kb.borrow().matrix, saved);
        // Zerada ou de tamanho errado: nada é gravado.
        let writes = kb.borrow().writes;
        for bad in [vec![0u8; 1024], vec![1u8; 10]] {
            std::fs::write(dir.join("keys-d4.bin"), bad).unwrap();
            assert!(k500_restore_keys(Shared(kb.clone()), dir.to_str().unwrap()).is_err());
        }
        std::fs::remove_file(dir.join("keys-d4.bin")).unwrap();
        assert!(k500_restore_keys(Shared(kb.clone()), dir.to_str().unwrap()).is_err());
        std::fs::remove_dir_all(&dir).ok();
        assert_eq!(kb.borrow().writes, writes);
    }

    #[test]
    fn info_notes_an_unknown_signature_and_keeps_reading() {
        let fake = Fake {
            last: vec![],
            signature: [9, 9, 9, 9, 9, 9],
        };
        let text = k500_info(fake).unwrap();
        assert!(text.contains("aviso: assinatura diferente"), "{text}");
        assert!(text.contains("perfil (0xb6)"), "{text}");
    }

    #[test]
    fn changed_bytes_lists_only_the_differences() {
        assert_eq!(
            changed_bytes(&[1, 2, 3, 4], &[1, 9, 3, 5]),
            vec![(1, 2, 9), (3, 4, 5)]
        );
        assert!(changed_bytes(&[1, 2], &[1, 2]).is_empty());
    }
}
