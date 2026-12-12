# salamandra

Configurador aberto de mouses gamer para Windows, Linux e macOS. Primeiro mouse:
Redragon M901-1 Perdition 2 (USB `04d9:fc40`, firmware Holtek). Meta da v1:
100% das funções do software oficial (só Windows), em três sistemas.

## Comandos
- testes do núcleo: `cargo test`
- lint: `cargo clippy --all-targets -- -D warnings` e `cargo fmt --check`
- CLI e MCP sem janela: `./run.sh cli` (binários em `target/release/`); `cargo build` e
  `cargo test` na raiz já cobrem só eles e o núcleo (`default-members`)
- CLI: `cargo run -p salamandra-cli -- --help`
- app: `./run.sh dev` (compila as telas e abre); `./run.sh build` gera o `.app`
- app sem interação: `salamandra-app --smoke` imprime o texto da tela e sai
- checagem do front: `cd app && npm run check`

## Arquitetura
- `crates/salamandra-device/`: contrato comum (`Driver`, `DeviceInfo`, `Capability`,
  `Registry`, `Transport`, `Error`). Não conhece nenhum modelo.
- `crates/salamandra-driver-*/`: um crate por família de dispositivo, sem I/O. Cada um
  implementa `Driver`. `salamandra-drivers` é o único que lista todos (uma feature por
  driver): tirar um dispositivo é desligar a feature; somar é criar o crate e a feature.
- Desenho físico (posição das teclas) é dado do driver: `crates/<driver>/layouts/*.json`,
  listado em `layout.rs` e lido pelo front com `device_layout`. Novo teclado = novo JSON,
  sem tela nova (`KeyboardLayout.svelte` só desenha o que recebe).
- `crates/salamandra-driver-redragon/`: mouses Redragon. Protocolo (pacotes, mapa de memória, modelos),
  sem I/O. Tudo testável sem mouse.
- `crates/salamandra-hid/`: transporte por `hidapi` (Windows `HidD_SetFeature`,
  Linux `hidraw`, macOS IOKit) e a API de alto nível `Mouse`.
- `crates/salamandra-cli/`: CLI. Biblioteca (`run`, `execute`: cada comando devolve o
  texto) mais um binário fino. Não pode depender de biblioteca de janela nem de `enigo` (o CI confere).
- `crates/salamandra-mcp/`: servidor MCP por stdio, escrito à mão. Cada ferramenta vira
  um comando do CLI; os testes usam `salamandra_driver_redragon::fake::MemoryTransport`.
- `crates/salamandra-service/`: serviço em segundo plano. Escuta os avisos do
  mouse e executa os atalhos (copiar, navegador...) com `enigo`. No macOS
  precisa da permissão de Acessibilidade.
- `crates/salamandra-usecases/`: casos de uso sobre as interfaces de `ports`
  (mouse e arquivos). Sem janela, USB ou sistema; testado com fakes.
- `app/`: telas Svelte; a única ligação com o Rust é `src/lib/bridge.ts`.
- `app/desktop/`: janela `wry` + `tao`, bandeja, diálogos e as implementações
  das interfaces. Só monta as peças e traduz mensagens.
- Camadas: `core` <- `usecases` <- `desktop`; `hid` e `service` são infra.
- Sem Tauri: a rede do Mac de trabalho bloqueia crates que ele exige. Ao somar
  dependência, conferir que ela baixa lá.
- `docs/protocol.md`: protocolo do M901-1, cada campo com a função de origem.
- `docs/official-features.md`: matriz função oficial x onde está no protocolo
  x situação. É a definição de "100%".
- Docs públicas em inglês (`.md`, padrão no GitHub) e pt-BR (`.pt-BR.md`):
  `README`, `CONTRIBUTING`, `docs/protocol` e `docs/official-features`. Mudou
  um, muda o outro no mesmo commit. `docs/work/` fica só em pt-BR.

## Regras do código
- IMPORTANT: escrever no mouse só nos endereços e tamanhos que o software
  oficial usa (`docs/protocol.md`). Região desconhecida pode inutilizar o mouse.
- IMPORTANT: nunca gravar perfil sem nenhum botão com clique esquerdo (regra do
  oficial: "at least one click function to be retained").
- Montagem de pacote é função pura no `salamandra-driver-redragon`, com teste que compara
  com os bytes do software oficial ou com leitura real do mouse.
- Nada do software oficial entra no repo: código, binário, imagem, `.ini` ou
  texto. Valores (endereços, códigos, padrões de fábrica) são fatos e entram
  como dados nossos, citando a origem.
- Texto de usuário em pt-BR e inglês: nenhuma string fixa no front, sempre
  `t("texto em pt-BR")` com a tradução em `app/src/lib/i18n.svelte.ts`
  (`node app/scripts/check-i18n.mjs` falha se faltar).
- Teclado (`core/keyboard.rs` e `service/keyboard_macos.rs`, só macOS): nunca
  gravar nem registrar teclas digitadas.
- App empacotado sem comportamento de navegador (`app/src/lib/nativeFeel.ts`):
  nada de seleção de texto fora de campos, Cmd+A, clique direito ou atalhos de
  navegador. Texto que o usuário precisa copiar leva a classe `selectable`.

## Fluxo de trabalho
- Trabalho atual: `docs/work/v1-multiplataforma/TASKS.md` e `HANDOFF.md`
- Verificar com `verify` antes de dizer que terminou (passos em `.agents/verify.steps`)
- Neste repo, cada mudança vai por branch e PR (`tools ship`, depois de
  `tools review`). O próprio agente faz o merge no `main` quando o CI passar
  e segue para a próxima sem pedir (autorizado pelo dono em 24/10/2026,
  automação de ponta a ponta; vale só para o Salamandra)
- Commits em inglês, Conventional Commits sem escopo (`feat: ...`)

## Armadilhas
- Teste no mouse real precisa do mouse e de confirmação humana do efeito
  físico (LED, ponteiro, tecla). Não entra no `verify`.
- Depois de gravar o perfil ativo, o LED só troca na sessão `F5` seguinte: a
  troca de perfil repete a sessão.
- Linux precisa de regra udev para o usuário abrir o `hidraw` sem root.
