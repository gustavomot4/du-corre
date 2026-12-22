// Interior do Hatch 03 para a câmera de dentro. Metros, +X à direita, +Y para
// cima, frente em -Z, como na pista. Só aparece quando a carroceria some, então
// colunas e para-brisa podem ser mais finos aqui do que por fora.
// road.cjs chama build() com a casca da cabine e as peças de fora já prontas.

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

// Pontos que o jogo também usa saem no GLB como nós.
const DRIVER_X = -.36
const EYE = [DRIVER_X, 1.2, .27]
const WHEEL = { at: [DRIVER_X, .934, -.32], tilt: -22, radius: .18 }
const CLUSTER = { at: [DRIVER_X, .998, -.572], tilt: -13 }
const STACK = { at: [0, .705, -.425], tilt: -9 }
const GEAR = [0, .445, -.18]
const HANDBRAKE = [.02, .455, .2]
const INNER_MIRROR = [0, 1.285, -.13]
const SIDE_MIRROR = [.868, .997, -.562]
// Um pouco para dentro do vidro, na altura da base.
const WIPERS = { L: [-.5, .7], R: [.1, .56] }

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
// Vetor normal do espelho para quem está em EYE enxergar na direção `seen`.
const sideSight = side => [side * .13, -.05, 1]
const INNER_SIGHT = [0, -.035, 1.73]
// Leva um plano XY desenhado na origem para `at`, de frente para `normal`.
const plane = (at, normal) => {
  const z = unit(normal), x = unit(cross([0, 1, 0], z)), y = cross(z, x)
  return p => add(at, add(add(scale(x, p[0]), scale(y, p[1])), scale(z, p[2])))
}
const mirrorNormal = (at, seen) => unit(add(unit(sub(EYE, at)), unit(seen)))

/* ---------- casca: teto, colunas e vidros ---------- */
function shell(surface, windows, out) {
  const inner = (x, t, depth) => {
    const e = .004, along = sub(surface(x + e, t), surface(x - e, t))
    const across = sub(surface(x, Math.min(1, t + e)), surface(x, Math.max(0, t - e)))
    const p = surface(x, t), n = unit(cross(along, across))
    const inward = dot(n, sub([0, .95, p[2]], p)) > 0 ? n : scale(n, -1)
    return add(p, scale(inward, depth))
  }
  // Grade plástica entre o vidro e o capô: cobre o recorte da lataria.
  out.black.grid([[.6, .004, .0], [.63, .004, -.03], [.63, -.026, -.1], [.63, -.04, -.13]].map(([x, up, ahead]) =>
    span(24, .2, .8).map(t => add(surface(x, t), [0, up, ahead]))))
  const mirrored = polygon => polygon.map(([x, t]) => [x, 1 - t])
  const side = [[.54, .05], [-.44, .035], [-.44, .228], [0, .227], [.2, .221], [.4, .198], [.5, .155]]
  const openings = [
    { name: "front", polygon: [[.605, .262], [.605, .738], [-.29, .737], [-.29, .263]] },
    { name: "side", polygon: side },
    { name: "side", polygon: mirrored(side) },
    { name: "side", polygon: windows[3] },
    { name: "side", polygon: windows[5] },
    { name: "rear", polygon: windows[1] },
  ]
  const within = (polygon, x, t) => {
    let hit = false
    polygon.forEach(([ax, at], i) => {
      const [bx, bt] = polygon[(i + 1) % polygon.length]
      if ((at > t) !== (bt > t) && x < (bx - ax) * (t - at) / (bt - at) + ax) hit = !hit
    })
    return hit
  }
  const xs = span(150, .64, -1.83), ts = span(150, 0, 1)
  const rows = xs.map(x => ts.map(t => inner(x, t, .02)))
  const solid = (i, j) => {
    const x = (xs[i] + xs[i + 1]) / 2, t = (ts[j] + ts[j + 1]) / 2
    return !openings.some(({ polygon }) => within(polygon, x, t))
  }
  // Forro de tecido no teto e plástico nas colunas.
  const roof = (i, j) => ts[j] > .245 && ts[j] < .75 && xs[i] < -.2
  out.lining.grid(rows, false, (i, j) => solid(i, j) && roof(i, j))
  out.panel.grid(rows, false, (i, j) => solid(i, j) && !roof(i, j))

  for (const { name, polygon } of openings) {
    // Contorno reamostrado para o acabamento e o vidro terem o mesmo passo.
    const outline = polygon.flatMap((p, i) => {
      const q = polygon[(i + 1) % polygon.length], length = Math.hypot(p[0] - q[0], (p[1] - q[1]) * 1.6)
      const n = Math.max(1, Math.round(length / .03))
      return range(n, k => [lerp(p[0], q[0], k / n), lerp(p[1], q[1], k / n)])
    })
    const middle = [0, 1].map(k => outline.reduce((s, p) => s + p[k], 0) / outline.length)
    const pane = name === "front" ? out.glassFront : name === "side" ? out.glassSide : out.glassRear
    pane.grid(span(name === "front" ? 12 : 5, 1, 0).map(k =>
      outline.map(p => inner(lerp(middle[0], p[0], k), lerp(middle[1], p[1], k), .003))), true)
    const n = outline.length
    const ring = depth => outline.map(([x, t]) => inner(x, t, depth))
    const lip = ring(.026)
    const outward = lip.map((p, i) => {
      const along = sub(lip[(i + 1) % n], lip[(i + n - 1) % n]), depth = sub(p, inner(...outline[i], 0))
      const o = unit(cross(along, depth))
      return dot(o, sub(p, inner(...middle, .026))) > 0 ? o : scale(o, -1)
    })
    const push = (base, k) => base.map((p, i) => add(p, scale(outward[i], k)))
    out.trim.grid([ring(.002), ring(.02), push(ring(.028), .005), push(ring(.028), .021), push(ring(.012), .027)], true)
  }
}

