//! Ctrl+C e `kill` encerram pelo caminho normal, para o teclado ser devolvido.

use std::sync::atomic::{AtomicBool, Ordering};

static ASKED: AtomicBool = AtomicBool::new(false);

#[cfg(unix)]
extern "C" fn remember(_: libc::c_int) {
    // Dentro de um sinal só é seguro mexer no atômico.
    ASKED.store(true, Ordering::Relaxed);
}

pub fn install() {
    #[cfg(unix)]
    for signal in [libc::SIGINT, libc::SIGTERM, libc::SIGHUP] {
        let handler = remember as extern "C" fn(libc::c_int);
        unsafe { libc::signal(signal, handler as libc::sighandler_t) };
    }
}

pub fn asked_to_quit() -> bool {
    ASKED.load(Ordering::Relaxed)
}
