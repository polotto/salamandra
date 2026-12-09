// Única ligação das telas com o programa: pedidos, avisos e diálogos nativos.

type Pending = { resolve: (value: unknown) => void; reject: (reason: unknown) => void };
export type Unlisten = () => void;

const pending = new Map<number, Pending>();
const listeners = new Map<string, Set<(payload: unknown) => void>>();
let next = 1;

declare global {
  interface Window {
    ipc?: { postMessage(message: string): void };
    __reply?: (id: number, ok: boolean, value: unknown) => void;
    __emit?: (name: string, payload: unknown) => void;
  }
}

if (typeof window !== "undefined") {
  window.__reply = (id, ok, value) => {
    const request = pending.get(id);
    pending.delete(id);
    if (request) (ok ? request.resolve : request.reject)(value);
  };
  window.__emit = (name, payload) => listeners.get(name)?.forEach((f) => f(payload));
}

export function invoke<T>(cmd: string, args: Record<string, unknown> = {}): Promise<T> {
  return new Promise<T>((resolve, reject) => {
    if (!window.ipc) return reject(new Error("sem ligação com o programa"));
    const id = next++;
    pending.set(id, { resolve: resolve as (value: unknown) => void, reject });
    window.ipc.postMessage(JSON.stringify({ id, cmd, args }));
  });
}

export async function listen<T>(name: string, handler: (payload: T) => void): Promise<Unlisten> {
  const set = listeners.get(name) ?? new Set();
  listeners.set(name, set);
  set.add(handler as (payload: unknown) => void);
  return () => set.delete(handler as (payload: unknown) => void);
}

export const openFile = () => invoke<string | null>("dialog_open");
/** Escolhe um app no sistema de arquivos; devolve o caminho. */
export const openApp = () => invoke<string | null>("dialog_open_app");
export const saveFile = (defaultPath: string) => invoke<string | null>("dialog_save", { defaultPath });
export const confirmDialog = (message: string) => invoke<boolean>("dialog_confirm", { message });
