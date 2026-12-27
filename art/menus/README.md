# Propostas de menu

Três direções em imagem. **O dono escolheu a B, Vitrine, em 25/12/2026 (D-121), e ela está no
jogo.** As páginas ficam como registro: são HTML parado, sem código do jogo. O motivo de cada uma
está em [ideias.md](ideias.md).

| Arquivo | Direção |
|---|---|
| `a-volta.html` | os nomes ficam presos às partes do carro |
| `b-vitrine.html` | uma fita de fotos passa de lado |
| `c-cambio.html` | o desenho das marchas é o menu |

Cada página tem quatro telas de 1920 × 1080: `#1` inicial, `#2` garagem, `#3` troca de roda e
`#4` pausa com ajustes. Abra com a âncora para ver uma por vez.

As fotos de fundo são do jogo e ficam em `generated/menus/raw/`, fora do Git. `fundo.gd` tira as
fotos. `hoje.gd` fotografava o menu antigo e não funciona com o novo. Os dois rodam com `godot --path game/godot --script` e
usam carreira, garagem e ajustes de mentira. As fontes saem de `python art/brand/gerar.py`.
