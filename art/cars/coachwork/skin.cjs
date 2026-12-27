// A chapa de um carro como uma conta: `f(x, y, z)` dá quanto o ponto está fora
// (positivo) ou dentro (negativo). Dela saem os painéis, cada um cortado pelo
// próprio contorno, com a quina virada e a parede que desce na fresta.
// Metros, +X à direita, +Y para cima, frente em -Z. O carro é simétrico: a conta
// recebe sempre x positivo.

const { add, sub, scale, dot, cross, unit, lerp, clamp, smooth } = require("../hatch-v3/shapes.cjs")
const { fill } = require("./weave.cjs")

/* ---------- curvas ---------- */
// Curva que passa por [x, y] sem ondular entre um e outro, já em tabela.
function curve(points, samples = 1500) {
  const P = [...points].sort((a, b) => a[0] - b[0]), n = P.length
  const d = P.slice(1).map((p, i) => (p[1] - P[i][1]) / (p[0] - P[i][0]))
  const m = P.map((_, i) => i === 0 ? d[0] : i === n - 1 ? d[n - 2] : d[i - 1] * d[i] <= 0 ? 0 : (d[i - 1] + d[i]) / 2)
  d.forEach((k, i) => {
    if (k === 0) { m[i] = 0; m[i + 1] = 0; return }
    const s = Math.hypot(m[i] / k, m[i + 1] / k)
    if (s > 3) { m[i] *= 3 / s; m[i + 1] *= 3 / s }
  })
  const at = x => {
    let i = 0
    while (i < n - 2 && x > P[i + 1][0]) i++
    const h = P[i + 1][0] - P[i][0], t = clamp((x - P[i][0]) / h), u = t * t, w = u * t
    return (2 * w - 3 * u + 1) * P[i][1] + (w - 2 * u + t) * h * m[i] + (3 * u - 2 * w) * P[i + 1][1] + (w - u) * h * m[i + 1]
  }
  return table(at, P[0][0], P[n - 1][0], samples)
}
function table(at, from, to, samples) {
  const values = Float64Array.from({ length: samples + 1 }, (_, i) => at(lerp(from, to, i / samples)))
  const pace = samples / (to - from)
  return x => {
    const f = (x - from) * pace
    if (f <= 0) return values[0]
    if (f >= samples) return values[samples]
    const i = f | 0
    return values[i] + (values[i + 1] - values[i]) * (f - i)
  }
}
// Linha quebrada com as quinas gastas em `soft` metros: chapa dobrada na prensa.
function folded(points, soft = .006, samples = 3000) {
  const P = [...points].sort((a, b) => a[0] - b[0])
  const line = x => {
    let i = 0
    while (i < P.length - 2 && x > P[i + 1][0]) i++
    return lerp(P[i][1], P[i + 1][1], (x - P[i][0]) / (P[i + 1][0] - P[i][0]))
  }
  const at = x => {
    let sum = 0
    for (let k = -4; k <= 4; k++) sum += line(x + soft * k / 4)
    return sum / 9
  }
  return table(at, P[0][0], P[P.length - 1][0], samples)
}

// Encontro de duas superfícies com um raio na quina: por fora e por dentro.
function rounded(a, b, r) {
  const u = a + r, v = b + r
  if (u <= 0 || v <= 0) return a > b ? a : b
  return Math.sqrt(u * u + v * v) - r
}
const welded = (a, b, r) => -rounded(-a, -b, r)

