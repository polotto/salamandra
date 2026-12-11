# Achados da engenharia reversa: teclado K500-B94

Fonte: `MKK_App_K500-B94.RGB.exe` (instalador Inno Setup, 3,4 MB, sha256
`5bac1a0b...ce493c`), pacote "K500-B94 Wired Keyboard" da Machenike. O programa
real é o `KeyboardDrv.exe` (MFC, 32 bits, sha256 `034ba636...d8ac486`), extraído
com `innoextract` sem executar nada. Analisado com `rea` 6.4 e Ghidra 12.1.4.
Para interoperabilidade. Nada do oficial entra no repo: só estes fatos, cada um
com a função de origem. Atualizado em 09/12/2026.

## Dispositivo
| Item | Valor | Origem |
| --- | --- | --- |
| VID:PID | `258a:0049` (Sino Wealth) | `Cfg.ini` (`VID`, `PID`) |
| Interface | usage page `0xFF00` (config), `0x0C` (mídia) | `FUN_00444ed0` |
| Assinatura | `02 00 00 00 00 1C` (o `Cfg.ini` escreve `PSD=2,0,0,0,0,28` em decimal; confirmar no teclado) | `Cfg.ini` (`PSD`), `FUN_00444ed0` |
| Versão do firmware | `HidD_GetAttributes`, campo de versão | `FUN_00444ed0` |
| Teclas | 104 (`Layout=0x68`), matriz de 0x84 posições | `Cfg.ini`, `FUN_0040cea0` |

O app abre 4 handles: configuração, comandos, mídia e música (`FUN_00444ed0`).
Se a assinatura de 6 bytes não bate, ele solta o dispositivo e não usa.

## Transporte
Tudo por Feature Report (`HidD_SetFeature` e `HidD_GetFeature`), 3 tentativas com
`Sleep(200)` entre elas (`FUN_004452a0`, `FUN_00445210`).

| Report | Bytes (com ID) | Uso |
| --- | --- | --- |
| `05` | 7 ou 9 | consulta curta |
| `06` | `0x408` | dados, envio e resposta |
| `08` | `0x200` | dados de música (`FUN_004453e0`, cabeçalho `08 0A 7A 01`, 0x17A bytes) |

### Consultas (report `05`)
- Assinatura: `05 81 00...` (9 bytes). Espera 20 ms. `GetFeature` de 7 bytes:
  `05` + 6 bytes de assinatura (`FUN_004454d0`).
- Leitura de página: `05 cmd page 00 00 00 00` (7 bytes). Espera 20 ms.
  `GetFeature(06, 0x407)`. A resposta repete o comando no primeiro byte e traz os
  dados a partir do offset 7 do payload (`FUN_00445700`, `FUN_00445a00`).

| Comando | Lê | Tamanho |
| --- | --- | --- |
| `0x83` | perfil | 136 bytes (`0x22` dwords) |
| `0x84` | matriz de teclas | 1024 bytes (`0x100` dwords) |

### Gravações (report `06`, 0x408 bytes)
Cabeçalho de 7 bytes no payload, dados a partir do offset 7. Matriz de teclas:
`cmd page 00 40 00 00 00`. Perfil: `cmd page` e zeros (o `0x40` não aparece).

| Comando | Grava | Tamanho | Origem |
| --- | --- | --- | --- |
| `0x03` | perfil (cabeçalho `03 page` e zeros) | 136 | `FUN_00445600` |
| `0x04` | matriz de teclas | 1024 | `FUN_004458e0` |
| `0x05` | buffers de macro, páginas `0xDC`, `0xE0`, `0xE4`, `0xE8` | 1024 | `FUN_00445c00` |
| `0x08` | tabela RGB (`RgbTabAddr`), até `0x3EB` bytes | | `FUN_00445b20` |
| `0x09` | matriz de LED por tecla (modo jogo), páginas `GameAddr` e `GameAddr+4` | 1024 | `FUN_00445830` |

### Páginas (padrões do app, `Cfg.ini` não os muda)
| Nome | Valor | Chave do `Cfg.ini` |
| --- | --- | --- |
| Perfil | `0xB6` | `ProAddr` |
| Tabela RGB | `0xB8` | `RgbTabAddr` |
| Jogo | `0xBC` | `GameAddr` |
| Teclas | `0xD4` | `KeyAddr` |
| Macros | `0xDC`, `0xE0`, `0xE4`, `0xE8` | fixo em `FUN_0040d3d0` |

