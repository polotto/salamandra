//! Diálogos nativos de arquivo e de confirmação.

use rfd::{FileDialog, MessageButtons, MessageDialog, MessageDialogResult, MessageLevel};
use serde_json::{json, Value};

/// `None` quando o comando não é um diálogo.
pub fn handle(command: &str, args: &Value) -> Option<Value> {
    let path = |p: Option<std::path::PathBuf>| json!(p.map(|p| p.to_string_lossy().into_owned()));
    Some(match command {
        "dialog_open" => path(file_dialog(args).pick_file()),
        "dialog_open_app" => path(app_dialog().pick_file()),
        "dialog_save" => path(file_dialog(args).save_file()),
        "dialog_confirm" => {
            let answer = MessageDialog::new()
                .set_title("Salamandra")
                .set_description(args["message"].as_str().unwrap_or_default())
                .set_level(MessageLevel::Warning)
                .set_buttons(MessageButtons::OkCancel)
                .show();
            json!(answer == MessageDialogResult::Ok)
        }
        _ => return None,
    })
}

fn file_dialog(args: &Value) -> FileDialog {
    let mut dialog = FileDialog::new().add_filter("JSON", &["json"]);
    if let Some(name) = args["defaultPath"].as_str() {
        dialog = dialog.set_file_name(name);
    }
    dialog
}

/// No macOS um app é uma pasta `.app`, que o diálogo trata como arquivo.
fn app_dialog() -> FileDialog {
    let dialog = FileDialog::new().set_title("Salamandra");
    if cfg!(target_os = "macos") {
        dialog
            .set_directory("/Applications")
            .add_filter("App", &["app"])
    } else if cfg!(windows) {
        dialog.add_filter("App", &["exe", "lnk", "bat", "cmd"])
    } else {
        dialog
    }
}
