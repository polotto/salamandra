# Handoff: v1-multiplataforma

Atualizado em: 09/12/2026

## Objetivo
Salamandra v1: 100% das funções do software oficial do M901-1 (só Windows),
rodando em Windows, Linux e macOS. Rust (núcleo, HID, serviço, CLI) + wry/tao
com Svelte 5 (app).

## Estado atual
- desenhos de dispositivo são dado do driver (`layouts/*.json`, `device_layout`): K500-B94 (teclas, camada Fn) e M901-1 (botões, aba Botões); F.12 (gravar Fn/macro por tecla) espera teste do dono no teclado
- branch: `main`, tudo commitado e enviado (fluxo: commit e push a cada task)
- repo público em https://github.com/polotto/salamandra, com README de compatibilidade e CONTRIBUTING
- concluído: Trilha 0, A.1 a A.7, C.1 a C.6
- testado no mouse (macOS), com confirmação do usuário: leitura, escrita
  (LED, DPI, polling, botões, macro, perfil ativo, reset, restore), eventos,
  atalho "copiar" pelo serviço, gravação de macro pelo app com tempo real,
  gravação de perfil pelo app, app empacotado (`Salamandra.app`, 4,4 MB)
- CI verde em Windows, Linux e macOS
- release: `release.yml` gera `.zip` (Windows), `.dmg` universal e `.deb`
  (com regra udev) numa Release em rascunho a cada tag `v*`.
  Sem assinatura: macOS com assinatura ad-hoc, README explica o aviso.
- falta: C.7 (arquitetura do front), Trilha B (ajustes do sistema
  operacional), I.2 (teste com mouse em Windows e Linux)

## Decisões tomadas
- `Mouse` no `salamandra-driver-redragon` (ex-`salamandra-core`), genérica sobre `Transport`: lógica testável
  sem mouse. `salamandra-hid` só implementa o transporte (`hidapi`, feature
  `macos-shared-device`).
- Macros no formato do editor oficial: atraso `06 lo hi` em unidades de
  10 ms, até 63 eventos, mouse só L/R/M.
- Atalhos embutidos rodam no PC (`salamandra-service`, `enigo`); o app sobe o
  serviço numa thread e repassa os avisos do mouse para a tela.
- Troca de perfil e restore fazem uma sessão `F5` a mais, senão o LED não
  acompanha (conferido no mouse).
- Arquivo de perfil: JSON próprio `{format: "salamandra-profile", version: 1}`,
  validado ao carregar. Nomes das macros em `macro-names.json` na pasta de
  configuração do app (como no oficial, ficam só no PC).
- Licença MIT.

## Próximos passos
1. Trilha B: velocidade do ponteiro, aceleração e duplo clique por sistema.
2. C.7: trocar os singletons do front por instâncias injetadas.
3. Nova versão: subir a versão em `Cargo.toml` e `app/package.json`,
   criar a tag `vX.Y.Z`, conferir o rascunho e publicar.

## Bloqueios e dúvidas em aberto
- Mídia "player" do oficial ainda sem código mapeado.
- Wayland: o serviço de atalhos usa `enigo` com X11.
- Sem máquina Windows e Linux para teste com o mouse (I.2).
- Menu da bandeja e erros do backend só em pt-BR.

## Como verificar
- `verify .` (testes Rust, clippy, fmt, `svelte-check`, checagem de i18n)
- com o mouse: `cargo run -p salamandra-cli -- show`
- app: `./run.sh dev`; release: `./run.sh build`; instalar no macOS: `./run.sh install`

## Arquivos principais
- `docs/protocol.md`, `docs/official-features.md`
- `crates/salamandra-driver-redragon/src/`: protocolo, modelos, eventos, `Mouse`
- `crates/salamandra-hid`, `crates/salamandra-service`, `crates/salamandra-cli`
- `app/desktop/src/`: janela wry + tao, comandos, bandeja, serviço
- `app/src/lib/`: `state.svelte.ts`, `ProfileEditor.svelte`,
  `ButtonsTab.svelte`, `MacrosView.svelte`, `i18n.svelte.ts`, `nativeFeel.ts`

## Engenharia reversa
- Ghidra 12.1 em modo headless (`analyzeHeadless` com um script que despeja
  todas as funções em C), sobre `hid.exe` e `ldcfg.exe` do instalador oficial.