## Ordem de gravação do app (`FUN_0040d3d0`, "ApplySetting")
Escolhida por flags. Cada gravação é seguida de `Sleep(0x32)`.
1. LED por tecla (bits `0x10`, `0x08` ou `0x04`): `cmd 9` em `GameAddr` e `GameAddr+4`.
2. Teclas (bit `0x01`): macros (`cmd 5`) e depois a matriz (`cmd 4`).
3. Perfil (bit `0x02`): `cmd 3` (`FUN_00445600`), depois `Sleep(0x14)`.

## Matriz de teclas (`FUN_0040cea0`, `FUN_0040c2c0`)
- 132 entradas (`0x84`) de 4 bytes. Entradas acima dessa faixa guardam funções
  compostas: uma entrada com byte 0 igual a `02` aponta para a extra em
  `0x84 + byte 3`.
- Macro: o byte 3 recebe `buffer_id - 1` (de 1 a `0x20`); `MacroBufferNum=0x20`,
  `MacroBufferSize=0x80` bytes por buffer.
- Códigos já mapeados em `FUN_0040c2c0` (byte 0 = tipo):
  - tipo `04`, mídia (uso de consumidor): Play/Pausa `CD`, Parar `B7`, Anterior `B6`,
    Próxima `B5`, Volume+ `E9`, Volume- `EA`, Mudo `E2`, Mídia `0183`.
  - tipo `06`, modificadores: `E0` a `E6` no byte 3.

## LED
- 22 modos (21 efeitos e "desligado"), descritos em `LedOpt1` a `LedOpt22` do
  `Cfg.ini` (índice, código do efeito e flags de velocidade, cor e direção).
- Cor por tecla: 3 planos (R, G, B) de `0x7E` bytes por grupo, `0x17A` bytes por
  grupo, até 10 grupos (`FUN_0040d3d0`). Modo jogo usa 5 grupos (`0x762` bytes em
  2 páginas).
- Perfil, bytes 0x3E e 0x3F: marca `5A A5` (`FUN_0040d260`).

## Funções do app oficial (inventário para a paridade)
Conforme `text.xml` e o código: configuração de teclas, editor de macros (gravar,
atraso automático, laços), mídia, perfis (criar, renomear, apagar, exportar,
importar, programa associado), 22 modos de LED com cor, velocidade, brilho e
direção, modo jogo (5 grupos de cor), modo música (10 modos, report `08`), reset
de tecla e restauração, idioma.

## Em aberto (não gravar até fechar)
- Campos do bloco de perfil de 136 bytes (modo, velocidade, brilho, cor, perfil
  ativo). Parser em `FUN_0040d260` e `FUN_0043ef00`.
- Codificação completa das entradas da matriz (tipo `01`, `02`, `05`) e tabela das
  teclas físicas para posição da matriz.
- Formato dos 0x80 bytes de um buffer de macro (`FUN_0040c9f0`).
- Efeito físico de cada gravação: precisa do teclado e confirmação humana.

## Leitura pelo Salamandra (`salamandra k500 info`)
Só lê: assinatura (`0x81`), perfil (`0x83`, página `0xB6`) e matriz (`0x84`, página `0xD4`).

Visto no teclado real (macOS, 10/12/2026, `salamandra k500 interfaces`): a USB interface 1
aparece em seis coleções (páginas `0001`, `000c`, `ff00`...), todas com o mesmo descritor de
251 bytes, cujo maior Feature Report tem 1032 bytes (`0x408`, report 6). A interface 0 é o
teclado comum (67 bytes, sem Feature). Por isso o Salamandra escolhe o dispositivo pelo
report ID declarado no descritor (5 comando, 6 dados), não pelo tamanho: no Windows são
handles separados, no macOS um só atende todos. A assinatura e o efeito das leituras ainda
precisam do teste com o `k500 info`.

### Teste real no macOS (10/12/2026, `salamandra k500 probe`)
- Ler o report 5 (6 bytes) antes de qualquer envio funciona e devolve `05 01 02 00 00 00`.
  Os reports 6 e 8 não respondem sem uma consulta antes.
