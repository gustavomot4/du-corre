"""Gera a fonte própria do Du Corre: "Corre", só maiúsculas, para títulos, logo e HUD.

Ideia: a letra reta do pixo paulistano, redesenhada com régua. Só traços retos,
em 0, 45 e 90 graus, cantos vivos, quinas cortadas a 45 graus no lugar de curva,
e pontas cortadas na horizontal. Duas faces da mesma estrutura:
  Corre Reta     em pé
  Corre Rasante  inclinada 11 graus para a frente

Determinística: mesmo código, mesma fonte. Saída em gerado/fontes/ (fora do git).
Uso: python design/fonte/gerar.py
Pede: fonttools, brotli, shapely.
"""

import math
from pathlib import Path

from fontTools.fontBuilder import FontBuilder
from fontTools.pens.ttGlyphPen import TTGlyphPen
from shapely.geometry import LineString, LinearRing, Polygon, box
from shapely.geometry.polygon import orient
from shapely.ops import unary_union

RAIZ = Path(__file__).resolve().parents[2]
SAIDA = RAIZ / "gerado" / "fontes"

UPM = 1000
CAPS = 700          # altura das maiúsculas
TRACO = 150         # espessura do traço
H = TRACO / 2
CH = 120            # tamanho da quina cortada
LADO = 48           # espaço de cada lado da letra
FORA = 60           # quanto a ponta passa do limite antes do corte reto


def letra(largura, tracos=(), aneis=(), solidos=(), cima=CAPS, baixo=0):
    """Engrossa os traços e corta tudo entre baixo e cima: as pontas ficam retas."""
    formas = []
    for t in tracos:
        formas.append(LineString(t).buffer(H, cap_style="flat", join_style="mitre", mitre_limit=4))
    for a in aneis:
        formas.append(LinearRing(a).buffer(H, cap_style="flat", join_style="mitre", mitre_limit=4))
    for s in solidos:
        formas.append(Polygon(s))
    forma = unary_union(formas).intersection(box(0, baixo, largura, cima))
    return largura, forma


def g(bw):
    """Linhas-guia de centro do traço para uma letra de largura bw."""
    return H, bw - H, H, CAPS - H, CAPS / 2  # esquerda, direita, base, topo, meio


