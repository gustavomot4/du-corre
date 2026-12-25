// Ferramentas de malha do interior e do kit: vetores, sólidos simples e o
// cálculo das normais. Metros, +X à direita, +Y para cima, frente em -Z.

const lerp = (a, b, t) => a + (b - a) * t
const clamp = (v, a = 0, b = 1) => Math.max(a, Math.min(b, v))
const smooth = t => { t = clamp(t); return t * t * (3 - 2 * t) }
const add = (a, b) => [a[0] + b[0], a[1] + b[1], a[2] + b[2]]
const sub = (a, b) => [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
const scale = (a, k) => [a[0] * k, a[1] * k, a[2] * k]
const dot = (a, b) => a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
const cross = (a, b) => [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
const unit = a => scale(a, 1 / (Math.hypot(...a) || 1))
const range = (n, f) => Array.from({ length: n }, (_, i) => f(i))
const span = (n, a, b) => range(n + 1, i => lerp(a, b, i / n))
const deg = a => a * Math.PI / 180

/* ---------- malha ---------- */
class Soup {
  constructor() { this.triangles = [] }
  tri(a, b, c) { this.triangles.push([a, b, c]) }
  quad(a, b, c, d) { this.tri(a, b, c); this.tri(a, c, d) }
  // Linhas de pontos ligadas entre si; `around` fecha cada linha.
  grid(rows, around = false, keep = () => true) {
    for (let i = 0; i + 1 < rows.length; i++) {
      const n = rows[i].length
      for (let j = 0; j < (around ? n : n - 1); j++) {
        const k = (j + 1) % n
        if (keep(i, j)) this.quad(rows[i][j], rows[i][k], rows[i + 1][k], rows[i + 1][j])
      }
    }
  }
  fan(ring) {
    const middle = scale(ring.reduce(add), 1 / ring.length)
    ring.forEach((p, i) => this.tri(middle, p, ring[(i + 1) % ring.length]))
  }
  place(f) { this.triangles = this.triangles.map(t => t.map(f)); return this }
  join(other) { for (const t of other.triangles) this.triangles.push(t); return this }

  // Suaviza entre faces quase no mesmo plano e mantém as quinas vivas.
  bake(crease = 42) {
    const limit = Math.cos(deg(crease))
    const key = p => p.map(v => Math.round(v * 2e4)).join()
    const faces = [], around = new Map()
    for (const t of this.triangles) {
      const normal = cross(sub(t[1], t[0]), sub(t[2], t[0]))
      if (Math.hypot(...normal) < 1e-9) continue
      faces.push({ t, normal, flat: unit(normal) })
      for (const p of t) {
        const k = key(p)
        if (!around.has(k)) around.set(k, [])
        around.get(k).push(faces.length - 1)
      }
    }
    const positions = [], normals = [], indices = [], seen = new Map()
    for (const { t, flat } of faces) {
      for (const p of t) {
        let sum = [0, 0, 0]
        for (const other of around.get(key(p))) {
          if (dot(faces[other].flat, flat) > limit) sum = add(sum, faces[other].normal)
        }
        const n = unit(sum), id = key(p) + "|" + n.map(v => Math.round(v * 200)).join()
        if (!seen.has(id)) {
          seen.set(id, positions.length / 3)
          positions.push(...p)
          normals.push(...n)
        }
        indices.push(seen.get(id))
      }
    }
    const Index = positions.length / 3 < 65535 ? Uint16Array : Uint32Array
    return {
      positions: new Float32Array(positions), normals: new Float32Array(normals), indices: new Index(indices),
    }
  }
}

/* ---------- formas ---------- */
function roundedBox([w, h, d], r = .006, steps = 2) {
  const soup = new Soup(), half = [w / 2, h / 2, d / 2]
  r = Math.min(r, ...half.map(v => v * .98))
  const cuts = half.map(v => [...span(steps, -v, r - v), ...span(steps, v - r, v)])
  const pull = p => {
    const core = p.map((v, i) => clamp(v, r - half[i], half[i] - r))
    return add(core, scale(unit(sub(p, core)), r))
  }
  for (let axis = 0; axis < 3; axis++) for (const side of [-1, 1]) {
    const a = (axis + 1) % 3, b = (axis + 2) % 3
    soup.grid(cuts[a].map(u => (side > 0 ? cuts[b] : [...cuts[b]].reverse()).map(v => {
      const p = [0, 0, 0]
      p[axis] = side * half[axis]; p[a] = u; p[b] = v
      return pull(p)
    })))
  }
  return soup
}
// Perfil [raio, z] girado em torno de Z.
function lathe(profile, segments = 24) {
  const soup = new Soup()
  soup.grid(profile.map(([r, z]) => range(segments, i => {
    const a = i / segments * Math.PI * 2
    return [r * Math.cos(a), r * Math.sin(a), z]
  })), true)
  return soup
}
function tube(path, radius, segments = 10, closed = false) {
  const soup = new Soup(), n = path.length
  const rows = path.map((p, i) => {
    const before = path[closed ? (i + n - 1) % n : Math.max(i - 1, 0)]
    const after = path[closed ? (i + 1) % n : Math.min(i + 1, n - 1)]
    const along = unit(sub(after, before))
    const u = unit(cross(along, Math.abs(along[2]) < .9 ? [0, 0, 1] : [0, 1, 0])), v = cross(along, u)
    const r = typeof radius === "function" ? radius(i / (n - 1)) : radius
    return range(segments, j => {
      const a = j / segments * Math.PI * 2
      return add(p, add(scale(u, r * Math.cos(a)), scale(v, r * Math.sin(a))))
    })
  })
  if (closed) rows.push(rows[0])
  soup.grid(rows, true)
  if (!closed) { soup.fan(rows[0]); soup.fan([...rows[n - 1]].reverse()) }
  return soup
}
// Linha quebrada com os cantos arredondados.
function bend(points, radius, steps = 4) {
  const out = [points[0]]
  for (let i = 1; i + 1 < points.length; i++) {
    const [p, c, q] = [points[i - 1], points[i], points[i + 1]]
    const far = (a) => Math.hypot(...a.map((v, k) => v - c[k]))
    const k = Math.min(radius, far(p) * .48, far(q) * .48)
    const a = c.map((v, j) => lerp(v, p[j], k / far(p))), b = c.map((v, j) => lerp(v, q[j], k / far(q)))
    for (const t of span(steps, 0, 1)) out.push(c.map((v, j) => (1 - t) ** 2 * a[j] + 2 * t * (1 - t) * v + t * t * b[j]))
  }
  out.push(points[points.length - 1])
  return out
}
const turnX = angle => {
  const c = Math.cos(deg(angle)), s = Math.sin(deg(angle))
  return ([x, y, z]) => [x, y * c - z * s, y * s + z * c]
}
const frame = (at, tilt) => { const turn = turnX(tilt); return p => add(at, turn(p)) }
const tiltX = angle => [Math.sin(deg(angle) / 2), 0, 0, Math.cos(deg(angle) / 2)]
// Quatérnio que leva Z a `normal`, com X na horizontal.
function facing(normal) {
  const z = unit(normal), x = unit(cross([0, 1, 0], z)), y = cross(z, x)
  const w = Math.sqrt(Math.max(0, 1 + x[0] + y[1] + z[2])) / 2
  return [(y[2] - z[1]) / (4 * w), (z[0] - x[2]) / (4 * w), (x[1] - y[0]) / (4 * w), w]
}

module.exports = {
  lerp, clamp, smooth, add, sub, scale, dot, cross, unit, range, span, deg, Soup, roundedBox, lathe, tube, bend, turnX, frame, tiltX, facing,
}
