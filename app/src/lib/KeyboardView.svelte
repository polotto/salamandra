<script lang="ts">
  import { onMount } from "svelte";
  import ActionEditor from "./ActionEditor.svelte";
  import KeyPicker from "./KeyPicker.svelte";
  import ShortcutRecorder from "./ShortcutRecorder.svelte";
  import ModifierChecks from "./ModifierChecks.svelte";
  import { keySources, keyboardConfig, setKeyboardConfig } from "./api";
  import { hostKeyFromEvent, hostKeyOptions } from "./hostKeys";
  import { drafts } from "./drafts.svelte";
  import { t } from "./i18n.svelte";
  import { presets, withPreset } from "./keyboardPresets";
  import type { HyperSource, KeyBinding, KeySource, KeyboardConfig, Modifier } from "./types";

  let { serviceError = null }: { serviceError?: string | null } = $props();

  const isMac = navigator.userAgent.includes("Mac");
  const modifiers: Modifier[] = ["Ctrl", "Shift", "Alt", "Cmd"];
  const sources: [HyperSource, string][] = [
    ["CapsLock", "Caps Lock"],
    ["RightCommand", "Command direito"],
    ["RightOption", "Option direito"],
  ];
  const modifierLabel = (m: Modifier) => (m === "Cmd" && !isMac ? "Win" : m);
  const modifierItems = (): [Modifier, string][] => modifiers.map((m) => [m, modifierLabel(m)]);
  const flip = (list: Modifier[], m: Modifier) => (list.includes(m) ? list.filter((x) => x !== m) : [...list, m]);
  const clone = <T,>(v: T): T => JSON.parse(JSON.stringify(v));

  const store = drafts.keyboard;
  let message = $state<string | null>(null);
  let error = $state<string | null>(null);
  let busy = $state(false);
  const dirty = $derived(JSON.stringify(store.draft) !== JSON.stringify(store.saved));
  const hyperOff = $derived(store.draft !== null && !store.draft.hyper.enabled && store.draft.bindings.some((b) => b.hyper));

  let inputs = $state<KeySource[]>([]);
  const idOf = (d: { vendor: number; product: number }) => `${d.vendor}:${d.product}`;
  const hex = (n: number) => n.toString(16).padStart(4, "0");
  async function loadSources() {
    try {
      inputs = await keySources();
    } catch {
      inputs = [];
    }
  }
  /** Opções do filtro: os conectados e, se o salvo não está, ele mesmo. */
  function deviceOptions(b: KeyBinding): [string, string][] {
    const list: [string, string][] = inputs.map((d) => [idOf(d), d.name]);
    if (b.device && !list.some(([id]) => id === idOf(b.device!))) {
      list.push([idOf(b.device), `${hex(b.device.vendor)}:${hex(b.device.product)} (${t("desconectado")})`]);
    }
    return list;
  }
  function pickDevice(b: KeyBinding, id: string) {
    const [vendor, product] = id.split(":").map(Number);
    b.device = id === "" ? null : { vendor, product };
  }

  onMount(async () => {
    loadSources();
    // Voltando de outra aba, o rascunho continua como estava.
    if (store.draft) return;
    try {
      const file = await keyboardConfig();
      store.saved = file.config;
      store.draft = clone(file.config);
      error = file.load_error;
    } catch (e) {
      error = String(e);
    }
  });

  function add() {
    message = null;
    store.draft?.bindings.push({ device: null, hyper: store.draft.hyper.enabled, modifiers: [], key: "", action: { type: "OpenApp", name: "" } });
  }

  function addPreset(id: string) {
    const preset = presets.find((p) => p.id === id);
    if (!store.draft || !preset) return;
    const { bindings, skipped } = withPreset(store.draft.bindings, preset);
    store.draft.bindings = bindings;
    const turnedOn = !store.draft.hyper.enabled;
    store.draft.hyper.enabled = true;
    message = [
      skipped > 0 ? `${skipped} ${t("atalho(s) já existiam e foram mantidos")}` : "",
      turnedOn ? t("O Hyper foi ligado.") : "",
    ]
      .filter(Boolean)
      .join(" ");
  }

  async function save() {
    if (!store.draft) return;
    busy = true;
    error = null;
    message = null;
    try {
      await setKeyboardConfig(store.draft);
      store.saved = clone(store.draft);
      message = t("Atalhos do teclado salvos");
    } catch (e) {
      error = String(e);
    } finally {
      busy = false;
    }
  }
