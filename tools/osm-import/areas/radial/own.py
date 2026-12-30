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
        self.area(points, place="square", paving="slabs")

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


def photo(middle, metre):
    """Metres of the world from a satellite picture 1440 wide, 813 high, seen from above."""
    lat, lon = middle
    north, east = scale()
    c = ((lon - LON) * east, (LAT - lat) * north)
    return lambda x, y: (c[0] + (x - 720) / metre, c[1] + (y - 406) / metre)


def hostel(d):
    """Hospedaria dos Imigrantes: the round garden, the wood by the gate and the yard."""
    at = photo((-23.5495, -46.6124), 3.75)
    many = lambda *points: [at(*p) for p in points]  # noqa: E731
    d.square(*many((255, 330), (480, 235), (640, 120), (790, 245), (706, 262), (560, 345), (385, 440), (345, 345)))
    d.lawn(*round_lawn(at(533, 336), 10.5, sides=18))
    d.lawn(*many((375, 345), (430, 318), (475, 340), (482, 380), (430, 405), (390, 400)))
    d.lawn(*many((500, 225), (590, 165), (685, 190), (700, 235), (650, 262), (600, 280), (560, 262)))
    d.lawn(*many((775, 335), (800, 330), (900, 500), (880, 560), (850, 480)))
    d.lawn(*many((600, 650), (690, 600), (735, 590), (720, 640), (640, 720), (600, 780)))
    d.trees(*many(
        (560, 205), (590, 190), (620, 180), (650, 195), (675, 215), (640, 230), (605, 235), (570, 240), (530, 235),
        (655, 250), (690, 235), (400, 335), (450, 325), (440, 400), (395, 385),
        (790, 350), (815, 385), (840, 430), (860, 470), (880, 520), (870, 565), (745, 455), (770, 490),
        (620, 670), (660, 625), (690, 610), (640, 700), (610, 740), (900, 610), (915, 650),
    ))


def platina(d):
    """Platina 220: the open floor round the tower, with beds along the sidewalk."""
    at = photo((-23.5426, -46.5775), 3.75)
    many = lambda *points: [at(*p) for p in points]  # noqa: E731
    d.square(*many((592, 352), (868, 288), (930, 560), (650, 608)))
    d.lawn(*many((880, 420), (893, 418), (925, 545), (905, 549)))
    d.lawn(*many((665, 585), (740, 572), (742, 584), (668, 598)))
    d.trees(*many((890, 440), (900, 480), (912, 520), (690, 588), (725, 580), (870, 320), (640, 560), (625, 500)))


if __name__ == "__main__":
    drawing = Drawing()
    palace(drawing)
    hostel(drawing)
    platina(drawing)
    (HERE / "own.osm").write_text(drawing.text(), encoding="utf-8")
