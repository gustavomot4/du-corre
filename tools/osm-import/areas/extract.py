"""Recorta o OpenStreetMap de uma área e guarda em areas/<área>/map.osm.gz.

    python3 tools/osm-import/areas/extract.py ibirapuera arquivo.osm

Fica o que toca os blocos da área e mais 700 m em volta, com as linhas inteiras,
porque o gerador precisa ver as mesmas ruas dos dois lados de uma divisa.
Só usa a biblioteca padrão.
"""

import gzip
import math
from pathlib import Path
import sys
import tomllib
from xml.etree import ElementTree
from xml.sax.saxutils import quoteattr

HERE = Path(__file__).resolve().parent
LAT, LON = -23.5614, -46.6559
AROUND_M = 700.0
BLOCK_M = 256.0
# O gerador não lê nada disto, e pesa.
NOISE = ("addr:", "source", "note", "fixme", "created_by", "wiki", "contact:", "survey",
         "phone", "website", "email", "url", "image", "opening_hours", "payment:", "operator",
         "check_date", "name:", "old_name", "alt_name", "description", "ref:", "IBGE", "geosampa")


def scale():
    phi = math.radians(LAT)
    return (111_132.92 - 559.82 * math.cos(2 * phi) + 1.175 * math.cos(4 * phi),
            111_412.84 * math.cos(phi) - 93.5 * math.cos(3 * phi))


def tags(element):
    pairs = [(t.get("k"), t.get("v")) for t in element.iter("tag")]
    return sorted((k, v) for k, v in pairs if not k.startswith(NOISE))


def text(pairs):
    return "".join(f"<tag k={quoteattr(k)} v={quoteattr(v)}/>" for k, v in pairs)


def main(area, source):
    rows = tomllib.loads((HERE / area / "area.toml").read_text("utf8"))["rows"]
    blocks = {(x, z) for z, first, last in rows for x in range(first, last + 1)}
    per_lat, per_lon = scale()
    reach = math.ceil(AROUND_M / BLOCK_M)
    near = {(x + i, z + j) for x, z in blocks
            for i in range(-reach, reach + 1) for j in range(-reach, reach + 1)}
    nodes, ways, relations = {}, {}, {}
    for _, e in ElementTree.iterparse(source):
        if e.tag == "node":
            nodes[int(e.get("id"))] = (float(e.get("lat")), float(e.get("lon")), tags(e))
        elif e.tag == "way":
            ways[int(e.get("id"))] = ([int(n.get("ref")) for n in e.iter("nd")], tags(e))
        elif e.tag == "relation":
            members = [(m.get("type"), int(m.get("ref")), m.get("role")) for m in e.iter("member")]
            relations[int(e.get("id"))] = (members, tags(e))
        else:
            continue
        e.clear()

    def inside(node):
        lat, lon, _ = nodes[node]
        x, z = (lon - LON) * per_lon, (LAT - lat) * per_lat
        return (math.floor(x / BLOCK_M), math.floor(z / BLOCK_M)) in near

    kept = {i for i, (line, _) in ways.items() if any(n in nodes and inside(n) for n in line)}
    whole = {i: r for i, r in relations.items()
             if any(kind == "way" and ref in kept for kind, ref, _ in r[0])}
    kept |= {ref for members, _ in whole.values() for kind, ref, _ in members
             if kind == "way" and ref in ways}
    used = {n for i in kept for n in ways[i][0] if n in nodes}
    used |= {n for n, (_, _, t) in nodes.items() if t and inside(n)}
    out = ['<?xml version="1.0" encoding="UTF-8"?>', '<osm version="0.6">',
           "<note>© OpenStreetMap contributors, ODbL 1.0</note>"]
    for i in sorted(used):
        lat, lon, t = nodes[i]
        out.append(f'<node id="{i}" lat="{lat:.7f}" lon="{lon:.7f}">{text(t)}</node>')
    for i in sorted(kept):
        line, t = ways[i]
        refs = "".join(f'<nd ref="{n}"/>' for n in line if n in nodes)
        out.append(f'<way id="{i}">{refs}{text(t)}</way>')
    for i in sorted(whole):
        members, t = whole[i]
        refs = "".join(f'<member type="{kind}" ref="{ref}" role={quoteattr(role or "")}/>'
                       for kind, ref, role in members)
        out.append(f'<relation id="{i}">{refs}{text(t)}</relation>')
    out.append("</osm>\n")
    path = HERE / area / "map.osm.gz"
    path.write_bytes(gzip.compress("\n".join(out).encode("utf8"), 9, mtime=0))
    print(f"{path}: {len(used)} pontos, {len(kept)} linhas, {len(whole)} relações, "
          f"{path.stat().st_size / 1e6:.1f} MB")


if __name__ == "__main__":
    main(*sys.argv[1:3])
