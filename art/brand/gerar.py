"""Gera a marca Du Corre (direção Vão, D-029): a fonte própria, os logos, o símbolo e o ícone.

Veio de design/direcoes/teste-modelo-forte/typefaces.py e marks.py, só com a direção escolhida,
para que a marca não dependa da pasta de testes.

Identidade reservada (D-026): este gerador e o que ele produz não estão sob a GPL do código.

Uso, na raiz do projeto:  python design/marca/gerar.py
Precisa de: fontTools, brotli, shapely e Pillow. O ícone em PNG e ICO usa o Chrome instalado.

Saídas:
  design/marca/*.svg              logos e ícone, em curvas (versionados)
  gerado/fontes/dc-vao.ttf|woff2  a fonte Du Corre Vão (TTF para o Godot, WOFF2 para páginas)
  gerado/marca/icone-*.png, du-corre.ico   o ícone rasterizado, para o executável
"""
from pathlib import Path
import io
import os
import shutil
import string
import subprocess
import tempfile
import unicodedata

from fontTools.agl import UV2AGL
from fontTools.fontBuilder import FontBuilder
from fontTools.ttLib import TTFont
from fontTools.pens.ttGlyphPen import TTGlyphPen
from shapely import LineString, Polygon, box, union_all
from shapely.affinity import scale, skew, translate
from shapely.geometry.polygon import orient

RAIZ = Path(__file__).resolve().parents[2]
MARCA = RAIZ / 'design' / 'marca'
FONTES = RAIZ / 'gerado' / 'fontes'
SAIDA = RAIZ / 'gerado' / 'marca'

# Cores. Noite e dia saem do kit: paleta.mjs "#418aff" --tema escuro|claro (ver DESIGN.md).
TINTA_NOITE = '#e4e8ef'   # on-background da noite
TINTA_DIA = '#151b24'     # on-background do dia
AZUL_DIA = '#2770e3'      # primary do dia: a sombra deslocada do logo de dia
ICONE_FUNDO = '#10131a'
ICONE_D = '#6298ee'       # primary da noite
VERMELHO = '#ff3852'      # luz de lanterna e giroflex: só em luz e no risco do símbolo, nunca em texto
GIROFLEX_V, GIROFLEX_A = '#ff1136', '#176aff'

