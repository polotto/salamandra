<script lang="ts">
  import { onMount } from "svelte";
  import { deviceLayout, fillKeyboardGameGroup, keyboardGameLight, keyboardKeys, setKeyboardGameKey } from "./api";
  import { t } from "./i18n.svelte";
  import { app } from "./state.svelte";
  import KeyboardLayout from "./KeyboardLayout.svelte";
  import { shortLabel } from "./keyboardLayout";
  import type { DeviceLayout, GameLightState, KeysState } from "./types";

  const PRESETS = ["#ff0000", "#ff8000", "#ffff00", "#00ff00", "#00ffff", "#0000ff", "#ff00ff", "#ffffff"];

  let light = $state<GameLightState | null>(null);
  let names = $state<KeysState | null>(null);
  let layout = $state<DeviceLayout | null>(null);
  let group = $state(0);
  let color = $state("#ff0000");
  let error = $state<string | null>(null);
  let message = $state<string | null>(null);
  let busy = $state(false);

  const labelOf = (m: number) => shortLabel(names?.keys.find((k) => k.index === m)?.name ?? "");
  const colorOf = (_m: number, led: number) => {
    const c = light?.groups[group]?.[led];
    return c && c !== "000000" ? `#${c}` : null;
  };

  async function run(job: () => Promise<GameLightState>, done?: string) {
    busy = true;
    message = null;
    try {
      light = await job();
      error = null;
      message = done ?? null;
    } catch (e) {
      error = String(e);
    } finally {
      busy = false;
    }
  }

  const paint = (_m: number, led: number) => run(() => setKeyboardGameKey(group, led, color));
  const fill = (c: string) => run(() => fillKeyboardGameGroup(group, c), t("Cores gravadas no teclado."));

  onMount(async () => {
    try {
      layout = await deviceLayout(app.keyboardLayoutId);
      names = await keyboardKeys();
      light = await keyboardGameLight();
    } catch (e) {
      error = String(e);
    }
  });
</script>

{#if !light}
  <div class="empty">
    <h2>{t("Teclado K500 não encontrado")}</h2>
    <p>{t("Conecte o teclado Machenike K500-B94 por USB.")}</p>
    {#if error}<p class="error selectable">{error}</p>{/if}
  </div>
{:else}
  <div class="game">
    <section class="card">
      <p class="muted">
        {t("Escolha o modo de jogo, uma cor e clique nas teclas. No teclado, ative o modo com Fn + número.")}
      </p>
      <div class="tabs" role="tablist">
        {#each Array.from({ length: layout?.groups ?? 0 }, (_, g) => g) as g}
          <button role="tab" aria-selected={group === g} class:active={group === g} disabled={busy} onclick={() => (group = g)}>
            Fn + {g + 1}
          </button>
        {/each}
      </div>
      <div class="colors">
        <input type="color" bind:value={color} aria-label={t("Cor")} />
        {#each PRESETS as p}
          <button class="swatch" class:on={color === p} style:background={p} aria-label={p} onclick={() => (color = p)}></button>
        {/each}
        <button disabled={busy} onclick={() => fill(color)}>{t("Pintar todas")}</button>
        <button disabled={busy} onclick={() => fill("#000000")}>{t("Apagar todas")}</button>
      </div>
    </section>
    {#if layout}<KeyboardLayout {layout} title={t("Teclas do teclado")} disabled={busy} label={labelOf} color={colorOf} onpick={paint} />{/if}
    <p class="muted">
      {t("O teclado não devolve as cores. O app mostra as últimas que ele mesmo gravou. Fn + 4 ainda não acende.")}
    </p>
  </div>
  <footer class="bar">
    <span class="status selectable">{error ?? message ?? ""}</span>
  </footer>
{/if}

<style>
  .game {
    display: grid;
    gap: 16px;
  }
  .card {
    display: grid;
    gap: 12px;
  }
  .card > p,
  .game > p {
    margin: 0;
  }
  .tabs {
    display: flex;
    gap: 6px;
    flex-wrap: wrap;
  }
  .tabs button.active {
    outline: 2px solid var(--accent, #4c8dff);
  }
  .colors {
    display: flex;
    align-items: center;
    gap: 8px;
    flex-wrap: wrap;
  }
  .swatch {
    width: 24px;
    height: 24px;
    padding: 0;
    border-radius: 50%;
    border: 1px solid #8888;
  }
  .swatch.on {
    outline: 2px solid var(--accent, #4c8dff);
  }
</style>
