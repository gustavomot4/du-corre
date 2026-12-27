// O mesmo carro para encher a rua: `<carro>-street.glb`, com três malhas de um material só,
// `Near`, `Mid` e `Far`. O trânsito desenha dezenas delas por instância, e quem pinta, acende
// e gira as rodas é game/godot/world/street_car.gdshader.
//
// Em cada ponto: COLOR.rgb é a cor do material, com raiz quadrada para caber em oito bits,
// e COLOR.a, quanto céu chega ali. UV.x é o que ele é (KINDS) e UV2, só nas rodas, o z do
// eixo e o raio, negativo na roda que esterça.
const fs = require("node:fs")
const path = require("node:path")
const { Thin, look, unit } = require("./thin.cjs")

// Quantos triângulos cada versão tem, com as rodas, e quantos em cada roda.
const STEPS = { Near: [9000, 640], Mid: [2600, 130], Far: [760, 0] }
// A ordem do shader.
const KINDS = ["plain", "paint", "glass", "head", "tail", "brake", "reverse", "blinker", "chrome", "rim", "tyre", "plate", "mirror", "dark"]
// O `cromado` da frente é o fundo do farol, que acende com ele.
const HATS = {
  pintura: "paint", cacamba: "paint", vidroEscuro: "glass", vidro: "glass", farol: "head", lampada: "head", lanterna: "tail", brake: "brake",
  lanternaBranca: "reverse", pisca: "blinker", friso: "chrome", cromado: "head", refletor: "tail", aluminio: "chrome",
  aroLiga: "rim", aroAco: "rim", bolt: "rim", pneu: "tyre", placa: "plate", espelho: "mirror", caixaRoda: "dark", cubo: "dark",
}
// O vidro da frente do farol é transparente, e ali o refletor aparece direto. O freio some
// atrás da roda, e o adesivo da série especial fica só no carro do jogador.
const SKIPPED = new Set(["lens", "caliper", "tintaSol", "tintaTarde", "tintaNoite"])
// O que dá a cara do carro encolhe por último.
const WEIGHTS = { head: 9, tail: 9, brake: 9, reverse: 7, blinker: 7, plate: 5, chrome: 1.6, glass: 2, paint: 1.3, dark: .3, plain: .55, mirror: .8 }
// O miolo escuro que tapa as frestas, para dentro da lata, em metros.
const CORE_M = { side: .24, end: .34, low: .24, under_belt: .2 }

const linear = hex => [1, 3, 5].map(i => { const v = parseInt(hex.slice(i, i + 2), 16) / 255; return v <= .04045 ? v / 12.92 : ((v + .055) / 1.055) ** 2.4 })

function merge(list) {
  const positions = [], normals = [], indices = []
  for (const { positions: p, normals: n, indices: t, at = [0, 0, 0] } of list) {
    const from = positions.length / 3
    for (let i = 0; i < p.length; i += 3) { positions.push(p[i] + at[0], p[i + 1] + at[1], p[i + 2] + at[2]); normals.push(n[i], n[i + 1], n[i + 2]) }
    for (const i of t) indices.push(i + from)
  }
  return { positions: Float32Array.from(positions), normals: Float32Array.from(normals), indices: Uint32Array.from(indices) }
}

class Mesh {
  constructor() { this.positions = []; this.normals = []; this.colors = []; this.uv = []; this.uv2 = []; this.indices = []; this.known = new Map() }
  put(p, n, rgb, light, kind, axle = 0, radius = 0) {
    const row = [...p.map(v => Math.round(v * 1e4)), ...n.map(v => Math.round(v * 400)), kind, axle, radius, ...rgb.map(v => Math.round(v * 1e4))].join()
    let i = this.known.get(row)
    if (i === undefined) {
      i = this.positions.length / 3
      this.known.set(row, i)
      this.positions.push(...p); this.normals.push(...n); this.uv.push(kind, 0); this.uv2.push(axle, radius)
      this.colors.push(...rgb.map(v => Math.round(Math.sqrt(v) * 255)), Math.round(Math.min(Math.max(light, 0), 1) * 255))
    }
    this.indices.push(i)
  }
  get triangles() { return this.indices.length / 3 }
}

