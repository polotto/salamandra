// Rótulos curtos das teclas. As posições vêm do driver (`device_layout`), não deste arquivo.

const SHORT: Record<string, string> = {
  printscreen: "PrtSc",
  capslock: "Caps",
  backspace: "Bksp",
  numlock: "Num",
  lshift: "Shift",
  rshift: "Shift",
  lctrl: "Ctrl",
  rctrl: "Ctrl",
  lalt: "Alt",
  ralt: "Alt",
  lgui: "Win",
  rgui: "Win",
  "kp/": "/",
  "kp*": "*",
  "kp-": "-",
  "kp+": "+",
  "kp.": ".",
};

/** Texto curto para caber dentro da tecla desenhada. */
export function shortLabel(name: string): string {
  if (name.startsWith("função 20")) return "Fn";
  if (name.startsWith("função") || name.startsWith("uso ")) return "…";
  if (name.startsWith("media:")) return "♪" + name.slice(6, 10);
  if (name.startsWith("macro:")) return "M" + name.slice(6);
  const kp = /^kp(\d)$/.exec(name);
  if (kp) return kp[1];
  return SHORT[name] ?? name;
}
