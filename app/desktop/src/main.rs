//! App do Salamandra: monta as peças e roda a janela.

#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]

mod assets;
mod autostart;
mod commands;
mod dialogs;
mod infra;
mod permissions;
mod shell;
mod signals;
mod single;

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::thread::JoinHandle;
use std::time::{Duration, Instant};

use serde_json::{json, Value};
use tao::event::{Event, StartCause, WindowEvent};
use tao::event_loop::{ControlFlow, EventLoopBuilder, EventLoopProxy};
use tao::window::{Window, WindowBuilder};
use tray_icon::menu::MenuEvent;
use tray_icon::{MouseButton, MouseButtonState, TrayIconEvent};
use wry::{WebView, WebViewBuilder};

use commands::Backend;
use infra::{DiskFiles, HidGateway};

type App = Backend<HidGateway, DiskFiles>;

enum UserEvent {
    /// Mensagem das telas.
    Message(String),
    /// Aviso do Rust para as telas.
    Emit(&'static str, Value),
    Menu(String),
    TrayClick,
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    signals::install();
    infra::migrate_config_dir();
    // `--hidden`: abre só na bandeja (usado ao iniciar com o sistema).
    let hidden = std::env::args().any(|a| a == autostart::HIDDEN_FLAG);
    // `--smoke` só imprime a tela e sai: não precisa da trava.
    let smoke_run = std::env::args().any(|a| a == "--smoke");
    let _single = if smoke_run {
        None
    } else {
        match single::acquire(hidden) {
            Some(guard) => Some(guard),
            None => return Ok(()),
        }
    };
    let backend = Arc::new(Backend::new(
        HidGateway,
        DiskFiles::new(),
        Arc::new(infra::HidKeyboard::default()),
    ));
    let events = EventLoopBuilder::<UserEvent>::with_user_event().build();
    forward_menu_events(events.create_proxy());

    let window = WindowBuilder::new()
        .with_title("Salamandra")
        .with_visible(!hidden)
        .with_inner_size(tao::dpi::LogicalSize::new(1100.0, 760.0))
        .with_min_inner_size(tao::dpi::LogicalSize::new(900.0, 600.0))
        .build(&events)?;
    let view = webview(&window, events.create_proxy())?;

    let stop = Arc::new(AtomicBool::new(false));
    let proxy = events.create_proxy();
    let mut workers = Vec::new();
    let mut tray = None;
    let mut _menu = None;
    // `--smoke`: abre, imprime o texto da tela e sai, sem escutar mouse nem teclado.
    let mut smoke = std::env::args()
        .any(|a| a == "--smoke")
        .then(|| Instant::now() + Duration::from_secs(5));

    #[cfg(target_os = "macos")]
    let mut layout_read: Option<Instant> = None;

    events.run(move |event, _, flow| {
        let tick = Instant::now() + Duration::from_millis(500);
        *flow = ControlFlow::WaitUntil(smoke.map_or(tick, |at| at.min(tick)));
        // O layout só pode ser lido aqui, na thread principal.
        #[cfg(target_os = "macos")]
        if layout_read.is_none_or(|at| at.elapsed() >= Duration::from_millis(500)) {
            layout_read = Some(Instant::now());
            salamandra_service::keyboard_macos::refresh_layout();
            salamandra_service::window_macos::refresh_screens();
        }
        if single::asked_to_show() {
            shell::show(&window);
        }
        if signals::asked_to_quit() {
            *flow = ControlFlow::Exit;
            return;
        }
        if smoke.is_some_and(|at| Instant::now() >= at) {
            smoke = Some(Instant::now() + Duration::from_secs(60));
            let _ = view.evaluate_script(
                "window.ipc.postMessage(JSON.stringify({screen: document.body.innerText}))",
            );
        }
        match event {
            // Bandeja, menu e serviços só depois que o sistema iniciou o app.
            Event::NewEvents(StartCause::Init) => {
                _menu = shell::app_menu().map_err(|e| eprintln!("menu: {e}")).ok();
                tray = shell::tray().map_err(|e| eprintln!("bandeja: {e}")).ok();
                if smoke.is_none() {
                    workers = start_services(&backend, &stop, &proxy);
                }
            }
            Event::UserEvent(UserEvent::Message(body)) => {
                let message: Value = serde_json::from_str(&body).unwrap_or_default();
                if let Some(screen) = message["screen"].as_str() {
                    println!("{screen}");
                    *flow = ControlFlow::Exit;
                    return;
                }
                let command = message["cmd"].as_str().unwrap_or_default();
                let args = &message["args"];
                let result = if command == "set_tray_text" {
                    if let Some(t) = &tray {
                        t.open.set_text(args["open"].as_str().unwrap_or_default());
                        t.quit.set_text(args["quit"].as_str().unwrap_or_default());
                    }
                    Ok(Value::Null)
                } else if let Some(answer) = dialogs::handle(command, args) {
                    Ok(answer)
                } else {
                    backend.handle(command, args).map_err(|e| e.to_string())
                };
                let (ok, value) = match result {
                    Ok(v) => (true, v),
                    Err(e) => (false, Value::String(e)),
                };
                call(&view, "__reply", &[message["id"].clone(), json!(ok), value]);
            }
            Event::UserEvent(UserEvent::Emit(name, payload)) => {
                call(&view, "__emit", &[json!(name), payload]);
            }
            Event::UserEvent(UserEvent::TrayClick) => shell::show(&window),
            Event::UserEvent(UserEvent::Menu(id)) if id == "open" => shell::show(&window),
            Event::UserEvent(UserEvent::Menu(id)) if id == "quit" => *flow = ControlFlow::Exit,
            // Fechar a janela só esconde; os atalhos seguem.
            Event::WindowEvent {
                event: WindowEvent::CloseRequested,
                ..
            } => window.set_visible(false),
            #[cfg(target_os = "macos")]
            Event::Reopen { .. } => shell::show(&window),
            Event::LoopDestroyed => {
                // Espera a escuta do teclado devolver o Caps Lock.
                stop.store(true, Ordering::Relaxed);
                for worker in workers.drain(..) {
                    let _ = worker.join();
                }
            }
            _ => {}
        }
    });
}

fn start_services(
    backend: &Arc<App>,
    stop: &Arc<AtomicBool>,
    proxy: &EventLoopProxy<UserEvent>,
) -> Vec<JoinHandle<()>> {
    let emit = |proxy: &EventLoopProxy<UserEvent>, name, payload| {
        let _ = proxy.send_event(UserEvent::Emit(name, payload));
    };
    let mut workers = Vec::new();
    let (app, halt, events, errors) = (backend.clone(), stop.clone(), proxy.clone(), proxy.clone());
    workers.push(std::thread::spawn(move || {
        salamandra_service::run(
            &halt,
            || app.configurator.preferred(),
            &|shortcut| {
                let actions = app.actions.read().ok()?;
                salamandra_service::custom_for(Some(&actions), shortcut)
            },
            |event| emit(&events, "device-event", json!(event)),
            |error| emit(&errors, "service-error", json!(error.to_string())),
        );
    }));
    #[cfg(target_os = "macos")]
    {
        let (keyboard, halt, errors) = (backend.keyboard.clone(), stop.clone(), proxy.clone());
        let marker = infra::config_dir().join("hyper-remap");
        workers.push(std::thread::spawn(move || {
            // Dá tempo de a tela carregar antes do primeiro aviso.
            std::thread::sleep(Duration::from_secs(2));
            salamandra_service::keyboard_macos::run(keyboard, &marker, &halt, move |e| {
                eprintln!("teclado: {e}");
                emit(&errors, "keyboard-error", json!(e.to_string()));
            });
        }));
    }
    workers
}

fn webview(
    window: &Window,
    proxy: EventLoopProxy<UserEvent>,
) -> Result<WebView, Box<dyn std::error::Error>> {
    // No Windows o protocolo próprio vira http://app.localhost/.
    let url = if cfg!(windows) {
        "http://app.localhost/"
    } else {
        "app://localhost/"
    };
    let builder = WebViewBuilder::new()
        .with_custom_protocol("app".into(), |_, request| {
            assets::serve(request.uri().path())
        })
        .with_navigation_handler(|target| {
            target.starts_with("app://localhost/") || target.starts_with("http://app.localhost/")
        })
        .with_new_window_req_handler(|target, _| {
            // Links externos abrem no navegador do sistema, nunca dentro do app.
            if target.starts_with("https://") {
                open_in_browser(&target);
            }
            wry::NewWindowResponse::Deny
        })
        .with_url(url)
        .with_ipc_handler(move |request| {
            let _ = proxy.send_event(UserEvent::Message(request.into_body()));
        });
    #[cfg(not(target_os = "linux"))]
    let view = builder.build(window)?;
    #[cfg(target_os = "linux")]
    let view = {
        use tao::platform::unix::WindowExtUnix;
        use wry::WebViewBuilderExtUnix;
        builder.build_gtk(window.default_vbox().ok_or("janela sem área GTK")?)?
    };
    Ok(view)
}

fn open_in_browser(url: &str) {
    let mut command = if cfg!(target_os = "macos") {
        std::process::Command::new("open")
    } else if cfg!(windows) {
        let mut c = std::process::Command::new("rundll32");
        c.arg("url.dll,FileProtocolHandler");
        c
    } else {
        std::process::Command::new("xdg-open")
    };
    if let Err(e) = command.arg(url).spawn() {
        eprintln!("link: {e}");
    }
}

fn forward_menu_events(proxy: EventLoopProxy<UserEvent>) {
    let menu = proxy.clone();
    MenuEvent::set_event_handler(Some(move |e: MenuEvent| {
        let _ = menu.send_event(UserEvent::Menu(e.id.0));
    }));
    TrayIconEvent::set_event_handler(Some(move |e| {
        if let TrayIconEvent::Click {
            button: MouseButton::Left,
            button_state: MouseButtonState::Up,
            ..
        } = e
        {
            let _ = proxy.send_event(UserEvent::TrayClick);
        }
    }));
}

/// Chama uma função global das telas com argumentos em JSON.
fn call(view: &WebView, function: &str, args: &[Value]) {
    let list: Vec<String> = args.iter().map(Value::to_string).collect();
    let _ = view.evaluate_script(&format!("window.{function}?.({})", list.join(",")));
}