def desenhar():
    G = {}
    c = CH
    top, bot = CAPS + FORA, -FORA

    def L_(bw):
        return g(bw)

    bw = 560
    l, r, b, t, m = L_(bw)
    G["A"] = letra(bw, [[(l, bot), (l, t - c), (l + c, t), (r - c, t), (r, t - c), (r, bot)], [(l, m - 30), (r, m - 30)]])
    G["B"] = letra(bw, aneis=[[(l, b), (l, t), (r - c, t), (r, t - c), (r, m + c * 0.6), (r - c * 0.6, m), (r, m - c * 0.6), (r, b + c), (r - c, b)]], tracos=[[(l, m), (r - c * 0.6, m)]])
    G["C"] = letra(bw, [[(bw + FORA, t), (l + c, t), (l, t - c), (l, b + c), (l + c, b), (bw + FORA, b)]])
    G["D"] = letra(bw, aneis=[[(l, b), (l, t), (r - c, t), (r, t - c), (r, b + c), (r - c, b)]])
    bw = 520
    l, r, b, t, m = L_(bw)
    G["E"] = letra(bw, [[(bw + FORA, t), (l, t), (l, b), (bw + FORA, b)], [(l, m), (bw - 50, m)]])
    G["F"] = letra(bw, [[(bw + FORA, t), (l, t), (l, bot)], [(l, m), (bw - 50, m)]])
    bw = 560
    l, r, b, t, m = L_(bw)
    G["G"] = letra(bw, [[(bw + FORA, t), (l + c, t), (l, t - c), (l, b + c), (l + c, b), (r, b), (r, m - 10), (bw * 0.5, m - 10)]])
    G["H"] = letra(bw, [[(l, bot), (l, top)], [(r, bot), (r, top)], [(l, m), (r, m)]])
    G["I"] = letra(TRACO, [[(H, bot), (H, top)]])
    G["J"] = letra(bw, [[(r, top), (r, b + c), (r - c, b), (-FORA, b)]])
    G["K"] = letra(bw, [[(l, bot), (l, top)], [(bw + 40, top), (l + 60, m), (bw + 40, bot)]])
    bw = 500
    l, r, b, t, m = L_(bw)
    G["L"] = letra(bw, [[(l, top), (l, b), (bw + FORA, b)]])
    bw = 700
    l, r, b, t, m = L_(bw)
    G["M"] = letra(bw, [[(l, bot), (l, t), (bw / 2, m - 40), (r, t), (r, bot)]])
    bw = 580
    l, r, b, t, m = L_(bw)
    G["N"] = letra(bw, [[(l, bot), (l, t), (r, b), (r, top)]])
    G["O"] = letra(bw, aneis=[[(l + c, t), (r - c, t), (r, t - c), (r, b + c), (r - c, b), (l + c, b), (l, b + c), (l, t - c)]])
    bw = 550
    l, r, b, t, m = L_(bw)
    bojo = [(l, m), (r - c * 0.7, m), (r, m + c * 0.7), (r, t - c), (r - c, t), (l, t), (l, bot)]
    G["P"] = letra(bw, [bojo])
    bw = 580
    l, r, b, t, m = L_(bw)
    G["Q"] = letra(bw, aneis=[[(l + c, t), (r - c, t), (r, t - c), (r, b + c), (r - c, b), (l + c, b), (l, b + c), (l, t - c)]], tracos=[[(bw * 0.52, b + 150), (bw + 80, -120)]])
    bw = 560
    l, r, b, t, m = L_(bw)
    bojo = [(l, m), (r - c * 0.7, m), (r, m + c * 0.7), (r, t - c), (r - c, t), (l, t), (l, bot)]
    G["R"] = letra(bw, [bojo, [(r - c * 0.7, m), (r, m - c * 0.7), (r, bot)]])
    # R de assinatura, para o logo: a perna passa da base como o risco do pixo.
    G["R.ss01"] = letra(bw + 120, [bojo, [(l + 110, m), (bw + 150, -170)]], baixo=-150)
    bw = 540
    l, r, b, t, m = L_(bw)
    G["S"] = letra(bw, [[(bw + FORA, t), (l + c, t), (l, t - c), (l, m + c * 0.5), (l + c * 0.5, m), (r - c * 0.5, m), (r, m - c * 0.5), (r, b + c), (r - c, b), (-FORA, b)]])
    bw = 540
    l, r, b, t, m = L_(bw)
    G["T"] = letra(bw, [[(-FORA, t), (bw + FORA, t)], [(bw / 2, t), (bw / 2, bot)]])
    bw = 570
    l, r, b, t, m = L_(bw)
    G["U"] = letra(bw, [[(l, top), (l, b + c), (l + c, b), (r - c, b), (r, b + c), (r, top)]])
    G["V"] = letra(bw, [[(l, top), (l, m + 60), (bw / 2, b - 20), (r, m + 60), (r, top)]])
    bw = 720
    l, r, b, t, m = L_(bw)
    G["W"] = letra(bw, [[(l, top), (l, b), (bw / 2, m + 40), (r, b), (r, top)]])
    bw = 580
    l, r, b, t, m = L_(bw)
    G["X"] = letra(bw, [[(l - 40, top), (r + 40, bot)], [(r + 40, top), (l - 40, bot)]])
    G["Y"] = letra(bw, [[(l, top), (l, m + c), (l + c, m), (r - c, m), (r, m + c), (r, top)], [(bw / 2, m), (bw / 2, bot)]])
    bw = 540
    l, r, b, t, m = L_(bw)
    G["Z"] = letra(bw, [[(-FORA, t), (r, t), (l, b), (bw + FORA, b)]])

    # Números: mesma régua. O zero leva um corte por dentro para não virar O.
    bw = 540
    l, r, b, t, m = L_(bw)
    anel0 = [(l + c, t), (r - c, t), (r, t - c), (r, b + c), (r - c, b), (l + c, b), (l, b + c), (l, t - c)]
    G["zero"] = letra(bw, aneis=[anel0], tracos=[[(l + 40, b + 150), (r - 40, t - 150)]])
    G["one"] = letra(360, [[(-40, t - 210), (360 - H - 40, t), (360 - H, t - 40), (360 - H, bot)]])
    G["two"] = letra(bw, [[(-FORA, t), (r - c, t), (r, t - c), (r, m + c * 0.5), (l, b), (bw + FORA, b)]])
    G["three"] = letra(bw, [[(-FORA, t), (r - c, t), (r, t - c), (r, m + c * 0.5), (r - c * 0.5, m), (l + 90, m)], [(r - c * 0.5, m), (r, m - c * 0.5), (r, b + c), (r - c, b), (-FORA, b)]])
    G["four"] = letra(bw, [[(l, top), (l, m - 20), (bw + FORA, m - 20)], [(r - 40, m + 150), (r - 40, bot)]])
    G["five"] = letra(bw, [[(bw + FORA, t), (l, t), (l, m + 20), (r - c, m + 20), (r, m + 20 - c), (r, b + c), (r - c, b), (-FORA, b)]])
    G["six"] = letra(bw, [[(bw + FORA, t), (l + c, t), (l, t - c), (l, b + c), (l + c, b), (r - c, b), (r, b + c), (r, m + 20 - c), (r - c, m + 20), (l, m + 20)]])
    G["seven"] = letra(bw, [[(-FORA, t), (r, t), (l + 70, bot)]])
    G["eight"] = letra(bw, aneis=[
        [(l + c * 0.6, t), (r - c * 0.6, t), (r, t - c * 0.6), (r, m + c * 0.4), (r - c * 0.4, m), (l + c * 0.4, m), (l, m + c * 0.4), (l, t - c * 0.6)],
        [(l + c * 0.4, m), (r - c * 0.4, m), (r, m - c * 0.4), (r, b + c), (r - c, b), (l + c, b), (l, b + c), (l, m - c * 0.4)]])
    G["nine"] = letra(bw, [[(-FORA, b), (r - c, b), (r, b + c), (r, t - c), (r - c, t), (l + c, t), (l, t - c), (l, m - 20 + c), (l + c, m - 20), (r, m - 20)]])

    # Pontuação e sinais
    q = TRACO
    G["period"] = letra(q, solidos=[[(0, 0), (q, 0), (q, q), (0, q)]])
    G["comma"] = letra(q, solidos=[[(0, 0), (q, 0), (q, q), (0, q)], [(q, 0), (q * 0.15, -150), (0, -150), (0, 0)]], baixo=-160)
    G["colon"] = letra(q, solidos=[[(0, 0), (q, 0), (q, q), (0, q)], [(0, 380), (q, 380), (q, 380 + q), (0, 380 + q)]])
    G["exclam"] = letra(q, [[(H, top), (H, 260)]], solidos=[[(0, 0), (q, 0), (q, q), (0, q)]])
    bw = 480
    l, r, b, t, m = L_(bw)
    G["question"] = letra(bw, [[(-FORA, t), (r - c, t), (r, t - c), (r, m + 80), (bw / 2, m - 20), (bw / 2, 260)]], solidos=[[(bw / 2 - H, 0), (bw / 2 + H, 0), (bw / 2 + H, q), (bw / 2 - H, q)]])
    G["periodcentered"] = letra(q, solidos=[[(0, 280), (q, 280), (q, 280 + q), (0, 280 + q)]])
    G["hyphen"] = letra(360, [[(-FORA, 300), (360 + FORA, 300)]])
    G["slash"] = letra(420, [[(-20, -80), (440, 780)]])
    G["quotesingle"] = letra(q, [[(H, top), (H, 480)]])
    bw = 540
    l, r, b, t, m = L_(bw)
    G["dollar"] = letra(bw, [[(bw + FORA, t), (l + c, t), (l, t - c), (l, m + c * 0.5), (l + c * 0.5, m), (r - c * 0.5, m), (r, m - c * 0.5), (r, b + c), (r - c, b), (-FORA, b)], [(bw / 2, -140), (bw / 2, CAPS + 140)]], cima=CAPS + 120, baixo=-120)
    G["percent"] = letra(600, [[(30, -40), (570, 740)]], solidos=[[(0, 520), (190, 520), (190, 700), (0, 700)], [(410, 0), (600, 0), (600, 180), (410, 180)]])
    G["plus"] = letra(500, [[(-FORA, 330), (500 + FORA, 330)], [(250, 80), (250, 580)]])

    # Acentos: traços curtos acima da letra, a mesma régua
    acentos = {
        "acute": [[(150, 780), (330, 930)]],
        "grave": [[(330, 780), (150, 930)]],
        "circumflex": [[(80, 780), (240, 920), (400, 780)]],
        "tilde": [[(60, 790), (180, 900), (300, 800), (420, 910)]],
    }
    bases = {"A": "A", "E": "E", "I": "I", "O": "O", "U": "U"}
    composicoes = {
        "Aacute": ("A", "acute"), "Agrave": ("A", "grave"), "Acircumflex": ("A", "circumflex"), "Atilde": ("A", "tilde"),
        "Eacute": ("E", "acute"), "Ecircumflex": ("E", "circumflex"), "Iacute": ("I", "acute"),
        "Oacute": ("O", "acute"), "Ocircumflex": ("O", "circumflex"), "Otilde": ("O", "tilde"), "Uacute": ("U", "acute"),
    }
    for nome, (base, ac) in composicoes.items():
        bwb, forma = G[base]
        dx = (bwb - 480) / 2
        marcas = [LineString([(x + dx, y) for x, y in tr]).buffer(H * 0.8, cap_style="flat", join_style="mitre", mitre_limit=4) for tr in acentos[ac]]
        marca = unary_union(marcas).intersection(box(-400, 770, bwb + 400, 960))
        G[nome] = (bwb, unary_union([forma, marca]))
    bwc, formac = G["C"]
    cedilha = LineString([(bwc / 2, 20), (bwc / 2, -110), (bwc / 2 - 130, -200)]).buffer(H * 0.7, cap_style="flat", join_style="mitre", mitre_limit=4)
    G["Ccedilla"] = (bwc, unary_union([formac, cedilha.intersection(box(-400, -230, bwc + 400, 20))]))
    G["space"] = (260, None)
    del bases
    return G


