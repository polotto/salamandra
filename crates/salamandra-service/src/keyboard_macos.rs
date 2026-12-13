//! Observa o teclado no macOS e aplica as regras de `salamandra_driver_redragon::keyboard`.
//! Não grava nem registra nenhuma tecla.

use std::collections::BTreeMap;
use std::path::Path;
use std::process::Command;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{channel, Sender};
use std::sync::{Arc, Mutex, RwLock};
use std::thread::sleep;
use std::time::Duration;

use core_foundation::runloop::{kCFRunLoopCommonModes, kCFRunLoopDefaultMode, CFRunLoop};
use core_graphics::event::{
    CGEvent, CGEventFlags, CGEventTap, CGEventTapLocation, CGEventTapOptions, CGEventTapPlacement,
    CGEventType, CallbackResult, EventField,
};
use salamandra_driver_redragon::custom::{Modifier, Op};
use salamandra_driver_redragon::keyboard::{Decision, HyperSource, Keyboard};
use salamandra_driver_redragon::Error;

use crate::hid_source_macos::Source;
use crate::Executor;

/// Código virtual do F18, para onde a tecla do Hyper é remapeada.
const F18: i64 = 79;
const F18_USAGE: u64 = 0x7_0000_006D;

const FLAGS: [(Modifier, CGEventFlags); 4] = [
    (Modifier::Ctrl, CGEventFlags::CGEventFlagControl),
    (Modifier::Shift, CGEventFlags::CGEventFlagShift),
    (Modifier::Alt, CGEventFlags::CGEventFlagAlternate),
    (Modifier::Cmd, CGEventFlags::CGEventFlagCommand),
];

#[link(name = "ApplicationServices", kind = "framework")]
extern "C" {
    fn AXIsProcessTrusted() -> bool;
}

/// Se o Salamandra já tem a permissão de Acessibilidade.
pub fn trusted() -> bool {
    // Só consulta a permissão de Acessibilidade; não recebe ponteiro.
    unsafe { AXIsProcessTrusted() }
}

/// Há algo para fazer com o teclado? Sem isso, nem escuta nem pede permissão.
fn needed(keyboard: &Mutex<Keyboard>) -> bool {
    keyboard.lock().is_ok_and(|k| {
        let config = k.config();
        config.hyper.enabled || !config.bindings.is_empty()
    })
}

/// Algum atalho vale só para um dispositivo?
fn by_device(keyboard: &Mutex<Keyboard>) -> bool {
    keyboard
        .lock()
        .is_ok_and(|k| k.config().bindings.iter().any(|b| b.device.is_some()))
}

/// Cuida do teclado até `stop`: escuta só quando há atalho e permissão, e
/// devolve a tecla do Hyper sempre que para. `marker` é o arquivo que lembra o
/// remapeamento feito por nós: sem ele, nada do sistema é apagado.
pub fn run(
    keyboard: Arc<Mutex<Keyboard>>,
    marker: &Path,
    stop: &AtomicBool,
    on_error: impl Fn(&Error) + Send + Clone + 'static,
) {
    // Sobra de um encerramento forçado: devolve a tecla antes de qualquer coisa.
    if let Err(e) = clear_ours(marker) {
        on_error(&e);
    }
    let mut warned = false;
    while !stop.load(Ordering::Relaxed) {
        if needed(&keyboard) {
            if trusted() {
                if warned {
                    // Texto vazio: a tela apaga o aviso.
                    on_error(&Error::Invalid(String::new()));
                }
                warned = false;
                if let Err(e) = listen(&keyboard, marker, stop, on_error.clone()) {
                    on_error(&e);
                    sleep(Duration::from_secs(5));
                }
            } else if !warned {
                warned = true;
                on_error(&Error::Invalid(
                    "sem permissão para o teclado: libere o Salamandra em Ajustes > \
                     Privacidade e Segurança > Acessibilidade"
                        .into(),
                ));
            }
        }
        sleep(Duration::from_millis(500));
    }
}