/* ---------- painel ---------- */
function dashboard(out) {
  const outline = bend([[-.83, .925], [-.72, .944], [-.52, .944], [-.45, .92], [-.44, .88], [-.47, .8], [-.478, .71], [-.53, .6], [-.66, .54]], .035)
  const at = (x, [z, y]) => {
    const wide = Math.abs(x) / .735, low = .047 * smooth((Math.abs(x) - .46) / .27)
    return [x, y - low * smooth((y - .6) / .3), z - .055 * wide * wide * smooth((z + .8) / .3)]
  }
  const rows = span(56, -.735, .735).map(x => outline.map(p => at(x, p)))
  const soft = outline.filter(([, y]) => y > .845).length
  out.dash.grid(rows.map(r => r.slice(0, soft)))
  out.panel.grid(rows.map(r => r.slice(soft - 1)))
  // Friso que separa as duas cores e a tampa do porta-luvas.
  const seam = span(40, -.72, .72).map(x => add(at(x, [-.452, .846]), [0, 0, .004]))
  out.gloss.join(tube(seam, .0045, 6))
  const glove = roundedBox([.42, .135, .03], .012).place(([x, y, z]) => {
    const p = at(.41 + x, [-.474, .745 + y])
    return add(p, [0, 0, z])
  })
  out.panel.join(glove)
  out.gloss.join(roundedBox([.07, .018, .014], .005).place(p => add(p, [.41, .782, -.468])))

  // Capelinho dos mostradores: por fora, a borda e o túnel por dentro.
  const hood = (z, grow, t = smooth((z + .76) / .2)) => {
    const w = lerp(.17, .196, t) * grow, h = lerp(.02, .143, t) * grow
    return range(29, i => {
      const a = i / 28 * Math.PI, c = Math.cos(a), s = Math.sin(a)
      return [DRIVER_X - Math.sign(c) * Math.abs(c) ** (2 / 3.2) * w, .934 + s ** (2 / 3.2) * h, z - .025 * (1 - s)]
    })
  }
  const outside = [...span(10, -.72, -.47).map(z => hood(z, 1)), hood(-.458, .985), hood(-.453, .955)]
  out.dash.grid(outside)
  out.black.grid([hood(-.453, .955), hood(-.462, .925, 1), hood(-.6, .87, 1)])
  out.black.fan(hood(-.6, .87, 1))

  // Coluna de direção, alavancas e miolo da chave.
  const column = frame(WHEEL.at, WHEEL.tilt)
  out.panel.join(tube([[0, 0, -.045], [0, 0, -.11], [0, -.004, -.2]], t => lerp(.036, .052, t), 16).place(column))
  for (const side of [-1, 1]) {
    out.black.join(tube([[side * .03, .01, -.075], [side * .1, .014, -.07], [side * .165, .022, -.055]], t => lerp(.0065, .009, t), 8).place(column))
  }
  out.chrome.join(lathe([[0, .012], [.011, .012], [.013, 0]], 16).place(p => add(turnX(-20)(p), [DRIVER_X + .06, .862, -.44])))

  vent(out, p => add(at(-.625, [-.452, .87]), p), .13, .056)
  vent(out, p => add(at(.625, [-.452, .87]), p), .13, .056)
}

