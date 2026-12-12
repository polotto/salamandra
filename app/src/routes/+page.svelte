<script lang="ts">
  import { onMount } from "svelte";
  import { app } from "$lib/state.svelte";
  import * as api from "$lib/api";
  import { onDeviceEvent, onKeyboardError, onServiceError, setTrayText } from "$lib/api";
  import { i18n, t } from "$lib/i18n.svelte";
  import ProfileEditor from "$lib/ProfileEditor.svelte";
  import MacrosView from "$lib/MacrosView.svelte";
  import ActionsView from "$lib/ActionsView.svelte";
  import KeyboardView from "$lib/KeyboardView.svelte";
  import KeyboardLightView from "$lib/KeyboardLightView.svelte";
  import KeyboardKeysView from "$lib/KeyboardKeysView.svelte";
  import KeyboardMacrosView from "$lib/KeyboardMacrosView.svelte";
  import KeyboardGameLightView from "$lib/KeyboardGameLightView.svelte";
  import PermissionsCard from "$lib/PermissionsCard.svelte";
  import { installNativeFeel } from "$lib/nativeFeel";
  import "../app.css";

  onMount(() => {
    installNativeFeel();
    app.connect().then(() => app.refreshKeyboard()).then(() => app.chooseStartPage());
    // Quem liga um segundo mouse com o app aberto vê o seletor ao voltar para a janela.
    const refreshMice = () => {
      // Mouse ligado depois da abertura: conecta e mostra o grupo dele.
      api
        .connectedMice()
        .then(async (m) => {
          app.mice = m;
          if (!app.connected && m.length > 0 && !app.busy) await app.connect();
        })
        .catch(() => {});
      app.refreshKeyboard();
    };
    window.addEventListener("focus", refreshMice);
    const unlisten = [onDeviceEvent((e) => app.onDeviceEvent(e)), onServiceError((m) => (app.error = m)), onKeyboardError((m) => (app.serviceError = m || null))];
    return () => {
      window.removeEventListener("focus", refreshMice);
      unlisten.forEach((u) => u.then((f) => f()));
    };
  });

  // O menu da bandeja é nativo: manda os textos do idioma atual para o backend.
  $effect(() => {
    setTrayText(t("Abrir Salamandra"), t("Sair")).catch((e) => {
      console.warn("bandeja", e);
      app.error = t("Não deu para traduzir o menu da bandeja");
    });
  });

  let autostart = $state(false);
  api.autostartEnabled().then((on) => (autostart = on)).catch(() => {});
  async function toggleAutostart(box: HTMLInputElement) {
    const on = box.checked;
    try {
      await api.setAutostart(on);
      autostart = on;
      app.error = null;
    } catch (e) {
      // O estado não mudou, então o Svelte não redesenha: desfaz a marca na mão.
      box.checked = autostart;
      app.error = String(e);
    }
  }

  let version = $state("");
  api.appVersion().then((v) => (version = v));

  // Cada dispositivo só aparece ligado. Quem está numa página dele não perde o lugar
  // se o cabo soltar: o grupo fica até a pessoa trocar de página.
  const showMouse = $derived(
    app.connected || app.page.kind === "profile" || app.page.kind === "macros" || app.page.kind === "actions",
  );
  const showKeyboard = $derived(app.keyboardConnected || app.page.kind === "light" || app.page.kind === "keys" || app.page.kind === "kbmacros" || app.page.kind === "kbgame");
  const pending = $derived(app.macroDirty || app.edited.some((_, p) => app.isDirty(p)));
  const rgb = (c: [number, number, number]) => `rgb(${c[0]}, ${c[1]}, ${c[2]})`;
</script>