- Enviar `05 81` com 9 bytes falha (`device not responding`): o descritor declara o report 5 com
  6 bytes (ID e 5). O Salamandra agora ajusta cada envio ao tamanho declarado (só descarta zeros).
  As leituras depois do envio falho dão `not ready`.
- Faltava confirmar, com o envio de 6 bytes, qual é a assinatura de verdade.

### Primeira leitura real (`salamandra k500 info`, macOS, 10/12/2026)
- Com o envio de 6 bytes, a consulta `05 81` funciona e as leituras respondem.
- Assinatura: `05 01 02 00 00 00` (ID e 5 bytes). Não é a `02 00 00 00 00 28` do `Cfg.ini`;
  vale a observada (`OBSERVED_SIGNATURE`).
- Página `0xB6`: 136 bytes, com a marca `5A A5` e valores como `03 03`, `55 55`, `07 44`.
- Página `0xD4`: 1024 bytes, 255 deles não nulos.
- Falta decodificar os campos (próximo passo: guardar os bytes brutos em arquivo para estudo).

### Primeira comparação antes e depois (`k500 dump`, macOS, 10/12/2026)
- Mudança feita no teclado: padrão de luz trocado com Fn + Alt (M), um passo.
- Página `0xB6` (perfil): só o byte de índice 13 (0 a partir do primeiro) mudou, de `0x08` para `0x09`.
  Hipótese: é o número do padrão de luz. Falta confirmar com mais passos.
- Página `0xD4` (matriz de teclas): idêntica. Trocar o padrão de luz não a altera.
- Próximo teste: trocar o padrão mais duas vezes, um dump por passo, e ver se o byte 13 sobe de 1 em 1
  (e o que acontece na volta ao início). Depois, o mesmo com brilho e velocidade.

### Observação ao vivo (`k500 watch`, 10/12/2026)
- Novo comando só de leitura: `salamandra k500 watch [segundos]` lê a página `0xB6` a cada 400 ms
  e imprime cada byte que muda (`byte 13: 0x09 -> 0x0a`).
- Em 8 s sem mexer no teclado, nenhum byte mudou: o perfil é estável e a leitura contínua não atrapalha.
- Uso: rodar o comando e, em outro momento, trocar padrão de luz, brilho e velocidade no teclado
  (Fn + teclas); cada troca mostra o byte correspondente. Isso fecha o mapa do perfil sem dumps manuais.

### Primeira gravação real (`k500 set-byte`, macOS, 10/12/2026)
- `k500 watch` mostrou, ao trocar padrão de luz e outras teclas Fn: byte 13 sobe de 1 em 1 (`09`, `0a`, `0b`);
  bytes 49 (`44`->`43`) e 51 (`42`->`44`) mudaram ao mexer em outras funções de luz (ainda sem rótulo).
- Gravação de teste: `k500 set-byte 13 0c` (leitura, troca de 1 byte, `cmd 3` com os 136 bytes, releitura).
  A releitura bateu e o dono confirmou que a luz foi para o padrão seguinte. Byte 13 = padrão de luz (confirmado).
- Proteções do comando: só K500, exige a marca `5A A5` nos bytes 6 e 7, índice dentro do bloco, confere a releitura.
  `k500 restore <pasta>` regrava um `k500 dump`.

### Mapa do perfil de luz (gravação no teclado + `FUN_0040d260` + `Cfg.ini`, 10/12/2026)
- Byte 13: índice do padrão de luz, o mesmo número do `LedOpt<n>` do `Cfg.ini` (1 em diante). Visto no teclado:
  o padrão `0x0c` (12, "Reaction" no `text.xml`) só acende ao apertar tecla.
- Os pares ficam a partir do byte 30 (o oficial começa em `0x16` e o dump tem 8 bytes antes, ou seja, dump = oficial + 8).
  Padrão `n` (1 a 20): bytes `30 + 2(n-1)` e `31 + 2(n-1)`. Padrões 21 (jogo) e 22 (desligado) não têm par.
- Primeiro byte do par (`FUN_0040d260`): nibble baixo = **cor** (índice na paleta; `07` = cor aleatória), nibble alto =
  **direção** (todos os modos do `Cfg.ini` têm direção desligada, então fica `0`).
