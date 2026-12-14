// Conjuntos prontos de atalhos do teclado. O usuário escolhe, confere e salva.
import type { Builtin, KeyBinding, Modifier } from "./types";

export type Preset = { id: string; label: string; bindings: KeyBinding[] };

const hyper = (key: string, action: KeyBinding["action"], modifiers: Modifier[] = []): KeyBinding => ({
  hyper: true,
  modifiers,
  key,
  action,
});
const builtin = (name: Builtin): KeyBinding["action"] => ({ type: "Builtin", name });
const isMac = typeof navigator !== "undefined" && navigator.userAgent.includes("Mac");

export const presets: Preset[] = [
  {
    id: "search",
    label: "Busca (Hyper + Espaço)",
    // Cmd+Espaço abre o Spotlight no macOS; Win+S abre a busca no Windows.
    bindings: [hyper("space", { type: "Keys", modifiers: ["Cmd"], key: isMac ? "space" : "s" })],
  },
  {
    id: "windows",
    label: "Janelas, estilo Omarchy (H J K L)",
    bindings: [
      // Estilo vim: H esquerda, J baixo, K cima, L direita.
      ...(
        [
          { key: "h", name: "Left" },
          { key: "j", name: "Down" },
          { key: "k", name: "Up" },
          { key: "l", name: "Right" },
        ] as const
      ).flatMap(({ key, name }) => [
        hyper(key, builtin(`WindowFocus${name}` as Builtin)),
        hyper(key, builtin(`WindowMove${name}` as Builtin), ["Shift"]),
      ]),
      hyper("=", builtin("WindowWider")),
      hyper("-", builtin("WindowNarrower")),
      hyper("=", builtin("WindowTaller"), ["Shift"]),
      hyper("-", builtin("WindowShorter"), ["Shift"]),
      hyper("f", builtin("WindowMaximize")),
      hyper("f", builtin("WindowFullscreen"), ["Shift"]),
      // Entre monitores: Alt troca "mover janela" por "mandar para a outra tela".
      hyper("h", builtin("WindowPrevScreen"), ["Alt"]),
      hyper("l", builtin("WindowNextScreen"), ["Alt"]),
      hyper("c", builtin("WindowCenter")),
      hyper("d", builtin("ShowDesktop")),
      hyper("tab", builtin("MissionControl")),
      // Fechar, minimizar e ciclar janelas do mesmo app.
      hyper("w", { type: "Keys", modifiers: [isMac ? "Cmd" : "Alt"], key: isMac ? "w" : "f4" }),
      hyper("m", isMac ? { type: "Keys", modifiers: ["Cmd"], key: "m" } : { type: "Keys", modifiers: ["Cmd"], key: "down" }),
      hyper("`", { type: "Keys", modifiers: [isMac ? "Cmd" : "Alt"], key: isMac ? "`" : "tab" }),
      // Área de trabalho anterior e próxima (macOS: Ctrl+setas; Windows: Win+Ctrl+setas).
      hyper(",", { type: "Keys", modifiers: isMac ? ["Ctrl"] : ["Cmd", "Ctrl"], key: "left" }),
      hyper(".", { type: "Keys", modifiers: isMac ? ["Ctrl"] : ["Cmd", "Ctrl"], key: "right" }),
    ],
  },
];

/** Soma o conjunto sem repetir atalho que já existe; devolve também quantos ficaram de fora. */
export function withPreset(current: KeyBinding[], preset: Preset): { bindings: KeyBinding[]; skipped: number } {
  const same = (a: KeyBinding, b: KeyBinding) =>
    a.hyper === b.hyper &&
    a.key.toLowerCase() === b.key.toLowerCase() &&
    [...a.modifiers].sort().join() === [...b.modifiers].sort().join();
  const fresh = preset.bindings.filter((b) => !current.some((c) => same(c, b)));
  return { bindings: [...current, ...fresh], skipped: preset.bindings.length - fresh.length };
}
