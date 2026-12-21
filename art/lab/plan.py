"""Desenha a planta local da V03 com os volumes e contatos medidos pelo Godot."""
import json
from pathlib import Path
from xml.sax.saxutils import escape


def draw(folder: Path):
    data = json.loads((folder / "medidas.json").read_text(encoding="utf8"))
    paper, ink, secondary, line = "#10191e", "#eff4ee", "#aebfc5", "#34474e"
    mint, amber, concrete = "#81efd2", "#ffbf68", "#687980"
    svg = [
        '<svg xmlns="http://www.w3.org/2000/svg" width="1440" height="1120" viewBox="0 0 1440 1120">',
        '<title>Du Corre · Planta do quarteirão da Noite Paulista</title>',
        '<defs><pattern id="grid" patternUnits="userSpaceOnUse" width="16" height="16">',
        '<path d="M16 0H0V16" stroke="#bfd7de" stroke-opacity=".09" fill="none"/></pattern>',
        '<clipPath id="frame"><rect x="64" y="160" width="752" height="848"/></clipPath></defs>',
        f'<rect width="1440" height="1120" fill="{paper}"/>',
        '<g font-family="system-ui, sans-serif">',
    ]
    add = svg.append

    def text(x, y, value, size=17, color=ink, weight=400, anchor="start"):
        add(f'<text x="{x}" y="{y}" font-size="{size}" font-weight="{weight}" fill="{color}" '
            f'text-anchor="{anchor}">{escape(value)}</text>')

    def path(d, stroke=line, width=1, fill="none"):
        add(f'<path d="{d}" fill="{fill}" stroke="{stroke}" stroke-width="{width}"/>')

    def box(x, z, width, depth, color):
        add(f'<rect x="{x-width/2}" y="{z-depth/2}" width="{width}" height="{depth}" fill="{color}"/>')

    def label(x, z, value, color=ink):
        text(440 + x*16, 928 + z*16, value, 15, color, 600, "middle")

    text(64, 58, "DU CORRE     /     NOITE PAULISTA", 17, mint, 700)
    text(62, 113, "Quarteirão da padaria", 44, ink, 650)
    text(1376, 57, "V03     /     ESTUDO DE ESCALA", 17, secondary, 650, "end")
    text(1376, 110, "Metros   ·   Y para cima   ·   tráfego no sentido −Z", 19, ink, 450, "end")
    path("M64 136H1376")
    add('<g clip-path="url(#frame)">')
    add('<rect x="64" y="160" width="752" height="848" fill="#26353b"/>')
    add('<g transform="translate(440 920) scale(16)">')
    for side in (-1, 1):
        for end in (-1, 1):
            add(f'<g transform="translate(0 -30) scale({side} {end})">')
            path("M7 50V8A2 2 0 0 1 9 6H30V10H11.65V50Z", concrete, 0, concrete)
            path("M7 50V8A2 2 0 0 1 9 6H30", "#c3cfd0", .15)
            for turn in ("", "matrix(0 1 1 0 1 -1)"):
                add(f'<g transform="{turn}">')
                path("M7 8L9 8.3V9.7L7 10Z", mint, .04, "#466d6b")
                box(7.55, 9, .3, 1.4, amber)
                add("</g>")
            add("</g>")
        for i in range(-6, 6):
            box(10*side, -29.5+i, 3.3, .55, "#bccacb")
        for i in range(-7, 7):
            box(.5+i, -30+9*side, .55, 3.3, "#bccacb")
        for x in ((0, 3.5) if side == 1 else (-3.5,)):
            for i in (-46, -16, -8, 0):
                box(x, i, .09, 3.6, "#7a9096")
        for z in ((3, -18, -41.6) if side > 0 else (-6, -18.8)):
            box(7.48*side, z, .25, .25, ink)
        box(8.66*side, -23.8, .25, .25, ink)
        box(side*17, -23.45, .25, .25, ink)
        path(f"M{14*side} -36v12", mint, .05)
        add(f'<g transform="translate(0 -30) scale({side} 1)">')
        route = "M4.85 11.5V8A4.15 4.15 0 0 1 9 3.85H12.5m-.5 -.24.5 .24-.5 .24"
        path(route, paper, .24)
        path(route, mint, .11)
        add("</g>")
        z = -2 if side == 1 else -14
        add(f'<g transform="translate(0 {z}) scale({side} 1)">')
        path("M7 -2.2L9 -1.6H10.32V1.6H9L7 2.2Z", amber, .075, "#736355")
        box(10.4, 0, .2, 3.6, amber)
        add("</g>")
    for x, z, w, d, _ in data["lots_xzwdh"]:
        box(x, z, w, d-.04, paper)
    box(10.2, -11, 2.3, 6.5, "#885137")
    box(9.08, -11, .13, 6.5, amber)
    for x, z in [(-8, -5), (-8, -17.25), (8, -19), (-8, -41.85), (8, -43)]:
        add(f'<circle cx="{x}" cy="{z}" r=".34" fill="#273f39" stroke="#98bf95" stroke-width=".08"/>')
    for x, z, _ in data["tires_xzy"]:
        add(f'<circle cx="{x}" cy="{z}" r=".18" fill="{amber}"/>')
    add('</g><rect x="64" y="160" width="752" height="848" fill="url(#grid)"/>')
    for x, z, name in [(16.3, -2, "GARAGEM  01"), (-16.3, -14, "GARAGEM  02"), (16.3, -11, "PADARIA")]:
        label(x, z, name, amber)
    label(1.75, 3.3, "HATCH")
    label(-19.8, -30.45, "←  1,5 %", mint)
    label(18.7, -30.45, "1,5 %  →", mint)
    label(0, -30.45, "Z −30")
    label(0, -6.5, "14,00 m")
    label(-19.8, -27.9, "12,00 m")
    path("M328 830V810m224 20V810M328 822H402M478 822H552M193 344H173m20 192H173M183 344V536", ink, 1.3)
    path("M118 258V194l-7 12m7 -12 7 12M118 258H182l-12 -7m12 7-12 7", mint, 1.6)
    text(139, 206, "−Z", 16, mint, 600)
    text(191, 264, "+X", 16, mint, 600)
    add("</g>")
    path("M64 160H816V1008H64Z")
    path("M64 1048h80m80 0h80", mint, 7)
    path("M144 1048h80", line, 7)
    for x, t in [(64, "0"), (144, "5"), (224, "10"), (304, "15 m")]:
        text(x, 1080, t, 16, secondary)
    text(816, 1054, "Traço verde   /   percurso da câmera C", 17, mint, 500, "end")
    for y, n, title in [(187, "01", "Esquina"), (495, "02", "Acessos"), (790, "03", "Perfil da transversal")]:
        text(880, y, n, 16, mint, 700)
        text(924, y, title, 28, ink, 650)

    def row(y, name, value):
        text(880, y, name, 17, secondary)
        text(1376, y, value, 17, ink, 550, "end")
        path(f"M880 {y+16}H1376")

    for y, name, value in [
        (237, "Raio da guia", "2,00 m"),
        (284, "Seção da guia", "16 × 14 cm"),
        (331, "Travessia pintada", "3,30 m"),
        (378, "Rebaixo livre", "1,40 m + abas de 0,30 m"),
        (425, "Piso de alerta", "1,40 × 0,30 m"),
        (543, "Garagem 01", "X +7   /   Z −2"),
        (590, "Garagem 02", "X −7   /   Z −14"),
        (637, "Vão de entrada", "3,20 m + abas de 0,60 m"),
        (684, "Recuo até a vitrine", "2,11 m"),
    ]:
        row(y, name, value)
    path("M882 855H1029L1376 934V959H882Z", "none", 0, "#25383d")
    path("M882 855H1029L1376 934", mint, 3)
    path("M1029 855V959M882 959H1376")
    text(880, 837, "Y 0,000", 16, ink, 600)
    text(1376, 906, "−0,495 m", 16, ink, 600, "end")
    for x, t, a in [(880, "0", "start"), (1029, "14 m", "middle"), (1376, "47 m", "end")]:
        text(x, 987, t, 16, secondary, 400, a)
    text(880, 1023, "Corte em |X|   ·   altura ampliada 15 vezes", 16, secondary)
    text(880, 1063, "Pontos âmbar   /   pneus dentro do recorte", 17, amber, 500)
    add("</g></svg>")
    output = folder / "planta.svg"
    output.write_text("\n".join(svg) + "\n", encoding="utf8")
    print("Planta", output)


if __name__ == "__main__":
    draw(Path(__file__).resolve().parents[2] / "generated/lab/rounds/V03")
