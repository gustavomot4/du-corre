// Triangulação de Delaunay por inserção, para encher um contorno qualquer com
// triângulos bem formados. Guarda vizinhos, então aceita ponto novo a qualquer
// momento: é assim que os vincos da chapa ganham malha fina só onde precisam.

const orient = (a, b, c) => (b[0] - a[0]) * (c[1] - a[1]) - (b[1] - a[1]) * (c[0] - a[0])

function inCircle(a, b, c, p) {
  const ax = a[0] - p[0], ay = a[1] - p[1], bx = b[0] - p[0], by = b[1] - p[1], cx = c[0] - p[0], cy = c[1] - p[1]
  const A = ax * ax + ay * ay, B = bx * bx + by * by, C = cx * cx + cy * cy
  return ax * (by * C - B * cy) - ay * (bx * C - B * cx) + A * (bx * cy - by * cx) > 1e-16
}

class Weave {
  // `box`: [menor, maior] de tudo o que será inserido.
  constructor([low, high]) {
    const w = Math.max(high[0] - low[0], high[1] - low[1], .01) * 20
    const cx = (low[0] + high[0]) / 2, cy = (low[1] + high[1]) / 2
    this.points = [[cx - w, cy - w], [cx + w, cy - w], [cx, cy + w]]
    // Vértices de cada triângulo e o vizinho do lado oposto a cada um.
    this.corners = [[0, 1, 2]]
    this.beside = [[-1, -1, -1]]
    this.alive = [true]
    this.last = 0
  }

  find(p) {
    let t = this.last
    for (let step = 0; step < 10000; step++) {
      const v = this.corners[t]
      let next = -1
      for (let k = 0; k < 3; k++) {
        const a = this.points[v[(k + 1) % 3]], b = this.points[v[(k + 2) % 3]]
        if (orient(a, b, p) < -1e-15) { next = this.beside[t][k]; break }
      }
      if (next < 0) return t
      t = next
    }
    throw Error("Lost while looking for a point")
  }

  // Índice do ponto, ou o de outro que já estava no mesmo lugar.
  insert(p) {
    const start = this.find(p)
    for (const v of this.corners[start]) {
      const q = this.points[v]
      if (Math.hypot(q[0] - p[0], q[1] - p[1]) < 1e-6) return v
    }
    const index = this.points.push(p) - 1
    const cavity = new Set([start]), queue = [start], rim = []
    while (queue.length) {
      const t = queue.pop()
      for (let k = 0; k < 3; k++) {
        const n = this.beside[t][k]
        if (cavity.has(n)) continue
        const [a, b] = [this.corners[t][(k + 1) % 3], this.corners[t][(k + 2) % 3]]
        if (n >= 0) {
          const [i, j, l] = this.corners[n].map(v => this.points[v])
          // Um triângulo achatado contra a borda também sai.
          if (inCircle(i, j, l, p) || orient(this.points[a], this.points[b], p) <= 1e-14) {
            cavity.add(n); queue.push(n)
            continue
          }
        }
        rim.push([a, b, n, t])
      }
    }
    // Um lado de dentro pode ter entrado na lista antes de o vizinho cair.
    const edges = rim.filter(([, , n]) => !cavity.has(n))
    const from = new Map(), to = new Map()
    const fresh = edges.map(([a, b, n, t]) => {
      const id = this.corners.push([index, a, b]) - 1
      this.beside.push([n, -1, -1]); this.alive.push(true)
      if (n >= 0) this.beside[n][this.beside[n].indexOf(t)] = id
      from.set(a, id); to.set(b, id)
      return id
    })
    for (const id of fresh) {
      const [, a, b] = this.corners[id]
      this.beside[id][1] = from.get(b)
      this.beside[id][2] = to.get(a)
    }
    for (const t of cavity) this.alive[t] = false
    this.last = fresh[0]
    return index
  }

  * triangles() {
    for (let t = 0; t < this.corners.length; t++) {
      if (this.alive[t] && this.corners[t].every(v => v > 2)) yield this.corners[t]
    }
  }

  edges() {
    const found = new Set()
    for (let t = 0; t < this.corners.length; t++) {
      if (!this.alive[t]) continue
      const [a, b, c] = this.corners[t]
      for (const [i, j] of [[a, b], [b, c], [c, a]]) found.add(i < j ? i + "|" + j : j + "|" + i)
    }
    return found
  }
}

const inside = (rings, [x, y]) => {
  let hit = false
  for (const ring of rings) for (let i = 0, j = ring.length - 1; i < ring.length; j = i++) {
    const [ax, ay] = ring[i], [bx, by] = ring[j]
    if ((ay > y) !== (by > y) && x < (bx - ax) * (y - ay) / (by - ay) + ax) hit = !hit
  }
  return hit
}

const apart = ([x, y], ring) => {
  let far = Infinity
  for (let i = 0, j = ring.length - 1; i < ring.length; j = i++) {
    const [ax, ay] = ring[j], [bx, by] = ring[i], ex = bx - ax, ey = by - ay
    const t = Math.max(0, Math.min(1, ((x - ax) * ex + (y - ay) * ey) / (ex * ex + ey * ey || 1)))
    far = Math.min(far, Math.hypot(x - ax - ex * t, y - ay - ey * t))
  }
  return far
}

