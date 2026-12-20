"""Rodada 3 do logo: dois turnos, dia (o corre) e noite (a noite paulista, sombria).

Mesmo nome em uma linha, fonte Corre Rasante, com o R que risca. Cada direção
tem uma luz da noite de São Paulo e a versão clara correspondente.
  dia.svg            claro, chapado, para o dia a dia e tamanhos pequenos
  noite.svg          noturno, com a luz (brilho, garoa, contraluz), para telas grandes
  noite-simples.svg  noturno chapado, para tamanhos pequenos e uma cor

Rode antes: python design/fonte/gerar.py
Depois:     python design/direcoes/logos/montar3.py
"""

from pathlib import Path

from montar2 import palavra, rasante

AQUI = Path(__file__).parent

# Geometria comum: DU, espaço, COR, R que risca, E
d_du, x = palavra(rasante, ["D", "U"], 0, 700)
d_cor, x2 = palavra(rasante, ["C", "O", "R"], x + 300, 700)
d_r, x3 = palavra(rasante, ["R.ss01"], x2, 700)
d_e, LARG = palavra(rasante, ["E"], x3 - 120, 700)
LETRAS = f"{d_du} {d_cor} {d_e}"
ALT = 870  # com a perna do R


def svg(nome, vb, corpo, defs=""):
    x, y, w, h = vb
    (AQUI / nome).write_text(
        f'<svg xmlns="http://www.w3.org/2000/svg" viewBox="{x:.0f} {y:.0f} {w:.0f} {h:.0f}" role="img" aria-label="Du Corre">'
        f"<title>Du Corre</title><defs>{defs}</defs>{corpo}</svg>\n",
        encoding="utf8",
    )


def chapado(nome, letras, r):
    svg(nome, (-20, -20, LARG + 60, ALT + 40), f'<path fill="{letras}" d="{LETRAS}"/><path fill="{r}" d="{d_r}"/>')


# 1. Lanterna: o nome no escuro, cinza de concreto; só o R aceso, vermelho de lanterna traseira.
def lanterna():
    defs = (
        '<linearGradient id="lt-concreto" x1="0" y1="0" x2="0" y2="1">'
        '<stop offset="0" stop-color="#a49c9e"/><stop offset="1" stop-color="#6e6668"/></linearGradient>'
        '<filter id="lt-brilho" x="-60%" y="-60%" width="220%" height="220%"><feGaussianBlur stdDeviation="38"/></filter>'
    )
    corpo = (
        f'<path fill="#ff2236" opacity=".75" filter="url(#lt-brilho)" d="{d_r}"/>'
        f'<path fill="url(#lt-concreto)" d="{LETRAS}"/>'
        f'<path fill="#ff3346" d="{d_r}"/>'
    )
    svg("lanterna-noite.svg", (-160, -160, LARG + 320, ALT + 320), corpo, defs)
    chapado("lanterna-noite-simples.svg", "#a49c9e", "#ff3346")
    chapado("lanterna-dia.svg", "#1a1617", "#e01a2f")


# 2. Garoa: branco frio de poste de LED, garoa riscando e o reflexo no asfalto molhado.
def garoa():
    base = 700
    defs = (
        '<linearGradient id="ga-led" x1="0" y1="0" x2="0" y2="1">'
        '<stop offset="0" stop-color="#eef4f8"/><stop offset="1" stop-color="#93a6b6"/></linearGradient>'
        f'<linearGradient id="ga-some" gradientUnits="userSpaceOnUse" x1="0" y1="{base}" x2="0" y2="{base + 560}">'
        '<stop offset="0" stop-color="#fff" stop-opacity=".45"/><stop offset="1" stop-color="#fff" stop-opacity="0"/></linearGradient>'
        f'<mask id="ga-mascara" maskUnits="userSpaceOnUse" x="-200" y="{base}" width="{LARG + 400}" height="700">'
        f'<rect x="-200" y="{base}" width="{LARG + 400}" height="700" fill="url(#ga-some)"/></mask>'
        '<filter id="ga-borra" x="-10%" y="-10%" width="120%" height="130%"><feGaussianBlur stdDeviation="2 14"/></filter>'
        '<pattern id="ga-chuva" width="46" height="180" patternUnits="userSpaceOnUse" patternTransform="rotate(14)">'
        '<rect x="0" y="0" width="4" height="90" fill="#7f93a5"/></pattern>'
        f'<clipPath id="ga-letras"><path d="{LETRAS} {d_r}"/></clipPath>'
        '<filter id="ga-halo" x="-20%" y="-40%" width="140%" height="180%"><feGaussianBlur stdDeviation="26"/></filter>'
    )
    reflexo = (
        f'<g mask="url(#ga-mascara)"><g transform="translate(0 {2 * base}) scale(1 -1)" filter="url(#ga-borra)">'
        f'<path fill="#93a6b6" d="{LETRAS} {d_r}"/></g></g>'
    )
    corpo = (
        f'<path fill="#cfe0ee" opacity=".22" filter="url(#ga-halo)" d="{LETRAS} {d_r}"/>'
        + reflexo
        + f'<path fill="url(#ga-led)" d="{LETRAS} {d_r}"/>'
        + f'<g clip-path="url(#ga-letras)"><rect x="-200" y="-200" width="{LARG + 400}" height="1200" fill="#4d6072" opacity=".0"/><rect x="-200" y="-200" width="{LARG + 400}" height="1200" fill="url(#ga-chuva)" opacity=".55"/></g>'
    )
    svg("garoa-noite.svg", (-140, -140, LARG + 280, ALT + 560), corpo, defs)
    chapado("garoa-noite-simples.svg", "#dfe8ef", "#9fb4c8")
    chapado("garoa-dia.svg", "#0f1419", "#3a5a78")


# 3. Giroflex: o nome em silhueta, quase sumindo no escuro, recortado pela luz vermelha e azul ao fundo.
def giroflex():
    defs = (
        '<filter id="gi-luz" filterUnits="userSpaceOnUse" x="-600" y="-600" width="6000" height="2200"><feGaussianBlur stdDeviation="150"/></filter>'
        '<filter id="gi-borda" x="-10%" y="-10%" width="120%" height="120%"><feGaussianBlur stdDeviation="5"/></filter>'
    )
    meio = LARG / 2
    corpo = (
        f'<ellipse cx="{meio * 0.45:.0f}" cy="430" rx="{meio * 0.42:.0f}" ry="360" fill="#ff2236" opacity=".75" filter="url(#gi-luz)"/>'
        f'<ellipse cx="{meio * 1.55:.0f}" cy="430" rx="{meio * 0.42:.0f}" ry="360" fill="#2f6bff" opacity=".75" filter="url(#gi-luz)"/>'
        # borda acesa: a silhueta deslocada em cor, borrada, por trás
        f'<g filter="url(#gi-borda)"><path fill="#ff4a5a" transform="translate(-10 -6)" d="{LETRAS} {d_r}"/>'
        f'<path fill="#5c8bff" transform="translate(10 -6)" d="{LETRAS} {d_r}"/></g>'
        f'<path fill="#16181d" d="{LETRAS} {d_r}"/>'
    )
    svg("giroflex-noite.svg", (-440, -420, LARG + 880, ALT + 840), corpo, defs)
    chapado("giroflex-noite-simples.svg", "#e4e7ee", "#ff4a5a")
    chapado("giroflex-dia.svg", "#101216", "#0066ff")


lanterna()
garoa()
giroflex()
print("ok")