</script>

<div class="page">
  {#if !isMac}
    <p class="note">{t("Os atalhos do teclado funcionam só no macOS por enquanto.")}</p>
  {/if}
  {#if serviceError}
    <p class="note alert selectable" role="alert">{serviceError}</p>
  {/if}

  {#if store.draft}
    {@const config = store.draft}
    <section class="card">
      <h3>{t("Tecla Hyper")}</h3>
      <p class="muted">{t("Uma tecla que vira várias ao mesmo tempo, para atalhos que não batem com os de outros programas.")}</p>
      <div class="fields">
        <label class="inline"><input type="checkbox" bind:checked={config.hyper.enabled} />{t("Usar uma tecla como Hyper")}</label>
        <label class="field">
          <span class="label">{t("Tecla do Hyper")}</span>
          <select bind:value={config.hyper.source}>
            {#each sources as [value, label]}<option {value}>{t(label)}</option>{/each}
          </select>
        </label>
        <div class="field">
          <span class="label">{t("Segura")}</span>
          <ModifierChecks
            items={modifierItems()}
            isOn={(m) => config.hyper.modifiers.includes(m)}
            toggle={(m) => (config.hyper.modifiers = flip(config.hyper.modifiers, m))}
          />
        </div>
      </div>
    </section>

    <section class="card">
      <div class="head">
        <h3>{t("Atalhos")}</h3>
        <select
          aria-label={t("Adicionar atalhos prontos")}
          value=""
          onchange={(e) => {
            addPreset(e.currentTarget.value);
            e.currentTarget.value = "";
          }}
        >
          <option value="">{t("Adicionar atalhos prontos...")}</option>
          {#each presets as p}<option value={p.id}>{t(p.label)}</option>{/each}
        </select>
        <button onclick={add}>{t("Adicionar atalho")}</button>
      </div>
      {#if hyperOff}
        <p class="note">{t("Há atalhos com Hyper, mas o Hyper está desligado.")}</p>
      {/if}
      {#if config.bindings.length === 0}
        <p class="muted">{t("Nenhum atalho ainda. Adicione um ou use os atalhos prontos.")}</p>
      {/if}
      <div class="list" role="list">
        {#if config.bindings.length > 0}
          <div class="cols" aria-hidden="true">
            <span>{t("Quando apertar")}</span><span>{t("Fazer")}</span><span></span>
          </div>
        {/if}
        {#each config.bindings as binding, i}
          <div class="binding" role="listitem">
            <div class="line trigger" role="group" aria-label={t("Quando apertar")}>
              <label class="inline"><input type="checkbox" bind:checked={binding.hyper} />Hyper</label>
              <ShortcutRecorder
                modifiers={binding.modifiers}
                key={binding.key}
                onrecord={(mods, key) => {
                  binding.modifiers = mods;
                  binding.key = key;
                }}
              />
              <label class="device">
                <span class="label">{t("Só no dispositivo")}</span>
                <select
                  value={binding.device ? idOf(binding.device) : ""}
                  onfocus={loadSources}
                  onchange={(e) => pickDevice(binding, e.currentTarget.value)}
                >
                  <option value="">{t("Qualquer dispositivo")}</option>
                  {#each deviceOptions(binding) as [id, name]}<option value={id}>{name}</option>{/each}
                </select>
              </label>
              <details class="manual">
                <summary>{t("Ajustar à mão")}</summary>
                <ModifierChecks
                  items={modifierItems()}
                  isOn={(m) => binding.modifiers.includes(m)}
                  toggle={(m) => (binding.modifiers = flip(binding.modifiers, m))}
                />
                <KeyPicker bind:value={binding.key} options={hostKeyOptions} fromEvent={hostKeyFromEvent} />
              </details>
            </div>
            <div class="line" role="group" aria-label={t("Fazer")}>
              <ActionEditor
                label={t("Ação")}
                action={binding.action}
                onchange={(next) => next && (binding.action = next)}
              />
            </div>
            <button class="remove" aria-label={t("Remover")} title={t("Remover")} onclick={() => {
                message = null;
                config.bindings.splice(i, 1);
              }}>×</button>
          </div>
        {/each}
      </div>
    </section>
  {/if}
</div>

<footer class="bar">
  <span class="status selectable">{error ?? message ?? (dirty ? t("Alterações não salvas") : "")}</span>
  <button disabled={!dirty || busy} onclick={() => (store.draft = clone(store.saved))}>{t("Descartar")}</button>
  <button class="primary" disabled={!dirty || busy || !store.draft} onclick={save}>{t("Salvar atalhos")}</button>
</footer>

<style>
  .page {
    flex: 1;
    overflow: auto;
    padding: 8px 0 16px;
    display: flex;
    flex-direction: column;
    gap: 12px;
    container-type: inline-size;
  }
  .card {
    background: var(--panel);
    border: 1px solid var(--border);
    border-radius: 10px;
    padding: 12px 16px;
  }
  h3 {
    margin: 0 0 4px;
    font-size: 15px;
  }
  .head {
    display: flex;
    align-items: center;
    flex-wrap: wrap;
    gap: 8px;
  }
  .head h3 {
    flex: 1;
    margin: 0;
  }
  .muted {
    color: var(--muted);
    margin: 4px 0 8px;
  }
  .note {
    margin: 0;
    color: var(--muted);
  }
  .alert {
    color: var(--error);
  }
  .fields {
    display: grid;
    grid-template-columns: minmax(0, 1fr);
    justify-items: start;
    gap: 12px;
  }
  .fields .field:last-child {
    grid-column: 1 / -1;
  }
  .field {
    display: flex;
    flex-direction: column;
    gap: 4px;
  }
  .label {
    font-size: 11px;
    text-transform: uppercase;
    color: var(--muted);
  }
  .inline {
    display: inline-flex;
    align-items: center;
    gap: 6px;
    white-space: nowrap;
  }
  .list {
    display: flex;
    flex-direction: column;
    margin-top: 8px;
  }
  .cols,
  .binding {
    display: grid;
    grid-template-columns: minmax(0, 1.2fr) minmax(0, 1fr) 28px;
    gap: 4px 16px;
  }
  .cols {
    position: sticky;
    top: 0;
    z-index: 1;
    background: var(--panel);
    padding: 4px 0;
    font-size: 11px;
    text-transform: uppercase;
    color: var(--muted);
    border-bottom: 1px solid var(--border);
  }
  .binding {
    align-items: start;
    padding: 6px 0;
    border-bottom: 1px solid var(--border);
  }
  .binding:last-child {
    border-bottom: none;
  }
  .line {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 4px 6px;
    min-width: 0;
  }
  .line :global(input),
  .line :global(select) {
    min-width: 0;
    max-width: 100%;
  }
  .line:not(.trigger) :global(select) {
    width: 100%;
  }
  .device {
    display: flex;
    flex-basis: 100%;
    flex-direction: column;
    gap: 2px;
    min-width: 0;
  }
  .manual {
    flex-basis: 100%;
    min-width: 0;
  }
  .manual summary {
    cursor: pointer;
    color: var(--muted);
    font-size: 12px;
  }
  .manual :global(.mods),
  .manual :global(.kpick) {
    margin-top: 4px;
  }
  .remove {
    padding: 0;
    width: 28px;
    height: 28px;
    line-height: 1;
    font-size: 18px;
  }
  .remove:hover {
    color: var(--error);
    border-color: var(--error);
  }
  /* Janela estreita: um bloco por atalho, com o nome de cada parte. */
  @container (max-width: 560px) {
    .cols {
      display: none;
    }
    .binding {
      grid-template-columns: minmax(0, 1fr) 28px;
    }
    .binding .line:nth-child(2) {
      grid-column: 1;
    }
    .remove {
      grid-column: 2;
      grid-row: 1;
    }
  }
</style>
