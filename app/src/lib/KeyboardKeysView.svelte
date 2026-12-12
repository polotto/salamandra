<script lang="ts">
  import { onMount } from "svelte";
  import { assignKeyboardMacro, deviceLayout, keyboardKeys, keyboardMacros, setKeyboardKey } from "./api";
  import { t } from "./i18n.svelte";
  import { app } from "./state.svelte";
  import type { DeviceLayout, KeysState, MacroSlot } from "./types";
  import KeyboardLayout from "./KeyboardLayout.svelte";
  import MacroPicker from "./MacroPicker.svelte";
  import { shortLabel } from "./keyboardLayout";

  let state_ = $state<KeysState | null>(null);
  let error = $state<string | null>(null);
  let message = $state<string | null>(null);
  let busy = $state(false);
  let selected = $state<number | null>(null);
  let choice = $state("k4");
  let slots = $state<MacroSlot[]>([]);
  let mode = $state<"count" | "held" | "press">("count");
  let macroSlot = $state(1);
  const keyboardMacros_ = $derived(
    slots.map((m) => ({ id: m.slot, name: `${t("Macro")} ${m.slot}`, count: m.supported ? m.steps.length : 0 })),
  );
  const keyOf = (c: { usage: number; media: boolean }) => `${c.media ? "m" : "k"}${c.usage}`;

  const labelOf = (m: number) => state_?.keys.find((k) => k.index === m)?.name ?? "";
  // Função de fábrica: é o que está impresso na tecla e o que a tela continua mostrando.
  const originalOf = (m: number) => layout?.keys.find((k) => k.matrix === m)?.default ?? labelOf(m);
  const isChanged = (m: number) => originalOf(m) !== labelOf(m) && labelOf(m) !== "";
  const originalChoice = (m: number) => {
    const name = originalOf(m);
    return state_?.choices.find((c) => (c.media ? `media:${c.name}` : c.name) === name) ?? null;
  };
  let layout = $state<DeviceLayout | null>(null);
  const drawn = $derived(new Set((layout?.keys ?? []).map((k) => k.matrix)));
  // Teclas que a matriz expõe mas o desenho não tem (ex.: a tecla extra do layout ISO): ficam numa lista de reserva.
  const others = $derived((layout ? state_?.keys ?? [] : []).filter((k) => !drawn.has(k.index) && k.editable));
  const current = $derived(state_?.keys.find((k) => k.index === selected) ?? null);

  async function run(job: () => Promise<KeysState>, done?: string) {
    busy = true;
    message = null;
    try {
      state_ = await job();
      error = null;
      message = done ?? null;
    } catch (e) {
      error = String(e);
    } finally {
      busy = false;
    }
  }

  function pick(index: number) {
    selected = index;
    const name = state_?.keys.find((k) => k.index === index)?.name;
    const found = state_?.choices.find((c) => (c.media ? `media:${c.name}` : c.name) === name);
    const macro = /^macro:(\d+)$/.exec(name ?? "");
    if (macro) {
      choice = "macro";
      macroSlot = Number(macro[1]);
    }
    else if (found) choice = keyOf(found);
  }

  function restore() {
    if (selected === null) return;
    const c = originalChoice(selected);
    if (!c) return;
    const index = selected;
    run(() => setKeyboardKey(index, c.usage, c.media), t("Tecla voltou à função original."));
  }

  const apply = () => {
    if (selected === null) return;
    const index = selected;
    if (choice === "macro") {
      run(() => assignKeyboardMacro(index, macroSlot, mode), t("Tecla ligada à macro e conferida no teclado."));
      return;
    }
    const c = state_?.choices.find((x) => keyOf(x) === choice);
    if (!c) return;
    run(() => setKeyboardKey(index, c.usage, c.media), t("Tecla trocada e conferida no teclado."));
  };

  onMount(async () => {
    try {
      layout = await deviceLayout(app.keyboardLayoutId);
    } catch (e) {
      error = String(e);
    }
    keyboardMacros().then((m) => (slots = m)).catch(() => {});
    run(keyboardKeys);
  });
</script>

