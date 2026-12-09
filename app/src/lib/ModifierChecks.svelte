<script lang="ts" generics="Id extends string | number">
  // Caixas de modificadores (Ctrl, Shift...). Igual no teclado, nas ações e nos botões do mouse.
  let {
    items,
    isOn,
    toggle,
  }: {
    items: [Id, string][];
    isOn: (id: Id) => boolean;
    toggle: (id: Id) => void;
  } = $props();
</script>

<span class="mods">
  {#each items as [id, text]}
    <label class:on={isOn(id)}>
      <input type="checkbox" checked={isOn(id)} onchange={() => toggle(id)} />{text}
    </label>
  {/each}
</span>

<style>
  .mods {
    display: inline-flex;
    flex-wrap: wrap;
    gap: 4px;
  }
  label {
    display: inline-flex;
    align-items: center;
    gap: 4px;
    padding: 1px 7px;
    font-size: 12px;
    border: 1px solid var(--border);
    border-radius: 6px;
    white-space: nowrap;
  }
  label.on {
    background: color-mix(in srgb, var(--text) 10%, transparent);
    border-color: var(--muted);
  }
</style>