// Perfil de lataria redonda: distância até uma linha que passa macia por [u, v], para
// quando ela sobe, vira e desce e não cabe numa `curve`. Positiva à esquerda de quem
// anda pela linha. Depois das pontas segue reto.
function lane(points, { step = .004, soft = 50 } = {}) {
  const rough = flow(points, step), far = rough.reduce((s, p, i) => (s.push(i ? s[i - 1] + Math.hypot(p[0] - rough[i - 1][0], p[1] - rough[i - 1][1]) : 0), s), [])
  const n = Math.ceil(far[far.length - 1] / step), pace = far[far.length - 1] / n
  let k = 0, line = Array.from({ length: n + 1 }, (_, i) => {
    while (k < far.length - 2 && far[k + 1] < i * pace) k++
    const t = clamp((i * pace - far[k]) / (far[k + 1] - far[k] || 1))
    return [lerp(rough[k][0], rough[k + 1][0], t), lerp(rough[k][1], rough[k + 1][1], t)]
  })
  for (let pass = 0; pass < soft; pass++) line = line.map((p, i) => i && i < n ? p.map((v, j) => (line[i - 1][j] + 2 * v + line[i + 1][j]) / 4) : p)
  const T = line.map((_, i) => {
    const a = line[Math.max(i - 1, 0)], b = line[Math.min(i + 1, n)], d = Math.hypot(b[0] - a[0], b[1] - a[1])
    return [(b[0] - a[0]) / d, (b[1] - a[1]) / d]
  })
  // Quanto a linha vira à direita por metro: de longe, um passo de lado anda pouco nela.
  const turns = T.map((_, i) => { const a = T[Math.max(i - 2, 0)], b = T[Math.min(i + 2, n)]; return (a[1] * b[0] - a[0] * b[1]) / (4 * pace) })
  const CELL = .03, first = new Map()
  const guess = (u, v) => {
    const a = Math.round(u / CELL), b = Math.round(v / CELL), key = a * 8192 + b
    let best = first.get(key)
    if (best === undefined) {
      let least = Infinity
      line.forEach(([x, y], i) => { const d = (x - a * CELL) ** 2 + (y - b * CELL) ** 2; if (d < least) { least = d; best = i } })
      first.set(key, best)
    }
    return best
  }
  return (u, v) => {
    let i = guess(u, v), t = 0
    for (let pass = 0; pass < 10; pass++) {
      const a = u - line[i][0], b = v - line[i][1], out = b * T[i][0] - a * T[i][1]
      t = (a * T[i][0] + b * T[i][1]) / pace / Math.max(1 + out * turns[i], .25)
      const next = clamp(i + Math.round(t), 0, n)
      if (next === i) break
      i = next
    }
    const s = clamp(i + t, 0, n), j = Math.min(Math.floor(s), n - 1), w = s - j
    const tx = lerp(T[j][0], T[j + 1][0], w), ty = lerp(T[j][1], T[j + 1][1], w), long = Math.hypot(tx, ty)
    return ((v - lerp(line[j][1], line[j + 1][1], w)) * tx - (u - lerp(line[j][0], line[j + 1][0], w)) * ty) / long
  }
}

