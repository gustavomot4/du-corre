// O que todo carro tem e muda pouco de um para o outro: roda, caixa de roda,
// chapa escura por trás das frestas, óptica dos faróis, retrovisor e limpador.
// E o carro inteiro, com o nome que o jogo espera de cada peça, gravado em GLB.

const fs = require("node:fs")
const path = require("node:path")
const { add, sub, scale, dot, cross, unit, lerp, clamp, smooth, range, span, Soup, roundedBox, lathe, tube } = require("../hatch-v3/shapes.cjs")
const { Mesh, flipped, sweep, eye, VIEWS, dense } = require("./skin.cjs")
const { fill, inside } = require("./weave.cjs")
const { toGLB, build } = require("../hatch-v3/hatch.js")

const PALETTE = {
  ...build("basico").materials,
  serigrafia: { color: "#050607", metalness: 0, roughness: .07 },
  // Adesivo de fábrica. Tem nome próprio porque a oficina troca a cor dele.
  faixa: { color: "#050607", metalness: 0, roughness: .07 },
  // Cromado de enfeite. O `cromado` da frente é o fundo do farol, e acende com ele.
  friso: { color: "#d9dcdf", metalness: 1, roughness: .16 },
  saia: { color: "#8d9095", metalness: .6, roughness: .38 },
  refletor: { color: "#8d1118", metalness: .1, roughness: .2 },
  aluminio: { color: "#aeb4ba", metalness: .9, roughness: .3 },
  plastico: { color: "#6f747d", metalness: 0, roughness: .52 },
  // Para-choque de popular, sem pintura.
  plasticoEscuro: { color: "#2a2c2f", metalness: 0, roughness: .56 },
  // Por dentro da caçamba: a tinta do carro, sem o adesivo do lado.
  cacamba: { color: "#a3141c", metalness: .3, roughness: .4 },
  madeira: { color: "#a8692f", metalness: 0, roughness: .5 },
  tintaSol: { color: "#f3b51f", metalness: 0, roughness: .3 },
  tintaTarde: { color: "#ee7a1c", metalness: 0, roughness: .3 },
  tintaNoite: { color: "#dc3a26", metalness: 0, roughness: .3 },
}

