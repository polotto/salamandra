<script module lang="ts">
  /** Só uma gravação por vez: iniciar outra cancela a anterior. */
  let cancelActive: (() => void) | null = null;
</script>

<script lang="ts">
  // Gravar o atalho inteiro: aperte os modificadores e a tecla de uma vez.
  import { t } from "./i18n.svelte";
  import { hostKeyFromEvent, hostKeyOptions, isMac } from "./hostKeys";
  import type { Modifier } from "./types";

  let {
    modifiers,
    key,
    onrecord,
  }: {
    modifiers: Modifier[];
    key: string;
    /** Chamado quando a gravação termina com uma tecla conhecida. */
    onrecord: (modifiers: Modifier[], key: string) => void;
  } = $props();

  const order: Modifier[] = ["Ctrl", "Shift", "Alt", "Cmd"];
  const name = (m: Modifier) => (m === "Cmd" && !isMac ? "Win" : m);
  const keyLabel = (k: string) => hostKeyOptions.find(([v]) => v === k)?.[1] ?? k;

  let recording = $state(false);
  let unknown = $state(false);
  /** Modificadores segurados agora, mostrados durante a gravação. */
  let held = $state<Modifier[]>([]);

  const fromEvent = (e: KeyboardEvent): Modifier[] =>
    order.filter((m) => ({ Ctrl: e.ctrlKey, Shift: e.shiftKey, Alt: e.altKey, Cmd: e.metaKey })[m]);

  function capture(e: KeyboardEvent) {
    e.preventDefault();
    e.stopPropagation();
    held = fromEvent(e);
    // Só modificadores apertados: espera a tecla.
    if (["Shift", "Control", "Alt", "Meta", "CapsLock"].includes(e.key)) return;
    const mods = fromEvent(e);
    if (e.code === "Escape" && mods.length === 0) {
      unknown = false;
      return stop();
    }
    const found = hostKeyFromEvent(e);
    unknown = found === undefined;
    if (found !== undefined) {
      onrecord(mods, found);
      stop();
    }
  }

  function release(e: KeyboardEvent) {
    held = fromEvent(e);
  }

  function start() {
    cancelActive?.();
    cancelActive = stop;
    unknown = false;
    held = [];
    recording = true;
    window.addEventListener("keydown", capture, true);
    window.addEventListener("keyup", release, true);
  }

  function stop() {
    if (cancelActive === stop) cancelActive = null;
    recording = false;
    held = [];
    window.removeEventListener("keydown", capture, true);
    window.removeEventListener("keyup", release, true);
  }

  $effect(() => () => stop());

  const shown = $derived(
    recording
      ? held.length > 0
        ? `${held.map(name).join(" + ")} + …`
        : t("Aperte o atalho... (Esc cancela)")
      : key === ""
        ? t("Sem atalho")
        : [...order.filter((m) => modifiers.includes(m)).map(name), keyLabel(key)].join(" + "),
  );
</script>

<span class="rec">
  <button class="chip" class:recording type="button" onclick={() => (recording ? stop() : start())} title={t("Gravar atalho")}>
    <span class="text">{shown}</span>
    <span class="act">{recording ? t("Cancelar") : t("Gravar")}</span>
  </button>
  {#if unknown}<span class="warn">{t("Essa tecla não está na lista.")}</span>{/if}
</span>

<style>
  .rec {
    display: inline-flex;
    flex-direction: column;
    gap: 4px;
    min-width: 0;
    max-width: 100%;
  }
  .chip {
    display: inline-flex;
    align-items: center;
    justify-content: space-between;
    gap: 12px;
    min-width: 0;
    max-width: 100%;
    text-align: left;
  }
  .text {
    min-width: 0;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .act {
    flex: none;
    font-size: 11px;
    text-transform: uppercase;
    color: var(--muted);
  }
  .recording {
    border-color: var(--accent);
    color: var(--accent);
  }
  .warn {
    color: var(--error);
    font-size: 12px;
  }
</style>
