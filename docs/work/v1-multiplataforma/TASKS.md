# v1-multiplataforma: 100% do software oficial em Windows, Linux e macOS

Contexto: um protótipo em Swift (fora deste repo) já cobria LED,
DPI, polling, perfil ativo, botões, macros, backup e restore, testado no mouse.
Esta versão porta para Rust + wry/tao e completa o que falta.

## Trilha 0: contrato
- [x] T0.1 matriz das funções oficiais em `docs/official-features.md`, cada uma
  com endereço/comando ou ajuste do sistema operacional
  - pronto quando: toda tela e opção do `en.ini` oficial está na matriz
- [x] T0.2 engenharia reversa do que falta: formato do atraso nas macros,
  tiro rápido com tecla, velocidade de rolagem (`0x20`), callback de leitura
  (`FUN_00410be0`), padrões de fábrica dos 5 perfis
- [x] T0.3 portar `docs/protocol.md` do protótipo e completar com T0.2

## Trilha A: núcleo Rust (depende de T0.3)
- [x] A.1 workspace cargo, `salamandra-core` com pacote e mapa de memória, testes portados do Swift
  - pronto quando: `cargo test` passa com os mesmos casos do protótipo
- [x] A.2 modelos: LED, DPI, polling, rolagem, botões, macros, padrões de fábrica
- [x] A.3 validação: clique esquerdo obrigatório, faixas de DPI, macro com até 63 eventos
- [x] A.4 `salamandra-hid`: `hidapi`, `Mouse` com leitura, `update`, macros, backup, restore
  - pronto quando: `salamandra show` lê o mouse no macOS (ok: backup idêntico ao do protótipo, 159 blocos; eventos `08 02 n` recebidos)
- [x] A.5 CLI com os mesmos comandos do protótipo
- [x] A.6 serviço em segundo plano: escuta os reports de entrada e executa os
  atalhos embutidos no PC (`01 FF <id>`), por sistema
  - pronto quando: botão com `shortcut:copy` copia texto no macOS (ok, conferido pelo usuário)
  - pendente: Wayland no Linux (o `enigo` padrão só faz X11)
- [x] A.7 teste de escrita pelo CLI Rust no mouse real (LED, botão, macro, reset, restore): tudo conferido pelo usuário; o restore ganhou a segunda sessão para o LED

## Trilha B: ajustes do sistema operacional (paralela à A)
- [ ] B.1 velocidade do ponteiro, aceleração, duplo clique e linhas de rolagem
  no Windows (`SystemParametersInfo`)
- [ ] B.2 o mesmo no macOS
- [ ] B.3 o mesmo no Linux (GNOME/KDE por `gsettings`/`kwriteconfig`; o resto avisa)

## Trilha C: app (wry + tao) (depende de A.4)
- [x] C.1 esqueleto wry + tao (trocou o Tauri), lista de perfis, conexão, avisos do mouse na tela
- [x] C.2 telas: Geral (polling, rolagem), DPI (link XY), Luz (gravação conferida no mouse pelo app); ajustes do SO ficam na Trilha B
- [x] C.3 botões com todas as funções e configurações de tiro rápido, com o aviso do clique esquerdo
- [x] C.4 gerenciador de macros: gravar teclado e mouse com tempo, editar,
  inserir atraso, repetições, repetir enquanto segura (gravação com tempo real conferida no mouse)
- [x] C.5 salvar/carregar perfil em arquivo, restaurar perfil, resetar tudo, backup e restore na tela
- [x] C.6 ícone na bandeja (fechar só esconde; Dock reabre) e i18n pt-BR/en com checagem no `verify`
  - [x] comportamento de app nativo no webview (sem seleção, Cmd+A, clique direito e atalhos de navegador), conferido no app empacotado
  - pendente: menu da bandeja e mensagens de erro do backend só em pt-BR
- [ ] C.7 arquitetura do front: trocar os singletons `app` e `keys` por instâncias
  injetadas (contexto do Svelte), separar casos de uso do estado de tela
  - pronto quando: só o i18n é global e `npm run check` passa