/* ---------- vistas ---------- */
// De onde se olha um painel: `way` é o rumo do raio que entra na chapa.
function view(way) {
  const d = unit(way)
  const U = Math.abs(d[1]) > .97 ? [1, 0, 0] : unit(cross(d, [0, 1, 0]))
  const V = cross(U, d)
  return {
    way: () => d, flat: p => [dot(p, U), dot(p, V)],
    ray: ([u, v]) => ({ from: sub(add(scale(U, u), scale(V, v)), scale(d, 3)), way: d }),
  }
}
// Vista que dá a volta no para-choque: reta no meio, gira em torno de um pivô em
// cada canto e segue reta pela lateral. `end` é -1 na frente e 1 atrás. Com
// `dive`, o olhar vem um pouco de cima e enxerga também o topo da peça.
function around({ end, straight, pivot, turn = .35, dive = 0 }) {
  const quarter = turn * Math.PI / 2
  const ray = ([s, v]) => {
    const side = s < 0 ? -1 : 1, far = Math.abs(s)
    const a = clamp((far - straight) / turn, 0, Math.PI / 2), past = Math.max(0, far - straight - quarter)
    const way = [-side * Math.sin(a), 0, -end * Math.cos(a)]
    const base = far <= straight ? [s, pivot] : [side * straight, pivot - end * past]
    return { from: [base[0] - way[0] * 3, v + dive * 3, base[1] - way[2] * 3], way: unit([way[0], -dive, way[2]]) }
  }
  const flat = ([x, y, z]) => {
    const side = x < 0 ? -1 : 1, far = Math.abs(x) - straight, ahead = (z - pivot) * end
    if (far <= 0 && ahead > 0) return [x, y - dive * ahead]
    if (ahead <= 0) return [side * (straight + quarter - ahead), y - dive * far]
    return [side * (straight + turn * Math.atan2(far, ahead)), y - dive * Math.hypot(far, ahead)]
  }
  // De frente para o carro o X cresce para a esquerda de quem olha: a folha sai
  // espelhada, e quem recorta precisa saber para onde é dentro.
  return { ray, flat, way: q => ray(q).way, mirrored: end < 0 }
}
// Vista de peça redonda: cada raio vem de fora para o ponto `at`. A folha abre em volta
// do eixo `pole`, "x" para o para-lama, que tem a roda no meio, e "y" para a cabine.
function dome(at, pole = "x", S = 1) {
  const turn = pole === "x" ? ([x, y, z]) => [x, -z, y] : ([x, y, z]) => [y, x, z]
  const back = pole === "x" ? ([a, b, c]) => [a, c, -b] : ([a, b, c]) => [b, a, c]
  const ray = ([u, v]) => {
    const far = Math.hypot(u, v), a = far / S, k = far ? Math.sin(a) / far : 0, d = back([Math.cos(a), u * k, v * k])
    return { from: add(at, scale(d, 3)), way: scale(d, -1) }
  }
  const flat = p => {
    const [a, b, c] = turn(sub(p, at)), wide = Math.hypot(b, c), k = wide ? Math.atan2(wide, a) * S / wide : 0
    return [b * k, c * k]
  }
  return { ray, flat, way: q => ray(q).way, mirrored: pole === "y" }
}
const VIEWS = {
  side: view([-1, 0, 0]), top: view([0, -1, 0]), front: view([0, 0, 1]), rear: view([0, 0, -1]),
  shoulder: view([-1, -.8, 0]), roofside: view([-1, -.55, 0]),
  cornerFront: view([-.8, 0, 1]), cornerRear: view([-.8, 0, -1]),
  hoodFront: view([0, -1, .35]), hatch: view([0, -.7, -1]), screen: view([0, -.8, 1]),
}
const eye = v => typeof v === "string" ? VIEWS[v] : v