fn listen(
    keyboard: &Arc<Mutex<Keyboard>>,
    marker: &Path,
    stop: &AtomicBool,
    on_error: impl Fn(&Error) + Send + Clone + 'static,
) -> Result<(), Error> {
    let actions = executor_thread(on_error.clone());
    let state = keyboard.clone();
    // Só pergunta a origem das teclas quando algum atalho é de um dispositivo.
    let wants_origin = by_device(keyboard);
    let origins = if wants_origin {
        match Source::start() {
            Ok(source) => Some(Arc::new(source)),
            Err(e) => {
                on_error(&e);
                None
            }
        }
    } else {
        None
    };
    let from = origins.clone();
    let tap = CGEventTap::new(
        CGEventTapLocation::HID,
        CGEventTapPlacement::HeadInsertEventTap,
        CGEventTapOptions::Default,
        vec![CGEventType::KeyDown, CGEventType::KeyUp],
        move |_, kind, event| handle(&state, &actions, from.as_deref(), kind, event),
    )
    .map_err(|()| Error::Io("o sistema recusou a escuta do teclado".into()))?;
    let source = tap
        .mach_port()
        .create_runloop_source(0)
        .map_err(|()| Error::Io("falha ao escutar o teclado".into()))?;
    let run_loop = CFRunLoop::get_current();
    run_loop.add_source(&source, unsafe { kCFRunLoopCommonModes });

    let mut applied = None;
    let mut ticks = 0u32;
    // Permissão retirada com a escuta ativa pode travar a entrada: sai na hora.
    // Mudou entre atalhos de qualquer dispositivo e de um só: recomeça a escuta.
    // Se a origem falhar ao ligar, os atalhos de dispositivo ficam parados (não valem
    // sem origem) e os demais seguem, sem reiniciar a escuta.
    while !stop.load(Ordering::Relaxed)
        && trusted()
        && needed(keyboard)
        && by_device(keyboard) == wants_origin
    {
        // O sistema desliga a escuta se ela demorar: religar é inofensivo.
        tap.enable();
        let wanted = keyboard.lock().ok().and_then(|k| {
            let hyper = &k.config().hyper;
            hyper.enabled.then_some(hyper.source)
        });
        // A cada 5 s reaplica: teclado conectado depois não herda o remapeamento.
        let changed = wanted != applied;
        if changed || ticks.is_multiple_of(20) {
            let result = match wanted {
                Some(source) => apply(source, marker),
                None => clear_ours(marker),
            };
            match result {
                Err(e) if changed => on_error(&e),
                _ => {}
            }
            applied = wanted;
        }
        ticks = ticks.wrapping_add(1);
        CFRunLoop::run_in_mode(
            unsafe { kCFRunLoopDefaultMode },
            Duration::from_millis(250),
            false,
        );
    }
    run_loop.remove_source(&source, unsafe { kCFRunLoopCommonModes });
    if let Ok(mut k) = keyboard.lock() {
        k.release_all();
    }
    clear_ours(marker)
}

/// Ações rodam fora da escuta, para não travar o teclado.
fn executor_thread(on_error: impl Fn(&Error) + Send + 'static) -> Sender<Vec<Op>> {
    let (sender, receiver) = channel::<Vec<Op>>();
    std::thread::spawn(move || {
        // Uma falha (ou pânico) numa ação não pode matar a fila: senão todo
        // atalho seguinte some em silêncio até reiniciar o app.
        let mut executor: Option<Executor> = None;
        for ops in receiver {
            if executor.is_none() {
                match Executor::new() {
                    Ok(e) => executor = Some(e),
                    Err(e) => {
                        on_error(&e);
                        continue;
                    }
                }
            }
            let Some(running) = executor.as_mut() else {
                continue;
            };
            match std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| running.ops(&ops))) {
                Ok(Ok(())) => {}
                Ok(Err(e)) => on_error(&e),
                Err(_) => {
                    on_error(&Error::Io("falha inesperada ao executar o atalho".into()));
                    executor = None;
                }
            }
        }
    });
    sender
}

