// Mede se as peças da oficina estão encaixadas nos carros, nos arquivos já gerados.
//
//   node art/cars/coachwork/encaixe.cjs [carro...] [--from=<pasta>] [--json=<arquivo>] [--onde]
//
// Uma linha por peça, em milímetros, e erro no fim se alguma passar do limite:
//   solto      o pedaço mais longe de tudo em que poderia estar preso
//   vão        o pior trecho entre a peça e a lataria, medido fatia por fatia
//   aberto     beirada sem fechamento que aparece, longe de qualquer chapa
//   roda       quanto a peça entra no espaço do pneu, com todo o curso e o esterço
//   vidro      quantas arestas furam um vidro
//   porta      quanto a saia sobe na porta
//   chão       altura do ponto mais baixo com o carro na suspensão mais baixa
//   simetria   diferença entre o lado direito e o esquerdo
// A ponteira de escape nasce no jogo, e quem confere é game/godot/tests/garage.gd.
const fs = require("node:fs")
const path = require("node:path")
const { sub, add, scale, dot, cross, range } = require("../hatch-v3/shapes.cjs")

const CARS = ["corca", "seta", "gole", "saideira", "charrete", "topazio", "unico", "fuzue", "bolota", "pareo", "firula"], SHEETS = { corca: "hatch" }
const LIMITS = { solto: 6, vão: 6, aberto: 10, roda: 3, vidro: 0, porta: 3, chão: 35, simetria: 6 }
// A suspensão a ar, a que mais baixa (game/data/parts/suspension/air.toml).
const LOWEST = .05, STEER = 35, TRAVEL = .048
// O que não é lataria: o forro escuro fica por dentro dela, e em vidro nada se prende.
const GLASS = /^(vidro|lens)/, INNER = /^(preto|caixaRoda|cacamba|vidro|lens|farol|lampada|cromado|placa)/
// O que sai do carro quando a peça entra (car_model.gd).
const GONE = { wing: /_Wing/, front: /_(Guard|Fog|Plate)/ }
// Peças em pé, presas só pelos pés: para elas vale `solto`.
const STANDING = /^(front_bullbar|skirts_step|trunk_|louver_|wing_(hatch|gt|clothesline)|roof_|hood_blower)/
// Peças de um lado só: a turbina, a fila de carburadores e os pregadores do varal,
// que ficaram onde o último dono deixou.
const ONE_SIDED = /^(front_drag|hood_stacks|wing_clothesline)$/
// O painel de som entra no lugar do vidro de trás.
const NO_GLASS = /^trunk_boot$/

/* ---------- arquivos ---------- */
function read(file) {
  const data = fs.readFileSync(file), size = data.readUInt32LE(12), json = JSON.parse(data.subarray(20, 20 + size)), bin = data.subarray(28 + size)
  const list = id => {
    const { bufferView, componentType, count, type, byteOffset = 0 } = json.accessors[id], view = json.bufferViews[bufferView]
    const Kind = { 5126: Float32Array, 5125: Uint32Array, 5123: Uint16Array }[componentType], n = count * (type === "VEC3" ? 3 : 1)
    const from = (view.byteOffset ?? 0) + byteOffset
    return new Kind(bin.buffer.slice(bin.byteOffset + from, bin.byteOffset + from + n * Kind.BYTES_PER_ELEMENT))
  }
  const groups = {}
  const walk = (index, at, group) => {
    const node = json.nodes[index], here = add(at, node.translation ?? [0, 0, 0])
    if (node.mesh !== undefined) for (const { attributes, indices, material } of json.meshes[node.mesh].primitives) {
      const P = list(attributes.POSITION), I = list(indices)
      const at = i => [P[i * 3] + here[0], P[i * 3 + 1] + here[1], P[i * 3 + 2] + here[2]]
      const triangles = range(I.length / 3, i => [at(I[i * 3]), at(I[i * 3 + 1]), at(I[i * 3 + 2])])
      groups[group].push({ name: json.meshes[node.mesh].name ?? node.name, material: json.materials[material].name, triangles })
    }
    for (const child of node.children ?? []) walk(child, here, group)
  }
  for (const root of json.scenes[0].nodes) {
    const node = json.nodes[root]
    groups[node.name] = []
    walk(root, [0, 0, 0], node.name)
  }
  return { groups, extras: json.nodes.find(n => n.name === "Body")?.extras }
}

