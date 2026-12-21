//! Uma cópia só do app. A segunda cópia avisa a primeira e sai.
//! Só Unix: no Windows ainda não há trava.
//! A trava é um `flock` em `<config>/app.lock`; o sistema a solta se o app morrer.

use std::sync::atomic::{AtomicBool, Ordering};

static SHOW: AtomicBool = AtomicBool::new(false);

/// Mantém a trava enquanto existir.
pub struct Guard(#[allow(dead_code)] std::fs::File);

/// `None` quando outra cópia já roda (a chamada deve sair).
#[cfg(unix)]
pub fn acquire(hidden: bool) -> Option<Guard> {
    use std::io::{Read, Seek, Write};
    use std::os::unix::io::AsRawFd;

    // Antes de o PID ficar visível: um SIGUSR1 sem handler encerraria o app.
    let handler = remember as extern "C" fn(libc::c_int);
    unsafe { libc::signal(libc::SIGUSR1, handler as libc::sighandler_t) };
    let dir = crate::infra::config_dir();
    let _ = std::fs::create_dir_all(&dir);
    let opened = std::fs::OpenOptions::new()
        .read(true)
        .write(true)
        .create(true)
        .truncate(false)
        .open(dir.join("app.lock"));
    let Ok(mut file) = opened else {
        // Sem a pasta, segue sem trava.
        return std::fs::File::open("/dev/null").ok().map(Guard);
    };
    if unsafe { libc::flock(file.as_raw_fd(), libc::LOCK_EX | libc::LOCK_NB) } != 0 {
        if !hidden {
            let mut text = String::new();
            let _ = file.read_to_string(&mut text);
            if let Ok(pid) = text.trim().parse::<i32>() {
                if pid > 1 {
                    unsafe { libc::kill(pid, libc::SIGUSR1) };
                }
            }
        }
        return None;
    }
    let _ = file.set_len(0);
    let _ = file.rewind();
    let _ = write!(file, "{}", std::process::id());
    let _ = file.flush();
    Some(Guard(file))
}

#[cfg(unix)]
extern "C" fn remember(_: libc::c_int) {
    // Dentro de um sinal só é seguro mexer no atômico.
    SHOW.store(true, Ordering::Relaxed);
}

#[cfg(not(unix))]
pub fn acquire(_hidden: bool) -> Option<Guard> {
    std::fs::File::open("NUL").ok().map(Guard)
}

/// A outra cópia pediu para mostrar a janela.
pub fn asked_to_show() -> bool {
    SHOW.swap(false, Ordering::Relaxed)
}

#[cfg(all(test, unix))]
mod tests {
    use super::*;

    #[test]
    fn flag_is_consumed_once() {
        SHOW.store(true, Ordering::Relaxed);
        assert!(asked_to_show());
        assert!(!asked_to_show());
    }
}
