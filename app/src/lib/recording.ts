// Só uma gravação de tecla por vez em todo o app: iniciar uma cancela a anterior,
// seja um seletor de tecla ou um gravador de atalho.
let cancelActive: (() => void) | null = null;

/** Registra a gravação que começou e cancela a que estava ativa. */
export function claimRecording(stop: () => void) {
  cancelActive?.();
  cancelActive = stop;
}

/** Libera a vaga, se ainda for desta gravação. */
export function releaseRecording(stop: () => void) {
  if (cancelActive === stop) cancelActive = null;
}
