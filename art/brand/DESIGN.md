---
version: alpha
name: Du Corre
description: A noite de São Paulo vista de dentro do carro, com o giroflex chegando ao longe.
colors:
  background: "#111419"
  surface: "#1a1e25"
  on-background: "#e4e8ef"
  on-surface: "#e4e8ef"
  muted: "#9da5b1"
  line: "#2f3339"
  border-control: "#646b76"
  primary: "#6298ee"
  on-primary: "#0c121a"
  primary-hover: "#72a8fe"
  primary-text: "#6298ee"
  primary-soft: "#1e2e47"
  on-primary-soft: "#b1cfff"
  focus: "#6298ee"
  danger-soft: "#3e1f1b"
  danger: "#f49287"
  on-danger: "#1a0e0d"
  success-soft: "#15301b"
  success: "#76c788"
  warning-soft: "#382409"
  warning: "#e2a355"
  info-soft: "#142a41"
  info: "#73b6fa"
typography:
  title:
    fontFamily: Du Corre Vao
    fontSize: 2.75rem
    fontWeight: 400
    lineHeight: 1
    letterSpacing: 0.035em
  menu:
    fontFamily: Du Corre Vao
    fontSize: 2rem
    fontWeight: 400
    lineHeight: 1.1
    letterSpacing: 0.035em
  body:
    fontFamily: Archivo
    fontSize: 1.125rem
    fontWeight: 500
    lineHeight: 1.45
  label:
    fontFamily: Archivo
    fontSize: 1rem
    fontWeight: 600
    lineHeight: 1.3
rounded:
  control: 0px
  surface: 4px
spacing:
  sm: 8px
  md: 16px
  lg: 32px
components:
  button-primary:
    backgroundColor: "{colors.primary}"
    textColor: "{colors.on-primary}"
    rounded: "{rounded.control}"
    height: 56px
---

<!-- Formato DESIGN.md do kit-frontend. Contraste: node <kit>/scripts/contraste.mjs DESIGN.md -->

## Overview

**Conceito:** a noite de São Paulo vista de dentro do carro. O nome some no escuro e só o contorno pega a luz: vermelho de um lado, azul do outro, como o giroflex que vem chegando.

**Direção aprovada:** Vão, escolhida pelo dono em 2026-12-20 (D-029), entre Vão, Plantão e Lastro. A avaliação cega com dois agentes preferia Lastro. Continua o Giroflex da rodada 3, de que o dono gostou.

**Elemento-assinatura:** a borda de luz. No logo, é o contorno vermelho e azul. No menu, é o cartão da vez, com a moldura clara e a faixa azul inclinada no pé. No símbolo, é o risco vermelho que corta o D. Fora disso, a tela fica escura e quieta.

**Voz:** marra, de quem é da rua (ver [MARCA.md](MARCA.md)). Botão: "Bora". Vazio: "Garagem vazia. Vai fazer corre." Erro: "Tá duro? Vai fazer corre. Faltam R$ 350."

**Público:** quem joga no PC com teclado ou controle, de noite, em tela grande. Hipóteses em MARCA.md.

**Como expressa a marca:** *Sem neurose*: tela escura, poucas cores, nada piscando sem motivo. *Pavio curto*: a letra é condensada, inclinada, de canto vivo. *Fechado com os seus*: a luz vem de fora, da rua e da polícia; o carro e o nome são o que se protege no escuro.

**O que se repete:** a letra Du Corre Vão em títulos, menu e números grandes; o azul de seleção; o vermelho só como luz e perigo.

**O que varia por superfície:** a tela inicial e as vitrines (garagem, mapa) usam a luz de giroflex; os menus de ajuste usam a superfície lisa, sem efeito. O HUD de direção é instrumento de carro e pode ter brilho próprio (D-043): ponteiro, shift light e ponta da barra. O brilho marca giro e troca de marcha, nunca enfeita.

## Colors

Duas paletas, os dois turnos da marca, geradas por `paleta.mjs "#418aff"` do kit. A noite é a principal e dá o tom. O dia é para o corre: manual, site, loja e qualquer fundo claro.

