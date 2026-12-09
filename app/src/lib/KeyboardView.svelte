<script lang="ts">
  import { onMount } from "svelte";
  import ActionEditor from "./ActionEditor.svelte";
  import { keyboardConfig, setKeyboardConfig } from "./api";
  import { t } from "./i18n.svelte";
  import type { HyperSource, KeyboardConfig, Modifier } from "./types";

  let { serviceError = null }: { serviceError?: string | null } = $props();

  const isMac = navigator.userAgent.includes("Mac");
  const modifiers: Modifier[] = ["Ctrl", "Shift", "Alt", "Cmd"];
  const sources: [HyperSource, string][] = [
    ["CapsLock", "Caps Lock"],
    ["RightCommand", "Command direito"],
    ["RightOption", "Option direito"],
  ];
  const modifierLabel = (m: Modifier) => (m === "Cmd" && !isMac ? "Win" : m);
  const flip = (list: Modifier[], m: Modifier) => (list.includes(m) ? list.filter((x) => x !== m) : [...list, m]);
  const clone = <T,>(v: T): T => JSON.parse(JSON.stringify(v));

  let saved = $state<KeyboardConfig | null>(null);
  let draft = $state<KeyboardConfig | null>(null);
  let message = $state<string | null>(null);
  let error = $state<string | null>(null);
  let busy = $state(false);
  const dirty = $derived(JSON.stringify(draft) !== JSON.stringify(saved));

  onMount(async () => {
    try {
      const file = await keyboardConfig();
      saved = file.config;
      draft = clone(file.config);
      error = file.load_error;
    } catch (e) {
      error = String(e);
    }
  });

  function add() {
    draft?.bindings.push({ hyper: draft.hyper.enabled, modifiers: [], key: "", action: { type: "OpenApp", name: "" } });
  }

  async function save() {
    if (!draft) return;
    busy = true;
    error = null;
    message = null;
    try {
      await setKeyboardConfig(draft);
      saved = clone(draft);
      message = t("Atalhos do teclado salvos");
    } catch (e) {
      error = String(e);
    } finally {
      busy = false;
    }
  }
</script>

{#if !isMac}
  <div class="intro muted">{t("Os atalhos do teclado funcionam só no macOS por enquanto.")}</div>
{/if}

{#if serviceError}
  <div class="intro warning selectable" role="alert">{serviceError}</div>
{/if}

{#if draft}
  {@const config = draft}
  <div class="rows">
    <div class="row">
      <label><input type="checkbox" bind:checked={config.hyper.enabled} />{t("Usar uma tecla como Hyper")}</label>
      <select aria-label={t("Tecla do Hyper")} bind:value={config.hyper.source}>
        {#each sources as [value, label]}<option {value}>{t(label)}</option>{/each}
      </select>
      <span class="muted">{t("segura:")}</span>
      {#each modifiers as m}
        <label>
          <input
            type="checkbox"
            checked={config.hyper.modifiers.includes(m)}
            onchange={() => (config.hyper.modifiers = flip(config.hyper.modifiers, m))}
          />{modifierLabel(m)}
        </label>
      {/each}
    </div>
    {#each config.bindings as binding, i}
      <div class="row">
        <label><input type="checkbox" bind:checked={binding.hyper} />Hyper</label>
        {#if !binding.hyper}
          {#each modifiers as m}
            <label>
              <input
                type="checkbox"
                checked={binding.modifiers.includes(m)}
                onchange={() => (binding.modifiers = flip(binding.modifiers, m))}
              />{modifierLabel(m)}
            </label>
          {/each}
        {/if}
        <input class="key" placeholder={t("Tecla")} aria-label={t("Tecla")} bind:value={binding.key} />
        <ActionEditor
          label={t("Ação")}
          action={binding.action}
          onchange={(next) => next && (binding.action = next)}
        />
        <button onclick={() => config.bindings.splice(i, 1)}>{t("Remover")}</button>
      </div>
    {/each}
    <div class="row"><button onclick={add}>{t("Adicionar atalho")}</button></div>
  </div>
{/if}

<footer class="bar">
  <span class="status selectable">{error ?? message ?? (dirty ? t("Alterações não salvas") : "")}</span>
  <button disabled={!dirty || busy} onclick={() => (draft = clone(saved))}>{t("Descartar ações")}</button>
  <button class="primary" disabled={!dirty || busy || !draft} onclick={save}>{t("Salvar atalhos")}</button>
</footer>

<style>
  .intro {
    padding: 10px 24px 0;
  }
  .rows {
    flex: 1;
    overflow: auto;
    margin: 10px 24px;
    background: var(--panel);
    border: 1px solid var(--border);
    border-radius: 10px;
  }
  .row {
    display: flex;
    align-items: center;
    flex-wrap: wrap;
    gap: 10px;
    padding: 6px 14px;
    border-bottom: 1px solid var(--border);
  }
  .row label {
    display: flex;
    align-items: center;
    gap: 4px;
  }
  .key {
    width: 90px;
  }
  .warning {
    color: var(--accent);
  }
  .muted {
    color: var(--muted);
  }
</style>
