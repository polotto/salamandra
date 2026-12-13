//! Qual dispositivo mandou a tecla. A escuta de teclas do sistema (CGEventTap)
//! não diz a origem; o IOKit diz. Aqui só se guarda, por poucos milissegundos,
//! de qual dispositivo veio a última tecla apertada ou solta, para casar com o
//! evento do sistema. Nenhuma tecla é registrada, nem o código dela.

use std::collections::VecDeque;
use std::ffi::c_void;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::thread::sleep;
use std::time::{Duration, Instant};

use core_foundation::base::{CFRelease, CFTypeRef, TCFType};
use core_foundation::number::CFNumber;
use core_foundation::runloop::{kCFRunLoopDefaultMode, CFRunLoop, CFRunLoopRef};
use core_foundation::string::{CFString, CFStringRef};
use salamandra_driver_redragon::keyboard::InputDevice;
use salamandra_driver_redragon::Error;

type Manager = *mut c_void;
type IoReturn = i32;
type Callback = extern "C" fn(*mut c_void, IoReturn, *mut c_void, *const c_void);

#[link(name = "IOKit", kind = "framework")]
unsafe extern "C" {
    fn IOHIDManagerCreate(allocator: *const c_void, options: u32) -> Manager;
    fn IOHIDManagerSetDeviceMatching(manager: Manager, matching: *const c_void);
    fn IOHIDManagerRegisterInputValueCallback(
        manager: Manager,
        callback: Callback,
        context: *mut c_void,
    );
    fn IOHIDManagerScheduleWithRunLoop(manager: Manager, run_loop: CFRunLoopRef, mode: CFStringRef);
    fn IOHIDManagerUnscheduleFromRunLoop(
        manager: Manager,
        run_loop: CFRunLoopRef,
        mode: CFStringRef,
    );
    fn IOHIDManagerOpen(manager: Manager, options: u32) -> IoReturn;
    fn IOHIDManagerClose(manager: Manager, options: u32) -> IoReturn;
    fn IOHIDCheckAccess(request: u32) -> u32;
    fn IOHIDValueGetElement(value: *const c_void) -> *const c_void;
    fn IOHIDValueGetIntegerValue(value: *const c_void) -> isize;
    fn IOHIDElementGetUsagePage(element: *const c_void) -> u32;
    fn IOHIDElementGetUsage(element: *const c_void) -> u32;
    fn IOHIDElementGetDevice(element: *const c_void) -> *const c_void;
    fn IOHIDDeviceGetProperty(device: *const c_void, key: CFStringRef) -> CFTypeRef;
}

/// Tipo de pedido "ouvir entrada" e resposta "liberado" do IOKit.
const LISTEN_EVENT: u32 = 1;
const ACCESS_GRANTED: u32 = 0;

/// O Salamandra já tem a permissão de Monitoramento de Entrada?
pub fn input_monitoring_granted() -> bool {
    // SAFETY: só consulta a permissão do processo; não recebe ponteiro.
    unsafe { IOHIDCheckAccess(LISTEN_EVENT) == ACCESS_GRANTED }
}

const KEYBOARD_PAGE: u32 = 0x07;
/// Códigos de teclas comuns; 0xE0 em diante são os modificadores.
const FIRST_KEY: u32 = 0x04;
const LAST_KEY: u32 = 0xDF;
/// Caps Lock vira só mudança de modificador no sistema, nunca tecla: não casa com nada.
const CAPS_LOCK: u32 = 0x39;
/// Quanto tempo um aviso do IOKit vale para casar com o evento do sistema.
const FRESH: Duration = Duration::from_millis(250);
/// Quanto esperar o aviso do IOKit quando o evento do sistema chega antes.
const WAIT: Duration = Duration::from_millis(25);

struct Seen {
    at: Instant,
    down: bool,
    device: InputDevice,
}

#[derive(Default)]
struct Shared {
    recent: Mutex<VecDeque<Seen>>,
    /// Origem da última tecla apertada: a repetição automática não gera aviso.
    last_down: Mutex<Option<InputDevice>>,
}

/// Escuta de origem das teclas, ligada enquanto houver atalho de dispositivo.
pub struct Source {
    shared: Arc<Shared>,
    stop: Arc<AtomicBool>,
}

impl Source {
    /// Liga a escuta. Falha se o sistema negar (falta a permissão de
    /// Monitoramento de Entrada).
    pub fn start() -> Result<Self, Error> {
        let shared = Arc::new(Shared::default());
        let stop = Arc::new(AtomicBool::new(false));
        let (ready, answer) = std::sync::mpsc::channel::<Result<(), Error>>();
        let (s, flag) = (shared.clone(), stop.clone());
        std::thread::spawn(move || run(s, flag, ready));
        match answer.recv_timeout(Duration::from_secs(3)) {
            Ok(Ok(())) => Ok(Self { shared, stop }),
            Ok(Err(e)) => Err(e),
            Err(_) => {
                stop.store(true, Ordering::Relaxed);
                Err(Error::Io("a escuta de dispositivos não respondeu".into()))
            }
        }
    }