# Linha central de cada letra numa grade de 60 x 99 (pares "xxyy"; "/" separa traços).
# Desenhada em bloco reto, com cantos chanfrados: a letra é de placa e de painel, não de pincel.
CENTRO = {
    'A': '0099 3000 6099/1163 4963', 'B': '0099 0000 4500 6012 6036 4548 0048/4548 6060 6087 4599 0099',
    'C': '6015 4700 1400 0014 0085 1499 4799 6084', 'D': '0000 3700 6019 6080 3799 0099 0000',
    'E': '6000 0000 0099 6099/0049 4749', 'F': '6000 0000 0099/0049 4749',
    'G': '6015 4700 1400 0014 0085 1499 4799 6084 6053 3353',
    'H': '0000 0099/6000 6099/0048 6048', 'I': '1000 5000/3000 3099/1099 5099', 'J': '6000 6083 4599 1599 0084 0074',
    'K': '0000 0099/6000 0058/2536 6099', 'L': '0000 0099 6099', 'M': '0099 0000 3058 6000 6099', 'N': '0099 0000 6099 6000',
    'O': '1600 4400 6016 6083 4499 1699 0083 0016 1600', 'P': '0099 0000 4500 6015 6041 4556 0056',
    'Q': '1600 4400 6016 6083 4499 1699 0083 0016 1600/3673 6399', 'R': '0099 0000 4500 6014 6036 4352 0052/3052 6199',
    'S': '6010 4900 1200 0012 0037 1249 4850 6062 6087 4899 1299 0088', 'T': '0000 6000/3000 3099',
    'U': '0000 0082 1799 4399 6082 6000', 'V': '0000 3099 6000', 'W': '0000 1099 3043 5099 6000', 'X': '0000 6099/0099 6000',
    'Y': '0000 3051 6000/3051 3099', 'Z': '0000 6000 0099 6099',
    '0': '1500 4500 6015 6084 4599 1599 0084 0015 1500/0068 6031', '1': '0719 3000 3099/0499 5699',
    '2': '0015 1500 4500 6015 6039 0079 0099 6099', '3': '0000 6000 2945 4845 6058 6086 4799 1299 0089',
    '4': '4100 0066 6466/4800 4899', '5': '6000 0000 0046 4746 6060 6085 4699 0099',
    '6': '5400 2700 0028 0084 1599 4599 6084 6061 4546 0046', '7': '0000 6000 1799',
    '8': '1248 0036 0012 1200 4800 6012 6036 4848 1248 0060 0087 1299 4899 6087 6060 4848',
    '9': '0699 3399 6071 6015 4500 1500 0015 0038 1553 6053',
    '.': '3097 3099', ',': '3095 2599', ':': '3030 3032/3097 3099', ';': '3030 3032/3095 2599', '!': '3000 3064/3097 3099',
    '?': '0016 1500 4500 6015 6036 3055 3064/3097 3099', '-': '0750 5350', '+': '0050 6050/3018 3082', '=': '0030 6030/0070 6070',
    '/': '0099 6000', '(': '4500 2020 2079 4599', ')': '1500 4020 4079 1599', '[': '4500 1500 1599 4599', ']': '1500 4500 4599 1599',
    '"': '1200 1222/4800 4822', "'": '3000 3022', '%': '0099 6000/0005 0018/6081 6094', '#': '1700 1099/5000 4399/0030 6030/0070 6070',
    '_': '0099 6099', '&': '6061 2499 0099 0070 4825 4811 3700 1300 0012 0027 6099', '*': '3010 3068/0519 5559/0559 5519',
    '<': '5510 0550 5590', '>': '0510 5550 0590', '|': '3000 3099', '\\': '0000 6099',
    '@': '6049 6040 3540 3566 6066 6009 5000 1000 0010 0088 1099 6099', '^': '0530 3000 5530', '~': '0049 1538 4560 6049',
    '`': '1500 3520', '{': '4600 2400 2440 0649 2459 2499 4699', '}': '1400 3600 3640 5449 3659 3699 1499',
}
CENTRO['$'] = CENTRO['S']
ACENTOS = {'\u0301': [(20, -23), (43, -34)], '\u0300': [(17, -34), (40, -23)], '\u0302': [(9, -23), (30, -35), (51, -23)],
           '\u0303': [(5, -24), (17, -32), (42, -23), (55, -31)], '\u0308': [(12, -28), (12, -27)],
           '\u0327': [(31, 100), (38, 116), (18, 124)]}


def poligono(s):
    return Polygon([tuple(map(float, p.split(','))) for p in s.split()])


# As letras do nome têm desenho próprio, mais pesado: são as que aparecem no logo.
BLOCOS = {
    'D': poligono('-12,-12 45,-12 72,10 72,89 45,111 -12,111') - poligono('15,11 35,11 45,20 45,79 35,88 15,88'),
    'U': poligono('-12,-12 15,-12 15,81 22,88 39,88 45,81 45,-12 72,-12 72,92 50,111 9,111 -12,92'),
    'C': poligono('72,32 45,32 45,17 39,11 21,11 15,17 15,82 21,88 39,88 45,82 45,66 72,66 72,92 50,111 10,111 -12,92 -12,7 10,-12 50,-12 72,7'),
    'O': poligono('-12,7 10,-12 50,-12 72,7 72,92 50,111 10,111 -12,92') - poligono('15,17 21,11 39,11 45,17 45,82 39,88 21,88 15,82'),
    'R': poligono('-12,-12 51,-12 72,6 72,44 55,58 77,111 47,111 28,64 15,64 15,111 -12,111') - poligono('15,11 38,11 45,17 45,35 38,41 15,41'),
    'E': poligono('-12,-12 72,-12 72,11 15,11 15,37 61,37 61,60 15,60 15,88 72,88 72,111 -12,111'),
}


def letra(c):
    if c == ' ':
        return Polygon()
    base, *marca = unicodedata.normalize('NFD', c.upper())
    if base in BLOCOS:
        partes = [BLOCOS[base]]
    else:
        partes = [LineString([(int(t[:2]), int(t[2:])) for t in traco.split()]).buffer(10, cap_style=3, join_style=2, mitre_limit=1.4)
                  for traco in CENTRO[base].split('/')]
    if base == '$':
        partes.append(box(25, -23, 35, 122))
    if base in ',;':
        partes.append(poligono('21,94 39,98 20,122 14,119'))
    if marca:
        partes.append(LineString(ACENTOS[marca[0]]).buffer(6))
        if marca[0] == '\u0308':
            partes.append(box(42, -34, 54, -22))
    # Condensada: 79 % da largura, para caber o nome inteiro numa linha.
    return scale(union_all(partes).simplify(.23), .79, 1, origin=(0, 0))