/* ---------- linhas ---------- */
const length = path => path.slice(1).reduce((s, p, i) => s + Math.hypot(...sub(p, path[i])), 0)
// Mesma linha, com um ponto a cada `step`, preservando as quinas.
function dense(path, step = .012, closed = false) {
  const out = [], n = path.length
  for (let i = 0; i < (closed ? n : n - 1); i++) {
    const a = path[i], b = path[(i + 1) % n]
    const k = Math.max(1, Math.round(Math.hypot(...a.map((v, j) => b[j] - v)) / step))
    for (let j = 0; j < k; j++) out.push(a.map((v, q) => lerp(v, b[q], j / k)))
  }
  if (!closed) out.push(path[n - 1])
  return out
}
// Curva macia por pontos soltos, em qualquer número de dimensões.
function flow(points, step = .012, closed = false) {
  const n = points.length, out = []
  const at = i => closed ? points[(i + n) % n] : points[clamp(i, 0, n - 1)]
  for (let i = 0; i < (closed ? n : n - 1); i++) {
    const [p, a, b, q] = [at(i - 1), at(i), at(i + 1), at(i + 2)]
    const k = Math.max(2, Math.round(Math.hypot(...a.map((v, j) => b[j] - v)) / step))
    for (let j = 0; j < k; j++) {
      const t = j / k, u = t * t, w = u * t
      out.push(a.map((v, c) => .5 * (2 * v + (b[c] - p[c]) * t + (2 * p[c] - 5 * v + 4 * b[c] - q[c]) * u + (3 * v - p[c] - 3 * b[c] + q[c]) * w)))
    }
  }
  if (!closed) out.push(points[n - 1])
  return out
}
// Como `flow`, para pontos espalhados sem régua: a curva não passa da conta entre
// um ponto longe e um perto, e os pontos de saída ficam todos à mesma distância.
function glide(points, step = .012, closed = false) {
  const n = points.length, rough = []
  const at = i => closed ? points[(i + 2 * n) % n] : i < 0 ? points[0].map((v, k) => 2 * v - points[1][k]) : i >= n ? points[n - 1].map((v, k) => 2 * v - points[n - 2][k]) : points[i]
  for (let i = 0; i < (closed ? n : n - 1); i++) {
    const P = [at(i - 1), at(i), at(i + 1), at(i + 2)], T = [0]
    for (let k = 1; k < 4; k++) T.push(T[k - 1] + Math.sqrt(Math.hypot(...P[k].map((v, j) => v - P[k - 1][j]))))
    const mid = (a, b, from, to, t) => a.map((v, j) => (v * (to - t) + b[j] * (t - from)) / (to - from))
    const k = Math.max(4, Math.ceil(Math.hypot(...P[1].map((v, j) => P[2][j] - v)) / step * 4))
    for (let j = 0; j < k; j++) {
      const t = lerp(T[1], T[2], j / k), A = [0, 1, 2].map(q => mid(P[q], P[q + 1], T[q], T[q + 1], t)), B = [0, 1].map(q => mid(A[q], A[q + 1], T[q], T[q + 2], t))
      rough.push(mid(B[0], B[1], T[1], T[2], t))
    }
  }
  rough.push(closed ? rough[0] : points[n - 1])
  const far = [0]
  for (let i = 1; i < rough.length; i++) far.push(far[i - 1] + Math.hypot(...rough[i].map((v, j) => v - rough[i - 1][j])))
  const m = Math.max(2, Math.round(far[far.length - 1] / step)), out = []
  for (let i = 0, k = 0; i < (closed ? m : m + 1); i++) {
    const d = far[far.length - 1] * i / m
    while (k < far.length - 2 && far[k + 1] < d) k++
    const t = clamp((d - far[k]) / (far[k + 1] - far[k] || 1))
    out.push(rough[k].map((v, j) => lerp(v, rough[k + 1][j], t)))
  }
  return out
}
// Polígono com cada canto arredondado: [u, v] ou [u, v, raio].
function corners(points, r = .02, steps = 5) {
  const n = points.length
  return points.flatMap((c, i) => {
    const p = points[(i + n - 1) % n], q = points[(i + 1) % n], own = c[2] ?? r
    const far = a => Math.hypot(a[0] - c[0], a[1] - c[1])
    if (own <= 0) return [[c[0], c[1]]]
    const k = Math.min(own, far(p) * .48, far(q) * .48)
    const [a, b] = [p, q].map(e => [0, 1].map(j => lerp(c[j], e[j], k / far(e))))
    return Array.from({ length: steps + 1 }, (_, s) => {
      const t = s / steps
      return [0, 1].map(j => (1 - t) ** 2 * a[j] + 2 * t * (1 - t) * c[j] + t * t * b[j])
    })
  })
}
// Linhas paralelas a uma linha 2D, às distâncias pedidas: os trilhos de um vinco.
const rails = (path, offsets, step = .016, closed = false) => {
  const line = dense(path, step, closed), n = line.length
  return offsets.flatMap(far => line.map((p, i) => {
    const a = line[closed ? (i + n - 1) % n : Math.max(i - 1, 0)], b = line[closed ? (i + 1) % n : Math.min(i + 1, n - 1)]
    const k = Math.hypot(b[0] - a[0], b[1] - a[1]) || 1
    return [p[0] - (b[1] - a[1]) / k * far, p[1] + (b[0] - a[0]) / k * far]
  }))
}
const arc = (cx, cy, r, from, to, n = 40) => Array.from({ length: n + 1 }, (_, i) => {
  const a = lerp(from, to, i / n) * Math.PI / 180
  return [cx + r * Math.cos(a), cy + r * Math.sin(a)]
})
const flipped = path => path.map(([x, y, z]) => [-x, y, z])

