//! Move e foca janelas pela Acessibilidade do macOS. As contas ficam em
//! `salamandra_driver_redragon::window`.

use std::ffi::c_void;
use std::sync::RwLock;

use core_foundation::array::CFArray;
use core_foundation::base::{CFType, CFTypeRef, TCFType};
use core_foundation::boolean::CFBoolean;
use core_foundation::dictionary::{CFDictionary, CFDictionaryRef};
use core_foundation::number::CFNumber;
use core_foundation::string::{CFString, CFStringRef};
use core_graphics::geometry::{CGPoint, CGRect, CGSize};
use core_graphics::window::{
    copy_window_info, kCGNullWindowID, kCGWindowBounds, kCGWindowLayer,
    kCGWindowListExcludeDesktopElements, kCGWindowListOptionOnScreenOnly, kCGWindowOwnerPID,
};
use objc2::MainThreadMarker;
use objc2_app_kit::NSScreen;
use salamandra_driver_redragon::window::{
    neighbor, neighbors, place, visible, Rect, WindowCommand,
};
use salamandra_driver_redragon::Error;

/// Área útil de cada tela (sem barra de menus e Dock).
static SCREENS: RwLock<Vec<Rect>> = RwLock::new(Vec::new());

/// Chamar só na thread principal, de tempos em tempos.
pub fn refresh_screens() {
    let Some(main) = MainThreadMarker::new() else {
        return;
    };
    let screens = NSScreen::screens(main);
    // O Cocoa mede de baixo para cima, a partir da primeira tela.
    let Some(height) = screens.iter().next().map(|s| s.frame().size.height) else {
        return;
    };
    let mut found: Vec<Rect> = screens
        .iter()
        .map(|screen| {
            let v = screen.visibleFrame();
            Rect {
                x: v.origin.x,
                y: height - v.origin.y - v.size.height,
                w: v.size.width,
                h: v.size.height,
            }
        })
        .collect();
    found.sort_by(|a, b| a.x.total_cmp(&b.x).then(a.y.total_cmp(&b.y)));
    if let Ok(mut current) = SCREENS.write() {
        *current = found;
    }
}

type Element = *const c_void;
const AX_POINT: u32 = 1;
const AX_SIZE: u32 = 2;

#[link(name = "ApplicationServices", kind = "framework")]
extern "C" {
    fn AXUIElementCreateApplication(pid: i32) -> Element;
    fn AXUIElementCreateSystemWide() -> Element;
    fn AXUIElementGetPid(e: Element, pid: *mut i32) -> i32;
    fn AXUIElementSetMessagingTimeout(e: Element, seconds: f32) -> i32;
    fn AXUIElementCopyAttributeValue(e: Element, name: CFStringRef, value: *mut CFTypeRef) -> i32;
    fn AXUIElementSetAttributeValue(e: Element, name: CFStringRef, value: CFTypeRef) -> i32;
    fn AXUIElementPerformAction(e: Element, action: CFStringRef) -> i32;
    fn AXValueCreate(kind: u32, value: *const c_void) -> CFTypeRef;
    fn AXValueGetValue(value: CFTypeRef, kind: u32, out: *mut c_void) -> bool;
}

fn attribute(of: &CFType, name: &'static str) -> Option<CFType> {
    let mut value: CFTypeRef = std::ptr::null();
    // Em caso de sucesso o valor devolvido é nosso (regra "Copy").
    unsafe {
        let status = AXUIElementCopyAttributeValue(
            of.as_CFTypeRef(),
            CFString::from_static_string(name).as_concrete_TypeRef(),
            &mut value,
        );
        (status == 0 && !value.is_null()).then(|| CFType::wrap_under_create_rule(value))
    }
}

fn set(of: &CFType, name: &'static str, value: CFTypeRef) -> bool {
    unsafe {
        AXUIElementSetAttributeValue(
            of.as_CFTypeRef(),
            CFString::from_static_string(name).as_concrete_TypeRef(),
            value,
        ) == 0
    }
}

/// Espera máxima por resposta de um app. O padrão do sistema é 6 s: um app
/// travado seguraria a fila de atalhos inteira.
const AX_TIMEOUT: f32 = 0.3;

fn application(pid: i32) -> Option<CFType> {
    unsafe {
        let e = AXUIElementCreateApplication(pid);
        if e.is_null() {
            return None;
        }
        AXUIElementSetMessagingTimeout(e, AX_TIMEOUT);
        Some(CFType::wrap_under_create_rule(e))
    }
}

/// O app que recebe o teclado agora, segundo o sistema (não a janela do topo:
/// painéis flutuantes de outro app ficam no topo sem ter o foco).
fn focused_pid() -> Option<i32> {
    unsafe {
        let system = AXUIElementCreateSystemWide();
        if system.is_null() {
            return None;
        }
        let system = CFType::wrap_under_create_rule(system);
        AXUIElementSetMessagingTimeout(system.as_CFTypeRef(), AX_TIMEOUT);
        let app = attribute(&system, "AXFocusedApplication")?;
        let mut pid = 0;
        (AXUIElementGetPid(app.as_CFTypeRef(), &mut pid) == 0 && pid > 0).then_some(pid)
    }
}