/* ---------- busca ---------- */
const lowest = (t, k) => Math.min(t[0][k], t[1][k], t[2][k]), highest = (t, k) => Math.max(t[0][k], t[1][k], t[2][k])
function closest(p, [a, b, c]) {
  const ab = sub(b, a), ac = sub(c, a), ap = sub(p, a), d1 = dot(ab, ap), d2 = dot(ac, ap)
  if (d1 <= 0 && d2 <= 0) return a
  const bp = sub(p, b), d3 = dot(ab, bp), d4 = dot(ac, bp)
  if (d3 >= 0 && d4 <= d3) return b
  const vc = d1 * d4 - d3 * d2
  if (vc <= 0 && d1 >= 0 && d3 <= 0) return add(a, scale(ab, d1 / (d1 - d3) || 0))
  const cp = sub(p, c), d5 = dot(ab, cp), d6 = dot(ac, cp)
  if (d6 >= 0 && d5 <= d6) return c
  const vb = d5 * d2 - d1 * d6
  if (vb <= 0 && d2 >= 0 && d6 <= 0) return add(a, scale(ac, d2 / (d2 - d6) || 0))
  const va = d3 * d6 - d5 * d4
  if (va <= 0 && d4 - d3 >= 0 && d5 - d6 >= 0) return add(b, scale(sub(c, b), (d4 - d3) / (d4 - d3 + d5 - d6)))
  // Triângulo sem área: qualquer canto serve.
  if (!(va + vb + vc > 0)) return a
  const k = 1 / (va + vb + vc)
  return add(a, add(scale(ab, vb * k), scale(ac, vc * k)))
}
class Tree {
  constructor(triangles) {
    const split = list => {
      const lo = [Infinity, Infinity, Infinity], hi = [-Infinity, -Infinity, -Infinity]
      for (const t of list) for (let k = 0; k < 3; k++) { lo[k] = Math.min(lo[k], lowest(t, k)); hi[k] = Math.max(hi[k], highest(t, k)) }
      if (list.length <= 8) return { lo, hi, list }
      const size = hi.map((v, k) => v - lo[k]), axis = size.indexOf(Math.max(...size)), half = list.length >> 1
      const order = list.map(t => [t[0][axis] + t[1][axis] + t[2][axis], t]).sort((a, b) => a[0] - b[0]).map(q => q[1])
      return { lo, hi, parts: [split(order.slice(0, half)), split(order.slice(half))] }
    }
    this.root = triangles.length ? split(triangles) : null
  }
  // Distância até o triângulo mais perto, ou `limit` se tudo estiver mais longe.
  near(p, limit = Infinity) {
    let best = limit * limit
    const away = ({ lo, hi }) => { let s = 0; for (let k = 0; k < 3; k++) { const d = Math.max(lo[k] - p[k], 0, p[k] - hi[k]); s += d * d } return s }
    const visit = node => {
      if (node.list) for (const t of node.list) { const d = sub(p, closest(p, t)); best = Math.min(best, dot(d, d)) }
      else for (const [d, part] of node.parts.map(q => [away(q), q]).sort((a, b) => a[0] - b[0])) if (d < best) visit(part)
    }
    if (this.root && away(this.root) < best) visit(this.root)
    return Math.sqrt(best)
  }
  // O raio de `from` na direção `way` encontra algo entre as duas distâncias?
  hits(from, way, near = 0, until = Infinity) {
    const visit = ({ lo, hi, list, parts }) => {
      let a = near, b = until
      for (let k = 0; k < 3; k++) {
        const w = way[k] || 1e-12, s = (lo[k] - from[k]) / w, e = (hi[k] - from[k]) / w
        a = Math.max(a, Math.min(s, e)); b = Math.min(b, Math.max(s, e))
      }
      if (a > b + 1e-9) return false
      if (parts) return visit(parts[0]) || visit(parts[1])
      return list.some(([u, v, w]) => {
        const e = sub(v, u), f = sub(w, u), p = cross(way, f), det = dot(e, p)
        if (Math.abs(det) < 1e-13) return false
        const t = sub(from, u), x = dot(t, p) / det, q = cross(t, e), y = dot(way, q) / det, far = dot(f, q) / det
        return x >= 0 && y >= 0 && x + y <= 1 && far >= near && far <= until
      })
    }
    return this.root ? visit(this.root) : false
  }
}

