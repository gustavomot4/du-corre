"""Prova geométrica da V08. Na raiz, use python art/cars/hatch-v3/fit.py."""

from hashlib import sha256
import json
import math
from pathlib import Path
import struct
import tomllib

import numpy as np


ROOT = Path(__file__).resolve().parents[3]
MODEL = ROOT / "generated/lab/hatch-road.glb"
SPEC = ROOT / "game/data/cars/hatch.toml"
REPORT = ROOT / "generated/lab/rounds/V08/encaixe.json"
PIVOTS = {
    "Wheel" + axle + side: np.array([x, 0.29, z])
    for axle, z in (("F", -1.245), ("R", 1.245))
    for side, x in (("L", -0.732), ("R", 0.732))
}
STEP_DEG = 0.5
RESERVE_MM = 3


def require(condition, message):
    if not condition:
        raise ValueError(message)


def read_glb(data):
    """Só o subconjunto estático, indexado e em metros do gerador do Hatch."""
    magic, version, size, length, kind = struct.unpack_from("<4sIII4s", data)
    require((magic, version, size, kind) == (b"glTF", 2, len(data), b"JSON"), "GLB inválido")
    doc = json.loads(data[20:20 + length])
    offset = 28 + length
    require(data[offset - 4:offset] == b"BIN\0", "Buffer binário ausente")

    def accessor(index, width):
        acc = doc["accessors"][index]
        view = doc["bufferViews"][acc["bufferView"]]
        require(not view.get("byteStride") and not view["buffer"] and "sparse" not in acc,
                "Os atributos precisam ser contíguos")
        dtype = {5121: "u1", 5123: "<u2", 5125: "<u4", 5126: "<f4"}[acc["componentType"]]
        start = offset + view.get("byteOffset", 0) + acc.get("byteOffset", 0)
        return np.frombuffer(data, dtype, width * acc["count"], start).reshape(-1, width)

    nodes = doc["nodes"]
    for node in nodes:
        require(not {"matrix", "scale", "rotation", "skin"}.intersection(node),
                f"Transformação inesperada em {node['name']}")
    roots = doc["scenes"][doc["scene"]]["nodes"]
    if len(roots) == 1:
        root = nodes[roots[0]]
        require("mesh" not in root and not any(root.get("translation", [])), "Raiz deslocada")
        roots = root["children"]
    require(len(roots) == 5 and {nodes[i]["name"] for i in roots} == {"Body", *PIVOTS},
            "Body e os quatro pivôs devem ser irmãos")

    groups = {}
    visited = set()
    calipers = {}
    for i in roots:
        node = nodes[i]
        name = node["name"]
        require("mesh" not in node, f"Malha fora dos filhos de {name}")
        center = np.array(node.get("translation", [0, 0, 0]), dtype=float)
        require(np.allclose(center, PIVOTS.get(name, 0), atol=1e-6, rtol=0), f"{name} fora de posição")
        parts = []
        labels = []
        for j in node["children"]:
            child = nodes[j]
            require(j not in visited and not child.get("children"), "Hierarquia inesperada")
            visited.add(j)
            translation = np.array(child.get("translation", [0, 0, 0]), dtype=float)
            caliper = child["name"].startswith("Caliper")
            if caliper:
                target = "Wheel" + child["name"].removeprefix("Caliper")
                require(name == "Body" and target in PIVOTS and target not in calipers,
                        f"Pinça inesperada em {name}")
                require(np.allclose(translation, PIVOTS[target], atol=1e-6, rtol=0),
                        f"Pinça fora do pivô em {target}")
                calipers[target] = []
                translation = translation - PIVOTS[target]
            for prim in doc["meshes"][child["mesh"]]["primitives"]:
                require(prim.get("mode", 4) == 4, "Primitiva sem triângulos")
                points = accessor(prim["attributes"]["POSITION"], 3) + translation
                faces = points[accessor(prim["indices"], 1).reshape(-1, 3)]
                require(np.isfinite(faces).all(), "Geometria não finita")
                material = doc["materials"][prim["material"]]["name"]
                require((material == "caliper") == caliper, "Pinça sem nó próprio")
                if caliper:
                    calipers[target].append(faces)
                else:
                    parts.append(faces)
                    labels.extend([material] * len(faces))
        groups[name] = center, np.concatenate(parts), np.array(labels)
    # As pinças acompanham curso e esterço. Incluí-las na envoltória de giro
    # também cobre sua posição fixa em torno de X, sem testar o interior do aro.
    require(calipers.keys() == PIVOTS.keys(), "Pinças incompletas")
    for target, parts in calipers.items():
        center, wheel, labels = groups[target]
        faces = np.concatenate(parts)
        groups[target] = center, np.concatenate((wheel, faces)), np.append(labels, ["caliper"] * len(faces))
    return groups


