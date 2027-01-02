// Formas que os volantes, as manoplas, os bancos e a gaiola usam: aro de seção livre,
// chapa com furos e quina chanfrada, costura e massa fundida. Metros, como em shapes.cjs.

const { lerp, clamp, add, sub, scale, cross, dot, unit, range, span, Soup, lathe } = require("../hatch-v3/shapes.cjs")
const { dense, corners } = require("./skin.cjs")
const { stamped, loose } = require("./details.cjs")

const TURN = Math.PI * 2
const circle = (n, r, z = 0, from = 0) => range(n, i => {
  const a = from + i / n * TURN
  return [r * Math.cos(a), r * Math.sin(a), z]
})
const ball = (r, n = 28) => lathe(range(15, i => {
  const a = lerp(-Math.PI / 2, Math.PI / 2, i / 14)
  return [Math.max(0, r * Math.cos(a)), r * Math.sin(a)]
}), n)
// Leva o eixo Z da forma para a direção `way`, com a origem em `at`.
const aim = (at, way) => {
  const z = unit(way), x = unit(cross(Math.abs(z[1]) > .95 ? [0, 0, 1] : [0, 1, 0], z)), y = cross(z, x)
  return p => add(at, add(add(scale(x, p[0]), scale(y, p[1])), scale(z, p[2])))
}
const shift = (soup, by) => soup.place(p => add(p, by))
// Leva uma forma deitada em Z para de pé em Y: o alto dela é `y`.
const upright = ([x, y, z]) => [x, z, -y]

/* ---------- aro ---------- */
// O caminho fechado de um aro, no plano XY: círculo ou, com `flat`, de base reta.
function loop(radius, { flat = null, n = 96, round = .03 } = {}) {
  if (flat === null) return circle(n, radius)
  const half = Math.sqrt(radius ** 2 - flat ** 2), from = Math.atan2(flat, half)
  const arc = range(72, i => { const a = lerp(from, Math.PI - from, i / 71); return [radius * Math.cos(a), radius * Math.sin(a)] })
  // Só as duas quinas de baixo são arredondadas.
  const low = [...arc.slice(-5), [-half + round, flat], [half - round, flat], ...arc.slice(0, 5)]
  const turned = dense(corners([low[0], [...arc[71], .05], [...arc[0], .05], low[low.length - 1]], .05, 9).slice(10, -10), .011)
  return [...arc.slice(5, -5), ...turned].map(([x, y]) => [x, y, 0])
}
// Um aro em volta de `path`. `thick(angulo)` é [para fora, para o motorista], em metros, e
// pode variar: é assim que nasce o apoio dos dedões. Devolve também quem acha um ponto
// da superfície, para a costura andar em cima dela.
function rim(path, thick, { square = 2.2, sides = 18, from = 0, to = TURN } = {}) {
  const n = path.length
  const at = (i, turn, by = 0) => {
    const p = path[(i % n + n) % n], before = path[(i + n - 1) % n], after = path[(i + 1) % n]
    const along = unit(sub(after, before)), out = [along[1], -along[0], 0]
    const [w, h] = thick(Math.atan2(p[1], p[0])), c = Math.cos(turn), s = Math.sin(turn)
    const u = Math.sign(c) * Math.abs(c) ** (2 / square) * (w + by), v = Math.sign(s) * Math.abs(s) ** (2 / square) * (h + by)
    return add(p, [out[0] * u, out[1] * u, v])
  }
  const inside = i => { const a = (Math.atan2(path[i % n][1], path[i % n][0]) + TURN) % TURN; return from <= to ? a >= from && a <= to : a >= from || a <= to }
  const soup = new Soup(), rows = range(n + 1, i => range(sides, k => at(i, k / sides * TURN)))
  const whole = to - from >= TURN - 1e-6
  soup.grid(rows, true, i => whole || inside(i))
  if (!whole) for (let i = 0; i < n; i++) if (inside(i) !== inside(i + 1)) soup.fan(inside(i) ? [...rows[i + 1]].reverse() : rows[i + 1])
  return { soup, at, n }
}
// Ponto cruzado por dentro do aro, de `i` em `i`: dois fios em X.
function crossed(out, { at, n }, { side = Math.PI, wide = .2, every = 1, by = .0004, r = .00075 } = {}) {
  for (let i = 0; i < n; i += every) for (const s of [-1, 1]) {
    const middle = scale(add(at(i, side, by + .0005), at(i + every, side, by + .0005)), .5)
    out.join(thread([at(i, side - s * wide, by), middle, at(i + every, side + s * wide, by)], r))
  }
}
// Um fio fino: tubo de quatro lados, barato.
function thread(path, r, sides = 4) {
  const soup = new Soup(), rows = path.map((p, i) => {
    const along = unit(sub(path[Math.min(i + 1, path.length - 1)], path[Math.max(i - 1, 0)]))
    const u = unit(cross(along, Math.abs(along[2]) < .9 ? [0, 0, 1] : [0, 1, 0])), v = cross(along, u)
    return range(sides, k => add(p, add(scale(u, r * Math.cos(k / sides * TURN)), scale(v, r * Math.sin(k / sides * TURN)))))
  })
  soup.grid(rows, true)
  return soup
}
// Pespunte: pontos soltos ao longo de um caminho, `long` de linha a cada `step`.
function dashed(path, { long = .0042, step = .0066, r = .0006 } = {}) {
  const soup = new Soup(), lengths = [0]
  for (let i = 1; i < path.length; i++) lengths.push(lengths[i - 1] + Math.hypot(...sub(path[i], path[i - 1])))
  const at = d => { let i = 1; while (i < path.length - 1 && lengths[i] < d) i++; const k = clamp((d - lengths[i - 1]) / (lengths[i] - lengths[i - 1] || 1)); return path[i - 1].map((v, a) => lerp(v, path[i][a], k)) }
  for (let d = 0; d + long < lengths[lengths.length - 1]; d += step) soup.join(thread([at(d), at(d + long)], r, 4))
  return soup
}

