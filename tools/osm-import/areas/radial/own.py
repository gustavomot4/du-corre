"""Escreve own.osm: gramados, praças e árvores que o OpenStreetMap não tem.

    python3 tools/osm-import/areas/radial/own.py

As posições são metros do mundo do jogo (x para leste, z para o sul), medidas em
imagens de satélite vistas só para conferir. Os números dos elementos são altos, para
não bater com os do mapa. Só usa a biblioteca padrão.
"""

import math
from pathlib import Path
import sys

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))
from extract import LAT, LON, scale  # noqa: E402

HERE = Path(__file__).resolve().parent
FIRST = 9_160_000_000


class Drawing:
    def __init__(self):
        self.next = FIRST
        self.nodes, self.ways = [], []

    def node(self, p, **tags):
        north, east = scale()
        lat, lon = LAT - p[1] / north, LON + p[0] / east
        self.next += 1
        body = "".join(f'<tag k="{k}" v="{v}"/>' for k, v in tags.items())
        self.nodes.append(f'<node id="{self.next}" lat="{lat:.7f}" lon="{lon:.7f}">{body}</node>')
        return self.next

    def area(self, points, **tags):
        ids = [self.node(p) for p in points]
        self.next += 1
        refs = "".join(f'<nd ref="{i}"/>' for i in [*ids, ids[0]])
        body = "".join(f'<tag k="{k}" v="{v}"/>' for k, v in tags.items())
        self.ways.append(f'<way id="{self.next}">{refs}{body}</way>')

    def lawn(self, *points):
        self.area(points, leisure="garden")

    def square(self, *points):
        self.area(points, place="square")

    def trees(self, *points):
        for p in points:
            self.node(p, natural="tree")

    def text(self):
        return "<osm>\n" + "\n".join(self.nodes + self.ways) + "\n</osm>\n"


def round_lawn(middle, a, b=None, sides=14):
    b = b or a
    turn = [k * math.tau / sides for k in range(sides)]
    return [(middle[0] + a * math.cos(t), middle[1] + b * math.sin(t)) for t in turn]


def palace(d):
    """Palácio das Indústrias: the gravel in front, its gardens and the big trees."""
    def at(x, y):  # Of the picture the garden was measured on.
        return (2890.7 + (x - 720) / 3.73, -1906 + (y - 406) / 3.73)

    d.square(at(385, 215), at(640, 95), at(880, 95), at(1010, 660), at(640, 690), at(395, 600), at(285, 500))
    d.lawn(at(445, 520), at(490, 485), at(548, 490), at(548, 575), at(500, 592), at(452, 570))
    d.lawn(*round_lawn(at(632, 512), 13.5, 13))
    d.lawn(at(480, 640), at(560, 625), at(640, 655), at(655, 735), at(500, 742))
    d.lawn(at(752, 585), at(812, 575), at(814, 690), at(760, 690))
    d.lawn(at(852, 590), at(905, 560), at(975, 625), at(960, 690), at(855, 690))
    d.lawn(at(870, 130), at(905, 130), at(925, 480), at(905, 490))
    d.trees(*[at(*p) for p in [
        (600, 480), (640, 470), (675, 500), (660, 545), (610, 545), (465, 535), (505, 575), (535, 520),
        (300, 260), (315, 310), (300, 370), (300, 430), (320, 470), (330, 540), (315, 600), (350, 660),
        (395, 600), (505, 650), (540, 690), (590, 660), (625, 700), (560, 640), (765, 640), (770, 682),
        (880, 662), (900, 640), (955, 650), (925, 600), (560, 90), (590, 120), (525, 110),
    ]])


if __name__ == "__main__":
    drawing = Drawing()
    palace(drawing)
    (HERE / "own.osm").write_text(drawing.text(), encoding="utf-8")
