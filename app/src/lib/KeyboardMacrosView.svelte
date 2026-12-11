<script lang="ts">
  import { onMount } from "svelte";
  import { assignKeyboardMacro, keyboardKeys, keyboardMacros, setKeyboardMacro } from "./api";
  import { t } from "./i18n.svelte";
  import type { KeysState, MacroSlot, MacroStep } from "./types";

  const clone = <T,>(v: T): T => JSON.parse(JSON.stringify(v));
  // Mesmo limite do driver: 0x80 bytes, 2 de cabeçalho; cada passo usa 2 bytes (6 com espera longa).
  const CAPACITY = 124;
  const bytes = (s: MacroStep[]) => s.reduce((n, x) => n + (x.delay_ms >= 128 ? 6 : 2), 0);

  let slots = $state<MacroSlot[]>([]);
  let keys = $state<KeysState | null>(null);
  let error = $state<string | null>(null);
  let message = $state<string | null>(null);
  let busy = $state(false);
  let selected = $state(1);
  let repeat = $state(1);
  let steps = $state<MacroStep[]>([]);
  let row = $state<number | null>(null);
  let addKey = $state(4);
  let delay = $state(10);
  let targetKey = $state<number | null>(null);
  let mode = $state<"count" | "held" | "press">("count");

  const slot = $derived(slots.find((s) => s.slot === selected) ?? null);
  const dirty = $derived(
    slot !== null && (repeat !== slot.repeat || JSON.stringify(steps) !== JSON.stringify(slot.steps)),
  );
  const choices = $derived(keys?.choices.filter((c) => !c.media) ?? []);
  const assignable = $derived(keys?.keys.filter((k) => k.editable) ?? []);
  const nameOf = (usage: number) => choices.find((c) => c.usage === usage)?.name ?? `0x${usage.toString(16)}`;
  // Resumo das teclas apertadas (as macros 9 a 32 já vêm de fábrica com uma tecla cada).
  const summary = (s: MacroSlot) =>
    s.supported ? s.names.filter((_, i) => s.steps[i].down).join(" ") : t("formato desconhecido");
  const label = (s: MacroSlot) => (s.supported ? (s.steps.length ? String(s.steps.length) : "") : "!");

  function load(s: MacroSlot | undefined) {
    repeat = s?.repeat ?? 1;
    steps = clone(s?.steps ?? []);
    row = null;
  }

  function choose(n: number) {
    selected = n;
    load(slots.find((s) => s.slot === n));
    message = null;
  }

  async function run<T>(job: () => Promise<T>, done: (r: T) => void, ok?: string) {
    busy = true;
    message = null;
    try {
      done(await job());
      error = null;
      message = ok ?? null;
    } catch (e) {
      error = String(e);
    } finally {
      busy = false;
    }
  }

  onMount(() => {
    run(
      () => Promise.all([keyboardMacros(), keyboardKeys()]),
      ([m, k]) => {
        slots = m;
        keys = k;
        targetKey = k.keys.find((x) => x.editable)?.index ?? null;
        choose(selected);
      },
    );
  });

  const save = () =>
    run(
      () => setKeyboardMacro(selected, repeat, $state.snapshot(steps)),
      (m) => {
        slots = m;
        load(m.find((s) => s.slot === selected));
      },
      t("Macro gravada e conferida no teclado."),
    );

  const assign = () => {
    const index = targetKey;
    if (index === null) return;
    run(
      () => assignKeyboardMacro(index, selected, mode),
      (k) => (keys = k),
      t("Tecla ligada à macro e conferida no teclado."),
    );
  };

  function add(kind: "tap" | "down" | "up") {
    const step = (down: boolean): MacroStep => ({ key: addKey, down, delay_ms: delay });
    const list = kind === "tap" ? [step(true), step(false)] : [step(kind === "down")];
    const at = row === null ? steps.length : row + 1;
    steps.splice(at, 0, ...list);
    row = at + list.length - 1;
  }

  function remove() {
    if (row === null) return;
    steps.splice(row, 1);
    row = steps.length ? Math.min(row, steps.length - 1) : null;
  }

  function move(d: number) {
    if (row === null) return;
    const to = row + d;
    if (to < 0 || to >= steps.length) return;
    [steps[row], steps[to]] = [steps[to], steps[row]];
    row = to;
  }

  // Mesma regra do driver: acima de 127 ms o teclado guarda centenas + resto (resto mínimo 3).
  const clampDelay = (v: number) => {
    const ms = Math.min(655350, Math.max(3, Math.round(v) || 3));
    return ms < 128 ? ms : Math.floor(ms / 100) * 100 + Math.max(3, ms % 100);
  };
</script>

