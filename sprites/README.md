# Sprites soltos

Cópias em PNG (fundo transparente, ampliadas) dos sprites que o jogo desenha,
para revisitar como imagem e usar no board de ideias. O jogo não lê esta pasta.
Para **editar** os personagens (gato, NPCs, monstros) use a pasta
`personagens/`, que é a que o jogo lê (veja `personagens/LEIA-ME.md`). As
moitas ainda saem de `native/src/cenario_dados.rs`.

- `npcs/<região>/<ponto>.png`: um NPC por ponto `npc_*` dos mapas (parado), 10x.
- `gatos/<cor>-<pose>.png`: o gato simples (minimalista) em cada pelagem, 10x.
- `moitas/<nome>.png`: as moitas, matos e samambaias que escondem o gato, 6x.
