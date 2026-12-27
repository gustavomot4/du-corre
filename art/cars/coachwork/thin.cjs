// Um carro inteiro com poucos triângulos. O que ninguém vê de fora sai primeiro, e o
// resto encolhe aresta por aresta, começando por onde a forma muda menos (Garland e
// Heckbert, "Surface Simplification Using Quadric Error Metrics", 1997). Código próprio.

// Quantas direções olham para o carro, e o tamanho de um ponto da imagem, em metros.
const VIEWS = 44, DOT_M = .0062, REACH_M = 2.9
// Um triângulo menor que um ponto conta como visto se nada passa na frente dele por mais
// que isto, em metros.
const HAIR_M = .004
// Visto só pelo avesso em pelo menos tantos pontos, o triângulo entra virado.
const BACK_DOTS = 12
// Pontos mais perto que isto são o mesmo, em metros.
const WELD_M = .0004
// Quanto custa mexer na beirada de uma chapa, comparado com o meio dela.
const EDGE = 12
// Normais mais parecidas que isto (cosseno) se juntam numa curva só.
const SMOOTH = .82

const dot = (a, b) => a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
const cross = (a, b) => [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
const unit = a => { const l = Math.hypot(...a) || 1; return [a[0] / l, a[1] / l, a[2] / l] }

// Direções espalhadas por igual, de pouco abaixo do horizonte até em cima. `aside` só
// olha do lado direito, para uma roda.
function directions(aside = false) {
  const out = []
  for (let i = 0; i < VIEWS; i++) {
    const y = -.12 + 1.1 * (i + .5) / VIEWS, turn = i * Math.PI * (3 - Math.sqrt(5)), flat = Math.sqrt(Math.max(1 - y * y, 0))
    const way = [Math.cos(turn) * flat, y, Math.sin(turn) * flat]
    if (aside) out.push(unit([Math.abs(way[0]) + .35, way[1], way[2]]))
    else out.push(way)
  }
  return out
}

// `solid` é uma lista de triângulos: positions, normals e indices. Devolve quais se vê
// (1, ou 2 pelo avesso) e uma função que diz quanto céu chega a um ponto, 0 a 1.
function look(positions, normals, indices, { aside = false, blockers = null } = {}) {
  const size = Math.ceil(2 * REACH_M / DOT_M), count = indices.length / 3, seen = new Uint8Array(count), behind = new Uint16Array(count)
  const sheets = directions(aside).map(way => {
    const right = unit(cross(Math.abs(way[1]) > .95 ? [1, 0, 0] : [0, 1, 0], way)), up = cross(way, right)
    const depth = new Float32Array(size * size).fill(-1e9), who = new Int32Array(size * size).fill(-1)
    const small = []
    const draw = (pos, idx, own) => {
      const n = pos.length / 3, u = new Float32Array(n), v = new Float32Array(n), w = new Float32Array(n)
      for (let i = 0; i < n; i++) {
        const x = pos[3 * i], y = pos[3 * i + 1] - .7, z = pos[3 * i + 2]
        u[i] = (x * right[0] + y * right[1] + z * right[2] + REACH_M) / DOT_M
        v[i] = (x * up[0] + y * up[1] + z * up[2] + REACH_M) / DOT_M
        w[i] = x * way[0] + y * way[1] + z * way[2]
      }
      for (let t = 0; t < idx.length / 3; t++) {
        const a = idx[3 * t], b = idx[3 * t + 1], c = idx[3 * t + 2]
        const area = (u[b] - u[a]) * (v[c] - v[a]) - (u[c] - u[a]) * (v[b] - v[a])
        if (Math.abs(area) < 1e-9) continue
        const x0 = Math.max(Math.ceil(Math.min(u[a], u[b], u[c]) - .5), 0), x1 = Math.min(Math.floor(Math.max(u[a], u[b], u[c]) - .5), size - 1)
        const y0 = Math.max(Math.ceil(Math.min(v[a], v[b], v[c]) - .5), 0), y1 = Math.min(Math.floor(Math.max(v[a], v[b], v[c]) - .5), size - 1)
        let hit = false
        for (let y = y0; y <= y1; y++) for (let x = x0; x <= x1; x++) {
          const px = x + .5, py = y + .5
          const p = ((u[b] - px) * (v[c] - py) - (u[c] - px) * (v[b] - py)) / area
          const q = ((u[c] - px) * (v[a] - py) - (u[a] - px) * (v[c] - py)) / area
          const r = 1 - p - q
          if (p < 0 || q < 0 || r < 0) continue
          hit = true
          const d = p * w[a] + q * w[b] + r * w[c], at = y * size + x
          if (d > depth[at]) { depth[at] = d; who[at] = own ? t : -1 }
        }
        if (!hit && own) small.push(t)
      }
    }
    if (blockers) draw(blockers.positions, blockers.indices, false)
    draw(positions, indices, true)
    const faces = t => {
      const n = [0, 1, 2].map(k => normals[3 * indices[3 * t] + k] + normals[3 * indices[3 * t + 1] + k] + normals[3 * indices[3 * t + 2] + k])
      return dot(n, way) > 0
    }
    const read = p => {
      const y = p[1] - .7
      const gx = Math.floor((p[0] * right[0] + y * right[1] + p[2] * right[2] + REACH_M) / DOT_M)
      const gy = Math.floor((p[0] * up[0] + y * up[1] + p[2] * up[2] + REACH_M) / DOT_M)
      if (gx < 0 || gy < 0 || gx >= size || gy >= size) return Infinity
      return p[0] * way[0] + y * way[1] + p[2] * way[2] - depth[gy * size + gx]
    }
    for (const t of who) {
      if (t < 0 || seen[t]) continue
      if (faces(t)) seen[t] = 1
      else if (behind[t] < 1000) behind[t]++
    }
    for (const t of small) {
      if (seen[t] || !faces(t)) continue
      const middle = [0, 1, 2].map(k => (positions[3 * indices[3 * t] + k] + positions[3 * indices[3 * t + 1] + k] + positions[3 * indices[3 * t + 2] + k]) / 3)
      if (read(middle) > -HAIR_M) seen[t] = 1
    }
    return { way, read }
  })
  // Folha solta com a normal ao contrário: só o avesso dela aparece.
  for (let t = 0; t < count; t++) if (!seen[t] && behind[t] >= BACK_DOTS) seen[t] = 2
  // De cima chega o céu e de lado, a rua: o chão não ilumina.
  const sky = (p, n) => {
    let sum = 0, all = 0
    for (const { way, read } of sheets) {
      const facing = dot(way, n)
      if (facing <= .05) continue
      all += facing
      if (read(p) > -.022) sum += facing
    }
    return all > 0 ? sum / all * Math.min(1, .55 + .5 * (n[1] + 1) / 1.6) : .2
  }
  return { seen, sky }
}

class Heap {
  constructor() { this.items = [] }
  push(item) {
    const a = this.items
    let i = a.push(item) - 1
    for (; i > 0;) {
      const up = (i - 1) >> 1
      if (a[up].cost <= item.cost) break
      a[i] = a[up]; i = up
    }
    a[i] = item
  }
  pop() {
    const a = this.items, first = a[0], last = a.pop()
    if (a.length) {
      let i = 0
      for (;;) {
        let k = 2 * i + 1
        if (k >= a.length) break
        if (k + 1 < a.length && a[k + 1].cost < a[k].cost) k++
        if (a[k].cost >= last.cost) break
        a[i] = a[k]; i = k
      }
      a[i] = last
    }
    return first
  }
  get size() { return this.items.length }
}

// O carro como pontos soltos no ar, juntos por material. `take` acrescenta triângulos de
// um grupo, e `shrink(alvo)` devolve a malha com no máximo tantos. Pode ser chamado de
// novo com um alvo menor: ele continua de onde parou.
class Thin {
  constructor() {
    this.at = []; this.group = []; this.leans = []; this.near = []; this.q = []; this.age = []
    this.tris = []; this.alive = 0
    this.known = new Map(); this.heap = null
  }
  corner(p, n, area, group) {
    const key = `${group}|${Math.round(p[0] / WELD_M)}|${Math.round(p[1] / WELD_M)}|${Math.round(p[2] / WELD_M)}`
    let i = this.known.get(key)
    if (i === undefined) {
      i = this.at.push([...p]) - 1
      this.known.set(key, i)
      this.group.push(group); this.leans.push([]); this.near.push(new Set()); this.q.push(new Float64Array(10)); this.age.push(0)
    }
    this.lean(i, n, area)
    return i
  }
  lean(i, n, area) {
    for (const one of this.leans[i]) {
      if (dot(unit(one), n) > SMOOTH) { for (let k = 0; k < 3; k++) one[k] += n[k] * area; return }
    }
    this.leans[i].push([n[0] * area, n[1] * area, n[2] * area])
  }
  // `weight` diz quanto o formato deste grupo importa.
  take(positions, normals, indices, keep, group, weight) {
    for (let t = 0; t < indices.length / 3; t++) {
      if (keep && !keep[t]) continue
      const [a, b, c] = [0, 1, 2].map(k => indices[3 * t + k])
      const [p, q, r] = [a, b, c].map(i => [positions[3 * i], positions[3 * i + 1], positions[3 * i + 2]])
      const way = keep && keep[t] === 2 ? -1 : 1
      const [l, m, n] = [a, b, c].map(i => unit([normals[3 * i] * way, normals[3 * i + 1] * way, normals[3 * i + 2] * way]))
      let face = cross([q[0] - p[0], q[1] - p[1], q[2] - p[2]], [r[0] - p[0], r[1] - p[1], r[2] - p[2]])
      const area = Math.hypot(...face) / 2
      if (area < 1e-10) continue
      const corners = [this.corner(p, l, area, group), this.corner(q, m, area, group), this.corner(r, n, area, group)]
      if (new Set(corners).size < 3) continue
      if (dot(face, [l[0] + m[0] + n[0], l[1] + m[1] + n[1], l[2] + m[2] + n[2]]) < 0) { corners.reverse(); face = face.map(v => -v) }
      const id = this.tris.push(corners) - 1
      this.alive++
      for (const i of corners) this.near[i].add(id)
      this.plane(corners, unit(face), p, area * weight)
    }
    ;(this.weights ??= new Map()).set(group, weight)
  }
  plane(corners, n, p, w) {
    const d = -dot(n, p), v = [n[0], n[1], n[2], d]
    for (const i of corners) {
      const q = this.q[i]
      let k = 0
      for (let r = 0; r < 4; r++) for (let c = r; c < 4; c++) q[k++] += v[r] * v[c] * w
    }
  }
  static cost(q, [x, y, z]) {
    return q[0] * x * x + 2 * q[1] * x * y + 2 * q[2] * x * z + 2 * q[3] * x + q[4] * y * y + 2 * q[5] * y * z + 2 * q[6] * y + q[7] * z * z + 2 * q[8] * z + q[9]
  }
  // As beiradas soltas de uma chapa ganham uma parede de pé, para o contorno ficar.
  fence() {
    const edges = new Map()
    this.tris.forEach((t, id) => {
      for (let k = 0; k < 3; k++) {
        const a = t[k], b = t[(k + 1) % 3], key = a < b ? a * 4194304 + b : b * 4194304 + a
        const old = edges.get(key)
        if (old) old.count++
        else edges.set(key, { a, b, id, count: 1 })
      }
    })
    for (const { a, b, id, count } of edges.values()) {
      if (count > 1) continue
      const t = this.tris[id], [p, q, r] = t.map(i => this.at[i])
      const face = unit(cross([q[0] - p[0], q[1] - p[1], q[2] - p[2]], [r[0] - p[0], r[1] - p[1], r[2] - p[2]]))
      const way = [0, 1, 2].map(k => this.at[b][k] - this.at[a][k]), long2 = dot(way, way)
      this.plane([a, b], unit(cross(way, face)), this.at[a], long2 * EDGE * .1 * this.weights.get(this.group[a]))
    }
    return edges
  }
  offer(a, b) {
    const q = this.q[a].map((v, k) => v + this.q[b][k]), p = this.at[a], r = this.at[b]
    const spots = [p, r, [0, 1, 2].map(k => (p[k] + r[k]) / 2)]
    // O melhor lugar para os dois juntos, se houver um só e ele estiver por perto.
    const [aa, ab, ac, ad, bb, bc, bd, cc, cd] = q
    const det = aa * (bb * cc - bc * bc) - ab * (ab * cc - bc * ac) + ac * (ab * bc - bb * ac)
    if (Math.abs(det) > 1e-18) {
      const s = [
        -(ad * (bb * cc - bc * bc) - ab * (bd * cc - bc * cd) + ac * (bd * bc - bb * cd)) / det,
        -(aa * (bd * cc - cd * bc) - ad * (ab * cc - bc * ac) + ac * (ab * cd - bd * ac)) / det,
        -(aa * (bb * cd - bc * bd) - ab * (ab * cd - bd * ac) + ad * (ab * bc - bb * ac)) / det,
      ]
      const far = Math.hypot(p[0] - r[0], p[1] - r[1], p[2] - r[2])
      if (Math.hypot(s[0] - spots[2][0], s[1] - spots[2][1], s[2] - spots[2][2]) < far * 1.2) spots.unshift(s)
    }
    let best = null, cost = Infinity
    for (const s of spots) { const c = Thin.cost(q, s); if (c < cost - 1e-15) { cost = c; best = s } }
    const long = Math.hypot(p[0] - r[0], p[1] - r[1], p[2] - r[2])
    this.heap.push({ cost: Math.max(cost, 0) + 1e-9 * long, a, b, to: best, ages: this.age[a] + this.age[b] })
  }
  flips(i, other, to) {
    for (const id of this.near[i]) {
      const t = this.tris[id]
      if (t.includes(other)) continue
      const old = t.map(k => this.at[k]), now = t.map(k => k === i ? to : this.at[k])
      const face = ([p, q, r]) => cross([q[0] - p[0], q[1] - p[1], q[2] - p[2]], [r[0] - p[0], r[1] - p[1], r[2] - p[2]])
      const before = face(old), after = face(now), size = Math.hypot(...after)
      if (size < 1e-12 || dot(before, after) < .25 * Math.hypot(...before) * size) return true
    }
    return false
  }
  shrink(target) {
    if (!this.heap) {
      this.heap = new Heap()
      for (const { a, b } of this.fence().values()) this.offer(a, b)
    }
    while (this.alive > target && this.heap.size) {
      const { a, b, to, ages } = this.heap.pop()
      if (!this.near[a] || !this.near[b] || this.age[a] + this.age[b] !== ages) continue
      if (this.flips(a, b, to) || this.flips(b, a, to)) continue
      for (const id of this.near[b]) {
        const t = this.tris[id]
        if (t.includes(a)) { for (const i of t) if (i !== b) this.near[i].delete(id); this.tris[id] = null; this.alive-- }
        else { t[t.indexOf(b)] = a; this.near[a].add(id) }
      }
      this.at[a] = to
      for (let k = 0; k < 10; k++) this.q[a][k] += this.q[b][k]
      for (const n of this.leans[b]) { const size = Math.hypot(...n); if (size > 0) this.lean(a, n.map(v => v / size), size) }
      this.near[b] = null; this.leans[b] = null
      this.age[a] = ages + 1
      const around = new Set()
      for (const id of this.near[a]) for (const i of this.tris[id]) if (i !== a) around.add(i)
      for (const i of around) this.offer(a, i)
    }
    return this.bake()
  }
  // Uma lista por grupo: posições e normais de cada canto, três cantos por triângulo.
  bake() {
    const out = new Map()
    for (const t of this.tris) {
      if (!t) continue
      const group = this.group[t[0]], [p, q, r] = t.map(i => this.at[i])
      const face = unit(cross([q[0] - p[0], q[1] - p[1], q[2] - p[2]], [r[0] - p[0], r[1] - p[1], r[2] - p[2]]))
      if (!out.has(group)) out.set(group, { positions: [], normals: [] })
      const { positions, normals } = out.get(group)
      for (const i of t) {
        let best = face, most = .45
        for (const n of this.leans[i]) { const one = unit(n), d = dot(one, face); if (d > most) { most = d; best = one } }
        positions.push(...this.at[i]); normals.push(...best)
      }
    }
    return out
  }
}

module.exports = { Thin, look, unit, dot, cross }
