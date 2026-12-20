"""Monta os logotipos finais das três direções a partir das curvas do logotipo.py do kit.

Cada direção ganha um detalhe próprio desenhado aqui, em vetor, sem <text>.
Rode depois do logotipo.py: python montar.py
"""

import re
from pathlib import Path

AQUI = Path(__file__).parent


def curvas(nome):
    s = (AQUI / "base" / f"{nome}-positivo.svg").read_text(encoding="utf8")
    vb = [float(v) for v in re.search(r'viewBox="([^"]+)"', s).group(1).split()]
    d = re.search(r' d="([^"]+)"', s).group(1)
    return vb, d


def gravar(arquivo, vb, corpo, rotulo="Du Corre"):
    x, y, w, h = vb
    svg = (
        f'<svg xmlns="http://www.w3.org/2000/svg" viewBox="{x:.0f} {y:.0f} {w:.0f} {h:.0f}" '
        f'role="img" aria-label="{rotulo}"><title>{rotulo}</title>{corpo}</svg>\n'
    )
    (AQUI / arquivo).write_text(svg, encoding="utf8")


# A. Pixo: letra alta, como o pixo no topo dos prédios, com o risco de assinatura por baixo.
def pixo(tinta, risco, arquivo):
    (x, y, w, h), d = curvas("a-pixo")
    esticar = 1.12  # o pixo puxa a letra para cima
    base_y = 0
    # Risco: começa grosso sob o D e afina até a ponta, passando do E.
    rx0, rx1 = x - 40, x + w + 420
    # Traço de spray: grosso na largada, afina e sobe na ponta, como a assinatura do pixo.
    risco_d = (
        f"M{rx0} {base_y + 170} C{x + w * 0.4} {base_y + 150} {x + w * 0.8} {base_y + 120} {rx1} {base_y - 60} "
        f"C{x + w * 0.8} {base_y + 230} {x + w * 0.4} {base_y + 330} {rx0 + 40} {base_y + 400} Z"
    )
    corpo = (
        f'<g transform="scale(1 {esticar})"><path fill="{tinta}" d="{d}"/></g>'
        f'<path fill="{risco}" d="{risco_d}"/>'
    )
    gravar(arquivo, (x - 60, y * esticar - 20, w + 560, h * esticar + 440), corpo)


# B. Adesivo: o adesivo de vidro traseiro, inclinado, com o contorno de recorte do vinil.
def adesivo(tinta, contorno, arquivo):
    (x, y, w, h), d = curvas("b-adesivo")
    inclina = -0.21  # cerca de 12 graus para a frente
    borda = 44
    corpo = (
        f'<g transform="matrix(1 0 {inclina} 1 0 0)">'
        f'<path d="{d}" fill="{contorno}" stroke="{contorno}" stroke-width="{borda}" stroke-linejoin="round"/>'
        f'<path d="{d}" fill="{tinta}"/></g>'
    )
    deslocamento = -inclina * h
    gravar(arquivo, (x - borda, y - borda, w + deslocamento + 2 * borda, h + 2 * borda), corpo)


# C. Sódio: letra larga de placa de oficina, cortada por um rasgo de velocidade.
def sodio(tinta, arquivo, fundo_id):
    (x, y, w, h), d = curvas("c-sodio")
    corte_y, corte_h = y + h * 0.26, h * 0.08
    inclina = -0.12
    corpo = (
        f'<defs><mask id="{fundo_id}" maskUnits="userSpaceOnUse" x="{x - 200}" y="{y - 50}" width="{w + 400}" height="{h + 100}">'
        f'<rect x="{x - 200}" y="{y - 50}" width="{w + 400}" height="{h + 100}" fill="#fff"/>'
        f'<rect x="{x - 200}" y="{corte_y}" width="{w + 400}" height="{corte_h}" fill="#000"/></mask></defs>'
        f'<g transform="matrix(1 0 {inclina} 1 0 0)"><path fill="{tinta}" mask="url(#{fundo_id})" d="{d}"/></g>'
    )
    gravar(arquivo, (x, y - 10, w - inclina * h + 10, h + 20), corpo)


pixo("#231716", "#d7262b", "a-pixo-positivo.svg")
pixo("#fbf5f5", "#ff4b45", "a-pixo-negativo.svg")
adesivo("#d4177a", "#22171b", "b-adesivo-positivo.svg")
adesivo("#ff3d9a", "#ffffff", "b-adesivo-negativo.svg")
sodio("#18120f", "c-sodio-positivo.svg", "corte-p")
sodio("#ff8a1a", "c-sodio-negativo.svg", "corte-n")
print("ok")