CMAP = {
    **{ord(ch): ch for ch in "ABCDEFGHIJKLMNOPQRSTUVWXYZ"},
    **{ord(ch.lower()): ch for ch in "ABCDEFGHIJKLMNOPQRSTUVWXYZ"},
    ord("0"): "zero", ord("1"): "one", ord("2"): "two", ord("3"): "three", ord("4"): "four",
    ord("5"): "five", ord("6"): "six", ord("7"): "seven", ord("8"): "eight", ord("9"): "nine",
    ord("."): "period", ord(","): "comma", ord(":"): "colon", ord("!"): "exclam", ord("?"): "question",
    ord("-"): "hyphen", ord("/"): "slash", ord("'"): "quotesingle", ord("$"): "dollar", ord("%"): "percent",
    ord("+"): "plus", 0xB7: "periodcentered", ord(" "): "space",
}
for maiuscula, nome in {"Á": "Aacute", "À": "Agrave", "Â": "Acircumflex", "Ã": "Atilde", "É": "Eacute", "Ê": "Ecircumflex",
                        "Í": "Iacute", "Ó": "Oacute", "Ô": "Ocircumflex", "Õ": "Otilde", "Ú": "Uacute", "Ç": "Ccedilla"}.items():
    CMAP[ord(maiuscula)] = nome
    CMAP[ord(maiuscula.lower())] = nome


