<script lang="ts">
  import type { DeviceLayout } from "./types";

  // Desenha as teclas na posição física dada por `layout` (qualquer dispositivo). A tela escolhe o texto e a cor de cada uma.
  let {
    layout,
    label,
    selected = null,
    color = () => null,
    locked = () => false,
    disabled = false,
    onpick,
    title = "",
  }: {
    layout: DeviceLayout;
    label: (matrix: number) => string;
    selected?: number | null;
    color?: (matrix: number, led: number) => string | null;
    locked?: (matrix: number) => boolean;
    disabled?: boolean;
    onpick: (matrix: number, led: number) => void;
    title?: string;
  } = $props();
</script>

<div class="board" style:aspect-ratio={`${layout.width} / ${layout.height}`} role="listbox" aria-label={title}>
  {#each layout.keys as k (k.matrix)}
    {@const c = color(k.matrix, k.led)}
    <button
      role="option"
      aria-selected={selected === k.matrix}
      class="cap"
      class:selected={selected === k.matrix}
      class:locked={locked(k.matrix)}
      style:left={`${(k.x / layout.width) * 100}%`}
      style:top={`${(k.y / layout.height) * 100}%`}
      style:width={`${(k.w / layout.width) * 100}%`}
      style:height={`${(k.h / layout.height) * 100}%`}
      style:background={c ?? undefined}
      style:color={c ? "#000" : undefined}
      {disabled}
      onclick={() => onpick(k.matrix, k.led)}
    >
      {label(k.matrix)}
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
  }
  .cap.selected {
    outline: 2px solid var(--accent, #4c8dff);
    z-index: 1;
  }
  .cap.locked {
    opacity: 0.6;
  }
</style>
