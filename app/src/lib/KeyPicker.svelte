<script module lang="ts">
  /** Só uma gravação por vez: iniciar outra cancela a anterior. */
  let cancelActive: (() => void) | null = null;
</script>

<script lang="ts" generics="V extends string | number">
  // Escolher uma tecla: lista ou gravação (aperte a tecla). Igual em todo o app.
  import { t } from "./i18n.svelte";
  import { modifiersFromEvent } from "./hostKeys";

  type Mods = ReturnType<typeof modifiersFromEvent>;

  let {
    value = $bindable(),
    options,
    fromEvent,
    onmodifiers,
    label = t("Tecla"),
  }: {
    value: V;
    options: [V, string][];
    /** Traduz a tecla apertada para um valor da lista. */
    fromEvent: (e: KeyboardEvent) => V | undefined;
    /** Se existir, a gravação também lê os modificadores apertados. */
    onmodifiers?: (mods: Mods) => void;
    label?: string;
  } = $props();

  let recording = $state(false);
  let unknown = $state(false);

  function capture(e: KeyboardEvent) {
    // Só modificadores apertados: espera a tecla.
    if (["Shift", "Control", "Alt", "Meta", "CapsLock"].includes(e.key)) return;
    e.preventDefault();
    e.stopPropagation();
    if (e.code === "Escape" && !e.ctrlKey && !e.altKey && !e.metaKey) {
      unknown = false;
      return stop();
    }
    const found = fromEvent(e);
    unknown = found === undefined;
    if (found !== undefined) {
      value = found;
      const mods = modifiersFromEvent(e);
      // Tecla sozinha mantém os modificadores já marcados.
      if (mods.ctrl || mods.shift || mods.alt || mods.meta) onmodifiers?.(mods);
      stop();
    }
  }

  function start() {
    cancelActive?.();
    cancelActive = stop;
    unknown = false;
    recording = true;
    window.addEventListener("keydown", capture, true);
  }

  function stop() {
    if (cancelActive === stop) cancelActive = null;
    recording = false;
    window.removeEventListener("keydown", capture, true);
  }

  $effect(() => () => window.removeEventListener("keydown", capture, true));
  const known = $derived(options.some(([v]) => v === value));
</script>

<span class="picker">
  <select aria-label={label} bind:value disabled={recording}>
    {#if !known}<option {value}>{value === "" ? t("Escolha uma tecla") : String(value)}</option>{/if}
    {#each options as [v, text]}<option value={v}>{text}</option>{/each}
  </select>
  <button class:recording type="button" onclick={() => (recording ? stop() : start())}>
    {recording ? t("Aperte a tecla... (Esc cancela)") : t("Gravar")}
  </button>
  {#if unknown}<span class="warn">{t("Essa tecla não está na lista.")}</span>{/if}
</span>

<style>
  .picker {
    display: inline-flex;
    align-items: center;
    flex-wrap: wrap;
    gap: 6px;
  }
  select {
    min-width: 110px;
    max-width: 100%;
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