{#if !keys}
  <div class="empty">
    <h2>{t("Teclado K500 não encontrado")}</h2>
    <p>{t("Conecte o teclado Machenike K500-B94 por USB.")}</p>
    {#if error}<p class="error selectable">{error}</p>{/if}
  </div>
{:else}
  <div class="layout">
    <aside class="list" aria-label={t("Macros do teclado")}>
      {#each slots as s}
        <button class="macro" class:selected={selected === s.slot} disabled={busy} title={summary(s)} onclick={() => choose(s.slot)}>
          <span class="n">{s.slot}</span>
          <span class="label">{t("Macro")} {s.slot}{#if s.supported && s.steps.length} <span class="sum">{summary(s)}</span>{/if}</span>
          <span class="count">{label(s)}</span>
        </button>
      {/each}
    </aside>

    <section class="editor">
      {#if slot && !slot.supported}
        <p class="card muted">{t("Esta macro tem um formato que o Salamandra ainda não entende. Ela continua no teclado, mas não dá para editar aqui.")}</p>
      {:else}
        <div class="top">
          <label class="rep">
            {t("Repetições")}
            <input class="num" type="number" min="1" max="65535" bind:value={repeat} onchange={() => (repeat = Math.min(65535, Math.max(1, Math.round(Number(repeat)) || 1)))} />
          </label>
          <span class="muted">{bytes(steps)}/{CAPACITY} {t("bytes")}</span>
        </div>

        <div class="card add">
          <select bind:value={addKey} aria-label={t("Tecla")}>
            {#each choices as c}<option value={c.usage}>{c.name}</option>{/each}
          </select>
          <label class="rep">
            {t("Espera")}
            <input class="num" type="number" min="3" max="655350" step="1" bind:value={delay} onchange={() => (delay = clampDelay(delay))} /> ms
          </label>
          <div class="group">
            <button onclick={() => add("tap")}>{t("Apertar e soltar")}</button>
            <button onclick={() => add("down")}>{t("Apertar")}</button>
            <button onclick={() => add("up")}>{t("Soltar")}</button>
          </div>
        </div>

        <div class="toolbar group">
          <button disabled={row === null} onclick={() => move(-1)}>{t("Subir")}</button>
          <button disabled={row === null} onclick={() => move(1)}>{t("Descer")}</button>
          <button disabled={row === null} onclick={remove}>{t("Apagar")}</button>
          <button disabled={steps.length === 0} onclick={() => ((steps = []), (row = null))}>{t("Limpar")}</button>
        </div>

        <div class="card rows">
          {#if steps.length === 0}
            <p class="muted empty-note">{t("Macro vazia. Adicione teclas acima.")}</p>
          {/if}
          {#each steps as s, i}
            <div class="row" class:selected={row === i} role="button" tabindex="0" onclick={() => (row = row === i ? null : i)} onkeydown={(ev) => (ev.key === "Enter" || ev.key === " ") && (ev.preventDefault(), (row = row === i ? null : i))}>
              <span class="n">{i + 1}</span>
              <span class="what">{s.down ? t("Apertar") : t("Soltar")} {nameOf(s.key)}</span>
              <input
                class="num"
                type="number"
                min="3"
                max="655350"
                value={s.delay_ms}
                aria-label={t("Espera")}
                onclick={(ev) => ev.stopPropagation()}
                onchange={(ev) => (s.delay_ms = clampDelay(+ev.currentTarget.value))}
              />
              <span class="muted">ms</span>
            </div>
          {/each}
        </div>

        <div class="card assign">
          <span>{t("Disparar esta macro pela tecla")}</span>
          <select bind:value={targetKey} aria-label={t("Tecla")}>
            {#each assignable as k}<option value={k.index}>{k.name}</option>{/each}
          </select>
          <select bind:value={mode} aria-label={t("Modo")}>
            <option value="count">{t("Repetir o número de vezes")}</option>
            <option value="held">{t("Repetir enquanto a tecla estiver apertada")}</option>
            <option value="press">{t("Liga e desliga a cada aperto")}</option>
          </select>
          <button disabled={busy || targetKey === null || dirty} onclick={assign}>{t("Ligar à tecla")}</button>
          {#if dirty}<span class="muted">{t("Grave a macro antes de ligar à tecla.")}</span>{/if}
        </div>
      {/if}
    </section>
  </div>
  <footer class="bar">
    <span class="status selectable">{error ?? message ?? (dirty ? t("Alterações não gravadas") : "")}</span>
    <button disabled={!dirty || busy} onclick={() => load(slot ?? undefined)}>{t("Descartar")}</button>
    <button class="primary" disabled={!dirty || busy || (slot !== null && !slot.supported)} onclick={save}>{t("Gravar no teclado")}</button>
  </footer>
{/if}

<style>
  .layout {
    display: flex;
    flex: 1;
    min-height: 0;
  }
  .list {
    width: 210px;
    border-right: 1px solid var(--border);
    overflow: auto;
    padding: 8px 8px 8px 0;
  }
  .macro {
    display: flex;
    gap: 8px;
    width: 100%;
    border: none;
    background: none;
    text-align: left;
    padding: 6px 8px;
  }
  .macro.selected {
    background: var(--selected);
  }
  .label {
    flex: 1;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .sum {
    color: var(--muted);
    font-size: 12px;
    margin-left: 4px;
  }
  .n,
  .count {
    color: var(--muted);
    min-width: 18px;
  }
  .editor {
    padding-left: 16px;
    flex: 1;
    display: flex;
    flex-direction: column;
    min-width: 0;
    overflow: auto;
  }
  .top {
    display: flex;
    align-items: center;
    gap: 16px;
    padding: 12px 0 0;
  }
  .rep {
    display: flex;
    align-items: center;
    gap: 8px;
  }
  .card {
    background: var(--panel);
    border: 1px solid var(--border);
    border-radius: 10px;
    margin: 10px 0 0;
    padding: 12px 16px;
  }
  .add,
  .assign {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 10px 14px;
  }
  .group {
    display: flex;
    flex-wrap: wrap;
    gap: 4px;
  }
  .toolbar {
    padding: 10px 0 0;
  }
  .toolbar button {
    padding-inline: 8px;
    font-size: 12px;
    white-space: nowrap;
  }
  .rows {
    padding: 4px 0 12px;
  }
  .row {
    display: flex;
    align-items: center;
    gap: 10px;
    padding: 0 10px;
    min-height: 34px;
    border-radius: 6px;
    cursor: pointer;
  }
  .row.selected {
    background: var(--selected);
  }
  .what {
    flex: 0 1 auto;
    min-width: 170px;
  }
  .num {
    width: 90px;
    text-align: right;
  }
  .muted {
    color: var(--muted);
  }
  .empty-note {
    padding: 12px;
    margin: 0;
  }
</style>