- Nada da decompilação é versionado; só os fatos, em `docs/protocol.md`.

## Migração para fora do Tauri (concluída em 09/12/2026, PR 24)

- Feito: `wry` + `tao` em `app/desktop/`, casos de uso em `crates/salamandra-usecases/`,
  Hyper e atalhos de teclado no macOS. Detalhes no `AGENTS.md`.
- Validado no Mac de trabalho pelo dono (Hyper, atalhos, janelas, seletores).
- Comandos atuais: `./run.sh dev`, `./run.sh build` e `./run.sh install` (macOS, instala em `~/Applications`).
- Pendente: `.msi`, `.rpm` e AppImage; menu do macOS traduzido; atalhos de teclado fora do macOS.

## Entregas de 09/12/2026 (PRs 24 a 29)
- Seletores iguais em todo o app (tecla, app, modificadores) e aba Teclado compacta, com atalhos prontos.
- Janelas estilo Omarchy em H J K L (`Hyper+H/J/K/L` foco, com `Shift` move), `Hyper+F` maximiza e `Hyper+Shift+F` liga e desliga a tela cheia.
- Iniciar com o sistema (aba Sobre): LaunchAgent, `.desktop` e chave `Run`; abre escondido com `--hidden`.
- Card "Permissões e ações suas" na aba Sobre (Acessibilidade no macOS, regra udev e X11 no Linux).
- `bundle.sh` assina com requisito fixo (`identifier "dev.polotto.salamandra"`): a permissão de Acessibilidade sobrevive a novos builds. Uma vez, remover e adicionar o app na lista.
- Gravação de configuração atômica (`.tmp` + `rename`).
- Teste no mouse físico feito pelo dono (Redragon Perdition): funcionou. Cores do card de permissões ajustadas ao tema escuro.
- Pendente: teste em Windows e Linux reais (task I.2).

## Aba Teclado em janela pequena (2026-12-09)
- Evidência: `teclado-900x600.png` (tamanho mínimo da janela, 900x600, com o IPC simulado).
- A janela não encolhe abaixo de 900x600; a consulta de contêiner de 460px só vale se a barra lateral mudar.
- Teste real no teclado e no mouse segue pendente (task I.1).

## Teclado K500-B94 e organização da tela (09 a 11/12/2026, PRs 33 a 51)
- Feito: luz (22 padrões com nome, velocidade, brilho e cor), troca de tecla por tecla
  (`k500 keys`, `remap`, `restore-keys`), aba Teclas no app. Remapeamento confirmado no teclado real,
  em tecla direta e indireta, sem religar. Detalhes em `docs/work/teclado-k500/RE-FINDINGS.md`.
- Mídia por tecla (tipo 04) implementada e testada com fakes; play e mute confirmados ao vivo (11/12/2026); anterior e próxima confirmados no Mac; os outros 6 sem efeito no macOS, pendentes de teste no Windows e Linux.
- Macros do teclado: formato decodificado e confirmado ao vivo (`h i` digitou `hi`; modo `04` repete enquanto a tecla está apertada, `02` liga e desliga). CLI e tela Macros no app prontas (testadas com fakes e no layout); a tela foi usada no teclado real (11/12/2026) e funcionou; as macros 9 a 32 vêm de fábrica com uma tecla e a lista mostra o resumo. Esperas `00 04` de fábrica ficam sem edição.
- Barra lateral agrupada por dispositivo (mouse, teclado, computador), esconde dispositivo
  desconectado. Perfis do mouse viraram abas no topo da página (PR 51).
- Pendente, precisa do teclado à mão: luz por tecla e modo jogo (sem comando de leitura, falta a
  tabela tecla para LED); macros (páginas `0xDC` a `0xE8`); teclas de mídia e função; camada Fn (testada ao vivo: só Win, Esc e setas usam as extras 60 a 69; falta decidir a edição).
- Pendente, precisa do Mac Air: conferir ao vivo as correções de Hyper e de janela da PR 38.
- Layout: eixo único de margem (`--gutter`), rodapé fixo e capturas por `app/scripts/layout/shots.mjs` (0 achados).
- Evidência do layout (11/12/2026): `node app/scripts/layout/shots.mjs` gera 44 capturas (11 telas, claro e escuro, 900x600 e 1400x900) e `report.json`; resultado 0 achados. Roda no `verify` quando há Chrome.