/* ---------- malha ---------- */
// Triângulos com a normal de cada ponto já conhecida.
class Mesh {
  constructor() { this.positions = []; this.normals = []; this.indices = [] }
  point(p, n) {
    this.positions.push(...p); this.normals.push(...n)
    return this.positions.length / 3 - 1
  }
  // Vira o triângulo para o lado da normal dos próprios pontos.
  tri(a, b, c) {
    const at = i => this.positions.slice(i * 3, i * 3 + 3), up = i => this.normals.slice(i * 3, i * 3 + 3)
    const face = cross(sub(at(b), at(a)), sub(at(c), at(a)))
    if (Math.hypot(...face) < 1e-12) return
    if (dot(face, add(add(up(a), up(b)), up(c))) < 0) this.indices.push(a, c, b)
    else this.indices.push(a, b, c)
  }
  // Faixa entre duas linhas de mesma contagem, já com índices.
  strip(one, two, closed = true) {
    const n = one.length
    for (let i = 0; i < (closed ? n : n - 1); i++) {
      const j = (i + 1) % n
      this.tri(one[i], one[j], two[j]); this.tri(one[i], two[j], two[i])
    }
  }
  join({ positions, normals, indices }) {
    const base = this.positions.length / 3
    for (const v of positions) this.positions.push(v)
    for (const v of normals) this.normals.push(v)
    for (const i of indices) this.indices.push(base + i)
    return this
  }
  mirrored() {
    const other = new Mesh()
    other.positions = this.positions.map((v, i) => i % 3 ? v : -v)
    other.normals = this.normals.map((v, i) => i % 3 ? v : -v)
    for (let i = 0; i < this.indices.length; i += 3) other.indices.push(this.indices[i], this.indices[i + 2], this.indices[i + 1])
    return other
  }
}

// Primeiro par de lados de um contorno que se cruzam: [i, j, ponto].
function crossing(ring) {
  const n = ring.length
  for (let i = 0; i < n; i++) {
    const a = ring[i], b = ring[(i + 1) % n]
    for (let k = 2; k < n - 1; k++) {
      const j = (i + k) % n, c = ring[j], d = ring[(j + 1) % n]
      const r = [b[0] - a[0], b[1] - a[1]], s = [d[0] - c[0], d[1] - c[1]], q = [c[0] - a[0], c[1] - a[1]]
      const whole = r[0] * s[1] - r[1] * s[0]
      if (Math.abs(whole) < 1e-18) continue
      const t = (q[0] * s[1] - q[1] * s[0]) / whole, u = (q[0] * r[1] - q[1] * r[0]) / whole
      if (t > 0 && t < 1 && u > 0 && u < 1) return [i, j, [a[0] + r[0] * t, a[1] + r[1] * t], k]
    }
  }
  return null
}
// Encolher um contorno dá nó nos cantos fechados: corta a voltinha fora.
function untangle(ring, frames, name) {
  for (let pass = 0; pass < 20; pass++) {
    const found = crossing(ring)
    if (!found) return [ring, frames]
    const [i, j, at, k] = found, n = ring.length
    if (Math.min(k, n - k) > 14) throw Error(`${name} crosses itself between points ${i} and ${j} of ${n}`)
    // A volta curta vai de i + 1 até j; a outra é o contorno de verdade.
    const [from, count] = k <= n / 2 ? [(i + 1) % n, k] : [(j + 1) % n, n - k]
    const gone = new Set(Array.from({ length: count }, (_, q) => (from + q) % n))
    const keep = (from + (count >> 1)) % n
    const points = [], own = []
    ring.forEach((p, q) => {
      if (gone.has(q) && q !== keep) return
      points.push(q === keep ? at : p); own.push(frames[q])
    })
    ring = points; frames = own
  }
  return [ring, frames]
}