function street(car, palette) {
  // `Body` e as rodas, com cada malha separada por material.
  const parts = name => [...car.groups.get(name)].filter(([key, m]) => m.indices.length && !SKIPPED.has(key.split("_")[0]))
    .map(([key, m]) => ({ material: key.split("_")[0], positions: m.positions, normals: m.normals, indices: m.indices }))
  const hat = material => KINDS.indexOf(HATS[material] ?? "plain")
  const body = parts("Body"), wheel = parts("WheelFR"), hub = car.pivots.WheelFR
  const wheels = Object.entries(car.pivots).filter(([name]) => name.startsWith("Wheel"))
  const flip = w => ({ ...w, positions: w.positions.map((v, i) => i % 3 ? v : -v), normals: w.normals.map((v, i) => i % 3 ? v : -v) })
  const mirrored = wheel.map(flip)
  const shadow = merge(wheels.flatMap(([, at]) => (at[0] > 0 ? wheel : mirrored).map(m => ({ ...m, at }))))

  const whole = merge(body), { seen, sky } = look(whole.positions, whole.normals, whole.indices, { blockers: shadow })
  const thin = new Thin()
  for (let k = 0, first = 0; k < body.length; k++) {
    const { material, positions, normals, indices } = body[k], count = indices.length / 3
    thin.take(positions, normals, indices, seen.subarray(first, first + count), material, WEIGHTS[HATS[material] ?? "plain"] ?? 1)
    first += count
  }
  // A roda parada no lugar dela, para a vista de lado.
  const round = merge(wheel.map(m => ({ ...m, at: [0, .7, 0] }))), view = look(round.positions, round.normals, round.indices, { aside: true })
  const spokes = new Thin()
  for (let k = 0, first = 0; k < wheel.length; k++) {
    const { material, positions, normals, indices } = wheel[k], count = indices.length / 3
    spokes.take(positions, normals, indices, view.seen.subarray(first, first + count), material, material === "pneu" ? 1 : 2.2)
    first += count
  }

  const { front, rear } = car.wheels, [low, high] = car.extent(2), wide = car.wide
  const meshes = {}
  for (const [name, [total, each]] of Object.entries(STEPS)) {
    const mesh = new Mesh()
    const paint = material => linear(palette[material].color)
    const outer = thin.shrink(total - 4 * ((each || 44) + 10) - 12)
    for (const [material, { positions, normals }] of outer) {
      const kind = hat(material), rgb = paint(material)
      for (let i = 0; i < positions.length; i += 3) {
        const p = positions.slice(i, i + 3), n = normals.slice(i, i + 3)
        mesh.put(p, n, rgb, sky(p.map((v, k) => v + n[k] * .01), n), kind)
      }
    }
    const rim = each ? spokes.shrink(each) : null
    for (const [, at] of wheels) {
      const side = Math.sign(at[0]), radius = at[1], grown = radius / hub[1], z = at[2]
      const steers = z < 0 ? -radius : radius
      const put = (p, n, rgb, kind) => mesh.put([side * p[0] + at[0], p[1] * grown + at[1], p[2] * grown + at[2]], [side * n[0], n[1], n[2]], rgb, .62, kind, z, steers)
      if (rim) for (const [material, { positions, normals }] of rim) {
        const rgb = paint(material), kind = hat(material), turned = side > 0 ? [0, 1, 2] : [0, 2, 1]
        for (let t = 0; t < positions.length; t += 9) for (const c of turned) put(positions.slice(t + 3 * c, t + 3 * c + 3), normals.slice(t + 3 * c, t + 3 * c + 3), rgb, kind)
      }
      else disc(put, side, car, hub[1], paint)
      back(put, side, car, hub[1], paint("pneu"))
    }
    core(mesh, { low, high, wide, belt: car.extras.surface.far_window[0] })
    meshes[name] = mesh
  }
  // Do eixo da frente aos para-choques, e a meia largura sem os espelhos.
  const measures = { axles: rear.z - front.z, nose: front.z - low, tail: high - front.z, half_width: wide, height: car.roof(), tyre: front.r, plates: [car.points.PlateFront[1], car.points.PlateRear[1]],
    seats: car.extras.surface.seats, window: car.extras.surface.far_window }
  return { meshes, measures }
}

// De longe a roda é um prato: a borracha em volta e o aro no meio.
function disc(put, side, car, radius, paint) {
  const SIDES = 11, out = car.tyre, hole = car.extras.wheel[1]
  const rubber = KINDS.indexOf("tyre"), metal = KINDS.indexOf("rim"), dark = paint("pneu"), rim = paint("aroLiga").map(v => v * .45)
  const ring = (i, r) => { const a = i / SIDES * Math.PI * 2; return [0, Math.sin(a) * r, Math.cos(a) * r] }
  const face = (corners, normal, rgb, kind) => { for (const p of side > 0 ? corners : [corners[0], corners[2], corners[1]]) put(p, normal(p), rgb, kind) }
  const flat = () => [1, 0, 0], round = p => unit([.25, p[1], p[2]])
  for (let i = 0; i < SIDES; i++) {
    const at = (k, r, x) => { const p = ring(k, r); p[0] = x; return p }
    face([at(i, 0, out - .02), at(i + 1, hole, out - .015), at(i, hole, out - .015)], flat, rim, metal)
    face([at(i, hole, out - .015), at(i + 1, radius, out), at(i, radius, out)], flat, dark, rubber)
    face([at(i, radius, out), at(i + 1, radius, out), at(i, radius, -out)], round, dark, rubber)
    face([at(i + 1, radius, out), at(i + 1, radius, -out), at(i, radius, -out)], round, dark, rubber)
  }
}