{#if !state_}
  <div class="empty">
    <h2>{t("Teclado K500 não encontrado")}</h2>
    <p>{t("Conecte o teclado Machenike K500-B94 por USB.")}</p>
    {#if error}<p class="error selectable">{error}</p>{/if}
    <button class="primary" disabled={busy} onclick={() => run(keyboardKeys)}>{t("Tentar de novo")}</button>
  </div>
{:else}
  <div class="keys">
    <section class="card">
      <p class="muted">{t("Escolha uma tecla para trocar a função dela. A fileira de baixo é a camada Fn (Fn + F1 a F12).")}</p>
      {#if layout}<KeyboardLayout
        {layout}
        layers={[undefined, "fn"]}
        title={t("Teclas do teclado")}
        {selected}
        disabled={busy}
        label={(m) => shortLabel(originalOf(m))}
        sub={(m) => (isChanged(m) ? `→ ${shortLabel(labelOf(m))}` : null)}
        changed={isChanged}
        locked={(m) => !(state_?.keys.find((k) => k.index === m)?.editable ?? false)}
        onpick={(m) => pick(m)}
      />{/if}
      {#if others.length}
        <p class="muted">{t("Outras teclas da matriz:")}</p>
        <div class="others">
          {#each others as k}
            <button class="chip" class:selected={selected === k.index} disabled={busy} onclick={() => pick(k.index)}>
              {shortLabel(k.name)} ({k.index})
            </button>
          {/each}
        </div>
      {/if}
    </section>

    {#if current}
      <section class="card">
        {#if current.editable}
          <p class="muted">
            {t("Original")}: <strong>{shortLabel(originalOf(current.index))}</strong>
            · {t("Atual")}: <strong>{shortLabel(current.name)}</strong>
          </p>
          <label class="row">
            <span>{t("Nova função")}</span>
            <select bind:value={choice} disabled={busy}>
              {#each state_.choices as c}
                <option value={keyOf(c)}>{c.media ? `${t("mídia")}: ${c.name}` : c.name}</option>
              {/each}
              <option value="macro">{t("Macro")}</option>
            </select>
          </label>
          {#if choice === "macro"}
            <label class="row">
              <span>{t("Macro")}</span>
              <MacroPicker items={keyboardMacros_} bind:value={macroSlot} disabled={busy} />
            </label>
            <label class="row">
              <span>{t("Modo")}</span>
              <select bind:value={mode} disabled={busy}>
                <option value="count">{t("Repetir o número de vezes")}</option>
                <option value="held">{t("Repetir enquanto a tecla estiver apertada")}</option>
                <option value="press">{t("Liga e desliga a cada aperto")}</option>
              </select>
            </label>
            <button onclick={() => (app.page = { kind: "kbmacros" })}>{t("Editar macros")}</button>
          {/if}
          <button disabled={busy || !isChanged(current.index) || !originalChoice(current.index)} onclick={restore}>
            {t("Voltar ao original")}
          </button>
          <button class="primary" disabled={busy} onclick={apply}>{choice === "macro" ? t("Ligar à macro") : t("Trocar tecla")}</button>
        {:else}
          <p class="muted">{t("Esta tecla não pode ser trocada aqui (luz, função ou Fn).")}</p>
        {/if}
        <p class="muted">{t("Cada troca é gravada na hora. Para desfazer, troque de volta.")}</p>
      </section>
    {/if}
  </div>
  <footer class="bar">
    <span class="status selectable">{error ?? message ?? ""}</span>
    <button disabled={busy} onclick={() => run(keyboardKeys)}>{t("Ler de novo")}</button>
  </footer>
{/if}

<style>
  .keys {
    display: grid;
    gap: 16px;
  }
  .others {
    display: flex;
    flex-wrap: wrap;
    gap: 6px;
  }
  .chip.selected {
    outline: 2px solid var(--accent, #4c8dff);
  }
  .row {
    display: flex;
    align-items: center;
    gap: 12px;
  }
  .card {
    display: grid;
    gap: 12px;
  }
  .card > p {
    margin: 0;
  }
</style>
