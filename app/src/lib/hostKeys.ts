// Teclas que o usuário escolhe nas telas, em dois vocabulários: o do computador
// (atalhos do teclado e ações) e o do mouse (códigos HID, lidos do núcleo).
// Uma tabela só, para o seletor e a gravação funcionarem igual em todo o app.

/** [KeyboardEvent.code, nome no computador, nome no mouse] */
type Row = [code: string, host: string, hid: string];

const letters: Row[] = [..."abcdefghijklmnopqrstuvwxyz"].map((c) => [`Key${c.toUpperCase()}`, c, c]);
const digits: Row[] = [..."1234567890"].map((c) => [`Digit${c}`, c, c]);
const functions: Row[] = Array.from({ length: 12 }, (_, i) => [`F${i + 1}`, `f${i + 1}`, `f${i + 1}`]);

const table: Row[] = [
  ...letters,
  ...digits,
  ["Space", "space", "space"],
  ["Enter", "enter", "enter"],
  ["Escape", "escape", "esc"],
  ["Tab", "tab", "tab"],
  ["Backspace", "backspace", "backspace"],
  ["Delete", "delete", "delete"],
  ["ArrowLeft", "left", "left"],
  ["ArrowRight", "right", "right"],
  ["ArrowUp", "up", "up"],
  ["ArrowDown", "down", "down"],
  ["Home", "home", "home"],
  ["End", "end", "end"],
  ["PageUp", "pageup", "pageup"],
  ["PageDown", "pagedown", "pagedown"],
  ["Minus", "-", "minus"],
  ["Equal", "=", "equal"],
  ["BracketLeft", "[", "lbracket"],
  ["BracketRight", "]", "rbracket"],
  ["Backslash", "\\", "backslash"],
  ["Semicolon", ";", "semicolon"],
  ["Quote", "'", "quote"],
  ["Backquote", "`", "grave"],
  ["Comma", ",", "comma"],
  ["Period", ".", "period"],
  ["Slash", "/", "slash"],
  ...functions,
];

/** Nomes legíveis para o que não é uma letra ou símbolo na tecla. */
const labels: Record<string, string> = {
  space: "Espaço",
  enter: "Enter",
  escape: "Esc",
  tab: "Tab",
  backspace: "Backspace",
  delete: "Delete",
  left: "Seta para a esquerda",
  right: "Seta para a direita",
  up: "Seta para cima",
  down: "Seta para baixo",
  home: "Home",
  end: "End",
  pageup: "Page Up",
  pagedown: "Page Down",
};

export type KeyOption = [value: string, label: string];

/** Opções do seletor de teclas do computador. */
export const hostKeyOptions: KeyOption[] = table.map(([, host]) => [host, labels[host] ?? host.toUpperCase()]);

/** Nome no computador da tecla apertada, ou `undefined` para modificadores e teclas fora da lista. */
export function hostKeyFromEvent(e: KeyboardEvent): string | undefined {
  return table.find(([code]) => code === e.code)?.[1];
}

/** Nome no mouse (o que `keys.list` usa) da tecla apertada. */
export function hidNameFromEvent(e: KeyboardEvent): string | undefined {
  return table.find(([code]) => code === e.code)?.[2];
}

/** Modificadores apertados junto com a tecla. */
export function modifiersFromEvent(e: KeyboardEvent): { ctrl: boolean; shift: boolean; alt: boolean; meta: boolean } {
  return { ctrl: e.ctrlKey, shift: e.shiftKey, alt: e.altKey, meta: e.metaKey };
}

/** Texto mostrado para uma tecla do mouse (nome do núcleo), igual ao das teclas do computador. */
export function hidLabel(hid: string): string {
  const host = table.find(([, , h]) => h === hid)?.[1];
  return host ? (labels[host] ?? host.toUpperCase()) : hid;
}

export const isMac = typeof navigator !== "undefined" && navigator.userAgent.includes("Mac");
/** Nome do modificador "Cmd" no sistema atual. */
export const metaName = isMac ? "Cmd" : "Win";
