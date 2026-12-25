# Propostas de menu

Três direções em imagem, para o dono escolher. São HTML parado, sem código do jogo. O motivo de
cada uma está em [ideias.md](ideias.md).

| Arquivo | Direção |
|---|---|
| `a-volta.html` | os nomes ficam presos às partes do carro |
| `b-vitrine.html` | uma fita de fotos passa de lado |
| `c-cambio.html` | o desenho das marchas é o menu |

Cada página tem quatro telas de 1920 × 1080: `#1` inicial, `#2` garagem, `#3` troca de roda e
`#4` pausa com ajustes. Abra com a âncora para ver uma por vez.

As fotos de fundo são do jogo e ficam em `generated/menus/raw/`, fora do Git. `fundo.gd` tira as
fotos e `hoje.gd` fotografa o menu atual. Os dois rodam com `godot --path game/godot --script` e
usam carreira, garagem e ajustes de mentira. As fontes saem de `python art/brand/gerar.py`.
