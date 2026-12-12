<script lang="ts">
  import { t } from "./i18n.svelte";
  import type { DeviceLayout } from "./types";

  // Desenha as teclas na posição física dada por `layout` (qualquer dispositivo). A tela escolhe o texto e a cor de cada uma.
  let {
    layout,
    layers = [undefined],
    maxWidth = 920,
    label,
    sub = () => null,
    changed = () => false,
    selected = null,
    color = () => null,
    locked = () => false,
    disabled = false,
    onpick,
    title = "",
  }: {
    layout: DeviceLayout;
    /** Camadas desenhadas: `undefined` é a principal; `"fn"` a camada Fn. */
    layers?: (string | undefined)[];
    /** Largura máxima em px (teclado largo, mouse estreito). */
    maxWidth?: number;
    label: (matrix: number) => string;
    /** Texto pequeno acima do principal (ex.: função atual quando difere da original). */
    sub?: (matrix: number) => string | null;
    /** Tecla com função diferente da de fábrica. */
    changed?: (matrix: number) => boolean;
    selected?: number | null;
    color?: (matrix: number, led: number) => string | null;
    locked?: (matrix: number) => boolean;
    disabled?: boolean;
    onpick: (matrix: number, led: number) => void;
    title?: string;
  } = $props();

  const shown = $derived(layout.keys.filter((k) => layers.includes(k.layer)));
  const height = $derived(Math.max(...shown.map((k) => k.y + k.h), 1));
</script>

<div class="board" style:max-width={`${maxWidth}px`}
  style:aspect-ratio={`${layout.width} / ${height}`} role="listbox" aria-label={title}>
  {#each shown as k (k.matrix)}
    {@const c = color(k.matrix, k.led)}
    <button
      role="option"
      aria-selected={selected === k.matrix}
      class="cap"
      class:selected={selected === k.matrix}
      class:locked={locked(k.matrix)}
      class:changed={changed(k.matrix)}
      title={sub(k.matrix) ?? undefined}
      style:left={`${(k.x / layout.width) * 100}%`}
      style:top={`${(k.y / height) * 100}%`}
      style:width={`${(k.w / layout.width) * 100}%`}
      style:height={`${(k.h / height) * 100}%`}
      style:background={c ?? undefined}
      style:color={c ? "#000" : undefined}
      {disabled}
      onclick={() => onpick(k.matrix, k.led)}
    >
      {#if k.label || sub(k.matrix)}<small>{k.label ? t(k.label) : sub(k.matrix)}</small>{/if}
      <span>{label(k.matrix)}</span>
    </button>
  {/each}
</div>

<style>
  .board {
    position: relative;
    width: 100%;
    max-width: 920px;
  }
  .cap {
    position: absolute;
    box-sizing: border-box;
    padding: 0;
    min-width: 0;
    font-size: clamp(7px, 1.25vw, 12px);
    line-height: 1;
    text-align: center;
    white-space: nowrap;
    overflow: hidden;
    text-overflow: clip;
    display: flex;
    flex-direction: column;
    align-items: center;
    justify-content: center;
  }
  .cap span,
  .cap small {
    max-width: 100%;
    min-width: 0;
    overflow: hidden;
  }
  .cap small {
    font-size: 0.8em;
    opacity: 0.7;
  }
  .cap.selected {
    outline: 2px solid var(--accent, #4c8dff);
    z-index: 1;
  }
  .cap.changed {
    border-style: dashed;
    border-color: var(--accent, #4c8dff);
  }
  .cap.locked {
    opacity: 0.6;
  }
</style>