// Saída de ar com moldura, fundo escuro e aletas.
function vent(out, place, w, h) {
  const ring = (gw, gh, z) => bend([[-gw, 0], [-gw, gh], [gw, gh], [gw, -gh], [-gw, -gh], [-gw, 0]], .012, 3).map(([x, y]) => place([x, y, z]))
  const [a, b] = [w / 2, h / 2]
  out.gloss.grid([ring(a, b, -.012), ring(a, b, .006), ring(a - .003, b - .003, .008), ring(a - .009, b - .009, .006), ring(a - .009, b - .009, -.014)])
  out.black.fan(ring(a - .008, b - .008, -.013))
  for (let i = 0; i < 4; i++) {
    const y = lerp(-b + .012, b - .012, i / 3)
    out.panel.join(roundedBox([w - .018, .0022, .016], .001, 1).place(p => place(add(turnX(18)(p), [0, y, -.003]))))
  }
  for (const x of [-.25, .25]) out.panel.join(roundedBox([.002, h - .018, .01], .0009, 1).place(p => place(add(p, [x * w, 0, -.007]))))
  out.panel.join(roundedBox([.012, .008, .008], .002, 1).place(p => place(add(p, [0, 0, .007]))))
}

/* ---------- console central ---------- */
function stack(out) {
  const on = frame(STACK.at, STACK.tilt), put = (soup, x, y, z = 0) => soup.place(p => on(add(p, [x, y, z])))
  out.panel.join(put(roundedBox([.275, .42, .15], .02, 3), 0, 0, -.075))
  for (const x of [-.066, .066]) vent(out, p => on(add(p, [x, .155, .004])), .118, .062)
  // Rádio de frente destacável, com visor, dois botões giratórios e seis memórias.
  out.gloss.join(put(roundedBox([.186, .056, .02], .004), 0, .072))
  for (const x of [-.076, .076]) out.chrome.join(put(lathe([[0, .026], [.0095, .026], [.0115, .023], [.0125, .01]], 22), x, .078))
  for (let i = 0; i < 6; i++) out.panel.join(put(roundedBox([.0165, .0075, .008], .002, 1), -.0475 + i * .019, .0525, .009))
  // Ventilação: três comandos giratórios com o risco claro.
  out.gloss.join(put(roundedBox([.24, .064, .012], .006), 0, -.02))
  for (const x of [-.078, 0, .078]) {
    out.black.join(put(lathe([[0, .026], [.0175, .026], [.02, .022], [.0225, .006], [.025, .005]], 26), x, -.02))
    out.mark.join(put(roundedBox([.0028, .014, .002], .0008, 1), x, -.0095, .026))
  }
  const labels = ["black", "alert", "black", "black"]
  labels.forEach((material, i) => out[material].join(put(roundedBox([.036, .02, .012], .004), -.066 + i * .044, -.082, .003)))
  out.black.join(put(roundedBox([.17, .05, .01], .006), 0, -.146, .001))
  out.panel.join(put(roundedBox([.162, .042, .012], .006), 0, -.146, .002))

  // Túnel, console baixo, coifa e porta-copos.
  const hump = z => bend([[-.17, .27], [-.125, .41], [.125, .41], [.17, .27]], .05, 5).map(([x, y]) => [x, y, z])
  out.carpet.grid([hump(-.82), hump(1)])
  out.panel.join(roundedBox([.2, .07, .62], .022, 3).place(p => add(p, [0, .42, -.07])))
  out.rubber.join(lathe([[.052, 0], [.05, .012], [.041, .026], [.044, .034], [.031, .052], [.034, .06], [.02, .08], [.012, .092]], 20)
    .place(([x, y, z]) => add(GEAR, [x, z, -y * 1.2])))
  for (const z of [.05, .13]) out.black.join(lathe([[.034, .012], [.037, .014], [.037, .008], [.032, -.02], [0, -.02]], 24).place(([x, y, w]) => [x - .045, .445 + w, z + y]))
}