- Segundo byte do par: nibble alto = **velocidade** (`SpeedHW=1,2,3,4`), nibble baixo = **brilho** (`LightHW=0,1,2,3,4`).
  Padrão de fábrica `LEDParam`: `07 23` (cor aleatória, velocidade 2, brilho 3).
- Confirmação no teclado (byte 57, padrão 14): `0x04` luz lenta, `0x40` brilho zero, `0x44` rápido e brilho máximo.
  No `watch`: brilho mínimo `03`->`00`, brilho máximo `00`->`04`, velocidade máxima `04`->`44`.
  (Uma versão anterior desta nota tinha os nibbles trocados; está corrigido.)
- A velocidade mínima que as teclas Fn geram é 0, fora do `SpeedHW` do oficial (1 a 4). Ao gravar, o Salamandra só usa 1 a 4.
- Flags por modo (`LedOpt`, colunas: índice, código de hardware, velocidade, brilho, direção, cor aleatória, cor):
  só os modos com a flag ligada aceitam aquele ajuste (por exemplo, modo 1 não tem velocidade).
- Cuidado: ao trocar brilho ou padrão no teclado, a leitura do perfil volta zerada por cerca de 0,4 s
  (bytes 55 a 132). O `set-byte` exige a marca `5A A5` nos bytes 6 e 129, e duas leituras iguais.
- Paleta (índice do nibble baixo do primeiro byte do par, conferida a olho no padrão 14, 10/12/2026):
  0 vermelho, 1 amarelo, 2 verde, 3 azul, 4 roxo, 5 magenta, 6 branco azulado, 7 aleatória (passa por todas as cores).
  Direção: nenhum dos 22 modos do `Cfg.ini` a usa, então o app não a expõe e a gravação a preserva.
- Em aberto: onde o oficial grava o código de hardware do efeito (`LedOpt` coluna 2); o byte 13 guarda o índice, não o código.

### Luz por tecla e modo jogo: formato de gravação (`FUN_0040d3d0`, `FUN_00445830`, `FUN_00445b20`, 10/12/2026)
Só análise do oficial, até o teste ao vivo da seção "Luz por tecla: teste ao vivo sem efeito" mais abaixo.
- O oficial **não lê** essas páginas de volta: só conhecemos os comandos de leitura `0x83` (perfil) e `0x84` (teclas).
  O estado de cor por tecla fica no programa. Para ler do teclado seria preciso testar um comando novo (palpite
  `0x88`/`0x89`, não confirmado), então não está feito.
- Modo jogo, `FUN_00445830(page)`: report `06` com `09 page 00 40 00 00 00` e 0x400 bytes de dados (resto zerado).
  Chamado duas vezes, com `GameAddr` (`0xBC`) e `GameAddr+4`, com `Sleep(0x32)` entre elas.
- Os dados são um buffer de `0x762` bytes (`0x7E` por plano). Cada grupo de cor ocupa `0x17A` bytes: 3 planos de `0x7E` bytes.
  Dentro de um plano, o byte é o canal (R, G ou B, nesta ordem pelo deslocamento `DAT_005e16ab/ac/ad`) da tecla,
  indexado pelo número do LED da tecla (menor que `0x84`). A cor guardada no programa é `0xBBGGRR`:
  byte 0 = R, byte 1 = G, byte 2 = B.
- O buffer vai de `0x762` bytes: os primeiros `0x400` na página `0xBC` e o resto na `0xC0`.
- Tabela RGB, `FUN_00445b20`: report `06` com `08 <DAT_005e0274> 00 40 00 00 00`, 0x15 bytes zerados e depois até `0x3EB`
  bytes de dados (o byte da página vem do estado do programa, valor padrão `0xB8`).
- Falta para gravar: tabela tecla -> número do LED (vem do `Cfg.ini`/layout), o sentido de cada um dos 5 grupos de cor
  e o conteúdo da tabela `0xB8`. Sem leitura, só o efeito visível no teclado confirma cada passo.