## Trilha D: distribuição (depende de C.1)
- [x] D.1 GitHub Actions: build, testes, clippy, fmt e checagens do front em Windows, Linux e macOS (`.github/workflows/ci.yml`), verde nos três
- [x] D.2 pacotes: `.zip` (Windows), `.dmg`, `.deb`, com regra udev no Linux (`.github/workflows/release.yml`, dispara com tag `v*`)

## Trilha E: projeto aberto
- [x] E.1 repo público, README com lista de compatibilidade (mouses, sistemas,
  funções), `CONTRIBUTING.md`, modelos de issue e PR, regra udev do Linux

## Integração
- [x] I.1 teste no mouse real no macOS (feito pelo dono em 09/12/2026 num Redragon Perdition: atalhos, Hyper, janelas e botões funcionaram)
- [ ] I.2 teste no Windows e no Linux (com o usuário, quando tiver máquina)

## Fora do escopo
- Atualização de firmware (o oficial não tem).
- Outros mouses (a arquitetura deve permitir, mas a v1 é só o M901-1).

## Trilha F: teclado K500-B94
- [x] F.1 luz: padrões, velocidade, brilho e cor
- [x] F.2 matriz de teclas decodificada e troca de tecla (CLI e aba Teclas)
- [x] F.3 barra lateral por dispositivo, perfis em abas
- [ ] F.4 luz por tecla e modo jogo (teclado à mão)
- [ ] F.5 camada Fn. Mídia por tecla e macros do teclado feitas (CLI e tela Macros no app), confirmadas ao vivo no CLI; tela Macros conferida no teclado real. Fn: só Win, Esc e setas usam as extras 60 a 69 (testado ao vivo); F1 a F12 e Alt são do firmware. Mídia: anterior e próxima testadas no Mac; os outros 6 usos sem efeito no macOS (conferir no Windows e Linux). Luz por tecla: os dados do modo jogo funcionam (Fn + 1 a 5); falta a tabela tecla -> LED e a tela. Falta decidir se vale editar esses 6 atalhos
- [x] F.8 tela Teclas do K500 desenhada no layout físico do teclado (`KeyboardLayout.svelte`, tabela de posições em `layouts/k500-b94.json`)
- [x] F.9 tela Luz por tecla do K500 (5 grupos do modo jogo, Fn+1 a Fn+5; sem leitura de volta; Fn+4 segue apagado, causa aberta)
- [x] F.10 layout como dado do driver (`layouts/k500-b94.json`, comando `device_layout`); telas sem números do K500 fixos
- [x] F.11 dispositivo ativo: `keyboard_model` dá o id do primeiro modelo de teclado do registro quando há teclado ligado (com mais de um modelo, trocar pelo probe do HID: F.13), que escolhe o desenho (`app.keyboardLayoutId`)
- [ ] F.12 camada Fn: Fn + F1 a F12 (entradas 180 a 191) editáveis na tela Teclas, numa fileira `layer: "fn"` do desenho; falta testar a gravação no teclado real
- [ ] F.13 layout de mouse (precisa da posição física dos botões do M901-1; hoje a tela é uma lista) , Fn + Win/Esc/setas (funções de firmware, não trocadas) e `keyboard_model` pelo probe do HID quando houver mais de um teclado
- [ ] F.15 atalho por dispositivo (macOS): o atalho global aceita "Só no dispositivo" (par USB fornecedor e produto). O sistema não diz a origem da tecla, então o serviço lê o IOKit (`hid_source_macos.rs`) e casa com o evento por tempo (até 25 ms). Falta testar no hardware: tecla 1 do mouse M901-1 dispara e a 1 do teclado não; a permissão de Monitoramento de Entrada ainda não está no cartão de permissões
- [ ] F.6 conferir Hyper e janelas (PR 38) no Mac Air
- [x] F.7 rodada de qualidade do layout: `node app/scripts/layout/shots.mjs` (capturas e medição)