// Recorte que encosta na borda, ou borda que cruza a si mesma, não tem malha
// possível: melhor parar e dizer onde.
function apartRings(rings, name) {
  const sides = rings.flatMap((ring, r) => ring.map((a, i) => [a, ring[(i + 1) % ring.length], r, i, ring.length]))
  const turn = (a, b, c) => (b[0] - a[0]) * (c[1] - a[1]) - (b[1] - a[1]) * (c[0] - a[0])
  for (let i = 0; i < sides.length; i++) for (let j = i + 1; j < sides.length; j++) {
    const [a, b, r, m, n] = sides[i], [c, d, s, k] = sides[j]
    if (r === s && (k - m <= 1 || k - m === n - 1)) continue
    if (Math.max(a[0], b[0]) < Math.min(c[0], d[0]) || Math.max(c[0], d[0]) < Math.min(a[0], b[0])) continue
    if (Math.max(a[1], b[1]) < Math.min(c[1], d[1]) || Math.max(c[1], d[1]) < Math.min(a[1], b[1])) continue
    if (turn(a, b, c) * turn(a, b, d) < 0 && turn(c, d, a) * turn(c, d, b) < 0)
      throw Error(`${name}: ring ${r} meets ring ${s} at ${a.map(v => v.toFixed(3))}`)
  }
}

/* ---------- chapa ---------- */
class Skin {
  constructor(f) { this.f = (x, y, z) => f(Math.abs(x), y, z) }

  // Primeiro ponto da chapa que o raio encontra, a no máximo `reach` metros.
  hit(from, way, reach = 6) {
    const at = t => this.f(from[0] + way[0] * t, from[1] + way[1] * t, from[2] + way[2] * t)
    let low = 0, value = at(0)
    if (value <= 0) return null
    for (let t = 0; t < reach;) {
      // A conta é quase uma distância: dá para andar por ela sem furar nada.
      t += clamp(value * .55, .004, .25)
      const next = at(t)
      if (next <= 0) {
        let high = t
        for (let k = 0; k < 26; k++) {
          const middle = (low + high) / 2
          if (at(middle) > 0) low = middle; else high = middle
        }
        return add(from, scale(way, (low + high) / 2))
      }
      low = t; value = next
    }
    return null
  }
  // O ponto da chapa que aparece em (u, v) numa vista.
  at(name, q) {
    const { from, way } = eye(name).ray(q)
    return this.hit(from, way)
  }
  normal([x, y, z], e = .0012) {
    const f = this.f
    return unit([f(x + e, y, z) - f(x - e, y, z), f(x, y + e, z) - f(x, y - e, z), f(x, y, z + e) - f(x, y, z - e)])
  }
  // Leva uma linha desenhada numa vista para cima da chapa. De lado ela é escrita
  // em [z, y]; de cima, em [x, z]; de frente e de trás, em [x, y].
  trace(name, path, step = .012, closed = false) {
    return this.drape(name, dense(path, step, closed).map(([a, b]) => name === "side" ? [0, b, a] : name === "top" ? [a, 0, b] : [a, b, 0]))
  }
  // O mesmo para pontos 3D marcados no olho: cada um anda no rumo da vista.
  drape(name, path) {
    const from = eye(name)
    return path.map(p => {
      const found = this.at(from, from.flat(p))
      if (!found) throw Error(`Nothing under ${typeof name === "string" ? name : "view"} at ${p.map(v => v.toFixed(3))}`)
      return found
    })
  }