// Medidas que a física também usa: saem da ficha do jogo, para não haver duas.
function sheet(id) {
  const text = fs.readFileSync(path.resolve(__dirname, `../../../game/data/cars/${id}.toml`), "utf8")
  const read = (axle, key) => {
    const block = text.split(`[${axle}]`)[1].split(/\n\[/)[0]
    return Number(block.match(new RegExp(`^${key}\\s*=\\s*(-?[\\d.]+)`, "m"))[1])
  }
  const axle = name => ({ x: read(name, "half_track_m"), z: read(name, "z_m"), r: read(name, "radius_m") })
  return { front: axle("front"), rear: axle("rear") }
}

class Car {
  constructor(id, wheels) {
    this.id = id
    this.wheels = wheels
    // As cores da PALETTE que neste carro são outras.
    this.colors = {}
    // Malhas por grupo: `Body`, `WheelFL`… e, dentro, por material e etiqueta.
    this.groups = new Map([["Body", new Map()]])
    this.pivots = {
      Body: [0, 0, 0],
      WheelFL: [-wheels.front.x, wheels.front.r, wheels.front.z], WheelFR: [wheels.front.x, wheels.front.r, wheels.front.z],
      WheelRL: [-wheels.rear.x, wheels.rear.r, wheels.rear.z], WheelRR: [wheels.rear.x, wheels.rear.r, wheels.rear.z],
    }
    this.points = {}
    this.leans = {}
    this.extras = {}
  }
  mesh(name, group = "Body") {
    if (!this.groups.has(group)) this.groups.set(group, new Map())
    const parts = this.groups.get(group)
    if (!parts.has(name)) parts.set(name, new Mesh())
    return parts.get(name)
  }
  put(name, mesh, group) { this.mesh(name, group).join(mesh instanceof Soup ? mesh.bake() : mesh); return this }
  // Desenha do lado direito e espelha. Lentes levam o lado no nome.
  pair(name, draw) {
    const own = new Mesh()
    const got = draw(own)
    const right = got instanceof Soup ? new Mesh().join(got.bake()) : own
    const lamp = LAMPS[name]
    this.put(lamp ? `${name}_${lamp}R` : name, right)
    this.put(lamp ? `${name}_${lamp}L` : name, right.mirrored())
    return this
  }
  // Os números que o jogo lê junto com a malha (game/godot/cars/models.gd).
  // `wide` é a meia largura da lata, sem os espelhos. `rim` é o raio do furo do pneu
  // e `tyre`, a largura dele. `hood` é a câmera do capô e `exit`, a saída de escape
  // pela lateral. `surface` e `optics` vão direto para os shaders.
  // `covered` são as peças que um para-choque novo tapa, pelo fim do nome. `cab` é
  // onde a cabine acaba, na picape: dali para trás não há nada em cima para bater.
  tell({ wide, rim, tyre, hood, exit, covered = [], cab = Infinity, surface, optics }) {
    const { front, rear } = this.wheels, [low, high] = this.extent(2)
    this.wide = wide
    this.tyre = seat(tyre)
    Object.assign(this.extras, {
      surface: { axles: [front.z, rear.z], post: [0, 0, 0, 0], raised_wires: false, ...surface }, optics,
      shadow: { tyres: [(front.x + rear.x) / 2, (rear.z - front.z) / 2], body: [wide - .33, (high - low) / 2 - .53], middle: (low + high) / 2 },
      wheel: [front.r, rim, 2 * seat(tyre)], hood, exit, covered,
      hull: { lower: this.hull(wide, .30, .97), cabin: this.hull(wide, .90, this.roof(), cab) },
    })
  }
  points_of(accept) {
    const found = []
    for (const [key, { positions }] of this.groups.get("Body")) {
      if (!/^(pintura|vidro|trim|preto)/.test(key) || key.includes("_")) continue
      for (let i = 0; i < positions.length; i += 3) if (accept(positions[i], positions[i + 1], positions[i + 2])) found.push([positions[i], positions[i + 1], positions[i + 2]])
    }
    return found
  }
  // O alto da lataria. A antena fica de fora: ela dobra, e a caixa de batida não.
  roof() {
    let top = 0
    for (const [key, { positions }] of this.groups.get("Body")) {
      if (!key.startsWith("pintura") || key.includes("_")) continue
      for (let i = 1; i < positions.length; i += 3) top = Math.max(top, positions[i])
    }
    return top
  }
  extent(axis) {
    const all = this.points_of(() => true).map(p => p[axis])
    return [all.reduce((a, b) => Math.min(a, b)), all.reduce((a, b) => Math.max(a, b))]
  }
  // Os pontos mais afastados da lata em cada direção, entre duas alturas: a caixa em
  // que o carro bate. Na ponta ela sobe um pouco, para não raspar na guia.
  hull(wide, low, high, until = Infinity) {
    const near = this.points_of((x, y, z) => Math.abs(x) <= wide && z <= until && y >= low + (Math.abs(z) > 1.6 ? .04 : 0) && y <= high)
    const picked = new Map()
    for (const rise of [-.6, -.15, .15, .7, 2]) for (let i = 0; i < 16; i++) {
      const a = (i + .5) / 16 * Math.PI, way = [Math.sin(a), rise, Math.cos(a)]
      const far = near.reduce((best, p) => {
        const reach = Math.abs(p[0]) * way[0] + p[1] * way[1] + p[2] * way[2]
        return reach > best[0] ? [reach, p] : best
      }, [-Infinity])[1].map(v => Math.round(v * 1000) / 1000)
      for (const side of [-1, 1]) {
        const p = [Math.abs(far[0]) * side, far[1], far[2]]
        picked.set(p.join(), p)
      }
    }
    return [...picked.values()].flat()
  }
  save(folder) {
    const parts = [], groups = []
    for (const [name, meshes] of this.groups) {
      const at = this.pivots[name] ?? [0, 0, 0], children = []
      for (const [key, mesh] of meshes) {
        if (!mesh.indices.length) continue
        const [material, tag] = key.split("_"), count = mesh.positions.length / 3
        if (!PALETTE[material]) throw Error(`No material for ${key}`)
        if (count >= 65535 && !this.id.endsWith("volume")) throw Error(`${key} has ${count} vertices`)
        if (!mesh.positions.every(Number.isFinite) || !mesh.normals.every(Number.isFinite)) throw Error(`${key} is broken`)
        children.push(parts.length)
        parts.push({
          name: name === "Body" ? key : `${key}_${name}`, material, node: LAMPS[material] ? tag : undefined, translation: undefined,
          positions: new Float32Array(mesh.positions), normals: new Float32Array(mesh.normals), indices: new (count < 65535 ? Uint16Array : Uint32Array)(mesh.indices),
        })
        if (material === "caliper") Object.assign(parts[parts.length - 1], { node: "Caliper" + tag, translation: this.pivots["Wheel" + tag] })
      }
      groups.push({ name, translation: at, children, ...(name === "Body" ? { extras: this.extras } : {}) })
    }
    for (const [name, at] of Object.entries(this.points)) {
      const half = (this.leans[name] ?? 0) / 2
      groups.push({ name, translation: at, ...(half ? { rotation: [Math.sin(half), 0, 0, Math.cos(half)] } : {}) })
    }
    fs.mkdirSync(folder, { recursive: true })
    const glb = toGLB({ parts, groups, materials: { ...PALETTE, ...this.colors } })
    const file = path.join(folder, `${this.id}-road.glb`)
    fs.writeFileSync(file, glb)
    const triangles = parts.reduce((s, p) => s + p.indices.length / 3, 0)
    if (process.env.COUNT) console.log(parts.map(p => `${p.name} ${p.indices.length / 3}`).join("\n"))
    console.log(`${path.basename(file)}: ${parts.length} meshes, ${triangles} triangles, ${glb.length} bytes`)
    return parts
  }
}
const LAMPS = { lanterna: "Taillight", lanternaBranca: "ReverseLight", brake: "Brake", pisca: "Indicator" }

/* ---------- por trás da chapa ---------- */
// Casca escura um pouco para dentro, para a fresta entre dois painéis ter fundo.
// `open` são as voltas dos faróis, `{ from, outline }`: ali quem faz o fundo é o
// próprio farol, e a casca passaria na frente do refletor. `gone` diz onde não há
// casca nenhuma, como na caçamba.
function lining(car, skin, { from, to, floor, inset = .02, wells, open = [], gone = () => false }) {
  const mesh = car.mesh("preto"), slices = span(56, from, to), around = 40
  const rows = slices.map(z => range(around + 1, j => {
    // Do meio de baixo, pelo lado direito, até o meio de cima.
    const a = lerp(-90, 90, j / around) * Math.PI / 180, way = [-Math.cos(a), -Math.sin(a), 0]
    const hub = [0, .62, z], start = sub(hub, scale(way, 2))
    const p = skin.hit(start, way, 2)
    if (!p) return null
    const n = skin.normal(p), q = sub(p, scale(n, inset))
    return { p: [Math.max(q[0], 0), Math.max(q[1], floor), q[2]], n }
  }))
  const cut = ([x, y, z]) => gone([x, y, z]) || wells.some(w => Math.hypot(z - w.z, y - w.y) < w.r + .012 && x > w.deep - .02)
  const lamps = open.map(({ from, outline }) => ({ flat: eye(from).flat, ring: outline.map(eye(from).flat) }))
  const between = (p, q, t) => add(p, scale(sub(q, p), t)), steps = span(5, 0, 1)
  const shows = ([a, b, c, d]) => lamps.some(({ flat, ring }) => steps.some(s => steps.some(t =>
    inside([ring], flat(between(between(a, b, s), between(d, c, s), t))))))
  for (const side of [1, -1]) {
    const ids = rows.map(row => row.map(q => q && mesh.point([q.p[0] * side, q.p[1], q.p[2]], [q.n[0] * side, q.n[1], q.n[2]])))
    for (let i = 0; i + 1 < rows.length; i++) for (let j = 0; j < around; j++) {
      const all = [[i, j], [i + 1, j], [i + 1, j + 1], [i, j + 1]]
      if (all.some(([a, b]) => !rows[a][b] || cut(rows[a][b].p)) || shows(all.map(([a, b]) => rows[a][b].p))) continue
      const [a, b, c, d] = all.map(([s, k]) => ids[s][k])
      mesh.tri(a, b, c); mesh.tri(a, c, d)
    }
  }
  return mesh
}

// Caixa de roda: a cinta em volta do pneu e o fundo.
function well(car, skin, { z, y, r, deep, low }) {
  car.pair("caixaRoda", mesh => {
    const a0 = Math.asin((low - y) / r), n = 36
    const ring = range(n + 1, i => {
      const a = lerp(a0, Math.PI - a0, i / n)
      return [y + r * Math.sin(a), z + r * Math.cos(a), a]
    })
    const outer = ring.map(([py, pz]) => {
      const p = skin.hit([1.4, py, pz], [-1, 0, 0], 1.3)
      return (p ? p[0] : .7) - .012
    })
    const rows = [0, .5, 1].map(t => ring.map(([py, pz, a], i) =>
      mesh.point([lerp(outer[i], deep, t), py, pz], [0, -Math.sin(a), -Math.cos(a)])))
    mesh.strip(rows[0], rows[1], false); mesh.strip(rows[1], rows[2], false)
    const wall = ring.map(([py, pz]) => mesh.point([deep, py, pz], [1, 0, 0])), hub = mesh.point([deep, low, z], [1, 0, 0])
    wall.forEach((v, i) => { if (i) mesh.tri(hub, wall[i - 1], v) })
  })
}

/* ---------- rodas ---------- */
// A roda nasce no eixo Z, com a face em +Z, e vai para os quatro cantos.
function wheels(car, draw) {
  for (const [axle, at] of Object.entries({ F: car.wheels.front, R: car.wheels.rear })) {
    const own = new Map()
    const put = (material, shape) => {
      if (!own.has(material)) own.set(material, new Mesh())
      own.get(material).join(shape instanceof Soup ? shape.bake() : shape)
    }
    draw(put, at.r)
    for (const side of ["L", "R"]) for (const [material, mesh] of own) {
      const turned = values => {
        const out = []
        for (let i = 0; i < values.length; i += 3) {
          const [x, y, z] = [values[i], values[i + 1], values[i + 2]]
          out.push(...side === "R" ? [z, y, -x] : [-z, y, x])
        }
        return out
      }
      const copy = { positions: turned(mesh.positions), normals: turned(mesh.normals), indices: mesh.indices }
      // A pinça acompanha o esterço mas não gira: fica na carroceria.
      if (material === "caliper") car.put(`caliper_${axle}${side}`, copy)
      else car.put(material, copy, `Wheel${axle}${side}`)
    }
  }
}
// Chapa estampada: um contorno com furos no plano XY, com altura `rise(x, y)` em Z
// e paredes de `depth` metros para trás.
function stamped({ outline, holes = [], seeds = [], rise, depth = .01, step = .02, bevel = .0016, turn = 12, back = false }) {
  const mesh = new Mesh(), e = .0008, least = Math.cos(turn * Math.PI / 180)
  const normal = ([x, y]) => unit([(rise(x - e, y) - rise(x + e, y)) / (2 * e), (rise(x, y - e) - rise(x, y + e)) / (2 * e), 1])
  const { points, triangles, loops } = fill([outline, ...holes], {
    step, seeds, bend: (p, q) => Math.hypot(p[0] - q[0], p[1] - q[1]) > .006 && dot(normal(p), normal(q)) < least,
  })
  const top = new Map(), lift = i => {
    if (!top.has(i)) top.set(i, mesh.point([...points[i], rise(...points[i])], normal(points[i])))
    return top.get(i)
  }
  for (const t of triangles) { const [a, b, c] = t.map(lift); mesh.tri(a, b, c) }
  loops.forEach((loop, r) => {
    const n = loop.length, spin = Math.sign(loop.reduce((s, i, k) => {
      const [p, q] = [points[i], points[loop[(k + 1) % n]]]
      return s + p[0] * q[1] - p[1] * q[0]
    }, 0)) * (r ? -1 : 1)
    const rows = loop.map((i, k) => {
      const [a, p, b] = [points[loop[(k + n - 1) % n]], points[i], points[loop[(k + 1) % n]]]
      const out = unit([(b[1] - a[1]) * spin, -(b[0] - a[0]) * spin, 0]), z = rise(...p)
      const lip = [p[0] + out[0] * bevel, p[1] + out[1] * bevel, z - bevel]
      return [lift(i), mesh.point(lip, unit(add(normal(p), out))), mesh.point(lip, out), mesh.point([lip[0], lip[1], z - depth], out)]
    })
    mesh.strip(rows.map(q => q[0]), rows.map(q => q[1])); mesh.strip(rows.map(q => q[2]), rows.map(q => q[3]))
  })
  return mesh
}
// A chapa estampada como sopa, para quem ainda vai mudar de lugar.
const loose = mesh => {
  const soup = new Soup(), at = i => mesh.positions.slice(i * 3, i * 3 + 3)
  for (let i = 0; i < mesh.indices.length; i += 3) soup.tri(at(mesh.indices[i]), at(mesh.indices[i + 1]), at(mesh.indices[i + 2]))
  return soup
}
// Emblema: aro cromado, fundo escuro e a figura, desenhada num círculo de raio 1.
function emblem(figure, r) {
  const raised = stamped({ outline: dense(figure.map(([x, y]) => [x * r, y * r]), .005, true), rise: () => .0088, depth: .006, step: .01, bevel: .0008 })
  return {
    metal: lathe([[r, -.004], [r, .004], [r * .94, .008], [r * .86, .006], [r * .84, .001]], 40).join(loose(raised)),
    dark: lathe([[r * .85, 0], [r * .85, .003], [0, .005]], 32),
  }
}
const ring = (r, n = 64, [x, y] = [0, 0]) => range(n, i => [x + r * Math.cos(i / n * Math.PI * 2), y + r * Math.sin(i / n * Math.PI * 2)])

// O número do pneu (175/65) é a largura na barriga. O aro é mais estreito que isso:
// `seat` é a meia largura dele, de onde a barriga sai.
const WALL = .012, seat = width => width / 2 - WALL
function tyre(put, { r, rim, width }) {
  const w = seat(width), wall = WALL
  put("pneu", lathe([
    [rim + .002, -w + .012], [rim + .02, -w - .002], [lerp(rim, r, .55), -w - wall], [r - .022, -w - .002], [r - .006, -w + .010],
    [r, -w + .022], [r, -.028], [r - .007, -.026], [r - .007, -.017], [r, -.015], [r, .015], [r - .007, .017], [r - .007, .026], [r, .028], [r, w - .022],
    [r - .006, w - .010], [r - .022, w + .002], [lerp(rim, r, .55), w + wall], [rim + .02, w + .002], [rim + .002, w - .012],
  ], 44))
}
// Disco, cubo e pinça, que ficam atrás de qualquer roda.
function brake(put, { rim }) {
  put("cubo", lathe([[rim - .012, -.03], [0, -.03]], 28))
  put("freio", lathe([[rim * .7, -.014], [rim * .7, -.002], [.05, -.002], [.05, -.014]], 36))
  put("caliper", roundedBox([.05, .11, .036], .008).place(([x, y, z]) => [x - rim * .62, y, z + .002]))
}
// Aro com a borda dobrada, até o fundo.
const barrel = (rim, w) => lathe([[rim + .008, w - .006], [rim + .006, w + .006], [rim - .004, w + .004], [rim - .006, w - .012], [rim - .014, w - .03], [rim - .012, -w + .02], [rim + .006, -w + .004]], 44)

/* ---------- óptica ---------- */
// Encosta um refletor por dentro da lente: anda no eixo dele até a boca toda ficar
// `clear` atrás da chapa. A lente foge para o lado, e a tigela olha para a frente.
function nested(skin, from, lamp, clear = .008) {
  const z = unit(lamp.way), x = unit(cross(lamp.up ?? [0, 1, 0], z)), y = cross(z, x), [a, b] = lamp.size
  const rim = range(24, i => add(scale(x, a * Math.cos(i / 12 * Math.PI)), scale(y, b * Math.sin(i / 12 * Math.PI))))
  const depth = at => rim.map(q => {
    const p = add(at, q), [foot] = skin.drape(from, [p]), n = skin.normal(foot)
    return { inside: dot(add(foot, scale(p, -1)), n), along: dot(z, n) }
  })
  let at = lamp.at
  for (let i = 0; i < 4; i++) at = add(at, scale(z, Math.min(...depth(at).map(d => (d.inside - clear) / d.along))))
  return { ...lamp, at }
}
// Refletor redondo ou retangular dentro de um farol: tigela, lâmpada e aro. `bulb` é
// o tamanho da lâmpada e `lit`, o material dela.
function bowl(car, side, { at, way, up = [0, 1, 0], size: [a, b], deep, square = 2, bulb = .22, lit = "lampada", ribs = 0, tag = "" }) {
  const z = unit(way), x = unit(cross(up, z)), y = cross(z, x)
  const place = ([u, v, w]) => {
    const p = add(at, add(add(scale(x, u), scale(y, v)), scale(z, w)))
    return [p[0] * side, p[1], p[2]]
  }
  const ring = (f, w, n = 40) => range(n, i => {
    const t = i / n * Math.PI * 2, c = Math.cos(t), s = Math.sin(t)
    const rib = ribs ? 1 + .012 * Math.cos(t * ribs) : 1
    return [Math.sign(c) * Math.abs(c) ** (2 / square) * a * f, Math.sign(s) * Math.abs(s) ** (2 / square) * b * f * rib, w]
  })
  const bowlRows = span(7, .16, 1).map(f => ring(f, -deep * (1 - f * f)))
  const soup = new Soup(); soup.grid(bowlRows.map(r => r.map(place)), true); soup.fan(bowlRows[0].map(place))
  car.put("farol" + tag, soup)
  const glow = new Soup(), rows = span(3, bulb, .02).map((f, i) => ring(f, -deep * .82 + deep * .35 * i / 3, 20))
  glow.grid(rows.map(r => r.map(place)), true); glow.fan(rows[3].map(place))
  car.put(LAMPS[lit] ? `${lit}_${LAMPS[lit]}${side > 0 ? "R" : "L"}` : lit + tag, glow)
}

/* ---------- miudezas ---------- */
// Limpador parado sobre o vidro. `lay` leva pontos [a, b] de uma vista para a chapa.
function wiper(car, skin, lay, { from, to, pivot, high = .012 }) {
  const lift = (p, k) => add(p, scale(skin.normal(p), k))
  const blade = lay(dense([from, to], .04)), [hub] = lay([pivot]), middle = blade[Math.floor(blade.length / 2)]
  const soup = tube(blade.map(p => lift(p, high)), .0055, 6)
  soup.join(tube([lift(hub, .006), lift(hub, .03), lift(middle, high + .012), lift(middle, high + .004)], .0065, 8))
  soup.join(tube([lift(hub, -.02), lift(hub, .034)], .013, 10))
  car.put("preto", soup)
}
// Peças com `_Plate`, `_Guard`, `_Fog` e `_Wing` no nome saem quando a oficina
// põe outra no lugar.
// Placa com a moldura; `end` é -1 na frente e 1 atrás, e `tilt` positivo joga a
// beirada de cima para dentro do carro. O texto, que é do jogo, inclina junto.
function plate(car, name, { at, size: [w, h] = [.4, .13], tilt = 0, end }) {
  const c = Math.cos(tilt), s = Math.sin(tilt)
  const place = lift => ([x, y, z]) => {
    const deep = (z + lift) * end
    return [at[0] + x, at[1] + y * c + deep * s * end, at[2] + deep * c - y * s * end]
  }
  const tag = name.slice(0, 6)
  car.put(`preto_${tag}`, roundedBox([w + .024, h + .02, .012], .004).place(place(.004)))
  car.put(`placa_${tag}`, roundedBox([w, h, .004], .0015, 1).place(place(.010)))
  car.points[name] = place(.0125)([0, 0, 0])
  car.leans[name] = -tilt * end
}
// Retrovisor: casca arredondada com o espelho virado para trás.
function mirror(car, { at, size: [a, b, c], root, material = "preto", square = 2.6, arm = "preto", thick = [.03, .022] }) {
  const power = (v, e) => Math.sign(v) * Math.abs(v) ** e
  const loop = (f, z) => range(28, i => {
    const q = i / 28 * Math.PI * 2
    return [at[0] + a * f * power(Math.cos(q), 2 / square), at[1] + b * f * power(Math.sin(q), 2 / square), at[2] + z]
  })
  const shell = span(12, -88, 50).map(t => {
    const w = t * Math.PI / 180
    return loop(power(Math.cos(w), 2 / square), c * power(Math.sin(w), 2 / square))
  })
  const rim = power(Math.cos(50 * Math.PI / 180), 2 / square), end = c * power(Math.sin(50 * Math.PI / 180), 2 / square)
  car.pair(material, () => {
    const soup = new Soup()
    soup.grid([...shell, loop(rim * .95, end + .004), loop(rim * .92, end - .008)], true); soup.fan([...shell[0]].reverse())
    return soup
  })
  car.pair("espelho", () => { const soup = new Soup(); soup.fan(loop(rim * .925, end - .006)); return soup })
  car.pair(arm, () => tube([root, [lerp(root[0], at[0], .55), lerp(root[1], at[1], .5), lerp(root[2], at[2], .5)], [at[0] - a * .5, at[1] - b * .3, at[2]]], t => lerp(...thick, t), 12))
}

module.exports = { Car, PALETTE, LAMPS, sheet, lining, well, wheels, stamped, loose, emblem, ring, seat, tyre, brake, barrel, nested, bowl, wiper, plate, mirror, VIEWS, dense, flipped, sweep }
