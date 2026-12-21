"""Tratamento de cor das imagens de referência (D-032): brilho em volta das luzes (bloom), curva, tom e vinheta.

É o mesmo tipo de pós-processamento que o Godot aplica na tela (Environment: glow, ajustes, tonemap),
feito aqui em NumPy para comparar tratamentos sobre o mesmo render.

Uso, na raiz do projeto:  python art/blender/tratar.py
Entrada: generated/visual/raw/*.png (de cena.py). Saída: generated/visual/*.png e generated/visual/prancha.png.
"""
from pathlib import Path

import numpy as np
from PIL import Image, ImageDraw, ImageFilter, ImageFont

RAIZ = Path(__file__).resolve().parents[2]
BRUTO = RAIZ / 'generated/visual/raw'
SAIDA = RAIZ / 'generated/visual'

# Cada tratamento: brilho, contraste, saturação, tom das sombras e das luzes (RGB somado), exposição, vinheta.
TRATAMENTOS = {
    'natural': dict(bloom=.22, contraste=1.0, sat=1.0, sombra=(0, 0, 0), luz=(0, 0, 0), expo=0, vinheta=.12),
    'cinema': dict(bloom=.85, contraste=1.28, sat=1.28, sombra=(-.04, .015, .05), luz=(.06, .02, -.045), expo=.08, vinheta=.3),
    'sombrio': dict(bloom=.32, contraste=1.12, sat=.58, sombra=(-.015, 0, .04), luz=(-.03, 0, .035), expo=-.25, vinheta=.42),
}

# O que vai na prancha: (render, tratamento, título, legenda).
PRANCHA = [
    ('noite', 'natural', 'A: NOITE NATURAL', 'Realista e neutro: a cor de cada luz como ela é.'),
    ('noite', 'cinema', 'B: NOITE CINEMA', 'Mais contraste, sombra fria, luz quente e brilho forte nas luzes.'),
    ('noite', 'sombrio', 'C: NOITE SOMBRIA', 'Fria e dessaturada, puxada para a marca. A luz de rua só acende o que importa.'),
    ('tarde', 'natural', 'FIM DE TARDE', 'O mesmo mundo com o sol baixo. Mostra o dia dinâmico.'),
    ('garoa', 'natural', 'GAROA', 'Céu fechado, chão molhado, névoa. Mostra o clima dinâmico.'),
]


def linear(a):
    return np.power(a, 2.2)


def tela(a):
    return np.power(np.clip(a, 0, 1), 1 / 2.2)


def bloom(img, forca):
    lin = linear(img)
    luz = np.clip(lin - .55, 0, None) * 2.5
    base = Image.fromarray((np.clip(luz, 0, 1) * 255).astype(np.uint8))
    soma = np.zeros_like(lin)
    for raio, peso in ((6, .5), (18, .3), (48, .2)):
        soma += np.asarray(base.filter(ImageFilter.GaussianBlur(raio)), dtype=np.float32) / 255 * peso
    return tela(lin + soma * forca)


def tratar(img, t):
    a = bloom(img, t['bloom'])
    a = a * (2 ** t['expo'])
    # Curva em S em torno do meio-tom: contraste sem estourar as luzes.
    a = .5 + (a - .5) * t['contraste']
    cinza = a @ np.array([.2126, .7152, .0722], dtype=np.float32)
    a = cinza[..., None] + (a - cinza[..., None]) * t['sat']
    peso_luz = np.clip(cinza, 0, 1)[..., None]
    a = a + np.array(t['sombra']) * (1 - peso_luz) + np.array(t['luz']) * peso_luz
    h, w = cinza.shape
    y, x = np.ogrid[-1:1:h * 1j, -1:1:w * 1j]
    a = a * (1 - t['vinheta'] * np.clip((x ** 2 + y ** 2) / 2, 0, 1) ** 1.3)[..., None]
    return np.clip(a, 0, 1)


def fonte(nome, tamanho):
    for p in (RAIZ / 'generated/fonts' / nome, Path('C:/Windows/Fonts/segoeui.ttf'), Path('/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf')):
        if p.exists():
            return ImageFont.truetype(str(p), tamanho)
    return ImageFont.load_default()


def principal():
    feitos = {}
    for render, nome_t, *_ in PRANCHA:
        img = np.asarray(Image.open(BRUTO / f'{render}.png').convert('RGB'), dtype=np.float32) / 255
        out = (tratar(img, TRATAMENTOS[nome_t]) * 255 + .5).astype(np.uint8)
        arq = SAIDA / f'{render}-{nome_t}.png'
        Image.fromarray(out).save(arq)
        feitos[(render, nome_t)] = arq
    # Prancha: uma coluna, imagem larga e legenda embaixo, no fundo da noite da marca.
    larg, alt, leg, m = 1600, 900, 96, 40
    titulo, texto = fonte('dc-vao.ttf', 40), fonte('segoeui.ttf', 26)
    cab = 150
    prancha = Image.new('RGB', (larg + 2 * m, cab + len(PRANCHA) * (alt + leg + m)), (17, 20, 25))
    d = ImageDraw.Draw(prancha)
    d.text((m, 40), 'DU CORRE: QUAL VISUAL?', font=fonte('dc-vao.ttf', 56), fill=(228, 232, 239))
    d.text((m, 106), 'Mesma cena, renderizada em tempo real (EEVEE). A, B e C mudam só o tratamento de cor.', font=texto, fill=(157, 165, 177))
    y = cab
    for render, nome_t, tit, desc in PRANCHA:
        im = Image.open(feitos[(render, nome_t)]).resize((larg, alt), Image.LANCZOS)
        prancha.paste(im, (m, y))
        d.text((m, y + alt + 14), tit, font=titulo, fill=(228, 232, 239))
        d.text((m, y + alt + 60), desc, font=texto, fill=(157, 165, 177))
        y += alt + leg + m
    prancha.save(SAIDA / 'prancha.png')
    print('ok:', ', '.join(p.name for p in feitos.values()), 'e prancha.png')


if __name__ == '__main__':
    principal()