  /* Um painel. `outline` é a volta dele na chapa e `holes`, os recortes, todos em
     pontos 3D. `gap` é a fresta inteira, dividida com o vizinho; `bevel`, a quina
     virada; `depth`, a altura da parede. `sink` afunda o painel: um número ou uma
     conta do ponto e da normal. `step` é o tamanho do triângulo na parte lisa, e
     `seeds`, pontos ao longo dos vincos, para a malha acompanhar a dobra. Com
     `halved`, o painel é a metade direita de uma peça: a beirada em x = 0 passa um fio
     para dentro da outra metade, que é o espelho dela, e não ganha fresta. Serve para o
     que dá a volta nos dois lados. */
  panel(mesh, { from, outline, holes = [], seeds = [], gap = .005, bevel = .003, depth = .014, sink = 0, step = .045, fine = .009, turn = 9, wall = true, halved = false, most }) {
    const seenFrom = eye(from), flat = seenFrom.flat
    const deep = typeof sink === "function" ? sink : () => sink
    const lift = q => {
      const p = this.at(seenFrom, q)
      return p && { p, n: this.normal(p) }
    }
    const area = ring => ring.reduce((s, p, i) => {
      const q = ring[(i + 1) % ring.length]
      return s + p[0] * q[1] - p[1] * q[0]
    }, 0)
    const clean = path => path.filter((p, i) => Math.hypot(...sub(p, path[(i + 1) % path.length])) > 1e-4)
    const rings = [outline, ...holes].map((path, r) => {
      const ring = clean(path)
      // Fora anda num sentido e furo no outro: a chapa fica sempre à esquerda.
      return area(ring.map(flat)) > 0 === (r === 0) !== Boolean(seenFrom.mirrored) ? ring : ring.reverse()
    })
    const frames = rings.map(ring => {
      const n = ring.map(p => {
        const m = this.normal(p), d = seenFrom.way(flat(p))
        return dot(m, d) < 0 ? m : scale(d, -1)
      })
      return ring.map((p, i) => {
        const a = ring[(i + ring.length - 1) % ring.length], b = ring[(i + 1) % ring.length]
        const one = unit(cross(n[i], unit(sub(p, a)))), two = unit(cross(n[i], unit(sub(b, p))))
        const middle = unit(add(one, two)), stretch = 1 / Math.max(.45, dot(middle, one))
        return { p, n: n[i], inward: scale(middle, stretch), out: scale(middle, -1) }
      })
    })
    const edge = gap / 2
    const joins = p => halved && Math.abs(p[0]) < 1e-5
    const shrunk = ({ p, inward }) => {
      const q = add(p, scale(inward, edge + bevel))
      return joins(p) ? [-2e-5, q[1], q[2]] : q
    }
    const inner = frames.map((ring, r) => {
      const name = `Panel at ${outline[0].map(v => v.toFixed(2))}, ring ${r}`
      const [points, own] = untangle(ring.map(f => flat(shrunk(f))), ring, name)
      frames[r] = own
      return points
    })
    apartRings(inner, `Panel at ${outline[0].map(v => v.toFixed(2))}`)
    const seen = new Map()
    const look = q => {
      const key = q[0] + "," + q[1]
      if (!seen.has(key)) seen.set(key, lift(q))
      return seen.get(key)
    }
    const least = Math.cos(turn * Math.PI / 180)
    const bend = (p, q) => {
      const a = look(p), b = look(q)
      if (!a || !b) return false
      const far = Math.hypot(...sub(a.p, b.p))
      if (far < fine * 2) return false
      if (dot(a.n, b.n) < least) return true
      // Um vinco inteiro pode caber entre dois pontos de normal igual.
      const c = look([(p[0] + q[0]) / 2, (p[1] + q[1]) / 2])
      return c && far > fine * 3 && Math.min(dot(a.n, c.n), dot(b.n, c.n)) < least
    }
    const { points, triangles, loops, lost } = fill(inner, { step, bend, most, seeds: seeds.map(flat) })
    if (Math.abs(lost) > 2e-6) {
      const at = outline[0].map(v => v.toFixed(2))
      console.warn(`Panel starting at ${at}: ${(lost * 1e4).toFixed(2)} cm² do not match its outline`)
    }
    const index = new Map()
    const place = i => {
      if (index.has(i)) return index.get(i)
      let found = look(points[i])
      if (!found) {
        // Rente à silhueta o raio passa por fora: usar o ponto da borda.
        let best = Infinity
        for (const ring of frames) for (const { p, n, inward } of ring) {
          const at = add(p, scale(inward, edge + bevel)), q = flat(at), far = Math.hypot(q[0] - points[i][0], q[1] - points[i][1])
          if (far < best) { best = far; found = { p: at, n } }
        }
      }
      const { p, n } = found
      const id = mesh.point(sub(p, scale(n, deep(p, n))), n)
      index.set(i, id)
      return id
    }
    for (const [a, b, c] of triangles) {
      const [i, j, k] = [place(a), place(b), place(c)]
      mesh.tri(i, j, k)
    }
    if (!wall) return mesh
    loops.forEach((loop, r) => {
      const frame = frames[r]
      const near = i => {
        // Pontos acrescentados entre dois do contorno pegam a média deles.
        let best = 0, far = Infinity
        inner[r].forEach((q, k) => {
          const e = Math.hypot(q[0] - points[i][0], q[1] - points[i][1])
          if (e < far) { far = e; best = k }
        })
        return frame[best]
      }
      const top = loop.map(place)
      const rows = loop.map(i => {
        const { p, n, out } = near(i), id = place(i), at = mesh.positions.slice(id * 3, id * 3 + 3)
        if (joins(p)) return [id, mesh.point(at, n), mesh.point(sub(at, scale(n, depth)), n)]
        const lip = add(at, sub(scale(out, bevel), scale(n, bevel * .8)))
        const slant = unit(add(n, out)), low = sub(add(at, scale(out, bevel)), scale(n, depth))
        // Altura negativa sobe: é o copo de um farol, visto por dentro.
        const facing = depth < 0 ? scale(out, -1) : out
        return [mesh.point(lip, slant), mesh.point(lip, facing), mesh.point(low, facing)]
      })
      if (bevel > 0) mesh.strip(top, rows.map(q => q[0]))
      if (Math.abs(depth) > bevel) mesh.strip(rows.map(q => q[1]), rows.map(q => q[2]))
    })
    return mesh
  }

