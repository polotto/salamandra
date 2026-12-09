//! `salamandra-service`: roda o serviço no terminal, mostrando os avisos do mouse.

use std::sync::atomic::AtomicBool;

fn main() {
    let stop = AtomicBool::new(false);
    #[cfg(target_os = "macos")]
    salamandra_service::keyboard_macos::refresh_layout();
    #[cfg(target_os = "macos")]
    salamandra_service::window_macos::refresh_screens();
    // `SALAMANDRA_ACTIONS` aponta para o custom-actions.json (ver docs/custom-actions.md).
    let mut actions = None;
    if let Ok(path) = std::env::var("SALAMANDRA_ACTIONS") {
        match salamandra_service::load_custom_actions(std::path::Path::new(&path)) {
            Ok(loaded) => actions = loaded,
            Err(e) => eprintln!("erro: {e}"),
        }
    }
    println!("salamandra-service: escutando o mouse (Ctrl+C para sair)");
    salamandra_service::run(
        &stop,
        || None,
        &|shortcut| salamandra_service::custom_for(actions.as_ref(), shortcut),
        |event| println!("{event:?}"),
        |error| eprintln!("erro: {error}"),
    );
}