fn handle(
    keyboard: &Mutex<Keyboard>,
    actions: &Sender<Vec<Op>>,
    source: Option<&Source>,
    kind: CGEventType,
    event: &CGEvent,
) -> CallbackResult {
    // Teclas que o próprio Salamandra envia passam direto.
    let sender = event.get_integer_value_field(EventField::EVENT_SOURCE_UNIX_PROCESS_ID);
    if sender == i64::from(std::process::id()) {
        return CallbackResult::Keep;
    }
    let down = matches!(kind, CGEventType::KeyDown);
    let repeat = event.get_integer_value_field(EventField::KEYBOARD_EVENT_AUTOREPEAT) != 0;
    // Pergunta sempre, mesmo para teclas sem atalho: gasta o aviso do IOKit.
    let origin = source.and_then(|s| s.device_for(down, repeat));
    let Ok(mut keyboard) = keyboard.lock() else {
        return CallbackResult::Keep;
    };
    let code = event.get_integer_value_field(EventField::KEYBOARD_EVENT_KEYCODE);
    if code == F18 && keyboard.config().hyper.enabled {
        keyboard.hyper(down);
        return CallbackResult::Drop;
    }
    // Tecla fora da tabela não tem atalho, mas ainda recebe o Hyper.
    let name = key_name(code).unwrap_or_default();
    let flags = event.get_flags();
    let held: Vec<Modifier> = FLAGS
        .iter()
        .filter(|(_, f)| flags.contains(*f))
        .map(|(m, _)| *m)
        .collect();
    match keyboard.key(&name, &held, down, repeat, origin) {
        Decision::Pass => CallbackResult::Keep,
        Decision::Swallow => CallbackResult::Drop,
        Decision::Add(modifiers) => {
            let added = FLAGS
                .iter()
                .filter(|(m, _)| modifiers.contains(m))
                .fold(flags, |all, (_, f)| all | *f);
            event.set_flags(added);
            CallbackResult::Keep
        }
        Decision::Run(ops) => {
            let _ = actions.send(ops);
            CallbackResult::Drop
        }
    }
}

/// Caracteres do layout ativo, por código de tecla. Preenchido pela thread
/// principal, a única em que o macOS deixa consultar o layout.
static LAYOUT: RwLock<BTreeMap<i64, char>> = RwLock::new(BTreeMap::new());

/// Chamar só na thread principal, no início e de tempos em tempos (o usuário
/// pode trocar de layout).
pub fn refresh_layout() {
    // Só as posições que escrevem caractere no teclado ANSI, mais a extra do ISO.
    let read = layout::read((0..=50).filter(|&c| c == 10 || ansi_name(c).is_some_and(is_char)));
    if let Ok(mut current) = LAYOUT.write() {
        *current = read;
    }
}

fn is_char(name: &str) -> bool {
    name.chars().count() == 1
}

/// Código da tecla que escreve o caractere; sem ela, a posição do ANSI.
pub(crate) fn key_code(c: char) -> Option<u32> {
    let layout = LAYOUT.read().ok()?;
    code_in(&layout, c)
}

fn code_in(layout: &BTreeMap<i64, char>, c: char) -> Option<u32> {
    let mut buffer = [0; 4];
    let name: &str = if c == ' ' {
        "space"
    } else {
        c.encode_utf8(&mut buffer)
    };
    layout
        .iter()
        .find(|(_, written)| **written == c)
        .map(|(code, _)| *code)
        .or_else(|| (0..128).find(|code| ansi_name(*code) == Some(name)))
        .and_then(|code| u32::try_from(code).ok())
}

/// Nome da tecla: a letra do layout ativo ou o nome pela posição.
fn key_name(code: i64) -> Option<String> {
    let layout = LAYOUT.read().ok()?;
    name_in(&layout, code)
}

fn name_in(layout: &BTreeMap<i64, char>, code: i64) -> Option<String> {
    match layout.get(&code) {
        // Letra ou símbolo do layout; dígitos ficam pela posição (AZERTY).
        Some(&c) if c.is_alphabetic() || (c.is_ascii_punctuation() && !is_digit(code)) => {
            Some(c.to_string())
        }
        _ => ansi_name(code).map(str::to_string),
    }
}

fn is_digit(code: i64) -> bool {
    ansi_name(code).is_some_and(|n| is_char(n) && n.chars().all(|c| c.is_ascii_digit()))
}

mod layout {
    use std::collections::BTreeMap;
    use std::ffi::c_void;

    use core_foundation::data::{CFDataGetBytePtr, CFDataRef};
    use core_foundation::string::CFStringRef;

    #[link(name = "Carbon", kind = "framework")]
    extern "C" {
        static kTISPropertyUnicodeKeyLayoutData: CFStringRef;
        fn TISCopyCurrentKeyboardLayoutInputSource() -> *const c_void;
        fn TISGetInputSourceProperty(source: *const c_void, key: CFStringRef) -> *const c_void;
        fn LMGetKbdType() -> u8;
        fn UCKeyTranslate(
            layout: *const u8,
            code: u16,
            action: u16,
            modifiers: u32,
            keyboard_type: u32,
            options: u32,
            dead_keys: *mut u32,
            capacity: usize,
            length: *mut usize,
            text: *mut u16,
        ) -> i32;
    }