def slab_edges(faces, low, high):
    """Recorta triângulos em X, inclusive arestas novas nos dois planos de corte."""
    a, b = faces, faces[:, [1, 2, 0]]
    swap = a[:, :, 0] > b[:, :, 0]
    left = np.where(swap[..., None], b, a)
    right = np.where(swap[..., None], a, b)
    x0, x1 = left[:, :, 0], right[:, :, 0]
    span = np.where(x1 == x0, 1, x1 - x0)

    def cut(bound):
        return left + ((bound - x0) / span)[..., None] * (right - left)

    start, end = cut(low), cut(high)
    inside = (x0 <= high) & (x1 >= low)
    segments = [(np.where((x0 < low)[..., None], start, left)[inside],
                 np.where((x1 > high)[..., None], end, right)[inside],
                 np.nonzero(inside)[0])]
    # A convenção semiaberta conserva pares por triângulo, mesmo na tangência.
    for bound, points in ((low, start), (high, end)):
        crossing = (x0 < bound) & (bound <= x1)
        pair = points[crossing].reshape(-1, 2, 3)
        segments.append((pair[:, 0], pair[:, 1], np.nonzero(crossing)[0][::2]))
    return tuple(np.concatenate(items) for items in zip(*segments))


def first_touch(faces, low, high, radius, droop):
    """Primeiro curso vertical em que o cilindro de giro alcança uma face."""
    a, b, ids = slab_edges(faces, low, high)
    # Em YZ o primeiro contato minimiza y - sqrt(r²-z²) nas bordas da projeção.
    # Cada segmento admite o extremo analítico ou uma de suas pontas.
    def edge_min(sign):
        dy = sign * (b[:, 1] - a[:, 1])
        dz = b[:, 2] - a[:, 2]
        length = np.hypot(dy, dz)
        z = -radius * dy * np.sign(dz) / np.where(length > 0, length, 1)
        t = np.where(dz == 0, dy < 0, (z - a[:, 2]) / np.where(dz == 0, 1, dz))
        p = a + np.clip(t, 0, 1)[:, None] * (b - a)
        delta = radius**2 - p[:, 2]**2
        return np.where(delta >= 0, sign * p[:, 1] - np.sqrt(np.maximum(0, delta)), np.inf), p

    begin, points = edge_min(1)
    finish = np.full(len(faces), -np.inf)
    np.maximum.at(finish, ids, -edge_min(-1)[0])
    # No início da extensão a roda já pode estar acima de uma chapa inferior.
    valid = np.flatnonzero(np.isfinite(begin) & (finish[ids] >= -droop))
    if not len(valid):
        return math.inf, None, None
    k = valid[begin[valid].argmin()]
    return float(begin[k]), ids[k], points[k]


def ring_hit(faces, vertex, travel):
    """Em giro completo, um único vértice descreve um círculo em X constante."""
    a, b, ids = slab_edges(faces, vertex[0], vertex[0])
    a = a[:, 1:] - [travel, 0]
    b = b[:, 1:] - [travel, 0]
    delta = b - a
    den = (delta * delta).sum(1)
    t = np.clip(-(a * delta).sum(1) / np.where(den > 0, den, 1), 0, 1)
    nearest = np.linalg.norm(a + delta * t[:, None], axis=1)
    farthest = np.maximum(np.linalg.norm(a, axis=1), np.linalg.norm(b, axis=1))
    radius = np.linalg.norm(vertex[1:])
    return ids[(nearest <= radius) & (radius <= farthest)]


