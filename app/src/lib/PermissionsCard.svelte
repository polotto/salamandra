<script lang="ts">
  import { onMount } from "svelte";
  import { permissions, openPermissionSettings, type PermissionItem } from "$lib/api";
  import { t } from "$lib/i18n.svelte";

  let items = $state<PermissionItem[]>([]);
  let failure = $state<string | null>(null);

  async function refresh() {
    try {
      items = await permissions();
      failure = null;
    } catch (e) {
      failure = String(e);
    }
  }

  // Quem libera algo nos ajustes do sistema volta para a janela: confere de novo.
  onMount(() => {
    refresh();
    window.addEventListener("focus", refresh);
    return () => window.removeEventListener("focus", refresh);
  });

  const texts: Record<string, () => { title: string; detail: string }> = {
    accessibility: () => ({
      title: t("Acessibilidade (macOS)"),
      detail: t("Precisa para os atalhos do teclado, a tecla Hyper e a organização de janelas. Libere o Salamandra em Ajustes do Sistema > Privacidade e Segurança > Acessibilidade. Se ele já aparece ligado e continua faltando, remova a entrada com o botão − e adicione de novo."),
    }),
    input_monitoring: () => ({
      title: t("Monitoramento de Entrada (macOS)"),
      detail: t("Precisa para um atalho valer só para um dispositivo (por exemplo, só o mouse). Libere o Salamandra em Ajustes do Sistema > Privacidade e Segurança > Monitoramento de Entrada. O app só vê de qual dispositivo veio a tecla, nunca qual tecla foi."),
    }),
    first_open: () => ({
      title: t("Primeira abertura (macOS)"),
      detail: t("O app não é assinado. Se o macOS bloquear, abra Ajustes do Sistema > Privacidade e Segurança e clique em Abrir Mesmo Assim."),
    }),
    udev_rule: () => ({
      title: t("Regra de acesso ao mouse (Linux)"),
      detail: t("Sem a regra udev, só o root abre o mouse. O pacote .deb instala a regra; depois, desligue e ligue o mouse no USB."),
    }),
    x11_session: () => ({
      title: t("Sessão X11 (Linux)"),
      detail: t("Os atalhos do teclado e dos botões funcionam em X11. No Wayland ainda não."),
    }),
    smartscreen: () => ({
      title: t("Primeira abertura (Windows)"),
      detail: t("O app não é assinado. No aviso do SmartScreen, clique em Mais informações e em Executar assim mesmo."),
    }),
    autostart: () => ({
      title: t("Iniciar com o sistema"),
      detail: t("Só você decide. Ligue na caixa acima para o Salamandra abrir sozinho ao entrar no sistema."),
    }),
    write_to_mouse: () => ({
      title: t("Gravar no mouse"),
      detail: t("O Salamandra nunca grava no mouse sozinho. Você confere e clica em Gravar no mouse."),
    }),
  };

  const label = (status: PermissionItem["status"]) =>
    status === "granted" ? t("Liberado") : status === "missing" ? t("Falta liberar") : t("Só você faz");
</script>

<div class="card perms">
  <div class="head">
    <h3>{t("Permissões e ações suas")}</h3>
    <button onclick={refresh}>{t("Verificar de novo")}</button>
  </div>
  <p class="muted">{t("O que o sistema pede que você libere e o que só você pode fazer.")}</p>
  {#if failure}<p class="status selectable">{failure}</p>{/if}
  <ul>
    {#each items as item (item.id)}
      {@const text = texts[item.id]?.()}
      {#if text}
        <li>
          <span class="state {item.status}">{label(item.status)}</span>
          <div class="body">
            <strong>{text.title}</strong>
            <span class="muted">{text.detail}</span>
          </div>
          {#if item.can_open && item.status !== "granted"}
            <button onclick={() => openPermissionSettings(item.id).catch((e) => (failure = String(e)))}>{t("Abrir ajustes")}</button>
          {/if}
        </li>
      {/if}
    {/each}
  </ul>
</div>

<style>
  .head {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 8px;
    margin-bottom: 4px;
  }
  .head h3 {
    margin: 0;
  }
  ul {
    list-style: none;
    margin: 8px 0 0;
    padding: 0;
    display: grid;
    gap: 8px;
  }
  li {
    display: grid;
    grid-template-columns: 104px minmax(0, 1fr) 120px;
    gap: 10px;
    align-items: start;
  }
  li > button {
    align-self: start;
    margin: 0;
  }
  .body {
    display: grid;
    gap: 2px;
    min-width: 0;
  }
  .state {
    font-size: 12px;
    padding: 1px 6px;
    border-radius: 999px;
    border: 1px solid var(--border);
    text-align: center;
    box-sizing: border-box;
    min-width: 104px;
    white-space: nowrap;
  }
  .state.granted {
    background: color-mix(in srgb, var(--ok) 16%, transparent);
    border-color: color-mix(in srgb, var(--ok) 45%, transparent);
    color: var(--ok);
  }
  .state.missing {
    background: color-mix(in srgb, var(--error) 16%, transparent);
    border-color: color-mix(in srgb, var(--error) 45%, transparent);
    color: var(--error);
  }
</style>