/* ---------- portas ---------- */
function doors(surface, out) {
  const belt = z => surface(clamp(-z - .095, -1.8, .63), 0)
  for (const side of [-1, 1]) {
    const flip = p => [p[0] * side, p[1], p[2]]
    const row = z => {
      const [bx, by] = belt(z).map(Math.abs), near = smooth((-z - .45) / .35)
      return bend([
        [bx - .012, by - .01], [bx - .05, by + .012], [.688 - near * .012, by - .004], [.676, .79], [.694, .74],
        [.694, .5], [.68, .46], [.684, .3], [.67, .265],
      ], .016, 3).map(([x, y]) => flip([x, y, z]))
    }
    for (const [from, to] of [[-.79, .392], [.408, 1.3]]) {
      const rows = span(26, from, to).map(row)
      const split = Math.round(rows[0].length * .56)
      out.dash.grid(rows.map(r => r.slice(0, split)))
      out.panel.grid(rows.map(r => r.slice(split - 1)))
      // Tecido no meio da porta, com o mesmo padrão do banco.
      const [a, b] = [from + .16, Math.min(to - .07, 1.02)]
      out.fabric.join(roundedBox([.012, .17, b - a], .005).place(p => flip(add(p, [.692, .645, (a + b) / 2]))))
      // Apoio de braço com puxador, maçaneta e manivela do vidro.
      const arm = (a + b) / 2 + .02
      out.dash.join(roundedBox([.07, .042, .34], .017, 3).place(([x, y, z]) => flip([.668 + x, .585 + y + .012 * Math.cos(z * 9), arm + z])))
      out.chrome.join(roundedBox([.012, .02, .085], .006).place(p => flip(add(p, [.672, .8, a + .06]))))
      out.black.join(roundedBox([.008, .036, .115], .004).place(p => flip(add(p, [.68, .8, a + .06]))))
      const crank = [.678, .505, a + .13]
      out.black.join(lathe([[0, .02], [.02, .018], [.023, 0]], 20).place(([x, y, z]) => flip(add([-z, y, x], crank))))
      out.black.join(tube([[-.018, 0, 0], [-.024, -.02, .035], [-.026, -.042, .08]], .0068, 8).place(p => flip(add(p, crank))))
      out.rubber.join(lathe([[0, .034], [.0105, .032], [.012, .018], [.009, 0]], 14).place(([x, y, z]) => flip(add([-.026 - z, y - .042, x + .08], crank))))
      // Alto-falante e porta-mapa.
      if (from < 0) {
        out.black.join(lathe([[0, .006], [.062, .008], [.07, .012], [.075, .004]], 30).place(([x, y, z]) => flip([.685 - z, .4 + y, -.52 + x])))
      }
      out.panel.join(roundedBox([.05, .1, (b - a) * .72], .014).place(p => flip(add(p, [.675, .345, arm + .04]))))
    }
    // Cinto de segurança na coluna e grampo de cima.
    const strap = [[.675, 1.24, .372], [.68, .95, .37], [.66, .62, .36], [.62, .42, .35]].map(flip)
    out.strap.grid(strap.map(p => [add(p, [0, 0, -.023]), add(p, [0, 0, .023])]))
    out.black.join(roundedBox([.018, .05, .075], .007).place(p => flip(add(p, [.668, 1.245, .372]))))
    // Alça do teto.
    out.panel.join(tube(bend([[.6, 1.372, .5], [.585, 1.335, .52], [.585, 1.335, .64], [.6, 1.372, .66]], .02).map(flip), .0085, 8))
    out.lining.join(roundedBox([.3, .016, .13], .007).place(([x, y, z]) => flip([.33 + x, 1.4 + y - .02 * Math.abs(x + .1), .285 + z])))
  }
  const floor = span(8, -.86, 1.02)
  out.carpet.grid(floor.map(z => [-.69, 0, .69].map(x => [x, .27, z])))
  out.carpet.grid([[-.69, .27, -.7], [-.69, .36, -.8], [-.69, .92, -.86]].map(p => [p, [0, p[1], p[2]], [.69, p[1], p[2]]]))
  // Pedais.
  for (const [x, w, h] of [[-.27, .042, .1], [-.375, .062, .052], [-.475, .062, .052]]) {
    out.rubber.join(roundedBox([w, h, .014], .005).place(p => add(turnX(-38)(p), [x, .4, -.655])))
    out.black.join(tube([[x, .4, -.665], [x, .52, -.74]], .007, 6))
  }
}

