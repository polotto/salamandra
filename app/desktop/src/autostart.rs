//! Abrir o app ao iniciar a sessão. Cada sistema tem o seu jeito, sem biblioteca extra:
//! macOS usa um LaunchAgent, Linux um `.desktop` em `autostart` e Windows a chave
//! `Run` do usuário. O app abre escondido na bandeja (`--hidden`).

use std::path::Path;
#[cfg(unix)]
use std::path::PathBuf;

use salamandra_driver_redragon::Error;

pub const HIDDEN_FLAG: &str = "--hidden";
const NAME: &str = "Salamandra";

pub fn is_enabled() -> bool {
    imp::is_enabled()
}

pub fn set_enabled(enabled: bool) -> Result<(), Error> {
    if enabled {
        let exe = std::env::current_exe().map_err(|e| Error::Io(e.to_string()))?;
        imp::enable(&exe)
    } else {
        imp::disable()
    }
}

fn io(e: impl std::fmt::Display) -> Error {
    Error::Io(e.to_string())
}

#[cfg(unix)]
fn home() -> PathBuf {
    std::env::var_os("HOME")
        .map(PathBuf::from)
        .unwrap_or_default()
}

#[cfg(unix)]
fn write_file(path: &Path, text: &str) -> Result<(), Error> {
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent).map_err(io)?;
    }
    std::fs::write(path, text).map_err(io)
}

#[cfg(unix)]
fn remove_file(path: &Path) -> Result<(), Error> {
    match std::fs::remove_file(path) {
        Ok(()) => Ok(()),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(()),
        Err(e) => Err(io(e)),
    }
}

#[cfg_attr(not(target_os = "macos"), allow(dead_code))]
fn launch_agent(exe: &Path) -> String {
    let exe = exe
        .to_string_lossy()
        .replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;");
    format!(
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n\
<!DOCTYPE plist PUBLIC \"-//Apple//DTD PLIST 1.0//EN\" \"http://www.apple.com/DTDs/PropertyList-1.0.dtd\">\n\
<plist version=\"1.0\">\n\
<dict>\n\
  <key>Label</key><string>dev.polotto.salamandra</string>\n\
  <key>ProgramArguments</key>\n\
  <array><string>{exe}</string><string>{HIDDEN_FLAG}</string></array>\n\
  <key>RunAtLoad</key><true/>\n\
</dict>\n\
</plist>\n"
    )
}

#[cfg_attr(not(target_os = "linux"), allow(dead_code))]
fn desktop_entry(exe: &Path) -> String {
    // Na chave Exec, aspas duplas protegem espaços e `\` e `"` levam barra.
    let quoted = exe
        .to_string_lossy()
        .replace('\\', "\\\\")
        .replace('"', "\\\"");
    format!(
        "[Desktop Entry]\nType=Application\nName={NAME}\nExec=\"{quoted}\" {HIDDEN_FLAG}\nTerminal=false\n"
    )
}

#[cfg(target_os = "macos")]
mod imp {
    use super::*;

    fn agents(file: &str) -> PathBuf {
        home().join("Library/LaunchAgents").join(file)
    }
    fn path() -> PathBuf {
        agents("dev.polotto.salamandra.plist")
    }
    /// Nome do arquivo antes da troca de domínio.
    fn legacy() -> PathBuf {
        agents("io.github.salamandra.plist")
    }
    pub fn is_enabled() -> bool {
        path().exists() || legacy().exists()
    }
    pub fn enable(exe: &Path) -> Result<(), Error> {
        write_file(&path(), &launch_agent(exe))?;
        remove_file(&legacy())
    }
    pub fn disable() -> Result<(), Error> {
        remove_file(&path())?;
        remove_file(&legacy())
    }
}

#[cfg(target_os = "linux")]
mod imp {
    use super::*;

    fn path() -> PathBuf {
        let base = std::env::var_os("XDG_CONFIG_HOME")
            .map(PathBuf::from)
            .filter(|p| p.is_absolute())
            .unwrap_or_else(|| home().join(".config"));
        base.join("autostart/salamandra.desktop")
    }
    pub fn is_enabled() -> bool {
        path().exists()
    }
    pub fn enable(exe: &Path) -> Result<(), Error> {
        write_file(&path(), &desktop_entry(exe))
    }
    pub fn disable() -> Result<(), Error> {
        remove_file(&path())
    }
}

#[cfg(windows)]
mod imp {
    use super::*;
    use std::process::Command;

    const KEY: &str = r"HKCU\Software\Microsoft\Windows\CurrentVersion\Run";

    fn reg(args: &[&str]) -> Result<std::process::Output, Error> {
        use std::os::windows::process::CommandExt;
        // CREATE_NO_WINDOW: sem piscar uma janela de console.
        Command::new("reg")
            .creation_flags(0x0800_0000)
            .args(args)
            .output()
            .map_err(io)
    }
    pub fn is_enabled() -> bool {
        reg(&["query", KEY, "/v", NAME]).is_ok_and(|o| o.status.success())
    }
    pub fn enable(exe: &Path) -> Result<(), Error> {
        let value = format!("\"{}\" {HIDDEN_FLAG}", exe.display());
        let out = reg(&["add", KEY, "/v", NAME, "/t", "REG_SZ", "/d", &value, "/f"])?;
        out.status
            .success()
            .then_some(())
            .ok_or_else(|| io("não consegui gravar no registro"))
    }
    pub fn disable() -> Result<(), Error> {
        if !is_enabled() {
            return Ok(());
        }
        let out = reg(&["delete", KEY, "/v", NAME, "/f"])?;
        out.status
            .success()
            .then_some(())
            .ok_or_else(|| io("não consegui apagar do registro"))
    }
}

#[cfg(not(any(target_os = "macos", target_os = "linux", windows)))]
mod imp {
    use super::*;
    pub fn is_enabled() -> bool {
        false
    }
    pub fn enable(_: &Path) -> Result<(), Error> {
        Err(io("sem suporte neste sistema"))
    }
    pub fn disable() -> Result<(), Error> {
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn launch_agent_runs_hidden_at_login_and_escapes_the_path() {
        let text = launch_agent(Path::new("/Apps/A&B <1>/Salamandra"));
        assert!(text.contains("<string>/Apps/A&amp;B &lt;1&gt;/Salamandra</string>"));
        assert!(text.contains("<string>--hidden</string>"));
        assert!(text.contains("<key>RunAtLoad</key><true/>"));
        assert!(text.contains("<string>dev.polotto.salamandra</string>"));
    }

    #[test]
    fn desktop_entry_quotes_a_path_with_spaces() {
        let text = desktop_entry(Path::new("/opt/My Apps/salamandra-app"));
        assert!(text.contains("Exec=\"/opt/My Apps/salamandra-app\" --hidden\n"));
        assert!(text.starts_with("[Desktop Entry]\n"));
    }
}