    /// De qual dispositivo veio a tecla que o sistema acabou de entregar.
    /// `repeat`: repetição automática, que vale a origem da última apertada.
    pub fn device_for(&self, down: bool, repeat: bool) -> Option<InputDevice> {
        if repeat {
            return *self.shared.last_down.lock().ok()?;
        }
        let deadline = Instant::now() + WAIT;
        loop {
            if let Some(device) = self.take(down) {
                if down {
                    *self.shared.last_down.lock().ok()? = Some(device);
                }
                return Some(device);
            }
            if Instant::now() >= deadline {
                return None;
            }
            sleep(Duration::from_millis(1));
        }
    }

    /// Pega o aviso mais antigo ainda fresco e do mesmo tipo.
    fn take(&self, down: bool) -> Option<InputDevice> {
        let mut recent = self.shared.recent.lock().ok()?;
        let now = Instant::now();
        recent.retain(|s| now.duration_since(s.at) < FRESH);
        let at = recent.iter().position(|s| s.down == down)?;
        recent.remove(at).map(|s| s.device)
    }
}

impl Drop for Source {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::Relaxed);
    }
}

fn run(
    shared: Arc<Shared>,
    stop: Arc<AtomicBool>,
    ready: std::sync::mpsc::Sender<Result<(), Error>>,
) {
    // SAFETY: o gerenciador nasce, vive e morre nesta thread; o contexto é o
    // `Arc` abaixo, que só é liberado depois de fechar o gerenciador.
    unsafe {
        let manager = IOHIDManagerCreate(std::ptr::null(), 0);
        if manager.is_null() {
            let _ = ready.send(Err(Error::Io(
                "o sistema recusou a escuta de dispositivos".into(),
            )));
            return;
        }
        IOHIDManagerSetDeviceMatching(manager, std::ptr::null());
        let context = Arc::into_raw(shared.clone()) as *mut c_void;
        IOHIDManagerRegisterInputValueCallback(manager, on_value, context);
        let run_loop = CFRunLoop::get_current();
        IOHIDManagerScheduleWithRunLoop(
            manager,
            run_loop.as_concrete_TypeRef(),
            kCFRunLoopDefaultMode,
        );
        let opened = IOHIDManagerOpen(manager, 0);
        if opened != 0 {
            let _ = ready.send(Err(Error::Io(format!(
                "sem permissão para ver de qual dispositivo vem cada tecla: libere o Salamandra em Ajustes > Privacidade e Segurança > Monitoramento de Entrada (código {opened:#x})"
            ))));
        } else {
            let _ = ready.send(Ok(()));
            while !stop.load(Ordering::Relaxed) {
                CFRunLoop::run_in_mode(kCFRunLoopDefaultMode, Duration::from_millis(200), false);
            }
            IOHIDManagerClose(manager, 0);
        }
        IOHIDManagerUnscheduleFromRunLoop(
            manager,
            run_loop.as_concrete_TypeRef(),
            kCFRunLoopDefaultMode,
        );
        CFRelease(manager as CFTypeRef);
        drop(Arc::from_raw(context as *const Shared));
    }
}

extern "C" fn on_value(context: *mut c_void, _: IoReturn, _: *mut c_void, value: *const c_void) {
    // SAFETY: `context` é o `Arc<Shared>` entregue em `run` e `value` vem do sistema.
    unsafe {
        let element = IOHIDValueGetElement(value);
        let usage = IOHIDElementGetUsage(element);
        if IOHIDElementGetUsagePage(element) != KEYBOARD_PAGE
            || !(FIRST_KEY..=LAST_KEY).contains(&usage)
            || usage == CAPS_LOCK
        {
            return;
        }
        let Some(device) = owner(IOHIDElementGetDevice(element)) else {
            return;
        };
        let shared = &*(context as *const Shared);
        if let Ok(mut recent) = shared.recent.lock() {
            recent.push_back(Seen {
                at: Instant::now(),
                down: IOHIDValueGetIntegerValue(value) != 0,
                device,
            });
            while recent.len() > 32 {
                recent.pop_front();
            }
        }
    }
}

unsafe fn owner(device: *const c_void) -> Option<InputDevice> {
    if device.is_null() {
        return None;
    }
    let number = |key: &str| -> Option<u16> {
        let key = CFString::new(key);
        // SAFETY: a propriedade pertence ao dispositivo; só é lida aqui.
        let raw = unsafe { IOHIDDeviceGetProperty(device, key.as_concrete_TypeRef()) };
        if raw.is_null() {
            return None;
        }
        let number = unsafe { CFNumber::wrap_under_get_rule(raw as _) };
        number.to_i32().and_then(|n| u16::try_from(n).ok())
    };
    Some(InputDevice {
        vendor: number("VendorID")?,
        product: number("ProductID")?,
    })
}