    /// O que cada tecla escreve sem modificador no layout ativo.
    pub fn read(codes: impl Iterator<Item = i64>) -> BTreeMap<i64, char> {
        let mut found = BTreeMap::new();
        // Ponteiros conferidos antes do uso; a fonte copiada é liberada no fim.
        unsafe {
            let source = TISCopyCurrentKeyboardLayoutInputSource();
            if source.is_null() {
                return found;
            }
            let data = TISGetInputSourceProperty(source, kTISPropertyUnicodeKeyLayoutData);
            if !data.is_null() {
                let bytes = CFDataGetBytePtr(data as CFDataRef);
                let keyboard = u32::from(LMGetKbdType());
                for code in codes {
                    let (mut dead, mut length, mut text) = (0, 0, [0u16; 4]);
                    // Ação 3 = só exibir; opção 1 = ignorar teclas mortas.
                    let status = UCKeyTranslate(
                        bytes,
                        code as u16,
                        3,
                        0,
                        keyboard,
                        1,
                        &mut dead,
                        text.len(),
                        &mut length,
                        text.as_mut_ptr(),
                    );
                    if status == 0 && length == 1 {
                        if let Some(c) = char::from_u32(u32::from(text[0])) {
                            if !c.is_control() && !c.is_whitespace() {
                                found.insert(code, c.to_lowercase().next().unwrap_or(c));
                            }
                        }
                    }
                }
            }
            core_foundation::base::CFRelease(source);
        }
        found
    }
}

/// Nome da tecla pela posição no teclado ANSI.
fn ansi_name(code: i64) -> Option<&'static str> {
    const NAMES: [(i64, &str); 73] = [
        (50, "`"),
        (0, "a"),
        (1, "s"),
        (2, "d"),
        (3, "f"),
        (4, "h"),
        (5, "g"),
        (6, "z"),
        (7, "x"),
        (8, "c"),
        (9, "v"),
        (11, "b"),
        (12, "q"),
        (13, "w"),
        (14, "e"),
        (15, "r"),
        (16, "y"),
        (17, "t"),
        (18, "1"),
        (19, "2"),
        (20, "3"),
        (21, "4"),
        (22, "6"),
        (23, "5"),
        (24, "="),
        (25, "9"),
        (26, "7"),
        (27, "-"),
        (28, "8"),
        (29, "0"),
        (30, "]"),
        (31, "o"),
        (32, "u"),
        (33, "["),
        (34, "i"),
        (35, "p"),
        (36, "enter"),
        (37, "l"),
        (38, "j"),
        (39, "'"),
        (40, "k"),
        (41, ";"),
        (42, "\\"),
        (43, ","),
        (44, "/"),
        (45, "n"),
        (46, "m"),
        (47, "."),
        (48, "tab"),
        (49, "space"),
        (51, "backspace"),
        (53, "escape"),
        (96, "f5"),
        (97, "f6"),
        (98, "f7"),
        (99, "f3"),
        (100, "f8"),
        (101, "f9"),
        (103, "f11"),
        (109, "f10"),
        (111, "f12"),
        (115, "home"),
        (116, "pageup"),
        (117, "delete"),
        (118, "f4"),
        (119, "end"),
        (120, "f2"),
        (121, "pagedown"),
        (122, "f1"),
        (123, "left"),
        (124, "right"),
        (125, "down"),
        (126, "up"),
    ];
    NAMES.iter().find(|(c, _)| *c == code).map(|(_, n)| *n)
}

fn source_usage(source: HyperSource) -> u64 {
    match source {
        HyperSource::CapsLock => 0x7_0000_0039,
        HyperSource::RightCommand => 0x7_0000_00E7,
        HyperSource::RightOption => 0x7_0000_00E6,
    }
}

/// O que fazer com o remapeamento que está no sistema.
#[derive(Debug, PartialEq)]
enum Mapping {
    Empty,
    /// Uma só entrada, desta origem para o F18.
    Hyper(u64),
    Other,
}

fn read_mapping(current: &str) -> Mapping {
    let field = |name: &str| -> Vec<u64> {
        current
            .split(name)
            .skip(1)
            .filter_map(|rest| {
                let value = rest.trim_start_matches([' ', '=', '"', ':']);
                value
                    .split(|c: char| !c.is_ascii_digit())
                    .next()?
                    .parse()
                    .ok()
            })
            .collect()
    };
    let source = field("HIDKeyboardModifierMappingSrc");
    let target = field("HIDKeyboardModifierMappingDst");
    match (source.as_slice(), target.as_slice()) {
        ([], []) => Mapping::Empty,
        ([s], [F18_USAGE]) => Mapping::Hyper(*s),
        _ => Mapping::Other,
    }
}