fn frame(window: &CFType) -> Option<Rect> {
    let position = attribute(window, "AXPosition")?;
    let size = attribute(window, "AXSize")?;
    let mut point = CGPoint::new(0.0, 0.0);
    let mut area = CGSize::new(0.0, 0.0);
    let read = unsafe {
        AXValueGetValue(position.as_CFTypeRef(), AX_POINT, (&raw mut point).cast())
            && AXValueGetValue(size.as_CFTypeRef(), AX_SIZE, (&raw mut area).cast())
    };
    read.then_some(Rect {
        x: point.x,
        y: point.y,
        w: area.width,
        h: area.height,
    })
}

fn set_frame(window: &CFType, to: Rect) -> Result<(), Error> {
    let point = CGPoint::new(to.x, to.y);
    let area = CGSize::new(to.w, to.h);
    let value = |kind, data: *const c_void| unsafe {
        let v = AXValueCreate(kind, data);
        (!v.is_null()).then(|| CFType::wrap_under_create_rule(v))
    };
    let (Some(position), Some(size)) = (
        value(AX_POINT, (&raw const point).cast()),
        value(AX_SIZE, (&raw const area).cast()),
    ) else {
        return Err(Error::Io("falha ao montar a posição da janela".into()));
    };
    // Posição duas vezes: ao trocar de tela, o sistema limita pelo tamanho antigo.
    let moved = set(window, "AXPosition", position.as_CFTypeRef());
    set(window, "AXSize", size.as_CFTypeRef());
    set(window, "AXPosition", position.as_CFTypeRef());
    if moved {
        Ok(())
    } else {
        Err(Error::Invalid("este app não deixa mover a janela".into()))
    }
}

/// Roda `f` com a animação de movimento dos apps desligada (o modo
/// `AXEnhancedUserInterface` anima cada passo e a janela passa por várias
/// formas até chegar). Devolve o modo como estava.
fn calm<T>(pids: &[i32], f: impl FnOnce() -> T) -> T {
    let apps: Vec<(CFType, bool)> = pids
        .iter()
        .filter_map(|pid| {
            let app = application(*pid)?;
            let on = attribute(&app, "AXEnhancedUserInterface")
                .and_then(|v| v.downcast::<CFBoolean>())
                .is_some_and(bool::from);
            if on {
                set(
                    &app,
                    "AXEnhancedUserInterface",
                    CFBoolean::false_value().as_CFTypeRef(),
                );
            }
            Some((app, on))
        })
        .collect();
    let result = f();
    for (app, _) in apps.iter().filter(|(_, on)| *on) {
        set(
            app,
            "AXEnhancedUserInterface",
            CFBoolean::true_value().as_CFTypeRef(),
        );
    }
    result
}

/// Janelas comuns visíveis, da frente para trás: dono e lugar.
fn on_screen() -> Vec<(i32, Rect)> {
    let options = kCGWindowListOptionOnScreenOnly | kCGWindowListExcludeDesktopElements;
    let Some(list) = copy_window_info(options, kCGNullWindowID) else {
        return Vec::new();
    };
    let list: CFArray<*const c_void> = list;
    list.iter()
        .filter_map(|item| {
            // Cada item é um dicionário que pertence à lista.
            let info: CFDictionary<CFString, CFType> =
                unsafe { CFDictionary::wrap_under_get_rule(*item as CFDictionaryRef) };
            let key = |k: CFStringRef| unsafe { CFString::wrap_under_get_rule(k) };
            let number = |k: CFStringRef| {
                info.find(key(k))?
                    .downcast::<CFNumber>()
                    .and_then(|n| n.to_i32())
            };
            if number(unsafe { kCGWindowLayer })? != 0 {
                return None;
            }
            let bounds = info.find(key(unsafe { kCGWindowBounds }))?;
            let bounds: CFDictionary = unsafe {
                CFDictionary::wrap_under_get_rule(bounds.as_CFTypeRef() as CFDictionaryRef)
            };
            let r = CGRect::from_dict_representation(&bounds)?;
            // Faixas e balões minúsculos não são janelas de trabalho.
            (r.size.width > 100.0 && r.size.height > 100.0).then_some((
                number(unsafe { kCGWindowOwnerPID })?,
                Rect {
                    x: r.origin.x,
                    y: r.origin.y,
                    w: r.size.width,
                    h: r.size.height,
                },
            ))
        })
        .collect()
}

/// A janela do app `pid` que está naquele lugar (a de menor diferença).
fn window_at(pid: i32, at: Rect) -> Option<CFType> {
    let windows = attribute(&application(pid)?, "AXWindows")?;
    if !windows.instance_of::<CFArray<*const c_void>>() {
        return None;
    }
    let list: CFArray<*const c_void> =
        unsafe { CFArray::wrap_under_get_rule(windows.as_CFTypeRef().cast()) };
    list.iter()
        .map(|w| unsafe { CFType::wrap_under_get_rule(*w) })
        .filter_map(|w| {
            let f = frame(&w)?;
            let gap: f64 = [f.x - at.x, f.y - at.y, f.w - at.w, f.h - at.h]
                .iter()
                .map(|d| d.abs())
                .sum();
            // Margem para arredondamento e sombra; além disso não é a mesma janela.
            (gap < 24.0).then_some((gap, w))
        })
        .min_by(|a, b| a.0.total_cmp(&b.0))
        .map(|(_, w)| w)
}