/* ---------- pedaços ---------- */
// Pedaços soltos entre si, com as beiradas que só um triângulo usa.
function pieces(triangles) {
  const ids = new Map(), parent = [], points = [], edges = new Map()
  const find = i => { while (parent[i] !== i) i = parent[i] = parent[parent[i]]; return i }
  const id = p => {
    const key = p.map(v => Math.round(v * 5e3)).join()
    if (!ids.has(key)) { ids.set(key, parent.length); parent.push(parent.length); points.push(p) }
    return ids.get(key)
  }
  const faces = triangles.map(t => t.map(id))
  for (const [a, b, c] of faces) {
    parent[find(a)] = find(b); parent[find(b)] = find(c)
    if (a === b || b === c || a === c) continue
    for (const [p, q] of [[a, b], [b, c], [c, a]]) { const key = p < q ? `${p},${q}` : `${q},${p}`; edges.set(key, (edges.get(key) ?? 0) + 1) }
  }
  const all = new Map(), own = i => {
    const root = find(i)
    if (!all.has(root)) all.set(root, { triangles: [], points: [], edges: [], open: [] })
    return all.get(root)
  }
  faces.forEach((f, i) => own(f[0]).triangles.push(triangles[i]))
  points.forEach((p, i) => own(i).points.push(p))
  for (const [key, count] of edges) {
    const [a, b] = key.split(",").map(Number), piece = own(a)
    piece.edges.push([points[a], points[b]])
    if (count === 1) piece.open.push([points[a], points[b]])
  }
  // Beiradas que quase coincidem, ou menores que um milímetro e meio, são da conta de
  // onde a malha foi recortada, e não um vão.
  const far = (p, q) => Math.hypot(p[0] - q[0], p[1] - q[1], p[2] - q[2])
  for (const piece of all.values()) {
    const open = piece.open.filter(([a, b]) => far(a, b) > .0015)
    piece.open = open.filter(([a, b], i) => !open.some(([c, d], j) => i !== j && (far(a, c) < .001 && far(b, d) < .001 || far(a, d) < .001 && far(b, c) < .001)))
  }
  return [...all.values()]
}
const some = (list, most) => { const step = Math.max(1, list.length / most); return range(Math.min(list.length, most), i => list[Math.floor(i * step)]) }
// Pontos de um triângulo a menos de 1 cm uns dos outros.
function filled([a, b, c]) {
  const n = Math.min(30, Math.ceil(Math.max(...[sub(b, a), sub(c, a), sub(c, b)].map(d => Math.hypot(...d))) / .01))
  return range(n + 1, i => range(n + 1 - i, j => add(a, add(scale(sub(b, a), i / n), scale(sub(c, a), j / n))))).flat()
}
const middle = ([a, b]) => scale(add(a, b), .5)
const crosses = (edges, tree) => edges.some(([a, b]) => tree.hits(a, sub(b, a), 0, 1))
// Distância de um pedaço a uma árvore: zero se uma aresta de um fura o outro.
function apart(piece, tree, limit = .4, most = 700) {
  let best = limit
  for (const p of some(piece.points, most)) best = Math.min(best, tree.near(p, best))
  if (best > 1e-4 && crosses(some(piece.edges, 2500), tree)) best = 0
  return best
}

