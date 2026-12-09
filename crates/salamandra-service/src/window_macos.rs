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
use salamandra_driver_redragon::window::{neighbor, place, Rect, WindowCommand};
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

fn application(pid: i32) -> Option<CFType> {
    unsafe {
        let e = AXUIElementCreateApplication(pid);
        (!e.is_null()).then(|| CFType::wrap_under_create_rule(e))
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

/// A janela do app `pid` que está naquele lugar.
fn window_at(pid: i32, at: Rect) -> Option<CFType> {
    let windows = attribute(&application(pid)?, "AXWindows")?;
    if !windows.instance_of::<CFArray<*const c_void>>() {
        return None;
    }
    let list: CFArray<*const c_void> =
        unsafe { CFArray::wrap_under_get_rule(windows.as_CFTypeRef().cast()) };
    let found = list
        .iter()
        .map(|w| unsafe { CFType::wrap_under_get_rule(*w) })
        .find(|w| {
            frame(w).is_some_and(|f| {
                [f.x - at.x, f.y - at.y, f.w - at.w, f.h - at.h]
                    .iter()
                    .all(|d| d.abs() < 2.0)
            })
        });
    found
}

pub(crate) fn run(command: WindowCommand) -> Result<(), Error> {
    let none = || Error::Invalid("nenhuma janela em foco para organizar".into());
    let mut windows = on_screen();
    let (pid, _) = *windows.first().ok_or_else(none)?;
    // Mexer na própria janela fora da thread principal derruba o app.
    let own = i32::try_from(std::process::id()).unwrap_or_default();
    if pid == own {
        return Err(Error::Invalid(
            "o Salamandra não organiza a própria janela".into(),
        ));
    }
    windows.retain(|(owner, _)| *owner != own);
    let focused =
        attribute(&application(pid).ok_or_else(none)?, "AXFocusedWindow").ok_or_else(none)?;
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
        WindowCommand::Focus(side) => {
            let Some((owner, at)) = beside(side) else {
                return Ok(());
            };
            let target = window_at(owner, at).ok_or_else(none)?;
            let app = application(owner).ok_or_else(none)?;
            set(&app, "AXFrontmost", CFBoolean::true_value().as_CFTypeRef());
            set(&target, "AXMain", CFBoolean::true_value().as_CFTypeRef());
            unsafe {
                AXUIElementPerformAction(
                    target.as_CFTypeRef(),
                    CFString::from_static_string("AXRaise").as_concrete_TypeRef(),
                );
            }
            Ok(())
        }
        WindowCommand::Move(side) if beside(side).is_some() => {
            let (owner, at) = beside(side).ok_or_else(none)?;
            let other = window_at(owner, at).ok_or_else(none)?;
            set_frame(&other, current)?;
            set_frame(&focused, at)
        }
        _ => {
            let screens = SCREENS.read().map(|s| s.clone()).unwrap_or_default();
            let to = place(command, current, &screens).ok_or_else(none)?;
            set_frame(&focused, to)
        }
    }
}