fn current_mapping() -> Result<Mapping, Error> {
    hidutil(&["property", "--get", "UserKeyMapping"]).map(|text| read_mapping(&text))
}

fn marked(marker: &Path) -> Option<u64> {
    std::fs::read_to_string(marker).ok()?.trim().parse().ok()
}

/// Remapeia a tecla para o F18, sem passar por cima de outro remapeamento.
fn apply(source: HyperSource, marker: &Path) -> Result<(), Error> {
    let usage = source_usage(source);
    match current_mapping()? {
        // Igual ao que queremos e não fomos nós: é do usuário, fica como está.
        Mapping::Hyper(s) if s == usage && marked(marker) != Some(usage) => return Ok(()),
        Mapping::Hyper(s) if marked(marker) != Some(s) => return Err(taken()),
        Mapping::Other => return Err(taken()),
        _ => {}
    }
    if let Some(dir) = marker.parent() {
        let _ = std::fs::create_dir_all(dir);
    }
    std::fs::write(marker, usage.to_string())
        .map_err(|e| Error::Io(format!("{}: {e}", marker.display())))?;
    set_mapping(&format!(
        r#"{{"HIDKeyboardModifierMappingSrc":{usage},"HIDKeyboardModifierMappingDst":{F18_USAGE}}}"#
    ))
}

/// Desfaz o remapeamento, só se foi o Salamandra que fez.
fn clear_ours(marker: &Path) -> Result<(), Error> {
    let Some(usage) = marked(marker) else {
        return Ok(());
    };
    if current_mapping()? == Mapping::Hyper(usage) {
        set_mapping("")?;
    }
    let _ = std::fs::remove_file(marker);
    Ok(())
}

fn taken() -> Error {
    Error::Invalid("já existe um remapeamento de teclas neste Mac; o Hyper não foi aplicado".into())
}

fn set_mapping(entry: &str) -> Result<(), Error> {
    let json = format!(r#"{{"UserKeyMapping":[{entry}]}}"#);
    hidutil(&["property", "--set", &json]).map(|_| ())
}

fn hidutil(args: &[&str]) -> Result<String, Error> {
    let output = Command::new("hidutil")
        .args(args)
        .output()
        .map_err(|e| Error::Io(format!("hidutil: {e}")))?;
    if !output.status.success() {
        return Err(Error::Io(String::from_utf8_lossy(&output.stderr).into()));
    }
    Ok(String::from_utf8_lossy(&output.stdout).into())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_key_name_is_known_to_the_domain_and_unique() {
        let names: Vec<_> = (0..128).filter_map(ansi_name).collect();
        assert_eq!(names.len(), 73);
        for n in &names {
            assert!(
                salamandra_driver_redragon::custom::parse_key(n).is_some(),
                "{n}"
            );
            assert_eq!(names.iter().filter(|x| *x == n).count(), 1, "{n}");
        }
    }

    #[test]
    fn characters_follow_the_layout_and_fall_back_to_ansi() {
        let none = BTreeMap::new();
        assert_eq!(code_in(&none, 'm'), Some(46));
        assert_eq!(code_in(&none, ' '), Some(49));
        assert_eq!(code_in(&none, 'ç'), None);
        // AZERTY: a posição do Q escreve A, e a do 1 escreve &.
        let azerty = BTreeMap::from([(12, 'a'), (0, 'q'), (18, '&')]);
        assert_eq!(code_in(&azerty, 'a'), Some(12));
        assert_eq!(name_in(&azerty, 12).as_deref(), Some("a"));
        assert_eq!(name_in(&azerty, 18).as_deref(), Some("1"));
    }

    #[test]
    fn reads_which_key_is_mapped_to_f18() {
        let entry = |s: u64, d: u64| {
            format!(
                "{{ HIDKeyboardModifierMappingDst = {d}; HIDKeyboardModifierMappingSrc = {s}; }}"
            )
        };
        assert_eq!(read_mapping("(null)"), Mapping::Empty);
        assert_eq!(read_mapping("(\n)"), Mapping::Empty);
        assert_eq!(
            read_mapping(&entry(30064771129, F18_USAGE)),
            Mapping::Hyper(30064771129)
        );
        // F18 como origem não é nosso.
        assert_eq!(read_mapping(&entry(F18_USAGE, 30064771129)), Mapping::Other);
        let two = entry(1, F18_USAGE) + &entry(2, F18_USAGE);
        assert_eq!(read_mapping(&two), Mapping::Other);
    }
}