<div class="shell">
  <nav class="sidebar">
    <div class="brand"><img src="/logo.svg" alt="" width="24" height="24" />Salamandra</div>
    {#if app.mice.length > 1}
      <select
        class="picker"
        aria-label={t("Mouse")}
        value={app.model?.id}
        disabled={app.busy || pending}
        title={pending ? t("Grave ou descarte as alterações para trocar de mouse") : undefined}
        onchange={async (e) => {
          const select = e.currentTarget;
          await app.connect(select.value);
          // Em falha o modelo não muda: o seletor volta para o mouse que segue em uso.
          select.value = app.model?.id ?? "";
        }}
      >
        {#each app.mice as m}<option value={m.id}>{m.name}</option>{/each}
      </select>
    {/if}
    {#if showMouse}
      <div class="section">{(app.model?.name ?? t("Mouse")).replace(/^Redragon\s+/i, "")}</div>
      <button
        class="item"
        class:selected={app.page.kind === "profile"}
        onclick={() => (app.page = { kind: "profile", index: app.page.kind === "profile" ? app.page.index : app.activeProfile ?? 0 })}
      >
        {t("Perfis")}
        {#if app.edited.some((_, p) => app.isDirty(p))}<span class="dirty" title={t("Alterações não gravadas")}></span>{/if}
      </button>
      <button class="item" class:selected={app.page.kind === "macros"} onclick={() => (app.page = { kind: "macros" })}>
        {t("Macros")}
      </button>
      <button class="item" class:selected={app.page.kind === "actions"} onclick={() => (app.page = { kind: "actions" })}>
        {t("Ações")}
      </button>
    {/if}
    {#if showKeyboard}
      <div class="section">K500-B94</div>
      <button class="item" class:selected={app.page.kind === "light"} onclick={() => (app.page = { kind: "light" })}>
        {t("Luz")}
      </button>
      <button class="item" class:selected={app.page.kind === "keys"} onclick={() => (app.page = { kind: "keys" })}>
        {t("Teclas")}
      </button>
      <button class="item" class:selected={app.page.kind === "kbgame"} onclick={() => (app.page = { kind: "kbgame" })}>
        {t("Luz por tecla")}
      </button>
      <button class="item" class:selected={app.page.kind === "kbmacros"} onclick={() => (app.page = { kind: "kbmacros" })}>
        {t("Macros")}
      </button>
    {/if}
    {#if !showMouse && !showKeyboard}
      <p class="nodevice">{t("Nenhum dispositivo conectado. Ligue um mouse ou teclado suportado por USB.")}</p>
    {/if}
    <div class="section">{t("Computador")}</div>
    <button class="item" class:selected={app.page.kind === "keyboard"} onclick={() => (app.page = { kind: "keyboard" })}>
      {t("Atalhos globais")}
    </button>
    <button class="item" class:selected={app.page.kind === "about"} onclick={() => (app.page = { kind: "about" })}>
      {t("Sobre")}
    </button>
    <div class="spacer"></div>
    <div class="lang">
      <button class:on={i18n.lang === "pt"} onclick={() => (i18n.lang = "pt")}>PT</button>
      <button class:on={i18n.lang === "en"} onclick={() => (i18n.lang = "en")}>EN</button>
    </div>
  </nav>

  <main class="content">
    {#if app.connected && app.model && !app.model.tested}
      <div class="untested" role="alert">
        <strong>{t("Modelo não testado no mouse físico.")}</strong>
        {t("Os valores vêm do software oficial e de documentação pública. Faça um backup antes de gravar e relate o resultado.")}
        <a href="https://github.com/polotto/salamandra/issues/new?template=model-test.yml" target="_blank" rel="noreferrer">{t("Relatar teste")}</a>
      </div>
    {/if}
    {#if !app.connected && (app.page.kind === "profile" || app.page.kind === "macros")}
      <div class="empty">
        <h2>{t("Mouse não encontrado")}</h2>
        <p>{t("Conecte um mouse Redragon suportado por USB.")}</p>
        {#if app.error}<p class="error selectable">{app.error}</p>{/if}
        <button class="primary" disabled={app.busy} onclick={() => app.connect()}>{t("Tentar de novo")}</button>
      </div>
    {:else if app.page.kind === "profile"}
      {@const p = app.page.index}
      <div class="ptabs" role="tablist">
        {#each app.edited as profile, i}
          <button role="tab" aria-selected={i === p} class:on={i === p} onclick={() => (app.page = { kind: "profile", index: i })}>
            <span class="dot" style:background={rgb(profile.led.rgb)}></span>
            {t("Perfil")} {i + 1}
            {#if app.activeProfile === i}<span class="tag">{t("ativo")}</span>{/if}
            {#if app.isDirty(i)}<span class="dirty" title={t("Alterações não gravadas")}></span>{/if}
          </button>
        {/each}
      </div>
      <header class="page-header">
        <h1>{t("Perfil")} {p + 1}</h1>
        {#if app.activeProfile === p}
          <span class="ok">{t("Perfil ativo no mouse")}</span>
        {:else}
          <span class="muted">{t("Este perfil não está ativo.")}</span>
          <button disabled={app.busy} onclick={() => app.activate(p)}>{t("Ativar")}</button>
        {/if}
        <span class="grow"></span>
        <span class="file-actions">
          <button disabled={app.busy} onclick={() => app.importProfile(p)}>{t("Carregar arquivo")}</button>
          <button disabled={app.busy} onclick={() => app.exportProfile(p)}>{t("Salvar em arquivo")}</button>
        </span>
      </header>
      <ProfileEditor bind:profile={app.edited[p]} />
      <footer class="bar">
        <span class="status selectable">{app.error ?? app.message ?? ""}</span>
        <button disabled={app.busy} onclick={() => app.loadFactory(p)}>{t("Padrão de fábrica")}</button>
        <button disabled={!app.isDirty(p) || app.busy} onclick={() => app.discard(p)}>{t("Descartar")}</button>
        <button class="primary" disabled={!app.isDirty(p) || app.busy} onclick={() => app.save(p)}>
          {t("Gravar no mouse")}
        </button>
      </footer>
    {:else if app.page.kind === "macros"}
      <header class="page-header"><h1>{t("Macros do mouse")}</h1></header>
      <MacrosView />
    {:else if app.page.kind === "actions"}
      <header class="page-header"><h1>{t("Ações")}</h1></header>
      <ActionsView />
    {:else if app.page.kind === "keyboard"}
      <header class="page-header"><h1>{t("Atalhos globais")}</h1></header>
      <KeyboardView serviceError={app.serviceError} />
    {:else if app.page.kind === "light"}
      <header class="page-header"><h1>{t("Luz do teclado K500")}</h1></header>
      <KeyboardLightView />
    {:else if app.page.kind === "keys"}
      <header class="page-header"><h1>{t("Teclas do teclado K500")}</h1></header>
      <KeyboardKeysView />
    {:else if app.page.kind === "kbgame"}
      <header class="page-header"><h1>{t("Luz por tecla do teclado K500")}</h1></header>
      <KeyboardGameLightView />
    {:else if app.page.kind === "kbmacros"}
      <header class="page-header"><h1>{t("Macros do teclado K500")}</h1></header>
      <KeyboardMacrosView />
    {:else}
      <header class="page-header"><h1>{t("Sobre")}</h1></header>
      <div class="about">
        <div class="card">
          <h3>Salamandra {version}</h3>
          <p>{t("Configurador aberto de mouses gamer para Windows, Linux e macOS.")}</p>
          {#if app.model}
            <p class="muted">
              {t("Mouse")}: {app.model.name} (USB {app.model.vendor_id.toString(16).padStart(4, "0")}:{app.model.product_id.toString(16).padStart(4, "0")}{app.model.release === null ? "" : `, ${t("versão")} ${app.model.release}`}).
            </p>
          {/if}
          <p class="muted">{t("Projeto independente, sem vínculo com a Redragon. Licença MIT.")}</p>
        </div>
        <div class="card">
          <h3>{t("Iniciar com o sistema")}</h3>
          <label class="autostart">
            <input type="checkbox" checked={autostart} onchange={(e) => toggleAutostart(e.currentTarget)} />
            {t("Abrir o Salamandra ao entrar no sistema")}
          </label>
          <p class="muted">{t("Ele abre escondido na bandeja e já aplica seus atalhos.")}</p>
        </div>
        <PermissionsCard />
        <div class="card">
          <h3>{t("Backup do mouse")}</h3>
          <p class="muted">{t("Salva tudo o que está no mouse: perfis, botões e macros.")}</p>
          <div class="actions">
            <button disabled={app.busy} onclick={() => app.backup()}>{t("Fazer backup")}</button>
            <button disabled={app.busy} onclick={() => app.restore()}>{t("Restaurar backup")}</button>
          </div>
        </div>
        <div class="card">
          <h3>{t("Padrão de fábrica")}</h3>
          <p class="muted">{t("Volta os 5 perfis para o padrão de fábrica. As macros não mudam.")}</p>
          <button
            disabled={app.busy}
            onclick={() => app.resetAll(t("Voltar todos os perfis para o padrão de fábrica?"))}>{t("Resetar todos os perfis")}</button
          >
        </div>
        <p class="status selectable">{app.error ?? app.message ?? ""}</p>
      </div>
    {/if}
  </main>
</div>

<style>
  .autostart {
    display: flex;
    align-items: center;
    gap: 8px;
  }
</style>