// Enche `rings` (o de fora primeiro, depois os furos) com pontos a cada `step`.
// `bend(p, q)` diz se a aresta entre dois pontos ainda dobra demais, e `seeds`
// são pontos que têm de existir: correm ao longo dos vincos.
function fill(rings, { step, bend, seeds = [], most = 6000 }) {
  const low = [Infinity, Infinity], high = [-Infinity, -Infinity]
  for (const p of rings[0]) for (const k of [0, 1]) {
    low[k] = Math.min(low[k], p[k]); high[k] = Math.max(high[k], p[k])
  }
  const weave = new Weave([low, high])
  const loops = rings.map(ring => ring.map(p => weave.insert(p)))
  // Os pontos dos vincos ficam numa grade grossa para a colmeia desviar deles.
  const near = new Map(), cell = step * .5, slot = ([x, y]) => Math.floor(x / cell) + "," + Math.floor(y / cell)
  for (const p of seeds) {
    if (!inside(rings, p) || !rings.every(ring => apart(p, ring) > .0035)) continue
    weave.insert(p)
    if (!near.has(slot(p))) near.set(slot(p), [])
    near.get(slot(p)).push(p)
  }
  const crowded = p => [-1, 0, 1].some(i => [-1, 0, 1].some(j =>
    near.get(slot([p[0] + i * cell, p[1] + j * cell]))?.some(q => Math.hypot(p[0] - q[0], p[1] - q[1]) < cell)))
  // Grade em colmeia, longe da borda, com um tremor para nunca haver quatro
  // pontos no mesmo círculo.
  const rise = step * .866
  let row = 0
  for (let y = low[1] + rise * .6; y < high[1]; y += rise, row++) {
    for (let x = low[0] + step * (row % 2 ? .35 : .85); x < high[0]; x += step) {
      const shake = k => (Math.sin(x * 917.3 + y * 311.7 * k + k) * 4375.85 % 1) * step * .04
      const p = [x + shake(1), y + shake(2)]
      if (inside(rings, p) && rings.every(ring => apart(p, ring) > step * .55) && !crowded(p)) weave.insert(p)
    }
  }
  // Toda aresta do contorno tem de existir na malha. A que falta é dividida, e
  // de novo a cada ponto que entra perto da borda.
  const mend = () => {
    for (let pass = 0; pass < 12; pass++) {
      const edges = weave.edges()
      let missing = 0
      loops.forEach((loop, r) => {
        const out = []
        loop.forEach((a, i) => {
          const b = loop[(i + 1) % loop.length]
          if (a !== b) out.push(a)
          if (a === b || edges.has(a < b ? a + "|" + b : b + "|" + a)) return
          missing++
          const p = weave.points[a], q = weave.points[b]
          const middle = weave.insert([(p[0] + q[0]) / 2, (p[1] + q[1]) / 2])
          if (middle !== a && middle !== b) out.push(middle)
        })
        loops[r] = out
      })
      if (!missing) return
    }
  }
  mend()
  const kept = () => [...weave.triangles()].filter(t => {
    const [a, b, c] = t.map(i => weave.points[i])
    return inside(rings, [(a[0] + b[0] + c[0]) / 3, (a[1] + b[1] + c[1]) / 3])
  })
  if (bend) for (let pass = 0; pass < 7 && weave.points.length < most; pass++) {
    const border = new Set()
    for (const loop of loops) loop.forEach((a, i) => {
      const b = loop[(i + 1) % loop.length]
      border.add(a < b ? a + "|" + b : b + "|" + a)
    })
    const split = new Set()
    for (const [a, b, c] of kept()) for (const [i, j] of [[a, b], [b, c], [c, a]]) {
      const key = i < j ? i + "|" + j : j + "|" + i
      if (!border.has(key) && !split.has(key) && bend(weave.points[i], weave.points[j])) split.add(key)
    }
    if (!split.size) break
    for (const key of split) {
      const [i, j] = key.split("|").map(Number), p = weave.points[i], q = weave.points[j]
      const middle = [(p[0] + q[0]) / 2, (p[1] + q[1]) / 2]
      if (rings.every(ring => apart(middle, ring) > .0025)) weave.insert(middle)
    }
    mend()
  }
  // A conta tem de fechar: área dos triângulos igual à do contorno menos os furos.
  const area = ring => ring.reduce((sum, p, i) => {
    const q = ring[(i + 1) % ring.length]
    return sum + (p[0] * q[1] - p[1] * q[0]) / 2
  }, 0)
  const triangles = kept(), whole = Math.abs(area(rings[0])) - rings.slice(1).reduce((sum, ring) => sum + Math.abs(area(ring)), 0)
  const covered = triangles.reduce((sum, [a, b, c]) => sum + orient(weave.points[a], weave.points[b], weave.points[c]) / 2, 0)
  return { points: weave.points, triangles, loops, lost: whole - covered }
}

module.exports = { fill, inside, apart, orient }
