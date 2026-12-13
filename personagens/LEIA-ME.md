# Personagens editáveis

Aqui estão os sprites de todos os personagens do jogo, um PNG por quadro.
O jogo lê esta pasta: o que você mudar aqui é o que aparece no jogo.

- **Exe normal**: leva a pasta inteira dentro dele (na hora de montar o exe).
- **Exe de teste** (`--features mapas-ao-vivo` ou `personagens-ao-vivo`): lê
  a pasta na hora, por cima do que veio no exe, e recarrega sozinho quando
  você salva um PNG. Ele procura a pasta `personagens` ao lado do exe ou até
  5 pastas acima (o exe de teste fica em `release/nativo`, então a pasta da
  raiz do repositório já serve). Outra pasta: `PRISMO_PERSONAGENS=caminho`.

Dá para editar em qualquer editor de pixel art (Aseprite, LibreSprite,
Pixelorama...). No Aseprite, abrir `anda1.png` pergunta se quer abrir a
sequência inteira como animação: diga que sim, edite os quadros e salve
(ele salva de volta em `anda1.png`, `anda2.png`...).

Regras gerais: fundo transparente, 1 pixel do PNG = 1 pixel da arte (o jogo
amplia sozinho), tudo olhando para a **direita** (o jogo espelha). Pixel meio
transparente conta como cheio se tiver mais da metade de opacidade.

## Gato (`gato/<quadro>.png`)

O Prismo dentro do jogo, o gatinho simples da tela e os gatos de Rivera.

- O tamanho da imagem é o tamanho do quadro: **os pés ficam no meio da
  largura e na última linha**. Pode aumentar o canvas, mas mantenha o gato
  centrado e apoiado na última linha (os quadros `*_edge` têm 4 linhas abaixo
  do chão, para o rabo pendurado na borda da janela).
- O corpo do gato é uma silhueta pintada com a cor da pelagem escolhida (as
  manchas da tricolor são automáticas). Por isso **qualquer cor vira corpo**,
  menos as cores das armas e coisas abaixo, que aparecem do jeito que estão:

| Cor       | O que é                              |
|-----------|--------------------------------------|
| `#e8893f` | corpo (a de referência; qualquer outra cor também vale) |
| `#dfe6ee` | lâmina / ponta da flecha             |
| `#7a4b25` | cabo                                 |
| `#e0b040` | guarda dourada                       |
| `#ffffff` | brilho                               |
| `#9aa3b5` | aro do escudo                        |
| `#4f7bd1` | escudo                               |
| `#6b3d1c` | arco / potinho                       |
| `#f0f0f0` | corda do arco                        |
| `#caa472` | haste da flecha                      |
| `#a0522d` | ração (quadros de comer)             |
| `#6fb8e8` | água (quadros de beber)              |

- Os nomes dos quadros são os que o código usa (`r_walk1`, `r_atk2`,
  `sit_a`...); respeite maiúsculas e minúsculas (`r_atkU1`). Quadro novo com
  outro nome só aparece se o código pedir por ele.

## NPCs (`npcs/<região>/<ponto>/<pose>.png`)

Um NPC por ponto `npc_*` dos mapas (a pasta é o nome do ponto sem o
`npc_`), mais os passantes (`passante1`, `passante2`...). A região é a do
mapa onde ele está: `rivera`, `esgoto`, `praia`, `pantano` ou `deserto`.

- 6 poses: `parado1`, `parado2` (respirando), `anda1` a `anda4`.
- Quadro de **16x24**, **pés no pixel (8, 23)**: o meio da largura, na última
  linha. O desenho de hoje ocupa só as 8 colunas do meio; tem folga para
  chapéu, cajado, cesto...
- NPC sem pasta (ponto novo num mapa) continua saindo do gerador de roupas.
  Para criar a pasta de um ponto novo a partir do gerador:
  `cargo test --test personagens -- --ignored exporta_npcs` (só cria as que
  faltam; depois de pôr o ponto na lista `NPCS` de `native/tests/personagens.rs`).

## Monstros (`monstros/<região>/<monstro>/<animação><n>.png`)

- 37 quadros por monstro: `parado1-6`, `anda1-8`, `prepara1-6`, `ataque1-6`,
  `dano1-3`, `morre1-8`. Quadro que falta fica invisível.
- Quadro de **48x40**, **pés no pixel (24, 32)**: o meio da largura, 8 linhas
  acima do fundo (as linhas de baixo são para o que passa do chão: a cobra
  enterrada, a água-viva). Monstro maior: aumente o canvas mantendo os pés no
  meio da largura e 8 linhas acima do fundo.
- O tamanho do corpo (para golpes e contato) sai do quadro `anda1`.
- Os desenhos nasceram do código em `tools/monstros` (um .py por região).
  `python3 tools/monstros/exporta.py` só cria os monstros que ainda não têm
  pasta, para não apagar o que foi editado aqui; `--refaz <monstro>` refaz um
  a partir do código (e apaga as edições dele).

## Ainda não está aqui

- A skin detalhada do gatinho da tela, que sai do pacote de gatos comprado
  (`cats_clipart`, fora do Git).
- Cenário, itens e efeitos (os mapas já são editáveis no Tiled).
