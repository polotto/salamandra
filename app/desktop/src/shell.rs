//! Janela, bandeja e menu.

use tao::window::Window;
use tray_icon::menu::{Menu, MenuItem};
use tray_icon::{Icon, TrayIcon, TrayIconBuilder};

pub struct Tray {
    _icon: TrayIcon,
    pub open: MenuItem,
    pub quit: MenuItem,
}

/// Ícone na bandeja com "Abrir" e "Sair". Os textos chegam traduzidos das telas.
pub fn tray() -> Result<Tray, Box<dyn std::error::Error>> {
    let open = MenuItem::with_id("open", "Abrir Salamandra", true, None);
    let quit = MenuItem::with_id("quit", "Sair", true, None);
    let menu = Menu::new();
    menu.append_items(&[&open, &quit])?;
    // No macOS a bandeja usa silhueta preta (template), pintada pelo sistema.
    let bytes: &[u8] = if cfg!(target_os = "macos") {
        include_bytes!("../icons/tray-template.png")
    } else {
        include_bytes!("../icons/32x32.png")
    };
    let icon = TrayIconBuilder::new()
        .with_tooltip("Salamandra")
        .with_menu(Box::new(menu))
        .with_icon(decode(bytes)?)
        .with_icon_as_template(cfg!(target_os = "macos"))
        .build()?;
    Ok(Tray {
        _icon: icon,
        open,
        quit,
    })
}

/// No macOS, copiar, colar e sair só funcionam com um menu do app.
pub fn app_menu() -> Result<Menu, tray_icon::menu::Error> {
    let menu = Menu::new();
    #[cfg(target_os = "macos")]
    {
        use tray_icon::menu::{PredefinedMenuItem, Submenu};

        let app = Submenu::new("Salamandra", true);
        app.append_items(&[
            &PredefinedMenuItem::hide(None),
            &MenuItem::with_id("quit", "Quit Salamandra", true, "CmdOrCtrl+Q".parse().ok()),
        ])?;
        let edit = Submenu::new("Edit", true);
        edit.append_items(&[
            &PredefinedMenuItem::undo(None),
            &PredefinedMenuItem::redo(None),
            &PredefinedMenuItem::separator(),
            &PredefinedMenuItem::cut(None),
            &PredefinedMenuItem::copy(None),
            &PredefinedMenuItem::paste(None),
            &PredefinedMenuItem::select_all(None),
        ])?;
        let window = Submenu::new("Window", true);
        window.append_items(&[
            &PredefinedMenuItem::minimize(None),
            &PredefinedMenuItem::close_window(None),
        ])?;
        menu.append_items(&[&app, &edit, &window])?;
        menu.init_for_nsapp();
    }
    Ok(menu)
}

pub fn show(window: &Window) {
    window.set_visible(true);
    window.set_minimized(false);
    window.set_focus();
}

fn decode(bytes: &[u8]) -> Result<Icon, Box<dyn std::error::Error>> {
    let mut decoder = png::Decoder::new(std::io::Cursor::new(bytes));
    decoder.set_transformations(
        png::Transformations::normalize_to_color8() | png::Transformations::ALPHA,
    );
    let mut reader = decoder.read_info()?;
    let mut buffer = vec![0; reader.output_buffer_size().ok_or("ícone grande demais")?];
    let info = reader.next_frame(&mut buffer)?;
    buffer.truncate(info.buffer_size());
    Ok(Icon::from_rgba(buffer, info.width, info.height)?)
}