| Papel | Noite | Dia | Uso |
| --- | --- | --- | --- |
| background | `#111419` | `#f4f7fb` | Fundo. Nunca preto puro: o escuro é tingido de azul |
| surface | `#1a1e25` | `#ffffff` | Painel de menu, cartão, HUD |
| on-background | `#e4e8ef` | `#151b24` | Texto e o logo de uma cor |
| muted | `#9da5b1` | `#626975` | Texto de apoio |
| primary | `#6298ee` | `#2770e3` | Seleção, ação principal, foco |
| on-primary | `#0c121a` | `#ffffff` | Texto sobre a seleção |
| danger | `#f49287` | `#a43b35` | Racha, polícia, risco. Sempre com rótulo |

Contraste calculado pelo kit: texto 15,0:1 à noite e 16,1:1 de dia; texto da seleção 6,5:1 à noite e 4,65:1 de dia. Os valores completos estão em `art/brand/contrast/escuro.md` e `claro.md`.

**Luz de giroflex** (`#ff1136`, `#ff2149`, `#176aff`, `#1f63ff`): só em luz, brilho e contorno do logo, nunca em texto nem em fundo chapado. O vermelho de ícone (`#ff3852`) é o risco do símbolo.

## Typography

**Du Corre Vão** é a letra própria do jogo: condensada, reta, de canto chanfrado, como letra de placa e de painel. Só caixa alta; as minúsculas usam os mesmos desenhos. Os números têm largura fixa, para o saldo não pular. Vai em títulos, no menu, no saldo e em números grandes do HUD, nunca abaixo de 18 px. Gerada por [gerar.py](gerar.py).

**Archivo** (SIL OFL 1.1) é para texto corrido, ajuda, legenda e valores pequenos, de 16 px para cima.

## Layout

Telas de 16:9, pensadas para 1080p a 3 m de distância. Margem lateral de 5% da largura. O menu é uma fita de fotos no terço de baixo (D-121), o carro fica no centro, acima dela, as abas no alto à esquerda e o saldo no canto superior direito. Os comandos ficam no rodapé à direita, com a tecla e o botão do controle.

## Elevation & Depth

No escuro, a elevação aparece em camadas mais claras (`background`, `surface`, `line`), não em sombra. A profundidade da cena vem da luz: o brilho do giroflex e o reflexo no asfalto.

## Shapes

Canto vivo nos controles (0 px) e quase vivo nas superfícies (4 px). A faixa de seleção é inclinada, como a letra.

## Components

- **Item de menu:** cartão inclinado com foto. Parado, foto escurecida e nome claro no pé. Na vez, ele cresce, ganha moldura `ink` e faixa `primary` com texto `on-primary`. Setas para cima e para baixo só aparecem quando ele muda um valor. O que não tem foto mostra um número grande ou um desenho em linha. Em racha e risco, a faixa é `danger`.
- **Aviso:** superfície com borda inteira, ícone e texto; cor de situação sempre com rótulo escrito.
- **Resultado:** o cartão da vez no alto da tela, com a foto do carro naquela hora, o título na faixa e as contas em uma placa ao lado. A faixa é `primary` quando deu certo e `danger` quando não deu. Perder ocupa o mesmo espaço que ganhar.
- **HUD de direção (D-043):** com turbina ou nitro no carro, o velocímetro ganha dois relógios pequenos ou duas barras. Sem eles, nada aparece. Copo é o padrão; Lâmina e Cerco são ajustes do jogador. Os números ficam sobre fundo escuro próprio, nunca direto na cena. No tamanho Normal, o mostrador do Copo ocupa menos de um quarto da altura da tela. O corte de giro se lê pela posição, não só pelo vermelho. Só mostra dado que o jogo tem: sem saldo nem nome de rua inventados. Código em `game/godot/hud/`.
- **Mapa da cidade (D-097):** fundo escuro, painel inclinado à esquerda e a cidade à direita. Âmbar (`warning`) é só do que o jogador pôs ali: o caminho e os pontos dele. Azul é trabalho, salmão é racha e polícia, verde é parque. O que o jogo chama vem em placa cheia, e o resto em placa escura com o desenho colorido. Todo tipo tem desenho e nome na legenda, então a cor nunca fala sozinha.
- **Saldo:** "R$" e o valor, em Du Corre Vão.

## Do's and Don'ts

- Use o logo com efeito (`logo-noite.svg`) só com 48 px de altura ou mais e só sobre fundo escuro. Abaixo disso, use `logo-negativo.svg`.
- Não use vermelho ou azul de giroflex em texto.
- Não use preto puro nem branco puro.
- Não ponha o logo dentro de um quadrado; o quadrado é só do ícone do aplicativo.
- Não estique, não gire e não troque as cores do logo.