def inclinar(forma, graus):
    if forma is None or graus == 0:
        return forma
    k = math.tan(math.radians(graus))
    from shapely import affinity
    return affinity.affine_transform(forma, [1, k, 0, 1, 0, 0])


def poligonos(forma):
    if forma is None or forma.is_empty:
        return []
    return list(forma.geoms) if hasattr(forma, "geoms") else [forma]


def contornos(forma, dx):
    """Contornos no sentido do TrueType: externo horário, furo anti-horário."""
    saida = []
    for p in poligonos(forma):
        p = orient(p.simplify(0.5), sign=-1.0)
        saida.append([(round(x + dx), round(y)) for x, y in list(p.exterior.coords)[:-1]])
        for furo in p.interiors:
            saida.append([(round(x + dx), round(y)) for x, y in list(furo.coords)[:-1]])
    return saida


def construir(face, graus):
    G = desenhar()
    ordem = [".notdef"] + sorted(G)
    fb = FontBuilder(UPM, isTTF=True)
    fb.setupGlyphOrder(ordem)
    fb.setupCharacterMap(CMAP)
    glifos, larguras = {}, {}
    for nome in ordem:
        pen = TTGlyphPen(None)
        if nome == ".notdef":
            for cont in [[(50, 0), (50, 700), (450, 700), (450, 0)], [(110, 60), (390, 60), (390, 640), (110, 640)]]:
                pen.moveTo(cont[0])
                for pt in cont[1:]:
                    pen.lineTo(pt)
                pen.closePath()
            glifos[nome], larguras[nome] = pen.glyph(), (500, 50)
            continue
        bw, forma = G[nome]
        forma = inclinar(forma, graus)
        # O T inclinado abre buraco dos lados: aperta o espaço dele.
        lado = 14 if nome == "T" else LADO
        for cont in contornos(forma, lado):
            pen.moveTo(cont[0])
            for pt in cont[1:]:
                pen.lineTo(pt)
            pen.closePath()
        glifo = pen.glyph()
        avanco = bw + 2 * lado if nome != "space" else bw
        glifos[nome] = glifo
        larguras[nome] = (avanco, lado)
    fb.setupGlyf(glifos)
    fb.setupHorizontalMetrics(larguras)
    fb.setupHorizontalHeader(ascent=950, descent=-250)
    familia = "Corre"
    fb.setupNameTable({
        "familyName": familia,
        "styleName": face,
        "uniqueFontIdentifier": f"DuCorre:{familia}-{face}:1.0",
        "fullName": f"{familia} {face}",
        "psName": f"{familia}-{face}",
        "version": "Version 1.000",
        "copyright": "Fonte do jogo Du Corre. Gerada por design/fonte/gerar.py.",
    })
    fb.setupOS2(sTypoAscender=950, sTypoDescender=-250, sTypoLineGap=0, usWinAscent=1000, usWinDescent=300,
                sCapHeight=CAPS, sxHeight=CAPS, usWeightClass=900, fsSelection=0x01 if graus else 0x40)
    fb.setupPost(italicAngle=-graus)
    fb.updateHead(macStyle=0x02 if graus else 0x00)
    SAIDA.mkdir(parents=True, exist_ok=True)
    base = SAIDA / f"corre-{face.lower()}"
    fb.save(f"{base}.ttf")
    fb.font.flavor = "woff2"
    fb.font.save(f"{base}.woff2")
    return base


if __name__ == "__main__":
    for face, graus in (("Reta", 0), ("Rasante", 11)):
        print(construir(face, graus))
