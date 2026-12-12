<script lang="ts">
  import { t } from "./i18n.svelte";

  /** Escolha de macro, igual para mouse e teclado: quem usa passa as macros do próprio dispositivo. */
  export interface MacroItem {
    /** Valor devolvido (índice ou número do buffer, conforme o dispositivo). */
    id: number;
    name: string;
    /** Quantas ações a macro tem; 0 é macro vazia. */
    count: number;
  }

  let {
    items,
    value = $bindable(),
    disabled = false,
    onchange,
  }: { items: MacroItem[]; value: number; disabled?: boolean; onchange?: (id: number) => void } = $props();
</script>

<select
  {value}
  {disabled}
  aria-label={t("Macro")}
  onchange={(e) => {
    value = Number(e.currentTarget.value);
    onchange?.(value);
  }}
>
  {#each items as m (m.id)}
    <option value={m.id}>{m.name} ({m.count ? `${m.count} ${t("ações")}` : t("vazia")})</option>
  {/each}
</select>