def aneis(s):
    for p in getattr(s, 'geoms', [s]):
        if p.is_empty:
            continue
        p = orient(p, 1)
        for r in [p.exterior, *p.interiors]:
            yield list(r.coords)[:-1]


def fonte():
    chars = string.printable[:95] + 'ÁÀÂÃÉÊÍÓÔÕÚÜÇáàâãéêíóôõúüç'
    glifos, metricas, cmap = {}, {}, {}
    for c in ' ' + chars:
        nome = UV2AGL.get(ord(c), 'uni%04X' % ord(c))
        cmap[ord(c)] = nome
        s = letra(c)
        caneta = TTGlyphPen(None)
        largura = 50
        if not s.is_empty:
            a, _, x, _ = s.bounds
            largura = 90 if c.isdigit() else x - a + 14  # números tabulares, para o saldo não pular
            for anel in aneis(s):
                pts = [(round((u - (x + a) / 2 + largura / 2) * 6), round((111 - v) * 6)) for u, v in anel]
                caneta.moveTo(pts[0])
                for p in pts[1:]:
                    caneta.lineTo(p)
                caneta.closePath()
            metricas[nome] = (round(largura * 6), round((largura - x + a) * 3))
        else:
            metricas[nome] = (round(largura * 6), 0)
        glifos[nome] = caneta.glyph()
    glifos['.notdef'], metricas['.notdef'] = glifos['question'], metricas['question']
    fb = FontBuilder(1000, isTTF=True)
    fb.setupGlyphOrder(['.notdef'] + list(cmap.values()))
    fb.setupCharacterMap(cmap)
    fb.setupGlyf(glifos)
    fb.setupHorizontalMetrics(metricas)
    fb.setupHorizontalHeader(ascent=940, descent=-160)
    fb.setupNameTable(dict(familyName='Du Corre Vao', styleName='Regular', psName='DuCorre-Vao',
                           uniqueFontIdentifier='DuCorre-Vao-1', fullName='Du Corre Vao'))
    fb.setupOS2(sTypoAscender=940, sTypoDescender=-160, usWinAscent=940, usWinDescent=160)
    fb.setupPost()
    fb.font.recalcTimestamp = False
    fb.font['head'].created = fb.font['head'].modified = 3800000000  # data fixa: mesma entrada, mesmo arquivo
    FONTES.mkdir(parents=True, exist_ok=True)
    for ext in ('ttf', 'woff2'):
        arq = FONTES / f'dc-vao.{ext}'
        fb.font.flavor = None if ext == 'ttf' else ext
        fb.save(arq)
        falta = set(map(ord, chars)) - TTFont(arq).getBestCmap().keys()
        if falta:
            raise SystemExit(f'{arq.name} sem {sorted(falta)}')


def nome():
    """DU CORRE em uma linha, inclinado 6 graus para a frente."""
    partes, x = [], 0
    for c in 'DU CORRE':
        if c == ' ':
            x += 21
            continue
        s = letra(c)
        a, _, r, _ = s.bounds
        partes.append(translate(s, x - a, 0))
        x += r - a + 10
    return skew(union_all(partes), xs=-6, origin=(0, 110))


def caminho(s):
    return ''.join('M' + ' '.join(f'{x:.2f},{y:.2f}' for x, y in r) + 'Z' for r in aneis(s))


def svg(vb, corpo, titulo):
    return (f'<svg xmlns="http://www.w3.org/2000/svg" viewBox="{vb}" role="img" aria-labelledby="t">'
            f'<title id="t">{titulo}</title>{corpo}</svg>\n')