/* ---------- bancos ---------- */
// Almofada entre z = 0 e `length`, com abas laterais e gomos costurados.
function cushion(out, width, length, depth, bolster, channels, place) {
  const us = span(26, -1, 1), vs = span(30, 0, 1)
  const point = (u, v) => {
    const side = Math.abs(u), wing = smooth((side - .52) / .3) * (1 - .55 * smooth((side - .86) / .14))
    const edge = 1 - Math.max(0, (side - .84) / .16) ** 3, ends = Math.min(1, Math.sin(Math.PI * clamp(v * 1, .0, 1)) * 4.5) ** .5
    const groove = side < .56 ? .006 * Math.exp(-((((v * channels) % 1 - .5) / .09) ** 2)) : 0
    const y = depth * edge * lerp(.45, 1, ends) + bolster * wing * lerp(.35, 1, ends) - groove
    return place([u * width / 2 * (1 - .03 * (1 - ends)), y, v * length])
  }
  const rows = vs.map(v => us.map(u => point(u, v)))
  const middle = j => Math.abs((us[j] + us[j + 1]) / 2) < .56
  out.fabric.grid(rows, false, (i, j) => middle(j))
  out.vinyl.grid(rows, false, (i, j) => !middle(j))
  const under = vs.map(v => us.map(u => place([u * width / 2, 0, v * length])))
  out.vinyl.grid(under)
  for (const j of [0, us.length - 1]) out.vinyl.grid(rows.map((r, i) => [r[j], under[i][j]]))
  for (const i of [0, vs.length - 1]) out.vinyl.grid([rows[i], under[i]])
}
function seats(out) {
  for (const x of [DRIVER_X, -DRIVER_X]) {
    cushion(out, .5, .5, .13, .035, 5, ([u, y, z]) => [x + u, .4 + y + .035 * (1 - z / .5), -.2 + z])
    const lean = p => add(turnX(-72)(p), [x, .46, .235])
    cushion(out, .5, .62, .085, .05, 7, ([u, y, z]) => lean([u * (1 - .16 * smooth((z - .34) / .28)), y, z]))
    out.vinyl.join(roundedBox([.27, .085, .17], .038, 4).place(p => lean(add(p, [0, .05, .745]))))
    for (const s of [-.055, .055]) out.chrome.join(tube([[s, .045, .6], [s, .045, .7]], .006, 8).place(lean))
    out.black.join(roundedBox([.42, .1, .46], .02).place(p => add(p, [x, .335, .04])))
  }
  cushion(out, 1.24, .46, .13, .012, 5, ([u, y, z]) => [u, .38 + y + .03 * (1 - z / .46), .74 + z])
  const back = p => add(turnX(-66)(p), [0, .43, 1.17])
  cushion(out, 1.24, .56, .09, .012, 7, back)
  for (const x of [-.34, .34]) out.vinyl.join(roundedBox([.24, .07, .1], .03, 3).place(p => back(add(p, [x, .04, .6]))))
  out.panel.join(roundedBox([1.3, .02, .42], .006).place(p => add(p, [0, .905, 1.55])))
}

