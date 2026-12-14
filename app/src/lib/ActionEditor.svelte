<script lang="ts">
  import AppPicker from "./AppPicker.svelte";
  import KeyPicker from "./KeyPicker.svelte";
  import ModifierChecks from "./ModifierChecks.svelte";
  import { hostKeyFromEvent, hostKeyOptions } from "./hostKeys";
  import { t } from "./i18n.svelte";
  import type { Builtin, CustomAction, Modifier } from "./types";

  type Kind = "Default" | "Keys" | Builtin | "Hyper" | "OpenApp" | "OpenUrl" | "Command" | "Sequence";

  let {
    label,
    action,
    onchange,
    allowDefault = false,
    allowHyper = false,
  }: {
    label: string;
    action: CustomAction | undefined;
    onchange: (next: CustomAction | undefined) => void;
    allowDefault?: boolean;
    allowHyper?: boolean;
  } = $props();

  const isMac = navigator.userAgent.includes("Mac");
  const allKinds: [Kind, string][] = [
    ["Default", "Padrão do atalho"],
    ["Keys", "Combinação de teclas"],
    ["OpenApp", "Abrir app"],
    ["OpenUrl", "Abrir endereço"],
    ["PlayPause", "Tocar ou pausar"],
    ["NextTrack", "Próxima faixa"],
    ["PreviousTrack", "Faixa anterior"],
    ["VolumeUp", "Aumentar volume"],
    ["VolumeDown", "Diminuir volume"],
    ["Mute", "Mudo"],
    ["ScrollUp", "Rolar para cima"],
    ["ScrollDown", "Rolar para baixo"],
    ["WindowFocusLeft", "Focar janela à esquerda"],
    ["WindowFocusRight", "Focar janela à direita"],
    ["WindowFocusUp", "Focar janela acima"],
    ["WindowFocusDown", "Focar janela abaixo"],
    ["WindowMoveLeft", "Mover janela para a esquerda"],
    ["WindowMoveRight", "Mover janela para a direita"],
    ["WindowMoveUp", "Mover janela para cima"],
    ["WindowMoveDown", "Mover janela para baixo"],
    ["WindowWider", "Alargar janela"],
    ["WindowNarrower", "Estreitar janela"],
    ["WindowTaller", "Aumentar a altura da janela"],
    ["WindowShorter", "Diminuir a altura da janela"],
    ["WindowMaximize", "Maximizar janela"],
    ["WindowFullscreen", "Tela cheia (liga e desliga)"],
    ["WindowCenter", "Centralizar janela"],
    ["WindowNextScreen", "Mover janela para a outra tela"],
    ["WindowPrevScreen", "Mover janela para a tela anterior"],
    ["MissionControl", "Mission Control"],
    ["Launchpad", "Launchpad (macOS)"],
    ["ShowDesktop", "Mostrar a área de trabalho"],
    ["Hyper", "Hyper (Ctrl+Alt+Shift+Cmd)"],
    ["Command", "Rodar comando"],
  ];
  const kinds = $derived(
    allKinds.filter(
      ([k]) => (isMac || (k !== "Launchpad" && !k.startsWith("Window"))) && (allowDefault || k !== "Default") && (allowHyper || k !== "Hyper"),
    ),
  );
  const modifierLabel = (m: Modifier) => (m === "Cmd" && !isMac ? "Win" : m);
  const modifiers: Modifier[] = ["Ctrl", "Shift", "Alt", "Cmd"];

  function kindOf(a: CustomAction | undefined): Kind {
    if (!a) return "Default";
    if (a.type === "Builtin") return a.name;
    return a.type === "Wait" ? "Sequence" : (a.type as Kind);
  }

  function setKind(kind: Kind) {
    if (kind === "Default") onchange(undefined);
    else if (kind === "Keys") onchange({ type: "Keys", modifiers: [], key: "" });
    else if (kind === "Hyper") onchange({ type: "Hyper" });
    else if (kind === "OpenApp") onchange({ type: "OpenApp", name: "" });
    else if (kind === "OpenUrl") onchange({ type: "OpenUrl", url: "" });
    else if (kind === "Command") onchange({ type: "Command", argv: [""] });
    else if (kind !== "Sequence") onchange({ type: "Builtin", name: kind });
  }

  function toggle(a: Extract<CustomAction, { type: "Keys" }>, m: Modifier) {
    a.modifiers = a.modifiers.includes(m) ? a.modifiers.filter((x) => x !== m) : [...a.modifiers, m];
  }
</script>

<div class="editor">
<select class="kind" aria-label={label} value={kindOf(action)} onchange={(e) => setKind(e.currentTarget.value as Kind)}>
  {#each kinds as [k, kl]}<option value={k}>{t(kl)}</option>{/each}
  {#if action?.type === "Sequence"}<option value="Sequence">{t("Sequência (edite no arquivo)")}</option>{/if}
</select>
{#if action?.type === "Keys"}
  {@const keys = action}
  <ModifierChecks
    items={modifiers.map((m) => [m, modifierLabel(m)])}
    isOn={(m) => keys.modifiers.includes(m)}
    toggle={(m) => toggle(keys, m)}
  />
  <KeyPicker
    bind:value={keys.key}
    options={hostKeyOptions}
    fromEvent={hostKeyFromEvent}
    onmodifiers={(m) => (keys.modifiers = modifiers.filter((x) => ({ Ctrl: m.ctrl, Shift: m.shift, Alt: m.alt, Cmd: m.meta })[x]))}
  />
{:else if action?.type === "OpenApp"}
  <AppPicker bind:value={action.name} />
{:else if action?.type === "OpenUrl"}
  <input class="field" placeholder={t("Endereço")} bind:value={action.url} />
{:else if action?.type === "Command"}
  {@const cmd = action}
  <span class="args">
    {#each cmd.argv as _, i}
      <input class="field" placeholder={i === 0 ? t("Programa") : t("Argumento")} bind:value={cmd.argv[i]} />
    {/each}
    <button onclick={() => cmd.argv.push("")}>{t("Adicionar argumento")}</button>
    {#if cmd.argv.length > 1}<button onclick={() => cmd.argv.pop()}>{t("Remover argumento")}</button>{/if}
  </span>
{:else if action?.type === "Hyper"}
  <span class="hint">{t("Hyper segura as quatro teclas enquanto o botão está apertado.")}</span>
{/if}
</div>

<style>
  .editor {
    display: flex;
    flex-direction: column;
    align-items: flex-start;
    gap: 6px;
    flex: 1 1 220px;
    min-width: 0;
  }
  .kind {
    width: 100%;
  }
  .args {
    display: flex;
    flex-direction: column;
    align-items: flex-start;
    gap: 6px;
    width: 100%;
    min-width: 0;
  }
  .field {
    width: 100%;
    min-width: 0;
    text-overflow: ellipsis;
  }
  .editor > :global(.field) {
    width: 100%;
  }
  .hint {
    color: var(--muted);
  }
</style>