### Matriz de teclas decodificada (leitura real do teclado, 10/12/2026)
- 1024 bytes: 132 entradas de 4 bytes (`KEY_SLOTS = 0x84`), depois as entradas extras (índice `0x84 + n`).
- Byte 0 = tipo. `00`: tecla comum, uso HID de teclado no byte 3. `02`: indireta, byte 3 = índice da entrada extra
  (o Esc, por exemplo, é a entrada 0, que aponta para a extra 13, que vale `29`). `04`: mídia, uso de consumidor
  de 16 bits nos bytes 2 e 3 (`0183` mídia, `ea` volume-, `e9` volume+, `e2` mudo, `b6` anterior, `b5` próxima,
  `cd` tocar, `b7` parar, `018a` e-mail, `0223` página inicial, `0194` meu computador, `0192` calculadora).
  `06`: modificador, `E0` a `E7` no byte 3. `0B`, `0C`, `0D`, `0E`, `12`, `20`: funções do teclado (luz, perfil,
  macro); a entrada 65 (tipo `20`) é provavelmente a tecla Fn. As extras de 60 a 81 guardam essas funções (só 6 são usadas por Fn + tecla; ver Camada Fn).
- As entradas são posições da matriz, não teclas na ordem do teclado. O nome vem do uso HID que cada uma guarda.
- `k500 keys` lista a função de cada tecla (só leitura). `k500 remap <índice> <tecla>` troca uma tecla comum,
  modificador ou mídia (`media:play`; a entrada extra, quando a tecla é indireta); funções e macros não são trocadas.
  Mídia tem teste só com fakes; play (0xCD) e mute (0xE2) foram gravados e testados ao vivo em 11/12/2026; 0xE9 e 0xEA vieram de fábrica; em 11/12/2026, no macOS, anterior (0xB6) e próxima (0xB5) funcionaram; parar (0xB7), player (0x0183), e-mail (0x018A), página inicial (0x0223), meu computador (0x0194) e calculadora (0x0192) não fizeram nada. O teclado enviou os códigos (gravação conferida); o macOS costuma ignorar esses usos de consumidor, então o efeito deve variar por sistema e precisa de teste no Windows e no Linux.
  A gravação lê duas vezes, exige matriz plausível (zerada por instantes após troca de luz não passa), regrava a
  matriz inteira e confere a releitura.
- **Confirmado no teclado real (11/12/2026):** `k500 remap 1 x` (tecla comum) e `k500 remap 0 x` (Esc, indireta)
  fazem a tecla escrever `x` na hora, sem reconectar e sem regravar o perfil. `k500 remap` de volta restaura.
  Cuidado ao testar: trocar uma tecla por F5 não mostra efeito num campo de texto e parece "tecla morta";
  teste com uma letra.
### Macros (decodificadas e confirmadas no teclado real, 11/12/2026)
- 32 buffers de 0x80 bytes, 8 por página (`0xDC`, `0xE0`, `0xE4`, `0xE8`). A leitura usa o comando `0x84` com
  a página da macro; a gravação usa `06 05 page 00 40 00 00 00` + 1024 bytes (`FUN_00445c00`). Grava-se a
  página inteira (lê, troca 0x80 bytes, regrava, confere).
- Buffer (`FUN_0040c9f0`): bytes 0 e 1 = repetições (big-endian, zero vira 1). Depois, eventos de 2 bytes
  `[estado, tecla]`: bit 7 do estado = soltar; 7 bits baixos = espera (mínimo 3). Espera maior que 127:
  `espera % 100` nos 7 bits e mais 4 bytes `00 03 hh ll` com `espera / 100`. Fim = `00 00`.
- Os buffers de fábrica têm esperas `00 04 hh ll` (unidade desconhecida); o Salamandra recusa decodificá-los.
- Entrada da matriz que dispara a macro (`FUN_0040c2c0`, `FUN_0040cea0`): `[10, 00, modo, buffer]`, com
  modo `01` repetir N vezes, `04` repetir enquanto a tecla está apertada, `02` liga e desliga a cada aperto
  (repete até apertar de novo). Os dois últimos foram testados no teclado real; a ordem é a inversa da dos textos `tc_macro_loop2/3`.
- `k500 macro-set <1-32> [--repeat N] <passos>`, `k500 macro-key <índice> <1-32> [count|held|press]`,
  `k500 restore-macros <pasta>` (o `k500 dump` agora salva as 4 páginas). Confirmado: macro `h i` numa
  tecla digitou `hi`; backup restaurado byte a byte. Modos `held` (04) e `press` (02) confirmados ao vivo; espera longa gravada (200 ms), temporização ainda não medida.
- Camada Fn: ver a seção abaixo.