def logos():
    s = nome()
    a, b, r, y = s.bounds
    m = 6
    vb = f'{a - m:.2f} {b - m:.2f} {r - a + 2 * m:.2f} {y - b + 2 * m:.2f}'
    d = caminho(s)
    arquivos = {
        # Uma cor: servem em tamanho pequeno, em alto contraste e em carimbo.
        'logo-negativo.svg': f'<path fill="{TINTA_NOITE}" d="{d}"/>',
        'logo-positivo.svg': f'<path fill="{TINTA_DIA}" d="{d}"/>',
        # Dia, o corre: tinta escura com a sombra azul deslocada.
        'logo-dia.svg': f'<path d="{d}" fill="{AZUL_DIA}" transform="translate(4 3)"/><path fill="{TINTA_DIA}" d="{d}"/>',
        # Noite: a letra some no escuro e o contorno pega a luz do giroflex, vermelho de um lado e azul do outro.
        'logo-noite.svg': f'''<defs><linearGradient id="borda"><stop stop-color="#ff2149"/><stop offset=".22" stop-color="#ff7a82"/><stop offset=".47" stop-color="#545773"/><stop offset=".66" stop-color="#83d4ff"/><stop offset="1" stop-color="#1f63ff"/></linearGradient>
<linearGradient id="corpo" x2="0" y2="1"><stop stop-color="#424e6a"/><stop offset=".36" stop-color="#161927"/><stop offset=".76" stop-color="#080d1b"/><stop offset="1" stop-color="#293455"/></linearGradient></defs>
<path d="{d}" fill="{GIROFLEX_V}" transform="translate(-3 1)"/><path d="{d}" fill="{GIROFLEX_A}" transform="translate(3 -1)"/><path d="{d}" fill="url(#corpo)" stroke="url(#borda)" stroke-width="2.8"/>''',
    }
    for arq, corpo in arquivos.items():
        (MARCA / arq).write_text(svg(vb, corpo, 'Du Corre'), encoding='utf8')

    # Símbolo: o D com o risco de luz que corta da esquerda. Grade de 16 px, pensado para 16 px de verdade.
    D = 'M4 3H10L14 6V10L10 13H4V9H6V11H9L11 9V7L9 5H3Z'
    RISCO = 'M2 6H8L7 8H2Z'
    (MARCA / 'simbolo.svg').write_text(svg('0 0 16 16', f'<path fill="{TINTA_DIA}" d="{D}"/><path fill="{TINTA_DIA}" d="{RISCO}"/>', 'Du Corre'), encoding='utf8')
    (MARCA / 'simbolo-negativo.svg').write_text(svg('0 0 16 16', f'<path fill="{TINTA_NOITE}" d="{D}"/><path fill="{TINTA_NOITE}" d="{RISCO}"/>', 'Du Corre'), encoding='utf8')
    # Ícone do aplicativo: o fundo quadrado é do sistema (barra de tarefas, atalho), não do logo (G17).
    (MARCA / 'icone.svg').write_text(svg('0 0 16 16', f'<rect width="16" height="16" fill="{ICONE_FUNDO}"/><path fill="{ICONE_D}" d="{D}"/><path fill="{VERMELHO}" d="{RISCO}"/>', 'Du Corre'), encoding='utf8')


def chrome():
    for p in (os.environ.get('CHROME'), r'C:\Program Files\Google\Chrome\Application\chrome.exe',
              '/Applications/Google Chrome.app/Contents/MacOS/Google Chrome', shutil.which('google-chrome'), shutil.which('chromium')):
        if p and Path(p).exists():
            return p
    return None


def icone_raster():
    from PIL import Image
    exe = chrome()
    if not exe:
        print('Chrome não encontrado (defina CHROME): pulei o PNG e o ICO do ícone.')
        return
    SAIDA.mkdir(parents=True, exist_ok=True)
    with tempfile.TemporaryDirectory() as tmp:
        pagina = Path(tmp) / 'icone.html'
        pagina.write_text(f'<html><body style="margin:0"><img src="{(MARCA / "icone.svg").as_uri()}" width="1024" height="1024" '
                          'style="display:block;image-rendering:pixelated"></body></html>', encoding='utf8')
        png = Path(tmp) / 'icone.png'
        subprocess.run([exe, '--headless=new', f'--user-data-dir={Path(tmp) / "perfil"}', '--allow-file-access-from-files',
                        '--hide-scrollbars', '--window-size=1024,1024', f'--screenshot={png}', pagina.as_uri()],
                       check=True, capture_output=True)
        grande = Image.open(png).convert('RGBA').crop((0, 0, 1024, 1024))
    for lado in (16, 32, 48, 256, 512, 1024):
        # A grade é de 16: múltiplos exatos, com NEAREST, mantêm os pixels nítidos em cada tamanho.
        grande.resize((lado, lado), Image.NEAREST).save(SAIDA / f'icone-{lado}.png')
    grande.save(SAIDA / 'du-corre.ico', sizes=[(z, z) for z in (16, 24, 32, 48, 64, 128, 256)])


if __name__ == '__main__':
    fonte()
    logos()
    icone_raster()
    print('ok: design/marca/*.svg, gerado/fontes/dc-vao.*, gerado/marca/')