/// Passa o foco para a janela `at` do app `owner`. Sem Acessibilidade no app
/// (ou se ele não responde), ao menos traz o app para a frente.
fn focus_window(owner: i32, at: Rect) -> bool {
    let Some(app) = application(owner) else {
        return activate(owner);
    };
    let target = window_at(owner, at);
    let front = set(&app, "AXFrontmost", CFBoolean::true_value().as_CFTypeRef());
    if let Some(target) = &target {
        set(target, "AXMain", CFBoolean::true_value().as_CFTypeRef());
        unsafe {
            AXUIElementPerformAction(
                target.as_CFTypeRef(),
                CFString::from_static_string("AXRaise").as_concrete_TypeRef(),
            );
        }
    }
    (front || target.is_some()) || activate(owner)
}

/// Plano B sem Acessibilidade: pede ao sistema para ativar o app.
fn activate(pid: i32) -> bool {
    use objc2_app_kit::{NSApplicationActivationOptions, NSRunningApplication};
    NSRunningApplication::runningApplicationWithProcessIdentifier(pid).is_some_and(|app| {
        #[allow(deprecated)]
        app.activateWithOptions(NSApplicationActivationOptions::ActivateIgnoringOtherApps)
    })
}

pub(crate) fn run(command: WindowCommand) -> Result<(), Error> {
    let none = || Error::Invalid("nenhuma janela em foco para organizar".into());
    let mut windows = on_screen();
    // Mexer na própria janela fora da thread principal derruba o app.
    let own = i32::try_from(std::process::id()).unwrap_or_default();
    let pid = focused_pid()
        .or_else(|| windows.first().map(|(p, _)| *p))
        .ok_or_else(none)?;
    if pid == own {
        return Err(Error::Invalid(
            "o Salamandra não organiza a própria janela".into(),
        ));
    }
    windows.retain(|(owner, _)| *owner != own);
    // Janela coberta por outras não é vizinha de ninguém: o foco e a troca
    // só olham para o que aparece na tela.
    let shown = visible(&windows.iter().map(|(_, r)| *r).collect::<Vec<_>>());
    let mut shown = shown.into_iter();
    windows.retain(|_| shown.next().unwrap_or(true));
    // A janela do topo daquele app: serve de plano B quando o app não
    // expõe a janela em foco pela Acessibilidade.
    let seen = windows.iter().find(|(p, _)| *p == pid).map(|(_, r)| *r);
    let focused = application(pid).and_then(|app| attribute(&app, "AXFocusedWindow"));
    let current = focused.as_ref().and_then(frame).or(seen);

    if let WindowCommand::Focus(side) = command {
        let current = current.ok_or_else(none)?;
        let others: Vec<Rect> = windows.iter().map(|(_, r)| *r).collect();
        // Tenta as próximas candidatas se a primeira não aceita o foco.
        for i in neighbors(current, &others, side).into_iter().take(4) {
            let (owner, at) = windows[i];
            if owner == pid && frame_matches(current, at) {
                continue;
            }
            if focus_window(owner, at) {
                return Ok(());
            }
        }
        return Ok(());
    }

    let focused = focused.ok_or_else(none)?;
    if command == WindowCommand::Fullscreen {
        // Lê o estado atual e grava o contrário: o mesmo atalho entra e sai.
        let on = attribute(&focused, "AXFullScreen")
            .and_then(|v| v.downcast::<CFBoolean>())
            .is_some_and(bool::from);
        let value = if on {
            CFBoolean::false_value()
        } else {
            CFBoolean::true_value()
        };
        return if set(&focused, "AXFullScreen", value.as_CFTypeRef()) {
            Ok(())
        } else {
            Err(Error::Invalid("esta janela não tem tela cheia".into()))
        };
    }
    let current = frame(&focused).ok_or_else(none)?;
    let others: Vec<Rect> = windows.iter().map(|(_, r)| *r).collect();
    let beside = |side| neighbor(current, &others, side).map(|i| windows[i]);

    match command {
        WindowCommand::Move(side) if beside(side).is_some() => {
            let (owner, at) = beside(side).ok_or_else(none)?;
            let other = window_at(owner, at).ok_or_else(none)?;
            calm(&[pid, owner], || {
                set_frame(&other, current)?;
                set_frame(&focused, at)
            })
        }
        _ => {
            let screens = SCREENS.read().map(|s| s.clone()).unwrap_or_default();
            let to = place(command, current, &screens).ok_or_else(none)?;
            calm(&[pid], || set_frame(&focused, to))
        }
    }
}

/// Mesmo retângulo, com a folga de arredondamento.
fn frame_matches(a: Rect, b: Rect) -> bool {
    [a.x - b.x, a.y - b.y, a.w - b.w, a.h - b.h]
        .iter()
        .all(|d| d.abs() < 2.0)
}