### Camada Fn: leitura da matriz real (11/12/2026, só leitura)
- Só a entrada 65 é função direta (`20 00 00 00`, a tecla Fn). Nenhuma outra das 132 entradas é função.
- Extras 132 a 143: F1 a F12 (alvos das entradas indiretas). 144 a 165: Win, Esc, teclas de navegação e dígitos.
- Extras 180 a 191: os 12 usos de mídia (`04`).
- Extras 192 a 213 (as "60 a 81" acima): funções, todas de fábrica: `0E 00 00 01/05/04/07/09`, `0B 00 03 00`,
  `12 00 03 00`, `0C 00 01 00`/`02 00`, `0D 00 02 00`/`01 00`, `0B 00 00 20` a `24`.
- **Teste ao vivo (11/12/2026):** gravei as letras `a` a `v` nas extras 60 a 81 (192 a 213) e o dono apertou Fn + tecla.
  Fn + Win = extra 60 (`a`, de fábrica `0E 00 00 01`); Fn + Esc = extra 61 (`b`, `0E 00 00 05`);
  Fn + Cima = extra 66 (`g`, `0C 00 01 00`); Fn + Baixo = extra 67 (`h`, `0C 00 02 00`);
  Fn + Esquerda = extra 68 (`i`, `0D 00 02 00`); Fn + Direita = extra 69 (`j`, `0D 00 01 00`).
  Ou seja, Fn + tecla lê a extra e a camada Fn é editável pela matriz. Fn + F1 a F12 e Fn + Alt não produziram nada: o firmware trata luz e perfil sem passar pelas extras (a sequência `babbaaaigjhghg` do dono era ruído). Só Win, Esc e as 4 setas usam as extras; as outras 16 não foram ligadas a nenhuma combinação testada.
  Teclado restaurado byte a byte (`k500 restore-keys`).
- Falta: decidir se o app edita os 6 atalhos (Win, Esc e setas); as outras 16 extras não têm combinação conhecida.


### Luz por tecla: teste ao vivo sem efeito (11/12/2026)
**Superado:** os testes desta seção usaram o padrão 21, que não é o modo jogo; os dados funcionam com Fn + 1 a 5 (seção "Modo jogo: dados funcionam", abaixo).
- Gravei `cmd 9` nas páginas `0xBC` e `0xC0` (buffer de `0x762` bytes, 5 grupos de `0x17A`, planos de `0x7E`, LEDs 0 a `0x7D`; o oficial aceita até `0x83`, que invadiria o plano seguinte, então o teste cobriu quase todas as teclas)
  com `0xFF` em todos os LEDs (primeiro só o plano R, depois R, G e B), e selecionei o padrão 21 (jogo) pelo byte 13 do perfil,
  inclusive regravando o perfil. O teclado ficou **todo apagado**: o padrão 21 é aceito, mas os dados gravados não acenderam nada.
- Conferido no oficial: o formato do buffer, o cabeçalho `09 page 00 40 00 00 00` e as páginas (`GameAddr=0xBC`, padrão do código)
  batem com o que gravei. Não achei o passo que falta. Suspeitas: um comando de ativação ou de leitura (`0x88`/`0x89`) antes,
  o código de hardware do efeito (coluna 2 de `LedOpt`, 0 no padrão 21) ou a seleção do grupo (`tc_game_mode1` a `5`).
- Estado final: padrão 1 e páginas do modo jogo zeradas (o conteúdo de fábrica delas não é legível).
- **Segunda rodada (11/12/2026), com a pista de `FUN_0040d260`:** o oficial grava, no começo do bloco de luz (dump: bytes 12, 13 e 14),
  `1` se o padrão atual for o de jogo (`GaoshouIndex`, padrão 13 no código; `RGBOFFIndex`, padrão 21), depois o índice do padrão (byte 13, confirmado) e o brilho com uma base. O byte 15 não tem função conhecida (testei 0 e 1 sem diferença).
  Com o byte 12 em `1` e dados `0xFF` em todos os LEDs, o teclado apagou (padrão 13 ou 21, byte 15 em 0 ou 1). Com o byte 12 em `0`
  e padrão 13, a luz mostrou o efeito "wave" normal. Ou seja, o byte 12 muda o comportamento (modo jogo ligado), mas os dados
  gravados em `0xBC`/`0xC0` não aparecem. Ainda falta: seleção do grupo de cor (`DefGameGpIndex`, `GameGpMask`) e o estado de `0xB8`.