def profile(wheel):
    """Cilindros por faixa axial. O máximo da norma YZ ocorre num vértice do recorte."""
    xmin, xmax = wheel[:, :, 0].min(), wheel[:, :, 0].max()
    edges = np.linspace(xmin, xmax, 21)
    for low, high in zip(edges[:-1], edges[1:]):
        a, b, _ = slab_edges(wheel, low, high)
        if len(a):
            yield low, high, np.linalg.norm(np.vstack((a, b))[:, 1:], axis=1).max()


def measure(body, labels, group, axle, lock):
    center, wheel, materials = group
    tire = wheel[materials == "pneu"].reshape(-1, 3)
    radius = np.hypot(tire[:, 1], tire[:, 2])
    tread = tire[radius >= radius.max() - 1e-6]
    ring = tread[tread[:, 0].argmax()]
    angles = np.sort(np.arctan2(tread[:, 2], tread[:, 1]))
    gap = np.diff(angles, append=angles[0] + math.tau).max()
    lift = center[1] - (radius.max() - 1e-6) * math.cos(gap / 2)
    require(abs(radius.max() - center[1]) < 1e-6 and lift < 0.003, "Raio ou piso incorreto")
    require(abs(center[1] + wheel[:, :, 1].min()) < 1e-6, "Sem contato no repouso")
    require(np.max(np.linalg.norm(wheel[:, :, 1:], axis=2)) <= center[1] + 1e-6,
            "Peça saliente atravessa a pista ao girar")
    require(abs(tire[:, 0].min() + tire[:, 0].max()) < 1e-6, "Pneu fora do eixo")

    # VehicleSpec::wheels usa carga/mola, com mola = (carga/g) * omega².
    droop = 9.81 / (math.tau * axle["ride_frequency_hz"])**2
    bump = axle["bump_travel_m"]
    limit = lock if axle["steered"] else 0
    count = math.ceil(limit / STEP_DEG)
    step = limit / count if count else 0
    # Entre amostras de esterço qualquer ponto gira no máximo meio passo.
    # Dilatar cada faixa em X e no raio por essa corda cobre também o intervalo.
    reach = np.linalg.norm(wheel, axis=2).max()
    pad = 2 * reach * math.sin(math.radians(step) / 4)
    bands = list(profile(wheel))
    extent = max(math.hypot(max(abs(x0), abs(x1)) + pad, r + pad)
                 for x0, x1, r in bands) + 1e-6
    relative = body - center
    bounds = np.array([extent, extent + max(droop, bump, 0.08), extent])
    near = ((relative.min(1) <= bounds) & (relative.max(1) >= -bounds)).all(1)
    local, names = relative[near], labels[near]
    rows = []
    for deg in np.linspace(-limit, limit, 2 * count + 1):
        c, s = math.cos(math.radians(deg)), math.sin(math.radians(deg))
        basis = np.array([[c, 0, s], [0, 1, 0], [-s, 0, c]])
        faces = local @ basis
        lower, upper = faces.min(1), faces.max(1)
        best = math.inf
        for x0, x1, r in bands:
            low, high, r = x0 - pad, x1 + pad, r + pad
            keep = ((lower[:, 0] <= high) & (upper[:, 0] >= low)
                    & (lower[:, 2] <= r) & (upper[:, 2] >= -r)
                    & (lower[:, 1] <= best + r) & (upper[:, 1] >= -droop - r))
            start, index, point = first_touch(faces[keep], low, high, r, droop)
            if start < best:
                best = start
                material = str(names[keep][index])
                location = center + basis @ point
        require(math.isfinite(best), "Caixa de roda fora da área examinada")
        row = {
            "steer_deg": float(deg), "clear_below_mm": math.floor(best * 1e6) / 1000,
            "material": material, "point_mm": np.round(location * 1000, 3).tolist(),
        }
        if abs(deg) in (0, limit):
            hits = ring_hit(faces, ring, 0.08)
            row["confirmed_at_80_mm"] = sorted(set(names[hits].tolist()))
            start, index, _ = first_touch(faces, ring[0], ring[0], np.linalg.norm(ring[1:]), droop)
            if -droop <= start <= 0.08:
                row["ring_touch_mm"] = round(start * 1000, 3)
                row["ring_material"] = str(names[index])
        rows.append(row)

    worst = min(rows, key=lambda row: row["clear_below_mm"])
    safe = worst["clear_below_mm"]
    return {
        "center_m": center.tolist(), "radius_mm": round(radius.max() * 1000, 3),
        "rest_floor_mm": round((center[1] + wheel[:, :, 1].min()) * 1000, 3),
        "max_floor_gap_bound_mm": math.ceil(lift * 1e6) / 1000,
        "ring_vertex_mm": np.round(ring * 1000, 6).tolist(),
        "droop_mm": round(droop * 1000, 3), "bump_mm": bump * 1000,
        "steering_pad_mm": round(pad * 1000, 3), "step_deg": step, "samples": len(rows),
        "worst": worst, "straight_and_locks": [row for row in rows if abs(row["steer_deg"]) in (0, limit)],
        "recommended_bump_mm": max(0, min(bump * 1000, math.floor(safe - RESERVE_MM))),
    }