/* ---------- peças que se mexem e espelhos ---------- */
function steeringWheel(out) {
  const { radius } = WHEEL
  out.leather.join(tube(range(64, i => {
    const a = i / 64 * Math.PI * 2
    return [radius * Math.cos(a), radius * Math.sin(a), 0]
  }), .0152, 14, true))
  for (const a of [4, 176, 270]) {
    const c = Math.cos(deg(a)), s = Math.sin(deg(a)), wide = a === 270 ? .052 : .034
    out.black.join(roundedBox([radius - .035, wide, .016], .007).place(([x, y, z]) => {
      const r = .035 + (x + (radius - .035) / 2), w = y * lerp(1.35, .85, r / radius)
      return [r * c - w * s, r * s + w * c, z - .03 * smooth((radius - .02 - r) / .1)]
    }))
  }
  out.panel.join(roundedBox([.155, .105, .05], .022, 4).place(([x, y, z]) => [x * (1 + y * 1.4), y - .006, z - .028 + .006 * Math.cos(x * 16)]))
  out.chrome.join(tube(range(28, i => [.017 * Math.cos(i / 28 * Math.PI * 2), .017 * Math.sin(i / 28 * Math.PI * 2), .004]), .0016, 6, true))
}
function gearLever(out) {
  out.chrome.join(tube([[0, .07, 0], [0, .16, .012], [0, .245, .03]], .0062, 10))
  out.leather.join(lathe([[0, .062], [.012, .06], [.0215, .05], [.0245, .036], [.022, .02], [.014, .004], [.011, 0]], 24).place(([x, y, z]) => [x, .225 + z, .03 - y]))
}
function handbrake(out) {
  out.black.join(tube([[0, 0, .02], [0, .012, -.07], [0, .03, -.15]], .012, 10))
  out.leather.join(tube([[0, .026, -.13], [0, .038, -.19], [0, .046, -.25]], t => .0165 + .002 * Math.sin(t * 9), 14))
  out.chrome.join(tube([[0, .046, -.25], [0, .0475, -.262]], .008, 12))
}
function wiper(out, length) {
  // Deitado: a lâmina aponta para +X e o vidro é o plano XY.
  out.black.join(lathe([[0, .022], [.014, .02], [.017, .004], [.017, -.01]], 16))
  out.black.join(tube([[0, 0, .012], [length * .3, .012, .02], [length * .62, .004, .014]], .0055, 6))
  out.black.join(roundedBox([length * .8, .009, .008], .003, 1).place(p => add(p, [length * .6, 0, .008])))
  out.rubber.join(roundedBox([length * .8, .004, .008], .001, 1).place(p => add(p, [length * .6, -.002, .001])))
}
function plate(soup, w, h, round) {
  soup.fan(bend([[-w, 0], [-w, h], [w, h], [w, -h], [-w, -h], [-w, 0]], round, 6).slice(0, -1).map(([x, y]) => [x, y, 0]))
}
// Fitinha amarrada no retrovisor: balança com o carro.
function ribbon(out) {
  for (const [side, long] of [[-1, .115], [1, .095]]) {
    out.ribbon.grid(span(14, 0, 1).map(t => {
      const y = -.012 - t * long, x = side * (.004 + .011 * Math.sin(t * 2.4)), z = .004 * Math.sin(t * 7 + side)
      return [[x - .0045, y, z], [x + .0045, y, z + .0015 * side]]
    }))
  }
  out.ribbon.join(roundedBox([.013, .012, .009], .004).place(p => add(p, [0, -.008, 0])))
}

/* ---------- o que se vê de fora ---------- */
// Capô recortado das peças prontas da pista, e retrovisores com a concha aberta.
function outside(parts, out) {
  for (const part of parts) {
    const paint = ["pintura", "pinturaDet"].includes(part.material)
    if (!paint && part.material !== "trim") continue
    const { positions: P, indices: I } = part
    for (let i = 0; i < I.length; i += 3) {
      const t = [0, 1, 2].map(k => [0, 1, 2].map(axis => P[I[i + k] * 3 + axis]))
      const [, y, z] = scale(t.reduce(add), 1 / 3)
      if (z < -.88 && y > .62) out[paint ? "pintura" : "trimOutside"].tri(...t)
    }
  }
  for (const side of [-1, 1]) {
    const at = [side * SIDE_MIRROR[0], SIDE_MIRROR[1], SIDE_MIRROR[2]]
    const place = plane(at, mirrorNormal(at, sideSight(side)))
    const ring = (w, h, z) => bend([[-w, 0], [-w, h], [w, h], [w, -h], [-w, -h], [-w, 0]], h * .72, 6).map(([x, y]) => place([x, y, z]))
    out.trimOutside.grid([ring(.0885, .0505, -.002), ring(.089, .051, .006), ring(.094, .056, .008), ring(.097, .059, .002)])
    out.pintura.grid([ring(.097, .059, .002), ring(.096, .058, -.03), ring(.084, .049, -.058), ring(.055, .03, -.074), ring(.002, .002, -.078)])
    out.trimOutside.join(tube([[side * .8, .955, -.6], [side * .75, .94, -.6], [side * .7, .925, -.59]], t => lerp(.024, .034, t), 12))
  }
}

