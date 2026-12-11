<script lang="ts">
  import { onMount } from "svelte";
  import { customActions, setCustomActions } from "./api";
  import { drafts } from "./drafts.svelte";
  import { t } from "./i18n.svelte";
  import { shortcuts } from "./shortcuts";
  import ActionEditor from "./ActionEditor.svelte";
  import type { CustomActions, Shortcut } from "./types";

  const store = drafts.actions;
  let message = $state<string | null>(null);
  let error = $state<string | null>(null);
  let busy = $state(false);

  const clone = <T,>(v: T): T => JSON.parse(JSON.stringify(v));
  // Ordem fixa dos atalhos: trocar para "Padrão" e voltar não suja o rascunho.
  const snapshot = (c: CustomActions | null) => JSON.stringify(shortcuts.map(([s]) => c?.bindings[s] ?? null));
  const dirty = $derived(snapshot(store.draft) !== snapshot(store.saved));

  onMount(async () => {
    // Voltando de outra aba, o rascunho continua como estava.
    if (store.draft) return;
    try {
      const file = await customActions();
      store.saved = file.actions;
      store.draft = clone(store.saved);
      error = file.load_error;
    } catch (e) {
      error = String(e);
    }
  });

  async function save() {
    if (!store.draft) return;
    busy = true;
    error = null;
    message = null;
    try {
      await setCustomActions(store.draft);
      store.saved = clone(store.draft);
      message = t("Ações salvas");
    } catch (e) {
      error = String(e);
    } finally {
      busy = false;
    }
  }
</script>

<div class="intro muted">
  {t("Troque o que cada atalho do mouse faz neste computador. Grave o atalho num botão na aba Botões.")}
</div>

{#if store.draft}
  <div class="page">
  <div class="rows">
    {#each shortcuts as [s, label]}
      <div class="row">
        <span class="name">{t(label)}</span>
        <ActionEditor
          label={t(label)}
          action={store.draft.bindings[s]}
          allowDefault
          allowHyper
          onchange={(next) => {
            if (!store.draft) return;
            if (next) store.draft.bindings[s] = next;
            else delete store.draft.bindings[s];
          }}
        />
      </div>
    {/each}
  </div>
  </div>
{/if}

<footer class="bar">
  <span class="status selectable">{error ?? message ?? (dirty ? t("Alterações não salvas") : "")}</span>
  <button disabled={!dirty || busy} onclick={() => (store.draft = clone(store.saved))}>{t("Descartar ações")}</button>
  <button class="primary" disabled={!dirty || busy || !store.draft} onclick={save}>{t("Salvar ações")}</button>
</footer>

<style>
  .intro {
    padding: 10px 0 0;
    line-height: 1.45;
    text-wrap: pretty;
  }
  .rows {
    margin: 12px 0;
    background: var(--panel);
    border: 1px solid var(--border);
    border-radius: 10px;
  }
  .row {
    display: grid;
    grid-template-columns: 230px minmax(0, 1fr);
    align-items: start;
    gap: 10px;
    padding: 6px 16px;
    border-bottom: 1px solid var(--border);
  }
  .row:last-child {
    border-bottom: none;
  }
  .name {
    padding-top: 5px;
  }
  .muted {
    color: var(--muted);
  }
</style>
