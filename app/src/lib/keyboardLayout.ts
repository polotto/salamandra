// Posição de cada tecla do K500-B94, em pixels de uma grade de 573x196.
// Origem: coordenadas das teclas, matriz e LED lidas do `Cfg.ini` do software oficial (fatos de
// posição, reescritos aqui; o oficial não é copiado). `matrix` é o índice da matriz de teclas
// (`k500 keys`) e `led` o número do LED da tecla no modo jogo. A tecla ISO extra (matriz 76) fica de fora.
export interface KeyBox {
  matrix: number;
  led: number;
  x: number;
  y: number;
  w: number;
  h: number;
}

export const LAYOUT_W = 573;
export const LAYOUT_H = 196;

export const KEY_LAYOUT: KeyBox[] = [
  { matrix: 0, led: 0, x: 1, y: 0, w: 31, h: 31 },
  { matrix: 12, led: 2, x: 65, y: 1, w: 31, h: 31 },
  { matrix: 18, led: 3, x: 97, y: 1, w: 31, h: 31 },
  { matrix: 24, led: 4, x: 129, y: 1, w: 31, h: 31 },
  { matrix: 30, led: 5, x: 161, y: 1, w: 31, h: 31 },
  { matrix: 36, led: 6, x: 208, y: 0, w: 31, h: 31 },
  { matrix: 42, led: 7, x: 240, y: 0, w: 31, h: 31 },
  { matrix: 48, led: 8, x: 272, y: 0, w: 31, h: 31 },
  { matrix: 54, led: 9, x: 303, y: 0, w: 31, h: 31 },
  { matrix: 60, led: 10, x: 351, y: 0, w: 31, h: 31 },
  { matrix: 66, led: 11, x: 383, y: 0, w: 31, h: 31 },
  { matrix: 72, led: 12, x: 415, y: 0, w: 31, h: 31 },
  { matrix: 78, led: 13, x: 447, y: 0, w: 31, h: 31 },
  { matrix: 84, led: 14, x: 478, y: 0, w: 31, h: 31 },
  { matrix: 90, led: 15, x: 511, y: 0, w: 31, h: 31 },
  { matrix: 96, led: 16, x: 542, y: 1, w: 31, h: 31 },
  { matrix: 1, led: 21, x: 1, y: 38, w: 31, h: 31 },
  { matrix: 7, led: 22, x: 33, y: 38, w: 31, h: 31 },
  { matrix: 13, led: 23, x: 65, y: 38, w: 31, h: 31 },
  { matrix: 19, led: 24, x: 97, y: 38, w: 31, h: 31 },
  { matrix: 25, led: 25, x: 129, y: 38, w: 31, h: 31 },
  { matrix: 31, led: 26, x: 161, y: 38, w: 31, h: 31 },
  { matrix: 37, led: 27, x: 192, y: 38, w: 31, h: 31 },
  { matrix: 43, led: 28, x: 224, y: 38, w: 31, h: 31 },
  { matrix: 49, led: 29, x: 256, y: 38, w: 31, h: 31 },
  { matrix: 55, led: 30, x: 288, y: 38, w: 31, h: 31 },
  { matrix: 61, led: 31, x: 319, y: 38, w: 31, h: 31 },
  { matrix: 67, led: 32, x: 351, y: 38, w: 31, h: 31 },
  { matrix: 73, led: 33, x: 383, y: 38, w: 31, h: 31 },
  { matrix: 79, led: 34, x: 415, y: 37, w: 62, h: 31 },
  { matrix: 85, led: 35, x: 478, y: 37, w: 31, h: 31 },
  { matrix: 91, led: 36, x: 510, y: 37, w: 31, h: 31 },
  { matrix: 97, led: 37, x: 542, y: 37, w: 31, h: 31 },
  { matrix: 2, led: 42, x: 0, y: 70, w: 48, h: 31 },
  { matrix: 8, led: 43, x: 49, y: 70, w: 31, h: 31 },
  { matrix: 14, led: 44, x: 81, y: 70, w: 31, h: 31 },
  { matrix: 20, led: 45, x: 113, y: 70, w: 31, h: 31 },
  { matrix: 26, led: 46, x: 145, y: 70, w: 31, h: 31 },
  { matrix: 32, led: 47, x: 177, y: 70, w: 31, h: 31 },
  { matrix: 38, led: 48, x: 209, y: 70, w: 31, h: 31 },
  { matrix: 44, led: 49, x: 240, y: 70, w: 31, h: 31 },
  { matrix: 50, led: 50, x: 272, y: 70, w: 31, h: 31 },
  { matrix: 56, led: 51, x: 304, y: 70, w: 31, h: 31 },
  { matrix: 62, led: 52, x: 335, y: 70, w: 31, h: 31 },
  { matrix: 68, led: 53, x: 367, y: 70, w: 31, h: 31 },
  { matrix: 74, led: 54, x: 399, y: 70, w: 31, h: 31 },
  { matrix: 75, led: 75, x: 407, y: 102, w: 31, h: 31 },
  { matrix: 86, led: 56, x: 478, y: 69, w: 31, h: 31 },
  { matrix: 92, led: 57, x: 510, y: 69, w: 31, h: 31 },
  { matrix: 98, led: 58, x: 542, y: 69, w: 31, h: 31 },
  { matrix: 87, led: 77, x: 478, y: 101, w: 31, h: 31 },
  { matrix: 93, led: 78, x: 510, y: 101, w: 31, h: 31 },
  { matrix: 99, led: 79, x: 542, y: 101, w: 31, h: 31 },
  { matrix: 3, led: 63, x: 1, y: 102, w: 54, h: 31 },
  { matrix: 9, led: 64, x: 57, y: 102, w: 31, h: 31 },
  { matrix: 15, led: 65, x: 89, y: 102, w: 31, h: 31 },
  { matrix: 21, led: 66, x: 121, y: 102, w: 31, h: 31 },
  { matrix: 27, led: 67, x: 153, y: 102, w: 31, h: 31 },
  { matrix: 33, led: 68, x: 185, y: 102, w: 31, h: 31 },
  { matrix: 39, led: 69, x: 216, y: 102, w: 31, h: 31 },
  { matrix: 45, led: 70, x: 248, y: 102, w: 31, h: 31 },
  { matrix: 51, led: 71, x: 280, y: 102, w: 31, h: 31 },
  { matrix: 57, led: 72, x: 312, y: 102, w: 31, h: 31 },
  { matrix: 63, led: 73, x: 343, y: 102, w: 31, h: 31 },
  { matrix: 69, led: 74, x: 375, y: 102, w: 31, h: 31 },
  { matrix: 81, led: 76, x: 430, y: 69, w: 31, h: 31 },
  { matrix: 88, led: 98, x: 478, y: 133, w: 31, h: 31 },
  { matrix: 94, led: 99, x: 510, y: 133, w: 31, h: 31 },
  { matrix: 4, led: 84, x: 1, y: 133, w: 71, h: 31 },
  { matrix: 10, led: 86, x: 73, y: 133, w: 31, h: 31 },
  { matrix: 16, led: 87, x: 105, y: 133, w: 31, h: 31 },
  { matrix: 22, led: 88, x: 137, y: 133, w: 31, h: 31 },
  { matrix: 28, led: 89, x: 168, y: 133, w: 31, h: 31 },
  { matrix: 34, led: 90, x: 200, y: 133, w: 31, h: 31 },
  { matrix: 40, led: 91, x: 232, y: 133, w: 31, h: 31 },
  { matrix: 46, led: 92, x: 264, y: 133, w: 31, h: 31 },
  { matrix: 52, led: 93, x: 296, y: 133, w: 31, h: 31 },
  { matrix: 58, led: 94, x: 328, y: 133, w: 31, h: 31 },
  { matrix: 64, led: 95, x: 359, y: 133, w: 31, h: 31 },
  { matrix: 70, led: 96, x: 391, y: 133, w: 54, h: 31 },
  { matrix: 82, led: 97, x: 447, y: 133, w: 31, h: 31 },
  { matrix: 5, led: 105, x: 1, y: 165, w: 39, h: 31 },
  { matrix: 11, led: 106, x: 41, y: 165, w: 39, h: 31 },
  { matrix: 17, led: 107, x: 80, y: 165, w: 39, h: 31 },
  { matrix: 35, led: 110, x: 120, y: 165, w: 200, h: 31 },
  { matrix: 53, led: 113, x: 319, y: 165, w: 31, h: 31 },
  { matrix: 59, led: 114, x: 351, y: 165, w: 31, h: 31 },
  { matrix: 65, led: 115, x: 383, y: 165, w: 31, h: 31 },
  { matrix: 77, led: 117, x: 415, y: 165, w: 31, h: 31 },
  { matrix: 83, led: 118, x: 447, y: 165, w: 31, h: 31 },
  { matrix: 89, led: 119, x: 479, y: 165, w: 31, h: 31 },
  { matrix: 100, led: 100, x: 542, y: 133, w: 31, h: 31 },
  { matrix: 101, led: 121, x: 542, y: 165, w: 31, h: 31 },
  { matrix: 95, led: 120, x: 510, y: 165, w: 31, h: 31 },
];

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
  if (name.startsWith("media:")) return "♪ " + name.slice(6);
  if (name.startsWith("macro:")) return "M" + name.slice(6);
  const kp = /^kp(\d)$/.exec(name);
  if (kp) return kp[1];
  return SHORT[name] ?? name;
}