// O avesso da roda, que aparece por baixo do carro: só um disco escuro.
function back(put, side, car, radius, rgb) {
  const SIDES = 10, x = .03 - car.tyre, kind = KINDS.indexOf("tyre"), n = [-1, 0, 0]
  const at = i => { const a = i / SIDES * Math.PI * 2; return [x, Math.sin(a) * radius * .97, Math.cos(a) * radius * .97] }
  for (let i = 0; i < SIDES; i++) for (const p of side > 0 ? [[x, 0, 0], at(i), at(i + 1)] : [[x, 0, 0], at(i + 1), at(i)]) put(p, n, rgb, kind)
}

function core(mesh, { low, high, wide, belt }) {
  const x = wide - CORE_M.side, from = [-x, CORE_M.low, low + CORE_M.end], to = [x, belt - CORE_M.under_belt, high - CORE_M.end]
  const kind = KINDS.indexOf("dark"), corner = (a, b, c) => [[from, to][a][0], [from, to][b][1], [from, to][c][2]]
  for (let axis = 0; axis < 3; axis++) for (const end of [0, 1]) {
    const n = [0, 0, 0]; n[axis] = end ? 1 : -1
    const ways = [[0, 0], [1, 0], [1, 1], [0, 0], [1, 1], [0, 1]]
    if (!end) ways.reverse()
    for (const [u, v] of ways) { const c = [0, 0, 0]; c[axis] = end; c[(axis + 1) % 3] = u; c[(axis + 2) % 3] = v; mesh.put(corner(...c), n, [.004, .004, .004], .3, kind) }
  }
}

function glb({ meshes, measures }) {
  const chunks = [], views = [], accessors = [], list = []
  let size = 0
  const push = (array, type, componentType, extra = {}, target = 34962) => {
    const bytes = Buffer.from(array.buffer, array.byteOffset, array.byteLength), pad = (4 - bytes.length % 4) % 4
    chunks.push(bytes, Buffer.alloc(pad))
    views.push({ buffer: 0, byteOffset: size, byteLength: bytes.length, target })
    size += bytes.length + pad
    const parts = { VEC2: 2, VEC3: 3, VEC4: 4, SCALAR: 1 }[type]
    return accessors.push({ bufferView: views.length - 1, componentType, count: array.length / parts, type, ...extra }) - 1
  }
  for (const [name, m] of Object.entries(meshes)) {
    const min = [1e9, 1e9, 1e9], max = [-1e9, -1e9, -1e9]
    m.positions.forEach((v, i) => { const f = Math.fround(v); min[i % 3] = Math.min(min[i % 3], f); max[i % 3] = Math.max(max[i % 3], f) })
    const attributes = {
      POSITION: push(Float32Array.from(m.positions), "VEC3", 5126, { min, max }), NORMAL: push(Float32Array.from(m.normals), "VEC3", 5126),
      COLOR_0: push(Uint8Array.from(m.colors), "VEC4", 5121, { normalized: true }),
      TEXCOORD_0: push(Float32Array.from(m.uv), "VEC2", 5126), TEXCOORD_1: push(Float32Array.from(m.uv2), "VEC2", 5126),
    }
    list.push({ name, primitives: [{ attributes, indices: push(Uint32Array.from(m.indices), "SCALAR", 5125, {}, 34963), material: 0 }] })
  }
  const nodes = list.map((m, i) => ({ name: m.name, mesh: i }))
  const json = {
    asset: { version: "2.0", generator: "du-corre street.cjs" }, scene: 0, scenes: [{ nodes: [nodes.length] }],
    nodes: [...nodes, { name: "Street", children: nodes.map((_, i) => i), extras: measures }],
    meshes: list, accessors, bufferViews: views, buffers: [{ byteLength: size }], materials: [{ name: "street" }],
  }
  let text = Buffer.from(JSON.stringify(json))
  text = Buffer.concat([text, Buffer.alloc((4 - text.length % 4) % 4, 32)])
  const head = (length, tag) => { const b = Buffer.alloc(8); b.writeUInt32LE(length, 0); b.writeUInt32LE(tag, 4); return b }
  const top = Buffer.alloc(12)
  top.writeUInt32LE(0x46546C67, 0); top.writeUInt32LE(2, 4); top.writeUInt32LE(12 + 8 + text.length + 8 + size, 8)
  return Buffer.concat([top, head(text.length, 0x4E4F534A), text, head(size, 0x004E4942), ...chunks])
}

function save(car, palette, folder) {
  const made = street(car, palette), file = path.join(folder, `${car.id}-street.glb`), bytes = glb(made)
  fs.writeFileSync(file, bytes)
  console.log(`${path.basename(file)}: ${Object.values(made.meshes).map(m => m.triangles).join(" / ")} triangles, ${bytes.length} bytes`)
}

module.exports = { save, KINDS }