/* ---------- montagem ---------- */
const MATERIALS = {
  dash: "#363a40", panel: "#575b62", lining: "#a19e96", trim: "#292b2f", fabric: "#434750", vinyl: "#36383d",
  carpet: "#1f2023", rubber: "#17181a", black: "#131416", gloss: "#101114", chrome: "#c9ccd1", leather: "#1a1b1d",
  strap: "#1e1f22", mark: "#e8ecf2", alert: "#c22019", ribbon: "#2f62c9", mirror: "#0a0c0f",
  pintura: "#a3141c", trimOutside: "#1c1d1f", glassFront: "#ffffff", glassSide: "#ffffff", glassRear: "#ffffff",
}

function build(surface, windows, roadParts) {
  const parts = [], groups = []
  const group = (name, fill, at = [0, 0, 0], rotation) => {
    const bin = Object.fromEntries(Object.keys(MATERIALS).map(k => [k, new Soup()])), children = []
    fill?.(bin)
    for (const [material, soup] of Object.entries(bin)) {
      if (!soup.triangles.length) continue
      children.push(parts.length)
      parts.push({ name: `${name}_${material}`, material, ...soup.bake() })
    }
    groups.push({ name, translation: at, rotation, children: children.length ? children : undefined })
  }
  group("Cabin", out => {
    shell(surface, windows, out)
    dashboard(out)
    stack(out)
    doors(surface, out)
    seats(out)
    // Corpo do retrovisor interno, com a haste colada no vidro, e luz de teto.
    const housing = plane(INNER_MIRROR, mirrorNormal(INNER_MIRROR, INNER_SIGHT))
    out.black.join(roundedBox([.236, .068, .03], .014, 3).place(([x, y, z]) => housing([x, y, z - .0165])))
    out.black.join(tube([add(INNER_MIRROR, [0, 0, -.03]), [0, 1.335, -.162]], .008, 8))
    out.panel.join(roundedBox([.13, .02, .07], .008).place(p => add(p, [0, 1.412, .42])))
    out.mark.join(roundedBox([.08, .008, .045], .003).place(p => add(p, [0, 1.401, .42])))
  })
  group("Outside", out => outside(roadParts, out))
  group("SteeringWheel", steeringWheel, WHEEL.at, tiltX(WHEEL.tilt))
  group("GearLever", gearLever, GEAR)
  group("Handbrake", handbrake, HANDBRAKE)
  group("Ribbon", ribbon, add(INNER_MIRROR, [0, -.028, -.022]))
  group("Cluster", null, CLUSTER.at, tiltX(CLUSTER.tilt))
  group("Radio", null, frame(STACK.at, STACK.tilt)([0, .0785, .0108]), tiltX(STACK.tilt))
  group("DriverEye", null, EYE)

  group("MirrorInner", out => plate(out.mirror, .11, .027, .012), INNER_MIRROR, facing(mirrorNormal(INNER_MIRROR, INNER_SIGHT)))
  for (const [name, side] of [["MirrorLeft", -1], ["MirrorRight", 1]]) {
    const at = [side * SIDE_MIRROR[0], SIDE_MIRROR[1], SIDE_MIRROR[2]]
    group(name, out => plate(out.mirror, .088, .05, .035), at, facing(mirrorNormal(at, sideSight(side))))
  }
  // Os limpadores giram no plano do para-brisa, em torno da base dele.
  const foot = surface(.585, .5), high = surface(.2, .5), up = unit(sub(high, foot))
  const normal = unit(cross([1, 0, 0], up))
  for (const [name, [x, length]] of Object.entries(WIPERS)) {
    const t = .5 + x / 1.4 * .5, base = surface(.6, clamp(t, .27, .73))
    group("Wiper" + name, out => wiper(out, length), [x, base[1] + .02, base[2]], facing(normal))
  }
  const materials = Object.fromEntries(Object.entries(MATERIALS).map(([k, color]) => [k, { color, metalness: 0, roughness: .7 }]))
  return { parts, groups, materials }
}

module.exports = { build }