- Estado final: byte 12 = 0, padrão 1, byte 15 = 1, páginas do modo jogo zeradas.

### Luz por tecla: o que `FUN_00442710` (carrega o estado do perfil) mostra (11/12/2026)
**Superado:** os testes desta seção usaram o padrão 21, que não é o modo jogo; os dados funcionam com Fn + 1 a 5 (seção "Modo jogo: dados funcionam", abaixo).
Nota: `FUN_*` e `DAT_*` são endereços do `KeyboardDrv.exe` do oficial, analisado no Ghidra.
- O modo atual vem do byte 13 do dump (`DAT_005e1671`). O byte 14 recebe `DefGameGpIndex` (padrão 0) somado a uma base (`DAT_005e166c`,
  valor não resolvido). Hipótese: o byte 14 junta brilho e/ou grupo de cor do modo jogo (de 0 a 4, `GaoshouGroupNum=5`); não está demonstrado.
  O perfil lido do teclado real (bytes 12 a 15 do `k500 info`, 11/12/2026) é `00 01 23 01`.
- As cores por tecla de cada grupo (`GaoshouKey[grupo][tecla]`) ficam só no programa; cada tecla tem um índice de cor (0 a 8) ou a cor
  padrão `DAT_005e1664`. Teclas sem entrada ficam em zero no buffer.
- Não achei nenhum passo extra de ativação. Hipóteses restantes: conteúdo exato do buffer ou um comando de leitura/ativação
  desconhecido. Sem o teclado reagir, não há como validar por tentativa; o caminho é capturar o tráfego USB do oficial no Windows.

### Modo jogo: dados funcionam, só aparecem com Fn + 1 a 5 (manual + teste ao vivo, 11/12/2026)
- Fonte: manual do K500-B94 (PDF do fabricante, seção 6). Fn + 1 a 5 entram nos modos de jogo 1 a 5 (FPS, CF, COD, LOL, QQ), cada um
  acendendo um conjunto fixo de teclas. Personalizar no teclado: Fn + `,` grava; depois apertar a tecla várias vezes muda a cor; Fn + `.` salva.
  Os modos de jogo são, portanto, um recurso do firmware, **não** o padrão 21 do perfil (que eu usava nos testes anteriores, sem efeito).
- Teste ao vivo: `cmd 9` com `06 09 page 00 40 00 00 00` + 1024 bytes em `0xBC` e `0xC0` (buffer de `0x762` bytes, 5 grupos de `0x17A`, planos R, G, B
  de `0x7E` bytes por grupo, um byte por LED) **funciona**: Fn + 1, 2, 3 e 5 mostraram branco com tudo em `0xFF`, e vermelho, verde,
  azul, branco e amarelo quando o grupo 1 tinha só o plano R, o 2 só G, o 3 só B, o 4 R+G+B e o 5 R+G. A ordem dos planos é R, G, B.
  Grupo i = Fn + (i+1), exceto Fn + 4, que continuou apagado (também com as páginas inteiras em `0xFF`, quando piscou branco e apagou).
- Não usei flag no byte 12 nem padrão 21 nesses testes finais: bastou gravar os dados e apertar Fn + 1 a 5.
- Efeito colateral: o conteúdo de fábrica dos 5 modos não é legível e foi sobrescrito. Restaura com Fn + Esc por 5 segundos (manual, item 8).
- Fn + F1 a F12 são as 12 mídias, na ordem das extras 180 a 191 (player, vol-, vol+, mudo, anterior, próxima, play, parar, e-mail, página
  inicial, meu computador, calculadora). Por isso o teste das extras 60 a 81 não as tocou. Fn + Win trava a tecla Win (extra 60) e
  Fn + Esc por 5 s restaura o padrão de fábrica (extra 61). Fn + PrtSc liga/desliga a luz; Fn + Alt direito troca o padrão; Fn + setas
  mudam brilho e velocidade; Fn + Ctrl direito troca a cor.
- Falta: tabela tecla -> número do LED (`Cfg.ini`, último campo de cada `K<n>`), o motivo de Fn + 4 e ler o estado de fábrica.
