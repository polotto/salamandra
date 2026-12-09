<script module lang="ts">
  let nextList = 0;
</script>

<script lang="ts">
  import { onMount } from "svelte";
  import { installedApps } from "./api";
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

  const listId = `installed-apps-${nextList++}`;
  let apps = $state<string[]>([]);
  onMount(() => {
    installedApps()
      .then((names) => (apps = names))
      .catch((e) => console.warn("apps", e));
  });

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
    ["WindowCenter", "Centralizar janela"],
    ["WindowNextScreen", "Mover janela para a outra tela"],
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

<select aria-label={label} value={kindOf(action)} onchange={(e) => setKind(e.currentTarget.value as Kind)}>
  {#each kinds as [k, kl]}<option value={k}>{t(kl)}</option>{/each}
  {#if action?.type === "Sequence"}<option value="Sequence">{t("Sequência (edite no arquivo)")}</option>{/if}
</select>
{#if action?.type === "Keys"}
  {@const keys = action}
  <span class="mods">
    {#each modifiers as m}
      <label><input type="checkbox" checked={keys.modifiers.includes(m)} onchange={() => toggle(keys, m)} />{modifierLabel(m)}</label>
    {/each}
  </span>
  <input class="field short" placeholder={t("Tecla")} bind:value={keys.key} />
{:else if action?.type === "OpenApp"}
  <input class="field" list={listId} placeholder={t("Nome do app")} bind:value={action.name} />
  <datalist id={listId}>
    {#each apps as name}<option value={name}></option>{/each}
  </datalist>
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

<style>
  .mods,
  .mods label,
  .args {
    display: flex;
    align-items: center;
    gap: 8px;
  }
  .args {
    flex: 1;
    flex-wrap: wrap;
  }
  .field {
    flex: 1;
    min-width: 160px;
  }
  .field.short {
    flex: 0 0 90px;
    min-width: 0;
  }
  .hint {
    color: var(--muted);
  }
</style>