/* ---------- medidas ---------- */
// Onde cada medida saiu do limite, com --onde.
const spots = process.argv.includes("--onde") ? [] : null
const tell = (what, [x, y, z]) => spots?.push(`${what} em x ${x.toFixed(3)} y ${y.toFixed(3)} z ${z.toFixed(3)}`)
function floating(parts, body) {
  const far = parts.map(p => apart(p, body)), held = far.map(d => d * 1000 <= LIMITS.solto), trees = []
  let worst = Math.max(0, ...far.filter((_, i) => held[i]))
  // Um pedaço também se prende a outro que já esteja preso.
  while (held.includes(false)) {
    let next = [Infinity, -1]
    parts.forEach((p, i) => {
      if (held[i]) return
      parts.forEach((q, j) => {
        if (!held[j]) return
        const key = `${i},${j}`
        trees[j] ??= new Tree(q.triangles)
        far[key] ??= Math.min(apart(p, trees[j]), apart(q, trees[i] ??= new Tree(p.triangles)))
        far[i] = Math.min(far[i], far[key])
      })
      if (far[i] < next[0]) next = [far[i], i]
    })
    if (next[1] < 0 || next[0] === Infinity) break
    if (next[0] * 1000 > LIMITS.solto) tell("solto", parts[next[1]].points[0])
    held[next[1]] = true
    worst = Math.max(worst, next[0])
  }
  return worst
}
// Fatias da peça, de 2 cm nos lados e em volta das pontas do carro: a que
// passa mais longe da lataria.
// Quanto se andou em volta da ponta do carro: reto na frente, em arco no canto e
// reto de novo no lado, que é como a parede da peça entra até a lataria.
function around([x, , z]) {
  const far = Math.abs(x) - .5, past = Math.abs(z) - 1.65
  return Math.sign(x) * (far < 0 ? Math.abs(x) : past > 0 ? .5 + .3 * Math.atan2(far, past) : .5 + .15 * Math.PI - past)
}
function gap(slot, parts, shell, axles, hub) {
  const slices = new Map()
  for (const part of parts) for (const p of part.triangles.flatMap(filled)) {
    const end = p[2] < 0 ? 0 : 1, turn = Math.atan2(p[1] - hub, p[2] - axles[end])
    const at = slot === "skirts" ? p[2] / .02 : slot === "flares" ? turn / .05 : around(p) / .02
    const key = `${slot === "flares" ? end : 0} ${slot === "skirts" || slot === "flares" ? Math.sign(p[0]) : 0} ${Math.round(at)}`
    if (!slices.has(key)) slices.set(key, [])
    slices.get(key).push(p)
  }
  const each = [...slices.entries()].filter(([, list]) => list.length > 3).map(([key, list]) => {
    let best = .3, spot = list[0]
    for (const p of some(list, 1500)) { const d = shell.near(p, best); if (d < best) { best = d; spot = p } if (best < .001) break }
    return [best, spot]
  }).sort((a, b) => b[0] - a[0])
  if (each.length && each[0][0] * 1000 > LIMITS.vão) tell("vão", each[0][1])
  return each.length ? each[0][0] : 0
}
const OUT = { front: () => [0, 0, -1], rear: () => [0, 0, 1], skirts: p => [Math.sign(p[0]), 0, 0], flares: p => [Math.sign(p[0]), 0, 0] }
function opened(slot, parts, body, own) {
  let worst = 0, where
  for (const part of parts) for (const edge of some(part.open, 1500)) {
    const p = middle(edge), ways = OUT[slot] ? [OUT[slot](p), [0, -1, 0]] : [[0, 1, 0], [0, .5, .86], [0, .5, -.86]]
    const d = body.near(p, .3)
    if (d <= worst || d * 1000 <= LIMITS.aberto) { worst = Math.max(worst, Math.min(d, LIMITS.aberto / 1000)); continue }
    if (ways.every(way => own.hits(p, way, .001) || body.hits(p, way, .001))) continue
    // Encostada em outro pedaço da mesma peça também está fechada.
    const other = Math.min(...parts.filter(q => q !== part).map(q => (q.tree ??= new Tree(q.triangles)).near(p, .3)), .3)
    if (Math.min(d, other) > worst) { worst = Math.min(d, other); where = p }
  }
  if (worst * 1000 > LIMITS.aberto + .05) tell("aberto", where)
  return worst
}
function wheelwell(points, wheels) {
  let worst = 0, where
  for (const { at, r, half, turns } of wheels) for (const p of points) {
    const d = sub(p, at)
    if (Math.abs(d[2]) > r + .06 || Math.abs(d[1]) > r + .1 || Math.sign(p[0]) !== Math.sign(at[0])) continue
    for (let up = 0; up <= TRAVEL + 1e-9; up += .012) for (const a of turns) {
      const c = Math.cos(a), s = Math.sin(a), across = d[0] * c - d[2] * s, along = d[0] * s + d[2] * c
      const deep = Math.min(half - Math.abs(across), r - Math.hypot(along, d[1] - up))
      if (deep > worst) { worst = deep; where = p }
    }
  }
  if (worst * 1000 > LIMITS.roda) tell("roda", where)
  return worst
}

