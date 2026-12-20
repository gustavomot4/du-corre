# Direções do logo: Du Corre

Rodada 1, 2026-12-20. Logotipo, cor e fonte juntos, aplicados na tela inicial do jogo com o hatch do protótipo pintado na cor de cada direção. Só uma direção vem da primeira ideia (A).

Referências de fora do setor (observadas, não medidas com `medir-referencia.mjs`, porque não são sites): o pixo do centro de São Paulo, o adesivo de vidro traseiro de carro rebaixado e a luz laranja das lâmpadas de sódio nas avenidas à noite. Leitura do agente: as três são coisas que o público vê todo dia e reconhece como da rua, não do mercado de jogos.

| Direção | Conceito em uma frase | Elemento-assinatura | Fonte | Cor |
| --- | --- | --- | --- | --- |
| A. Pixo | O nome é um rolê na parede: letra alta e o risco de spray assinando por baixo | O risco de spray que afina e sobe na ponta | Big Shoulders Display 900, esticada na vertical | Vermelho spray `#d7262b` sobre concreto `#efe9e6` |
| B. Adesivo | O nome é o adesivo no vidro de trás do carro rebaixado | O contorno de recorte do vinil e a inclinação para a frente | Unbounded 800, minúscula, inclinada 12° | Rosa candy `#d4177a` com acento neon `#09cdaf` |
| C. Sódio | O nome é a noite: asfalto escuro, luz laranja do poste e o rasgo da velocidade | O rasgo horizontal que corta as letras | Archivo 900 na largura máxima (125), inclinada | Laranja sódio `#ff8a1a` sobre asfalto `#18120f` |

Arquivos: `a-pixo.html`, `b-adesivo.html`, `c-sodio.html`, logos em `logos/` (gerados por `logos/montar.py` a partir do `logotipo.py` do kit), prancha de tamanhos em `prancha-marca/`.

Escolha sem juízo externo: a escolha cega com dois agentes novos não foi feita nesta rodada.

## Rodada 2, 2026-12-20

Rodada 1 reprovada inteira (ver `design/correcoes.md`); os arquivos dela estão em `rodada-1/`.

Fonte própria **Corre** (`design/fonte/gerar.py`): a letra reta do pixo redesenhada com régua, só traços retos a 0, 45 e 90 graus, quinas cortadas, pontas retas. Duas faces, Reta e Rasante (11 graus). Assinatura do logo: o `R.ss01`, um R cuja perna passa da base, pintado na cor de acento.

Sistema de cor: cada momento da promessa tem a sua cor. Trampo `#ffd60a`, racha `#ff7a2f` a `#ff2d87`, fuga `#0066ff` com `#ff2a4a`, texto `#141414`. Cada direção põe um momento na frente.

| Direção | Conceito | Logo |
| --- | --- | --- |
| Fuga | Se os home colar: azul e vermelho do giroflex | Uma linha, Rasante, R vermelho riscando |
| Trampo | De dia é trampo: amarelo de caçamba | Empilhado, Reta, DU pequeno, R rosa riscando |
| Racha | De noite é racha: pôr do sol laranja e rosa | Duas linhas, Rasante, eco de velocidade atrás |

Escolha sem juízo externo nesta rodada também.

## Rodada 3, 2026-12-20

Pedido: "um ar mais sombrio de a noite paulista", com duas versões de logo, uma clara para o dia (o corre) e uma noturna. A fonte Corre e o R que risca ficaram. Rodada 2 movida para `rodada-2/`.

Logo: uma linha, Corre Rasante, R que risca. Cada direção é uma luz real da noite de São Paulo, com três arquivos: `*-noite.svg` (com a luz, para tela grande), `*-noite-simples.svg` (chapado, para tamanho pequeno) e `*-dia.svg` (claro). Gerados por `logos/montar3.py`.

| Direção | Noite | Dia |
| --- | --- | --- |
| Lanterna | Nome cinza de concreto no escuro; só o R aceso, vermelho de lanterna (`#ff3346`) | Tinta `#1a1617` sobre concreto claro, R `#e01a2f` |
| Garoa | Branco frio de LED, garoa nas letras, reflexo no asfalto molhado | Tinta `#0f1419` sobre céu nublado, R `#3a5a78` |
| Giroflex | Silhueta quase sumindo, contraluz vermelho e azul | Tinta `#101216`, R `#0066ff` |

Tema escuro pelo kit: fundo sem preto puro, tingido; texto sem branco puro; cor de ação dessaturada no escuro. Escolha sem juízo externo.
