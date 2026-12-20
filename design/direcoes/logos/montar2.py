"""Rodada 2 do logo: o nome escrito com a fonte própria Corre (design/fonte/gerar.py).

Rode antes: python design/fonte/gerar.py
Depois:     python design/direcoes/logos/montar2.py
Grava SVG em curvas, sem <text>, um arquivo por versão. Os arquivos desta rodada estão em ../rodada-2/logos/.
"""

from pathlib import Path

from fontTools.pens.svgPathPen import SVGPathPen
from fontTools.pens.transformPen import TransformPen
from fontTools.ttLib import TTFont

AQUI = Path(__file__).parent
FONTES = AQUI.parents[2] / "gerado" / "fontes"


def palavra(fonte, glifos, x0=0.0, y0=0.0, escala=1.0, junto=-20):
    """Caminho SVG de uma sequência de glifos. y do SVG cresce para baixo: espelha."""
    gs = fonte.getGlyphSet()
    pen = SVGPathPen(gs)
    x = x0
    for nome in glifos:
        tp = TransformPen(pen, (escala, 0, 0, -escala, x, y0))
        gs[nome].draw(tp)
        x += (gs[nome].width + junto) * escala
    return pen.getCommands(), x


def gravar(nome, vb, corpo):
    x, y, w, h = vb
    (AQUI / nome).write_text(
        f'<svg xmlns="http://www.w3.org/2000/svg" viewBox="{x:.0f} {y:.0f} {w:.0f} {h:.0f}" role="img" aria-label="Du Corre">'
        f"<title>Du Corre</title>{corpo}</svg>\n",
        encoding="utf8",
    )


reta = TTFont(FONTES / "corre-reta.ttf")
rasante = TTFont(FONTES / "corre-rasante.ttf")
CORRE = ["C", "O", "R", "R.ss01", "E"]

# 1. Fuga: uma linha, inclinada; o segundo R vem em vermelho e a perna dele risca por baixo do E.
def fuga(cor, risco, arquivo):
    d1, x = palavra(rasante, ["D", "U"], 0, 700)
    d2, x2 = palavra(rasante, ["C", "O", "R"], x + 300, 700)
    d3, x3 = palavra(rasante, ["R.ss01"], x2, 700)
    d4, x4 = palavra(rasante, ["E"], x3 - 120, 700)
    corpo = f'<path fill="{cor}" d="{d1} {d2} {d4}"/><path fill="{risco or cor}" d="{d3}"/>'
    gravar(arquivo, (-20, -20, x4 + 60, 900), corpo)


# 2. Trampo: empilhado, DU pequeno em cima de CORRE, em pé, como carimbo de caçamba; o R que risca vem no acento.
def trampo(cor, acento, arquivo):
    d2, x2 = palavra(reta, ["C", "O", "R"], 0, 1180)
    d3, x3 = palavra(reta, ["R.ss01"], x2, 1180)
    d4, x4 = palavra(reta, ["E"], x3 - 120, 1180)
    d1, _ = palavra(reta, ["D", "U"], 0, 420, escala=0.6)
    gravar(arquivo, (-10, -10, x4 + 30, 1370), f'<path fill="{cor}" d="{d1} {d2} {d4}"/><path fill="{acento or cor}" d="{d3}"/>')


# 3. Racha: duas linhas inclinadas, CORRE recuado pela inclinação, com um eco de velocidade atrás.
def racha(cor, eco, arquivo):
    d1, x1 = palavra(rasante, ["D", "U"], 0, 700)
    d2, x2 = palavra(rasante, CORRE, 140, 1500)
    corpo = ""
    if eco:
        e1, _ = palavra(rasante, ["D", "U"], -70, 700)
        e2, _ = palavra(rasante, CORRE, 70, 1500)
        corpo = f'<path fill="{eco}" d="{e1} {e2}"/>'
    corpo += f'<path fill="{cor}" d="{d1} {d2}"/>'
    gravar(arquivo, (-90, -20, x2 + 140, 1700), corpo)


if __name__ == "__main__":
    fuga("#ffffff", "#ff2a4a", "fuga-negativo.svg")
    fuga("#0b1230", "#ff2a4a", "fuga-positivo.svg")
    trampo("#141414", "#ff2d87", "trampo-positivo.svg")
    trampo("#ffd60a", "#ff2d87", "trampo-negativo.svg")
    racha("#1a0d12", "#ffffff", "racha-sobre-marca.svg")
    racha("#1a0d12", "#ff2d87", "racha-positivo.svg")
    racha("#ffffff", "#ff7a2f", "racha-negativo.svg")
    print("ok")
