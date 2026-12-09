<script lang="ts">
  import { onMount } from "svelte";
  import { customActions, setCustomActions } from "./api";
  import { t } from "./i18n.svelte";
  import { shortcuts } from "./shortcuts";
  import ActionEditor from "./ActionEditor.svelte";
  import type { CustomActions, Shortcut } from "./types";

  let saved = $state<CustomActions | null>(null);
  let draft = $state<CustomActions | null>(null);
  let message = $state<string | null>(null);
  let error = $state<string | null>(null);
  let busy = $state(false);

  const clone = <T,>(v: T): T => JSON.parse(JSON.stringify(v));
  // Ordem fixa dos atalhos: trocar para "Padrão" e voltar não suja o rascunho.
  const snapshot = (c: CustomActions | null) => JSON.stringify(shortcuts.map(([s]) => c?.bindings[s] ?? null));
  const dirty = $derived(snapshot(draft) !== snapshot(saved));

  onMount(async () => {
    try {
      const file = await customActions();
      saved = file.actions;
      draft = clone(saved);
      error = file.load_error;
    } catch (e) {
      error = String(e);
    }
  });

  async function save() {
    if (!draft) return;
    busy = true;
    error = null;
    message = null;
    try {
      await setCustomActions(draft);
      saved = clone(draft);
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

{#if draft}
  <div class="rows">
    {#each shortcuts as [s, label]}
      <div class="row">
        <span class="name">{t(label)}</span>
        <ActionEditor
          label={t(label)}
          action={draft.bindings[s]}
          allowDefault
          allowHyper
          onchange={(next) => {
            if (!draft) return;
            if (next) draft.bindings[s] = next;
            else delete draft.bindings[s];
          }}
        />
      </div>
    {/each}
  </div>
{/if}

<footer class="bar">
  <span class="status selectable">{error ?? message ?? (dirty ? t("Alterações não salvas") : "")}</span>
  <button disabled={!dirty || busy} onclick={() => (draft = clone(saved))}>{t("Descartar ações")}</button>
  <button class="primary" disabled={!dirty || busy || !draft} onclick={save}>{t("Salvar ações")}</button>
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
  .row:last-child {
    border-bottom: none;
  }
  .name {
    width: 190px;
  }
  .muted {
    color: var(--muted);
  }
</style>
