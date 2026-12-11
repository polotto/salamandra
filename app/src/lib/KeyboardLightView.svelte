<script module lang="ts">
  // Sobrevive à troca de aba (a tela é desmontada): estado lido e rascunho.
  let kept: { light: LightState; pattern: number; speed: number; brightness: number; color: number } | null = null;
</script>

<script lang="ts">
  import { onDestroy, onMount } from "svelte";
  import { keyboardLight, setKeyboardLight } from "./api";
  import { i18n, t } from "./i18n.svelte";
  import type { LightState } from "./types";

  let light = $state<LightState | null>(kept?.light ?? null);
  let error = $state<string | null>(null);
  let message = $state<string | null>(null);
  let busy = $state(false);
  // Rascunho: nada vai para o teclado até apertar "Gravar".
  let pattern = $state(kept?.pattern ?? 1);
  let speed = $state(kept?.speed ?? 1);
  let brightness = $state(kept?.brightness ?? 0);
  let color = $state(kept?.color ?? 0);

  const current = $derived(light?.patterns.find((p) => p.id === pattern) ?? null);
  const dirty = $derived.by(() => {
    if (!light) return false;
    return (
      pattern !== light.active ||
      (current?.settings != null && (current.settings.speed !== speed || current.settings.brightness !== brightness ||
          (current.has_color && current.settings.color !== color)))
    );
  });
  const label = (p: { name_en: string; name_pt: string }) => (i18n.lang === "pt" ? p.name_pt : p.name_en);

  const colorLabel = (c: { name_en: string; name_pt: string }) => (i18n.lang === "pt" ? c.name_pt : c.name_en);

  function load(next: LightState) {
    light = next;
    pattern = next.active;
    pick(next.active);
    error = null;
  }

  function pick(id: number) {
    pattern = id;
    const settings = light?.patterns.find((p) => p.id === id)?.settings;
    if (settings) {
      speed = Math.max(settings.speed, light!.speed_min);
      brightness = settings.brightness;
      color = settings.color;
    }
  }

  async function run(job: () => Promise<LightState>, done?: string) {
    busy = true;
    message = null;
    try {
      load(await job());
      message = done ?? null;
    } catch (e) {
      error = String(e);
    } finally {
      busy = false;
    }
  }

  const save = () =>
    run(
      () =>
        setKeyboardLight(pattern, current?.has_speed ? speed : null, current?.has_brightness ? brightness : null,
          current?.has_color ? color : null,
        ),
      t("Gravado e conferido no teclado."),
    );

  onMount(() => {
    if (!kept) run(keyboardLight);
  });

  onDestroy(() => {
    kept = light ? { light, pattern, speed, brightness, color } : null;
  });
</script>

{#if !light}
  <div class="empty">
    <h2>{t("Teclado K500 não encontrado")}</h2>
    <p>{t("Conecte o teclado Machenike K500-B94 por USB.")}</p>
    {#if error}<p class="error selectable">{error}</p>{/if}
    <button class="primary" disabled={busy} onclick={() => run(keyboardLight)}>{t("Tentar de novo")}</button>
  </div>
{:else}
  <div class="light">
    <section class="card">
      <h3>{t("Padrão de luz")}</h3>
      <div class="patterns" role="radiogroup" aria-label={t("Padrão de luz")}>
        {#each light.patterns as p}
          <button
            role="radio"
            aria-checked={pattern === p.id}
            class="pattern"
            class:selected={pattern === p.id}
            class:active={light.active === p.id}
            disabled={busy}
            onclick={() => pick(p.id)}
          >
            <span class="num">{p.id}</span>{label(p)}
          </button>
        {/each}
      </div>
    </section>

    <section class="card">
      {#if current?.settings}
        <label class="slider">
          <span>{t("Velocidade")}: {current.has_speed ? speed : "-"}</span>
          <input type="range" min={light.speed_min} max={light.speed_max} bind:value={speed} disabled={busy || !current.has_speed} />
        </label>
        {#if !current.has_speed}<p class="muted">{t("Este padrão não tem velocidade.")}</p>{/if}
        <label class="slider">
          <span>{t("Brilho")}: {current.has_brightness ? brightness : "-"}</span>
          <input type="range" min={light.brightness_min} max={light.brightness_max} bind:value={brightness} disabled={busy || !current.has_brightness} />
        </label>
        {#if !current.has_brightness}<p class="muted">{t("Este padrão não tem brilho.")}</p>{/if}
        {#if current.has_color}
          <div class="colors" role="radiogroup" aria-label={t("Cor")}>
            <span>{t("Cor")}</span>
            {#each light.colors.filter((c) => !c.random || current.has_random_color) as c}
              <button
                role="radio"
                aria-checked={color === c.id}
                class="pattern"
                class:selected={color === c.id}
                disabled={busy}
                onclick={() => (color = c.id)}
              >
                {colorLabel(c)}
              </button>
            {/each}
          </div>
        {:else}
          <p class="muted">{t("Este padrão não tem cor.")}</p>
        {/if}
      {:else}
        <p class="muted">{t("Este padrão não tem ajustes.")}</p>
      {/if}
      <p class="muted">{t("Cada gravação reescreve o perfil de luz do teclado. Grave só quando estiver satisfeito.")}</p>
    </section>
  </div>
  <footer class="bar">
    <span class="status selectable">{error ?? message ?? ""}</span>
    <button disabled={busy} onclick={() => run(keyboardLight)}>{t("Ler de novo")}</button>
    <button class="primary" disabled={busy || !dirty} onclick={save}>{t("Gravar no teclado")}</button>
  </footer>
{/if}

<style>
  .light {
    display: grid;
    gap: 16px;
  }
  .card {
    display: grid;
    gap: 16px;
    align-content: start;
  }
  .card > :global(*) {
    margin: 0;
  }
  .patterns {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(140px, 1fr));
    gap: 8px;
  }
  .pattern {
    display: flex;
    align-items: center;
    gap: 8px;
    text-align: left;
  }
  .pattern.selected {
    outline: 2px solid var(--accent, #4c8dff);
    outline-offset: -2px;
  }
  .pattern.active .num {
    font-weight: 700;
  }
  .num {
    opacity: 0.6;
    min-width: 1.4em;
  }
  .colors {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(140px, 1fr));
    gap: 8px;
  }
  .colors > span {
    grid-column: 1 / -1;
  }
  .slider {
    display: grid;
    gap: 6px;
    width: 100%;
  }
  :global(.bar button.primary:disabled) {
    opacity: 1;
    background: var(--border, #d8d8dc);
    color: var(--muted, #55555c);
  }
  .slider input {
    width: 100%;
    margin: 0;
  }
</style>
