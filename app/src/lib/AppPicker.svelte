<script module lang="ts">
  let nextList = 0;
  /** A lista de apps é pedida uma vez para todas as linhas. */
  let installed: Promise<string[]> | null = null;
</script>

<script lang="ts">
  // Escolher um app: digitar, ver os instalados ou procurar no disco. Igual em todo o app.
  import { onMount } from "svelte";
  import { installedApps } from "./api";
  import { openApp } from "./bridge";
  import { t } from "./i18n.svelte";

  let { value = $bindable() }: { value: string } = $props();

  const listId = `installed-apps-${nextList++}`;
  let apps = $state<string[]>([]);
  let error = $state<string | null>(null);

  onMount(() => {
    (installed ??= installedApps().catch(() => []))
      .then((names) => (apps = names))
      .catch((e) => console.warn("apps", e));
  });

  /** App instalado vira só o nome; fora das pastas de apps, fica o caminho. */
  function nameOf(path: string): string {
    const file = path.split(/[\\/]/).pop() ?? path;
    const name = file.replace(/\.app$/i, "");
    return apps.includes(name) ? name : path;
  }

  async function browse() {
    error = null;
    try {
      const path = await openApp();
      if (path) value = nameOf(path);
    } catch (e) {
      error = String(e);
    }
  }
</script>

<span class="kpick">
  <input list={listId} placeholder={t("Nome do app")} aria-label={t("Nome do app")} bind:value />
  <datalist id={listId}>
    {#each apps as name}<option value={name}></option>{/each}
  </datalist>
  <button type="button" onclick={browse}>{t("Escolher...")}</button>
  {#if error}<span class="warn selectable">{error}</span>{/if}
</span>

<style>
  .kpick {
    display: inline-flex;
    align-items: center;
    flex-wrap: wrap;
    gap: 6px;
    width: 100%;
    min-width: 0;
  }
  input {
    flex: 1 1 130px;
    width: 0;
    text-overflow: ellipsis;
    min-width: 0;
  }
  .warn {
    color: var(--error);
    font-size: 12px;
  }
</style>