  /* Perfil corrido sobre a chapa: frisos, borrachas e pingadeiras. `section` é um
     polígono de [para fora, para cima], e `path`, uma linha de pontos na chapa. */
  moulding(mesh, path, section, { closed = false, up = [0, 1, 0], caps = true } = {}) {
    const n = path.length
    const rows = path.map((p, i) => {
      const a = path[closed ? (i + n - 1) % n : Math.max(i - 1, 0)], b = path[closed ? (i + 1) % n : Math.min(i + 1, n - 1)]
      const along = unit(sub(b, a)), out = this.normal(p)
      let side = unit(cross(along, out))
      if (dot(side, typeof up === "function" ? up(p) : up) < 0) side = scale(side, -1)
      return section.map(([o, h]) => add(p, add(scale(out, o), scale(side, h))))
    })
    sweep(mesh, rows, { closed, caps })
    return mesh
  }
}

// Liga seções iguais uma à outra, com as quinas do perfil vivas.
function sweep(mesh, rows, { closed = false, caps = true, round = false } = {}) {
  const k = rows[0].length, all = closed ? [...rows, rows[0]] : rows
  const middle = ring => scale(ring.reduce(add), 1 / ring.length)
  const centres = all.map(middle)
  const faceNormal = (i, j) => {
    const a = all[Math.max(i - 1, 0)], b = all[Math.min(i + 1, all.length - 1)]
    const along = sub(b[j], a[j]), across = sub(all[i][(j + 1) % k], all[i][j])
    const n = unit(cross(along, across)), out = sub(scale(add(all[i][j], all[i][(j + 1) % k]), .5), centres[i])
    return dot(n, out) < 0 ? scale(n, -1) : n
  }
  for (let j = 0; j < k; j++) {
    const ids = all.map((row, i) => {
      const n = faceNormal(i, j)
      const [before, after] = round ? [unit(add(n, faceNormal(i, (j + k - 1) % k))), unit(add(n, faceNormal(i, (j + 1) % k)))] : [n, n]
      return [mesh.point(row[j], before), mesh.point(row[(j + 1) % k], after)]
    })
    mesh.strip(ids.map(q => q[0]), ids.map(q => q[1]), false)
  }
  if (closed || !caps) return mesh
  for (const [ring, next] of [[all[0], all[1]], [all[all.length - 1], all[all.length - 2]]]) {
    const n = unit(sub(middle(ring), middle(next))), hub = mesh.point(middle(ring), n)
    const ids = ring.map(p => mesh.point(p, n))
    ids.forEach((id, i) => mesh.tri(hub, id, ids[(i + 1) % k]))
  }
  return mesh
}

module.exports = {
  Skin, Mesh, eye, curve, folded, lane, table, rounded, welded, view, around, dome, VIEWS, dense, flow, glide, corners, rails, arc, flipped, length, sweep,
}
