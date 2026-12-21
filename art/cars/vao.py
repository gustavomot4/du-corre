"""Composição e prova do menu Vão dos hatches 02 e 03."""

import math
from pathlib import Path
import random


def compose(folder: Path, wheels, lights):
    import numpy as np
    from PIL import Image, ImageDraw, ImageFilter

    output = folder / "vao"
    with Image.open(output / "raw.png") as raw:
        car = raw.crop(raw.getbbox())
        car.save(output / "car.png")

    # Mesma perspectiva e sementes nos dois estudos para isolar a mudança de carroceria.
    W, H = 1440, 900
    Y, X = np.ogrid[:H, :W]
    rng = random.Random(214)
    r = rng.randint
    noise = np.random.default_rng(392)
    cold, warm = (38, 108, 255), (255, 18, 52)
    floor = 546
    bg = np.zeros((H, W, 3)) + [7, 10, 17]

    def rgb(v):
        return np.uint8(np.clip(v, 0, 255))

    def glow(x, y, rx, ry, c, power=1):
        x1, x2 = max(0, int(x-rx*2.6)), min(W, int(x+rx*2.6+1))
        y1, y2 = max(0, int(y-ry*2.6)), min(H, int(y+ry*2.6+1))
        strength = np.exp(-((X[:, x1:x2]-x)/rx)**2 - ((Y[y1:y2]-y)/ry)**2)
        bg[y1:y2, x1:x2] += strength[..., None] * np.array(c) * power

    glow(1000, 420, 740, 380, cold, .54)
    im = Image.fromarray(rgb(bg))
    d = ImageDraw.Draw(im)
    lamps = []
    for layer in range(3):
        x = -41
        while x < W:
            w, y = r(44, 142), r(40+layer*95, 370+layer*58)
            color = tuple(int(t*(.33-.12*layer)+6) for t in im.getpixel((max(x, 0), min(y+80, 520))))
            d.rectangle((x, y, x+w, floor), color)
            d.rectangle((x+12, y-12, x+w-16, y), color)
            if r(0, 3) == 1:
                d.line((x+22, y-70, x+22, y), color, 2)
                lamps.append((x+22, y-70, (255, 18, 30), 2))
            for h in range(y+6, floor, 12+layer*4):
                for a in range(x+4, x+w-6, 10+layer*4):
                    if r(0, 9) > 2:
                        continue
                    tint = rng.choice([cold, (255, 192, 121), (175, 210, 250)])
                    d.rectangle((a, h, a+r(3, 8), h+r(2, 6)), tuple(int(t*r(18, 76)/100) for t in tint))
            x += w+r(-9, 32)

    # Torres de transmissão da Paulista, fiação e passarela.
    for x, top in [(884, 68), (933, 135), (396, 92)]:
        for z in range(0, 229, 12):
            w = 2+z//16
            d.line([(x-w, top+z), (x+w, top+z+12), (x+w, top+z), (x-w, top+z+12)], "#090e18", 2)
            if z % 60 == 0:
                lamps.append((x, top+z, (255, 30, 25), 2))
        d.line((x, top-53, x, top+15), "#090e18", 3)
        lamps.append((x, top-53, (255, 20, 10), 2))
    for x in range(10, W, 19):
        lamps.append((x, r(471, 520), rng.choice([warm, cold, (250, 205, 159)]), r(1, 4)))
    im = im.filter(ImageFilter.GaussianBlur(2.1))
    d = ImageDraw.Draw(im)
    for x, y, c, s in lamps:
        d.ellipse((x-s, y-s, x+s, y+s), c)
    for x in [1310, 652]:
        d.line((x, 121, x+5, 540), "#060910", 10)
        for h in [155, 187, 222]:
            d.line((x-26, h, x+28, h), "#060910", 5)
            for z in range(3):
                wire = [(t, h+z*6+75*math.sin((t-x)/660*math.pi)+.06*(t-x)) for t in range(-4, 1450, 4)]
                d.line(wire, "#0a0c12", r(1, 3))
    for x, y in [(1190, 164), (1003, 286), (834, 359)]:
        d.line([(x+68, 540), (x+68, y+25), (x+44, y), (x, y)], "#090c12", 5)
        d.line((x, y, x+29, y), "#fff1d5", 4)
        lamps.append((x+13, y, (192, 223, 255), 9))
    d.rectangle((0, 517, W, floor), "#10121d")
    d.line((0, 517, W, 517), "#60596a", 2)
    bg = np.array(im.filter(ImageFilter.GaussianBlur(1.1)), float)
    for x, y, c, s in lamps:
        glow(x, y, s*4, s*3, c, .39)
        if s == 9:
            glow(x, y, 110, 88, c, .34)
            glow(x, y, 143, 2, c, .52)
    glow(1230, 466, 523, 167, cold, .43)
    glow(535, 490, 228, 119, warm, .64)
    for x, c in [(493, warm), (1360, cold)]:
        glow(x, 482, 108, 7, c, 1)
        glow(x, 482, 15, 6, (250, 240, 246), 1)

    # Reflexos quebrados na lâmina de água.
    def ripple(data):
        h = len(data)
        dx = noise.normal(0, 1, (h, W))*4 + noise.normal(0, 1, (h, 1))*8
        dy = noise.normal(0, 1, (h, W))*9
        rows = np.clip(np.arange(h)[:, None]+dy, 0, h-1).astype(int)
        return data[rows, np.clip(X+dx, 0, W-1).astype(int)]

    bg[floor:] = ripple(bg[floor-1:2*floor-H-1:-1])*.52 + [7, 9, 14]
    for x, c in [(522, warm), (1290, cold)]:
        glow(x, 624, 68, 237, c, .45)
        glow(x, 637, 180, 204, c, .19)
    w, x, bottom = 850, 506, 744
    h = round(w*car.height/car.width)
    car = np.array(car.resize((w, h), Image.Resampling.LANCZOS), float)
    pix = car[:, :, :3]
    u = np.arange(w)[None, :]
    pix[:] = pix**1.22/255**.22
    pix[:] += np.exp(-((u-101)/174)**2)[..., None]*pix.mean(axis=2)[..., None]*[.81, -.08, .05]
    pix[:] += ((u/w)**2)[..., None]*pix.mean(axis=2)[..., None]*[-.13, .02, .51]
    alpha = car[:, :, 3:]/255
    reflection = np.zeros_like(bg)
    reflection[bottom-h:bottom, x:x+w] = pix*alpha
    bg[bottom-36:] += ripple(reflection[bottom-1:2*bottom-H-37:-1])*.24
    bg[floor:] *= np.maximum(.15, noise.normal(1, .32, (H-floor, W, 1)))
    bg *= 1-.91*np.exp(-((X-x-w/2)/(.55*w))**6-((Y-bottom+37)/58)**2)[..., None]
    for a, b in wheels:
        bg *= 1-.98*np.exp(-((X-x-w*a)/87)**2-((Y-bottom+h*(1-b))/14)**2)[..., None]
    region = bg[bottom-h:bottom, x:x+w]
    region[:] = region*(1-alpha)+alpha*pix
    for a, b in lights:
        glow(x+w*a, bottom-h+h*b, 56, 38, warm, .48)
        glow(x+w*a, bottom-h+h*b, 128, 2, warm, .23)
    shade = np.clip(X/550, 0, 1)**2
    bg = bg*(.06+.94*shade[..., None]) + np.array([6, 8, 14])*(1-shade[..., None])
    glow(116, 209, 175, 74, warm, .32)
    glow(531, 186, 158, 81, cold, .36)
    bg *= np.clip((915-Y)/166, .13, 1)[..., None]
    bg += noise.normal(0, 2.7, (H, W, 1))
    im = Image.fromarray(rgb(bg))
    d = ImageDraw.Draw(im, "RGBA")
    for _ in range(1650):
        a, b, length = r(0, W), r(0, H), r(3, 19)
        d.line((a, b, a-length*.28, b+length), (202, 220, 255, r(3, 28)))
    im.save(output / "street.webp", quality=94)


def capture(folder: Path):
    from playwright.sync_api import sync_playwright

    failures = []
    with sync_playwright() as pw:
        browser = pw.chromium.launch(channel="chrome", args=["--disable-gpu"])
        page = browser.new_page(viewport={"width": 1440, "height": 900})
        page.on("requestfailed", lambda request: failures.append(request.url))
        page.goto((folder / "a-vao.html").as_uri())
        page.evaluate("document.fonts.ready")
        if failures:
            raise RuntimeError(f"Falha ao carregar o menu Vão: {failures}")
        assert page.locator(":focus").inner_text() == "Bora"
        page.screenshot(path=folder / "vao/tela.png")
        page.keyboard.press("ArrowDown")
        assert page.locator(":focus").inner_text() == "Garagem"
        browser.close()