def main():
    data, config = MODEL.read_bytes(), SPEC.read_bytes()
    groups = read_glb(data)
    spec = tomllib.loads(config.decode("utf-8"))
    lock = spec["steering"]["max_angle_deg"]
    _, body, labels = groups["Body"]
    points = np.concatenate([(f + c).reshape(-1, 3) for c, f, _ in groups.values()])
    dimensions = np.ptp(points, axis=0)
    require(np.allclose(dimensions, [1.948, 1.631, 3.948], atol=0.01, rtol=0), "Escala do Hatch")
    report = {
        "model_sha256": sha256(data).hexdigest(),
        "spec_sha256": sha256(config).hexdigest(),
        "method": [
            "Centros do GLB, esterço e curso da ficha. Curso positivo para cima a partir do repouso.",
            "Giro completo em X antes do esterço em Y. Vinte cilindros por roda cobrem as faces móveis.",
            "As pinças seguem curso e esterço. Seu volume está incluído na roda. A folga interna do aro fica fora da prova.",
            "Cilindros dilatados pela corda de meio passo cobrem os ângulos entre amostras.",
            "clear_below_mm mede o limite conservador de compressão desde o repouso. A prova começa na extensão máxima.",
            "ring_touch_mm e confirmed_at_80_mm cruzam a trajetória circular de um vértice real com as faces do Body.",
            "O anel confirma contatos, mas isoladamente pode perder outros. Geometria rígida sem deformação ou dinâmica.",
        ],
        "dimensions_xyz_mm": np.round(dimensions * 1000, 3).tolist(),
        "track_mm": round((groups["WheelFR"][0][0] - groups["WheelFL"][0][0]) * 1000, 3),
        "wheelbase_mm": round((groups["WheelRL"][0][2] - groups["WheelFL"][0][2]) * 1000, 3),
        "lock_deg": lock, "reserve_mm": RESERVE_MM,
        "wheels": {},
    }
    wheels = report["wheels"]
    for name in PIVOTS:
        axle = spec["front" if name.startswith("WheelF") else "rear"]
        result = measure(body, labels, groups[name], axle, lock)
        x, y, z = result["center_m"]
        spec_center = [math.copysign(axle["half_track_m"], x), axle["radius_m"], axle["z_m"]]
        result["glb_minus_spec_mm"] = np.round((np.array([x, y, z]) - spec_center) * 1000, 3).tolist()
        wheels[name] = result
        clear = result["worst"]["clear_below_mm"]
        print(f"{name}  extensão {result['droop_mm']:.3f} mm  limite conservador {clear:.3f} mm"
              f"  esterço {result['worst']['steer_deg']:+.1f}°"
              f"  piso em repouso {result['rest_floor_mm']:.3f} mm")
    recommended = min(w["recommended_bump_mm"] for w in wheels.values())
    report["recommended_common_bump_mm"] = recommended
    hits = sum(bool(p["confirmed_at_80_mm"]) for w in wheels.values() for p in w["straight_and_locks"])
    report["confirmed_poses_at_80_mm"] = hits
    REPORT.parent.mkdir(parents=True, exist_ok=True)
    REPORT.write_text(json.dumps(report, indent=2, ensure_ascii=False, allow_nan=False) + "\n", encoding="utf-8")
    print(f"Contato confirmado em {hits} poses a 80 mm. Curso comum recomendado {recommended:g} mm.")
    require(recommended >= 48, "A ficha de ensaio da V08 requer 48 mm com reserva")


if __name__ == "__main__":
    main()