/* ---------- chapa ---------- */
// Chapa recortada, com furos: `outline` e `holes` são listas [x, y] ou [x, y, raio do canto].
// `bend(x, y)` afunda a chapa em Z. As duas faces e as paredes saem juntas.
function plate({ outline, holes = [], depth = .004, bevel = .0008, bend = () => 0, step = .008, tight = .004 }) {
  const ring = list => dense(corners(list.map(p => p.length > 2 ? p : [...p, .0015]), .002, 5), tight, true)
  const face = stamped({ outline: ring(outline), holes: holes.map(ring), rise: (x, y) => bend(x, y) + depth / 2, depth: depth / 2, step, bevel })
  const front = loose(face), back = new Soup()
  for (const [a, b, c] of front.triangles) back.tri(...[a, c, b].map(([x, y, z]) => { const m = bend(x, y); return [x, y, 2 * m - z] }))
  return front.join(back)
}
const disc = (r, n = 28, x = 0, y = 0) => circle(n, r).map(([a, b]) => [x + a, y + b, 0])
// Ranhura comprida entre dois pontos, de ponta redonda.
function slot([x0, y0], [x1, y1], r0, r1 = r0, n = 9) {
  const a = Math.atan2(y1 - y0, x1 - x0)
  return [
    ...range(n, i => { const t = a + Math.PI / 2 + i / (n - 1) * Math.PI; return [x0 + r0 * Math.cos(t), y0 + r0 * Math.sin(t), 0] }),
    ...range(n, i => { const t = a - Math.PI / 2 + i / (n - 1) * Math.PI; return [x1 + r1 * Math.cos(t), y1 + r1 * Math.sin(t), 0] }),
  ]
}
const spin = (a, list) => { const c = Math.cos(a), s = Math.sin(a); return list.map(([x, y, ...rest]) => [x * c - y * s, x * s + y * c, ...rest]) }

/* ---------- massa fundida ---------- */
// Malha de onde `field` passa de negativo (dentro) para positivo, na caixa [de, até], em
// cubos de `cell` cortados em seis tetraedros. Serve para o que não tem eixo: a caveira.
function molded(field, [lo, hi], cell) {
  const n = lo.map((v, k) => Math.ceil((hi[k] - v) / cell)), soup = new Soup()
  const point = (i, j, k) => [lo[0] + i * cell, lo[1] + j * cell, lo[2] + k * cell]
  const index = (i, j, k) => (i * (n[1] + 1) + j) * (n[2] + 1) + k
  const values = new Float64Array((n[0] + 1) * (n[1] + 1) * (n[2] + 1))
  for (let i = 0; i <= n[0]; i++) for (let j = 0; j <= n[1]; j++) for (let k = 0; k <= n[2]; k++) values[index(i, j, k)] = field(...point(i, j, k))
  const TETS = [[0, 5, 1, 6], [0, 1, 2, 6], [0, 2, 3, 6], [0, 3, 7, 6], [0, 7, 4, 6], [0, 4, 5, 6]]
  const CORNERS = [[0, 0, 0], [1, 0, 0], [1, 1, 0], [0, 1, 0], [0, 0, 1], [1, 0, 1], [1, 1, 1], [0, 1, 1]]
  const tri = (a, b, c, inner) => { const m = cross(sub(b, a), sub(c, a)); dot(m, sub(a, inner)) >= 0 ? soup.tri(a, b, c) : soup.tri(a, c, b) }
  for (let i = 0; i < n[0]; i++) for (let j = 0; j < n[1]; j++) for (let k = 0; k < n[2]; k++) {
    const at = CORNERS.map(([a, b, c]) => index(i + a, j + b, k + c)), v = at.map(q => values[q])
    if (v.every(q => q > 0) || v.every(q => q <= 0)) continue
    const p = CORNERS.map(([a, b, c]) => point(i + a, j + b, k + c))
    for (const tet of TETS) {
      const inside = tet.filter(q => v[q] <= 0), outside = tet.filter(q => v[q] > 0)
      const cut = (a, b) => { const t = v[a] / (v[a] - v[b]); return p[a].map((q, e) => lerp(q, p[b][e], t)) }
      if (inside.length === 1) tri(...outside.map(q => cut(inside[0], q)), p[inside[0]])
      else if (inside.length === 3) tri(...inside.map(q => cut(q, outside[0])), scale(inside.map(q => p[q]).reduce(add), 1 / 3))
      else if (inside.length === 2) {
        const [a, b] = inside, [c, d] = outside, mid = scale(add(p[a], p[b]), .5)
        tri(cut(a, c), cut(a, d), cut(b, d), mid); tri(cut(a, c), cut(b, d), cut(b, c), mid)
      }
    }
  }
  return soup
}
// União e corte com a quina fundida em `k` metros.
const melt = (a, b, k) => { const h = clamp(.5 + .5 * (b - a) / k); return lerp(b, a, h) - k * h * (1 - h) }
const carve = (a, b, k) => -melt(-a, b, k)
const egg = ([x, y, z], [cx, cy, cz], [rx, ry, rz]) => {
  const q = Math.hypot((x - cx) / rx, (y - cy) / ry, (z - cz) / rz)
  return (q - 1) * Math.min(rx, ry, rz)
}

module.exports = { TURN, circle, ball, aim, shift, upright, loop, rim, crossed, thread, dashed, plate, disc, slot, spin, molded, melt, carve, egg }