function measure(car, folder) {
  const road = read(path.join(folder, `${car}-road.glb`)), kit = read(path.join(folder, `${car}-kit.glb`))
  const body = road.groups.Body, text = fs.readFileSync(path.resolve(__dirname, `../../../game/data/cars/${SHEETS[car] ?? car}.toml`), "utf8")
  const [, front, rear] = text.split(/\n\[(?:front|rear)\]/).map(block => key => Number(block.match(new RegExp(`^${key}\\s*=\\s*(-?[\\d.]+)`, "m"))?.[1]))
  // A barriga do pneu passa 9 mm da borda do aro (tyre, em details.cjs).
  const half = (road.extras?.wheel?.[2] ?? .185) / 2 + .012, steer = range(15, i => (i / 7 - 1) * STEER * Math.PI / 180)
  const wheels = [front, rear].flatMap((axle, end) => [-1, 1].map(side => ({
    at: [side * axle("half_track_m"), axle("radius_m"), axle("z_m")], r: axle("radius_m"), half, turns: end ? [0] : steer,
  })))
  const axles = [front("z_m"), rear("z_m")], hub = front("radius_m")
  const flat = list => list.flatMap(p => p.triangles)
  const glass = new Tree(flat(body.filter(p => GLASS.test(p.material) && !/lens/.test(p.material))))
  // A porta é o painel que o raio encontra no meio do carro.
  const doors = pieces(flat(body.filter(p => p.material === "pintura" && !p.name.includes("_")))).filter(p => p.points.some(q => q[0] > .5) && p.points.some(q => Math.abs(q[2]) < .5 && q[1] > .55 && q[1] < .8 && q[0] > .6))
  const foot = Math.min(...doors.filter(p => Math.max(...p.points.map(q => q[2])) < 1.3).map(p => Math.min(...p.points.map(q => q[1]))))
  const cache = {}, rows = []
  for (const [name, own] of Object.entries(kit.groups)) {
    if (!own.length) continue
    const [slot, style] = name.split("_"), closed = slot === "front" && !["lip", "bullbar"].includes(style)
    const gone = slot === "wing" ? GONE.wing : closed ? GONE.front : /^$/
    const key = String(gone)
    cache[key] ??= (() => {
      const left = body.filter(p => !gone.test(p.name) && !GLASS.test(p.material) && !/^(lanterna|brake|pisca)/.test(p.material))
      return { all: new Tree(flat(left)), shell: new Tree(flat(left.filter(p => !INNER.test(p.material)))) }
    })()
    const { all, shell } = cache[key], triangles = flat(own), parts = pieces(triangles)
    const points = parts.flatMap(p => [...p.points, ...p.edges.map(middle)]), tree = new Tree(triangles)
    const twins = some(points, 1200), mirrored = twins.map(([x, y, z]) => tree.near([-x, y, z], .3)), uneven = Math.max(...mirrored)
    if (uneven * 1000 > LIMITS.simetria && !ONE_SIDED.test(name)) tell("simetria", twins[mirrored.indexOf(uneven)])
    const row = {
      carro: car, peça: name, pedaços: parts.length,
      solto: floating(parts, all) * 1000,
      vão: STANDING.test(name) || ["hood", "wing"].includes(slot) ? null : gap(slot, parts, shell, axles, hub) * 1000,
      aberto: opened(slot, parts, all, tree) * 1000,
      roda: wheelwell(points, wheels) * 1000,
      vidro: NO_GLASS.test(name) ? null : parts.reduce((n, p) => n + some(p.edges, 6000).filter(([a, b]) => glass.hits(a, sub(b, a), 0, 1)).length, 0),
      porta: slot === "skirts" ? Math.max(0, Math.max(...points.filter(p => shell.near(p, .03) < .029).map(p => p[1])) - foot) * 1000 : null,
      chão: ["front", "rear", "skirts"].includes(slot) ? (points.reduce((m, p) => Math.min(m, p[1]), 9) - LOWEST) * 1000 : null,
      simetria: ONE_SIDED.test(name) ? null : uneven * 1000,
    }
    row.falhas = Object.entries(LIMITS).filter(([k, limit]) => row[k] !== null && (k === "chão" ? row[k] < limit : row[k] > limit + .05)).map(([k]) => k)
    row.onde = spots?.splice(0).join(", ")
    rows.push(row)
  }
  return rows
}

module.exports = { measure, LIMITS, read, Tree, pieces }
if (require.main === module) {
  const args = process.argv.slice(2), option = name => args.find(a => a.startsWith(`--${name}=`))?.slice(name.length + 3)
  const folder = path.resolve(option("from") ?? path.resolve(__dirname, "../../../generated/lab")), chosen = args.filter(a => !a.startsWith("--"))
  const rows = (chosen.length ? chosen : CARS).flatMap(car => measure(car, folder)), keys = ["pedaços", ...Object.keys(LIMITS)]
  console.log(`${"carro".padEnd(9)}${"peça".padEnd(19)}${keys.map(k => k.padStart(9)).join("")}`)
  for (const row of rows) {
    const cells = keys.map(k => (row[k] === null ? "-" : k === "pedaços" || k === "vidro" ? String(row[k]) : row[k].toFixed(row[k] < 10 ? 1 : 0)) + (row.falhas.includes(k) ? "*" : ""))
    console.log(`${row.carro.padEnd(9)}${row.peça.padEnd(19)}${cells.map(c => c.padStart(9)).join("")}`)
    if (row.onde) console.log(`${" ".repeat(10)}${row.onde}`)
  }
  if (option("json")) fs.writeFileSync(option("json"), JSON.stringify(rows, null, 1))
  const bad = rows.filter(r => r.falhas.length)
  console.log(bad.length ? `${bad.length} de ${rows.length} peças fora do limite (*)` : `OK: ${rows.length} peças encaixadas`)
  process.exitCode = bad.length ? 1 : 0
}
