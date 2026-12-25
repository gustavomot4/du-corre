// Peças de lataria do Hatch 03 que o jogador compra: para-choques, saias, abas,
// capôs, aerofólios e teto. Metros, +X à direita, +Y para cima, frente em -Z.
// Cada peça nasce em cima da carroceria pronta: raios medem a chapa e o desenho
// acompanha a curva dela. road.cjs chama build() com as peças de fora.
// O nó de cada uma é `<vaga>_<estilo>`, como nas fichas de game/data/parts.

const {
  lerp, clamp, smooth, add, sub, scale, dot, cross, unit, range, span, deg, Soup, roundedBox, lathe, tube, bend, turnX,
} = require("./shapes.cjs")

const MATERIALS = {
  pintura: "#a3141c", preto: "#141517", carbono: "#1b1c1f", tela: "#08090a", cromado: "#d9dcdf", friso: "#d9dcdf",
  aluminio: "#aeb4ba", lampada: "#f4f6f8", refletor: "#8d1118",
}
// Rodas em ±1,245 m, com a borda da caixa a este raio. No alto, a pista levanta
// a chapa em até 32 mm (bodyPoint em road.cjs).
const HATCH = {
  // Rodas da frente e de trás, altura do cubo e raio da caixa.
  axles: [-1.245, 1.245], hub: .29, arch: .347,
  raise: (across, up) => .032 * clamp((.48 - Math.hypot(across, up)) / .12) * clamp(up / .21),
  cover: ["pintura"], metal: ["pintura", "caixaRoda"],
  // Volta de cada para-choque (ver contour), alturas do desenho para as do carro,
  // quanto tudo anda em z e a janela da placa.
  front: { straight: .45, turn: .36, back: -1.65, limit: 1.012, floor: .2, heights: [.26, .3, .34, .38, .42, .46], y: y => y, dz: 0 },
  rear: {
    straight: .45, turn: .3, back: 1.6, limit: .918, floor: .285, heights: [.34, .38, .42, .46], y: y => y, dz: 0,
    plate: [[0, .435], [.215, .435], [.215, .305], [0, .305]],
  },
  // Soleiras: metade do comprimento, e quanto elas andam para o lado e para cima.
  // `low` é até onde a aba desce: na frente da roda dianteira, atrás da de trás e
  // do lado da porta, a partir do cubo.
  side: {
    half: .872, dx: 0, dy: 0, materials: ["pintura"], low: { front: .085, rear: .015, door: .112 },
    // Recorte da aba larga em volta do cubo. `even` alisa frisos e degraus da
    // lataria embaixo das abas.
    box: [[-.445, -.13], [-.445, .30], [-.335, .415], [.335, .415], [.445, .30], [.445, -.13]], even: false,
  },
  // Metade do capô entre os vincos, da grade ao para-brisa, em [x, z].
  hood: [[0, -1.925], [.405, -1.905], [.44, -1.84], [.47, -1.7], [.535, -1.4], [.60, -1.05], [.635, -.86], [.5, -.832], [0, -.822]],
  // Quanto cada grupo anda e estreita: o que vai no fim do teto, na beirada da
  // tampa, em pé sobre o teto e deitado nele. `bow(x)` puxa as pontas para a frente
  // quando a beirada faz curva. Na picape, `top(x, z)` diz a altura de onde ele se
  // apoia, no lugar da chapa, e `rack` encurta o bagageiro com `long`.
  edge: { dz: 0, dy: 0, wide: 1 }, lid: { dz: 0, dy: 0, wide: 1 }, tall: { dz: 0, dy: 0, wide: 1 }, roof: { dz: 0, dy: 0, wide: 1 },
}
const mix = (a, b, t) => a.map((v, i) => lerp(v, b[i], t))
const plus = (soup, at) => soup.place(p => add(p, at))
const both = soup => soup.join(mirror(soup))

/* ---------- medir a chapa ---------- */
// Caixas dentro de caixas, para cada raio testar poucos triângulos.
class Sheet {
  constructor(parts, materials) {
    this.triangles = []
    for (const { name, material, positions: P, indices } of parts) {
      if (!materials.includes(material) || name.includes("Wheel")) continue
      for (let i = 0; i < indices.length; i += 3) {
        this.triangles.push([0, 1, 2].map(k => Array.from(P.subarray(indices[i + k] * 3, indices[i + k] * 3 + 3))))
      }
    }
    const boxes = this.triangles.map(t => ({
      t, lo: [0, 1, 2].map(k => Math.min(t[0][k], t[1][k], t[2][k])), hi: [0, 1, 2].map(k => Math.max(t[0][k], t[1][k], t[2][k])),
    }))
    const split = list => {
      const lo = [0, 1, 2].map(k => list.reduce((m, b) => Math.min(m, b.lo[k]), 9))
      const hi = [0, 1, 2].map(k => list.reduce((m, b) => Math.max(m, b.hi[k]), -9))
      if (list.length <= 8) return { lo, hi, list: list.map(b => b.t) }
      const size = hi.map((v, k) => v - lo[k]), axis = size.indexOf(Math.max(...size))
      list.sort((a, b) => a.lo[axis] + a.hi[axis] - b.lo[axis] - b.hi[axis])
      const half = list.length >> 1
      return { lo, hi, parts: [split(list.slice(0, half)), split(list.slice(half))] }
    }
    this.root = split(boxes)
  }
  // Primeiro ponto que o raio encontra, ou null.
  hit(from, way) {
    let best = Infinity
    const stack = [this.root]
    while (stack.length) {
      const { lo, hi, list, parts } = stack.pop()
      let near = 0, far = best
      for (let k = 0; k < 3; k++) {
        const a = (lo[k] - from[k]) / (way[k] || 1e-12), b = (hi[k] - from[k]) / (way[k] || 1e-12)
        near = Math.max(near, Math.min(a, b)); far = Math.min(far, Math.max(a, b))
      }
      if (near > far + 1e-9) continue
      if (parts) { stack.push(...parts); continue }
      for (const [a, b, c] of list) {
        const e = sub(b, a), f = sub(c, a), p = cross(way, f), det = dot(e, p)
        if (Math.abs(det) < 1e-12) continue
        const t = sub(from, a), u = dot(t, p) / det, q = cross(t, e), v = dot(way, q) / det
        const reach = dot(f, q) / det
        if (u >= 0 && v >= 0 && u + v <= 1 && reach > 0 && reach < best) best = reach
      }
    }
    return best < Infinity ? add(from, scale(way, best)) : null
  }
}

/* ---------- formas ---------- */
function mirror(soup) {
  const other = new Soup()
  for (const t of soup.triangles) other.tri(...[t[0], t[2], t[1]].map(([x, y, z]) => [-x, y, z]))
  return other
}
// Anéis fechados ligados entre si, com tampas, virados para fora.
function solid(rings) {
  const soup = new Soup()
  soup.grid(rings, true)
  soup.fan(rings[0])
  soup.fan([...rings[rings.length - 1]].reverse())
  const volume = soup.triangles.reduce((sum, [a, b, c]) => sum + dot(a, cross(b, c)), 0)
  if (volume < 0) soup.triangles = soup.triangles.map(([a, b, c]) => [a, c, b])
  return soup
}
// Chapa em pé: `front` e `back` são linhas [z, y] de mesma contagem.
const slab = (front, back, x, thick) => solid(front.map((p, i) => [
  [x - thick / 2, p[1], p[0]], [x + thick / 2, p[1], p[0]],
  [x + thick / 2, back[i][1], back[i][0]], [x - thick / 2, back[i][1], back[i][0]],
]))
// Distância até a borda de um polígono, positiva dentro; `r` engorda e arredonda.
const blob = (points, r = 0) => (u, v) => {
  let far = Infinity, within = false
  points.forEach(([ax, ay], i) => {
    const [bx, by] = points[(i + 1) % points.length], ex = bx - ax, ey = by - ay
    const t = clamp(((u - ax) * ex + (v - ay) * ey) / (ex * ex + ey * ey))
    far = Math.min(far, Math.hypot(u - ax - ex * t, v - ay - ey * t))
    if ((ay > v) !== (by > v) && u < ex * (v - ay) / ey + ax) within = !within
  })
  return (within ? far : -far) + r
}
// Curva suave por [x, y], constante além das pontas.
const curve = keys => x => {
  if (x <= keys[0][0]) return keys[0][1]
  for (let i = 1; i < keys.length; i++) if (x <= keys[i][0]) {
    return lerp(keys[i - 1][1], keys[i][1], smooth((x - keys[i - 1][0]) / (keys[i][0] - keys[i - 1][0])))
  }
  return keys[keys.length - 1][1]
}

// Pedaço de uma superfície `at(u, v)` onde `cut(u, v, ponto)` é positivo, com a
// quina quebrada em `bevel` metros e uma parede de `depth` até a chapa.
function patch({ at, u, v, cut, bevel = .004, depth = .03, away = p => sub(p, [0, .55, clamp(p[2], -1.2, 1.2)]) }) {
  const soup = new Soup(), us = span(...u), vs = span(...v)
  const points = us.map(a => vs.map(b => at(a, b)))
  const nodes = points.map((row, i) => row.map((p, j) => {
    const along = sub(points[Math.min(i + 1, us.length - 1)][j], points[Math.max(i - 1, 0)][j])
    const over = sub(row[Math.min(j + 1, vs.length - 1)], row[Math.max(j - 1, 0)])
    const n = unit(cross(along, over))
    return { p, n: dot(n, away(p)) > 0 ? n : scale(n, -1), d: cut(us[i], vs[j], p) }
  }))
  const between = (a, b, level) => {
    const t = (level - a.d) / (b.d - a.d)
    return { p: mix(a.p, b.p, t), n: unit(mix(a.n, b.n, t)), d: level }
  }
  const clip = (ring, level, above) => ring.flatMap((a, i) => {
    const b = ring[(i + 1) % ring.length], keep = q => above ? q.d >= level : q.d <= level
    const out = keep(a) ? [a] : []
    return keep(a) !== keep(b) ? [...out, between(a, b, level)] : out
  })
  const steps = bevel > 0 ? [[0, bevel], [.3 * bevel, .3 * bevel], [bevel, 0]] : [[0, 0]]
  const sunk = (q, by) => add(q.p, scale(q.n, -by))
  const face = (a, b, c, towards) => {
    if (dot(cross(sub(b, a), sub(c, a)), towards) < 0) soup.tri(a, c, b)
    else soup.tri(a, b, c)
  }
  const triangle = corners => {
    if (corners.every(q => q.d <= 0)) return
    steps.forEach(([low, fall], k) => {
      const [high, rest] = steps[k + 1] ?? [Infinity, 0]
      const ring = clip(clip(corners, low, true), high, false)
      const placed = ring.map(q => sunk(q, high === Infinity ? 0 : lerp(fall, rest, clamp((q.d - low) / (high - low)))))
      for (let i = 1; i + 1 < placed.length; i++) face(placed[0], placed[i], placed[i + 1], ring[0].n)
    })
    if (depth <= 0 || corners.every(q => q.d > 0)) return
    const edge = corners.flatMap((a, i) => {
      const b = corners[(i + 1) % 3]
      return a.d > 0 !== b.d > 0 ? [between(a, b, 0)] : []
    })
    if (edge.length < 2) return
    const [a, b] = edge, inner = corners.reduce((x, y) => x.d > y.d ? x : y)
    const [ta, tb, ba, bb] = [sunk(a, bevel), sunk(b, bevel), sunk(a, depth), sunk(b, depth)]
    const outwards = sub(ta, inner.p)
    face(ta, tb, bb, outwards); face(ta, bb, ba, outwards)
  }
  for (let i = 0; i + 1 < nodes.length; i++) for (let j = 0; j + 1 < nodes[0].length; j++) {
    const [a, b, c, d] = [nodes[i][j], nodes[i + 1][j], nodes[i + 1][j + 1], nodes[i][j + 1]]
    triangle([a, b, c]); triangle([a, c, d])
  }
  return soup
}

/* ---------- a volta do para-choque ---------- */
// `s` corre por fora do carro na altura do para-choque: 0 no meio, positivo à
// direita, em metros. `o` é quanto o ponto sai dessa linha.
function contour(sheet, fit, { straight, turn, back, limit, floor, heights, y: high }, out, drawn) {
  // O desenho conta a volta em `drawn` metros; o carro tem `limit`.
  const pace = limit / drawn
  const aim = s => {
    const side = s < 0 ? -1 : 1, far = Math.abs(s)
    if (far <= straight) return { from: [s, out * 4], way: [0, -out] }
    const angle = Math.min((far - straight) / turn, Math.PI / 2)
    const way = [side * Math.sin(angle), out * Math.cos(angle)]
    const past = Math.max(0, far - straight - turn * Math.PI / 2)
    return { from: [side * straight + way[0] * 3, back - out * past + way[1] * 3], way: [-way[0], -way[1]] }
  }
  const hit = (s, y) => {
    const { from, way } = aim(s)
    return sheet.hit([from[0], Math.max(y, floor), from[1]], [way[0], 0, way[1]])
  }
  const N = 160
  let line = span(N, -limit, limit).map(s => {
    const { from, way } = aim(s)
    const found = heights.map(y => hit(s, y)).filter(Boolean)
    const reach = Math.min(...found.map(p => (p[0] - from[0]) * way[0] + (p[2] - from[1]) * way[1]))
    return [from[0] + way[0] * reach, from[1] + way[1] * reach]
  })
  for (let pass = 0; pass < 3; pass++) {
    line = line.map((p, i) => i && i < N ? p.map((v, k) => (line[i - 1][k] + 2 * v + line[i + 1][k]) / 4) : p)
  }
  const normals = line.map((_, i) => {
    const a = line[Math.max(i - 2, 0)], b = line[Math.min(i + 2, N)]
    const n = unit([out * (a[1] - b[1]), 0, out * (b[0] - a[0])])
    return [n[0], n[2]]
  })
  const read = s => {
    const at = clamp((s + limit) / (2 * limit)) * N, i = Math.min(Math.floor(at), N - 1), t = at - i
    return { c: mix(line[i], line[i + 1], t), n: mix(normals[i], normals[i + 1], t) }
  }
  const drawnRead = s => read(s * pace)
  const point = (s, y, o) => {
    const { c, n } = drawnRead(s)
    return [c[0] + n[0] * o, high(y), c[1] + n[1] * o]
  }
  // Quanto a chapa recua dessa linha em cada altura.
  const skin = (s, y) => {
    const p = hit(s * pace, high(y)), { c, n } = drawnRead(s)
    return p ? (p[0] - c[0]) * n[0] + (p[2] - c[1]) * n[1] : -.05
  }
  // Distância até a caixa de roda deste lado do carro.
  const clear = ([x, y, z]) => {
    const across = Math.abs(z) - Math.abs(fit.axles[out < 0 ? 0 : 1]), up = y - fit.hub
    return Math.hypot(across, up - fit.raise(across, up)) - (fit.arch + .015)
  }
  return { limit: drawn, point, skin, read: drawnRead, clear }
}

// Lâmina que corre em volta: `ring(s)` devolve pontos [o, y].
function blade(line, from, to, n, ring) {
  return solid(span(n, from, to).map(s => ring(s).map(([o, y]) => line.point(s, y, o))))
}

// Casca de para-choque. `shape(y)` é o quanto ela sai, `holes` recorta e
// `bottom(s)` é a borda de baixo.
function shell(out, line, { top, bottom, shape, holes = [], flare = .012, material = "pintura", rows = 36, columns = 128 }) {
  const { limit } = line, low = Math.min(...span(60, 0, limit).map(bottom)) - .012
  const at = (s, y) => {
    const blend = smooth((y - top + .06) / .055), spread = flare * smooth((Math.abs(s) - limit + .17) / .15)
    return line.point(s, y, lerp(shape(y, Math.abs(s)) + spread, line.skin(s, y) + .006, blend))
  }
  out[material].join(patch({
    at, u: [columns, -limit, limit], v: [rows, low, top + .012], bevel: .005, depth: .03,
    cut: (s, y, p) => Math.min(top - y, y - bottom(Math.abs(s)), limit - .004 - Math.abs(s), line.clear(p),
      ...holes.map(hole => -hole(Math.abs(s), y))),
  }))
}
// Fundo escuro atrás dos recortes.
function backing(out, line, { from, to, reach, o = () => .004, material = "tela", hole }) {
  out[material].join(patch({
    at: (s, y) => line.point(s, y, Math.max(o(y, Math.abs(s)), line.skin(s, y) + .006)),
    u: [96, -reach, reach], v: [14, from, to], bevel: 0, depth: 0,
    cut: (s, y) => Math.min(hole ? hole(Math.abs(s), y) + .016 : 1),
  }))
}
function lamp(out, at, radius, deep = .05) {
  const back = p => [p[0], p[1], -p[2]]
  out.preto.join(plus(lathe([[0, -deep], [radius * .55, -deep * .95], [radius * .96, -deep * .3], [radius, 0], [radius, .006]], 28), [0, 0, 0]).place(back).place(p => add(p, at)))
  out.cromado.join(lathe([[radius, .004], [radius * 1.04, .008], [radius * .98, .014], [radius * .9, .01]], 28).place(back).place(p => add(p, at)))
  out.lampada.join(lathe([[radius * .92, .009], [radius * .7, .016], [radius * .35, .02], [0, .021]], 28).place(back).place(p => add(p, at)))
}

/* ---------- frente ---------- */
const chin = curve([[.125, .052], [.17, .05], [.24, .026], [.32, .02], [.42, .026], [.46, .02]])
const FRONTS = {
  lip(out, { front }) {
    out.preto.join(blade(front, -.985, .985, 110, s => {
      const k = 1 - .75 * smooth((Math.abs(s) - .72) / .26), reach = .012 + .036 * k
      return [[-.012, .232], [.002, .206], [reach - .012, .172], [reach, .158], [reach - .002, .147], [-.03, .15], [-.05, .2]]
    }))
  },
  sport(out, { front }) {
    const mouth = blob([[0, .43], [.225, .43], [.385, .285], [.43, .185], [0, .185]], .016)
    const duct = blob([[.62, .31], [.80, .33], [.835, .225], [.66, .2]], .014)
    shell(out, front, { top: .5, bottom: () => .125, shape: chin, holes: [mouth, duct] })
    backing(out, front, { from: .15, to: .47, reach: .5, hole: mouth })
    backing(out, front, { from: .17, to: .36, reach: .9, hole: duct, material: "preto" })
    for (const s of [-.735, .735]) lampOn(out, front, s, .262, .036)
    out.preto.join(blade(front, -.93, .93, 100, s => {
      const k = 1 - smooth((Math.abs(s) - .6) / .33)
      return [[-.02, .137], [.05, .135], [.056 + .022 * k, .126], [.056 + .022 * k, .119], [-.02, .118]]
    }))
  },
  race(out, { front }) {
    const mouth = blob([[0, .438], [.33, .438], [.42, .3], [.47, .175], [0, .175]], .016)
    const duct = blob([[.60, .40], [.70, .415], [.775, .19], [.64, .175]], .012)
    const slit = blob([[.845, .41], [.88, .405], [.90, .24], [.868, .235]], .008)
    const deep = curve([[.12, .06], [.18, .058], [.26, .036], [.34, .026], [.43, .03], [.47, .02]])
    shell(out, front, { top: .505, bottom: () => .118, shape: deep, holes: [mouth, duct, slit], flare: .02 })
    backing(out, front, { from: .14, to: .48, reach: .56, hole: mouth })
    backing(out, front, { from: .15, to: .44, reach: .97, hole: (s, y) => Math.max(duct(s, y), slit(s, y)), material: "preto" })
    out.carbono.join(blade(front, -.99, .99, 120, s => {
      const reach = .06 + .072 * (1 - smooth((Math.abs(s) - .62) / .36))
      return [[-.06, .118], [reach - .006, .118], [reach, .113], [reach - .006, .106], [-.06, .106]]
    }))
    for (const side of [-1, 1]) {
      const foot = front.point(side * .3, .114, .112), high = front.point(side * .29, .235, .036)
      out.aluminio.join(tube([foot, high], .005, 8))
      // Aletas que empurram o ar para fora da roda.
      for (const [low, long] of [[.255, .3], [.345, .22]]) {
        const from = .915 - long
        out.carbono.join(solid(span(14, 0, 1).map(t => {
          const s = side * (from + long * t), y = low + .075 * t ** 1.4, reach = .024 + .062 * smooth(t * 2.4) * (1 - .35 * t)
          return [[-.02, y + .002], [reach, y + .006], [reach, y], [-.02, y - .004]].map(([o, h]) => front.point(s, h, o))
        })))
      }
    }
  },
  bullbar(whole, { front, fit }) {
    const z = -2.135, r = .021
    const out = apart(whole, ([x, y, d]) => [x, y + fit.front.y(.3) - .3, d + fit.front.dz])
    const hoop = bend([[-.46, .235, z + .06], [-.4, .3, z], [-.36, .66, z + .035], [.36, .66, z + .035], [.4, .3, z], [.46, .235, z + .06]], .09, 8)
    out.friso.join(tube(hoop, r, 14))
    out.friso.join(tube(bend([[-.405, .27, z + .012], [-.38, .245, z], [.38, .245, z], [.405, .27, z + .012]], .05, 5), r * .8, 12))
    out.friso.join(tube([[-.375, .475, z + .018], [.375, .475, z + .018]], r * .72, 12))
    for (const side of [-1, 1]) {
      // Laterais que abraçam os faróis.
      out.friso.join(tube(bend([
        [side * .385, .5, z + .02], [side * .62, .5, z + .06], [side * .76, .47, z + .2], [side * .79, .34, z + .26], [side * .62, .27, z + .1], [side * .4, .29, z + .01],
      ], .08, 6), r * .8, 12))
      out.preto.join(plus(roundedBox([.03, .1, .16], .006), [side * .3, .26, z + .09]))
      lamp(out, [side * .185, .55, z - .012], .078, .075)
      out.preto.join(plus(roundedBox([.016, .1, .02], .004), [side * .185, .5, z + .03]))
    }
  },
}
// Gavetas que levam cada peça por `move` antes de guardar.
const apart = (out, move) => Object.fromEntries(Object.entries(out).map(([key, soup]) => [key, { join: other => soup.join(other.place(move)) }]))
function lampOn(out, line, s, y, radius) {
  const p = line.point(s, y, .012), { n } = line.read(s)
  const turn = Math.atan2(n[0], -n[1]) * .55, c = Math.cos(turn), w = Math.sin(turn)
  const own = Object.fromEntries(["preto", "cromado", "lampada"].map(k => [k, new Soup()]))
  lamp(own, [0, 0, 0], radius, .03)
  for (const key in own) out[key].join(own[key].place(([a, b, d]) => [a * c - d * w, b, a * w + d * c]).place(q => add(q, p)))
}

/* ---------- traseira ---------- */
const tail = curve([[.14, .03], [.22, .028], [.32, .022], [.42, .02], [.46, .012]])
// Janela da placa, que continua a de fábrica.
const plateHole = fit => fit.rear.plate ? [blob(fit.rear.plate, .016)] : []
const REARS = {
  apron(out, { rear }) {
    for (const side of [-1, 1]) {
      out.pintura.join(solid(span(40, .34, .905).map(a => {
        const k = smooth((a - .34) / .16), reach = .006 + .03 * k, low = lerp(.268, .172, k)
        return [[-.05, .32], [-.02, .3], [reach - .012, low + .03], [reach, low + .012], [reach - .003, low], [-.07, low + .004]]
          .map(([o, y]) => rear.point(side * a, y, o))
      })))
    }
  },
  sport(out, { rear, fit }) {
    const vent = blob([[.735, .40], [.775, .405], [.79, .27], [.75, .262]], .01)
    const bottom = curve([[.40, .285], [.56, .175], [1, .165]])
    shell(out, rear, { top: .5, bottom, shape: tail, holes: [...plateHole(fit), vent], columns: 112 })
    backing(out, rear, { from: .25, to: .42, reach: .86, hole: vent, material: "preto" })
    valance(out, rear, fit)
    reflectors(out, rear)
  },
  diffuser(out, { rear, fit }) {
    const vent = blob([[.735, .40], [.775, .405], [.79, .27], [.75, .262]], .01)
    const bottom = curve([[.48, .29], [.60, .17], [1, .155]])
    shell(out, rear, { top: .5, bottom, shape: tail, holes: [...plateHole(fit), vent], columns: 112 })
    backing(out, rear, { from: .25, to: .42, reach: .86, hole: vent, material: "preto" })
    reflectors(out, rear)
    // A rampa sobe atrás do eixo e some embaixo do para-choque.
    const own = apart(out, ([x, y, z]) => [x, fit.rear.y(y), z + fit.rear.dz])
    const floor = z => lerp(.128, .285, smooth((z - 1.42) / .5))
    own.carbono.join(solid(span(18, 1.4, 1.895).map(z => {
      const wide = lerp(.44, .56, smooth((z - 1.4) / .4))
      return [[-wide, floor(z)], [wide, floor(z)], [wide, floor(z) - .008], [-wide, floor(z) - .008]].map(([x, y]) => [x, y, z])
    })))
    for (const x of [-.52, -.33, -.115, .115, .33, .52]) {
      const zs = span(10, 1.5, 1.93)
      own.carbono.join(slab(zs.map(z => [z, floor(Math.min(z, 1.89)) - .004]), zs.map((z, i) => [z + .01, .118 + .03 * smooth(i / 10)]), x, .007))
    }
    // Luz de neblina no meio, como nos monopostos.
    own.preto.join(plus(roundedBox([.1, .05, .05], .008), [0, .238, 1.885]))
    own.refletor.join(plus(roundedBox([.082, .034, .02], .006), [0, .238, 1.907]))
  },
}
function valance(out, rear, fit) {
  const own = apart(out, ([x, y, z]) => [x, fit.rear.y(y), z + fit.rear.dz])
  out.preto.join(patch({
    at: (s, y) => rear.point(s, y, lerp(-.012, .008, smooth((y - .15) / .12))),
    u: [48, -.62, .62], v: [12, .135, .325], bevel: .003, depth: .02,
    cut: (s, y) => blob([[-.58, .32], [.58, .32], [.55, .165], [-.55, .165]], .012)(s, y),
  }))
  for (const x of [-.24, -.08, .08, .24]) {
    own.preto.join(slab([[1.78, .27], [1.79, .15]], [[1.885, .262], [1.868, .155]], x, .01))
  }
}
function reflectors(out, rear) {
  for (const side of [-1, 1]) out.refletor.join(patch({
    at: (s, y) => rear.point(side * s, y, tail(y) + .005), u: [14, .44, .66], v: [6, .33, .39], bevel: .002, depth: .008,
    cut: blob([[.47, .372], [.635, .372], [.625, .352], [.47, .352]], .004),
  }))
}

/* ---------- lados ---------- */
// Perfil [x, y] puxado ao longo de z, com `swell(z)` empurrando para fora.
function sill(profile, half, swell = () => 0, n = 48) {
  return both(solid(span(n, -half, half).map(z => profile.map(([x, y]) => [x + swell(z), y, z]))))
}
const SKIRTS = {
  street(out) {
    const ends = z => .01 * smooth((Math.abs(z) - .68) / .16)
    out.pintura.join(sill([[.79, .345], [.816, .335], [.828, .31], [.838, .25], [.852, .19], [.852, .15], [.842, .138], [.7, .14], [.72, .2]], .868, ends))
  },
  sport(out) {
    const swell = z => .016 * smooth((z - .35) / .4) + .012 * smooth((-z - .62) / .2)
    const profile = curve([[0, .806], [.12, .824], [.3, .83], [.55, .852], [.78, .872], [.92, .872], [1, .858]])
    const at = (z, t) => [profile(t) + swell(z), lerp(.385, .118, t), z]
    // Entrada de ar falsa antes da roda de trás.
    const scoop = blob([[.42, .30], [.66, .24], [.70, .56], [.60, .60]], .02)
    const half = new Soup()
    half.join(patch({
      at, u: [90, -.872, .872], v: [18, 0, 1], bevel: .004, depth: .03, away: () => [1, 0, 0],
      cut: (z, t) => Math.min(.868 - Math.abs(z), .27 * (t - .01), .27 * (.99 - t), -scoop(z, t)),
    }))
    out.pintura.join(both(half))
    const dark = patch({
      at: (z, t) => add(at(z, t), [-.022, 0, 0]), u: [20, .38, .74], v: [10, .2, .66], bevel: 0, depth: 0, away: () => [1, 0, 0],
      cut: (z, t) => scoop(z, t) + .03,
    })
    out.tela.join(both(dark))
    out.preto.join(sill([[.74, .128], [.862, .126], [.884, .119], [.884, .112], [.74, .11]], .85, z => swell(z)))
  },
  blade(out) {
    out.preto.join(sill([[.79, .3], [.818, .28], [.826, .235], [.83, .17], [.822, .15], [.72, .15]], .862))
    out.carbono.join(sill([[.74, .142], [.905, .14], [.915, .134], [.905, .128], [.74, .128]], .84, z => .018 * smooth((z + .84) / 1.4)))
    const fin = slab([[.60, .14], [.70, .215], [.735, .245]], [[.84, .136], [.846, .225], [.842, .262]], .925, .007)
    out.carbono.join(both(fin))
    const rods = new Soup()
    for (const z of [-.6, 0, .5]) rods.join(tube([[.826, .24, z], [.892, .14, z]], .0045, 8))
    out.aluminio.join(both(rods))
  },
}

// Lateral em volta das rodas sem os frisos: a leitura de cada ponto sobe até a
// parte mais saltada por perto e é amaciada. Responde como uma Sheet.
function evened(sheet, { axles, hub }) {
  const STEP = .02, W = 36, H = 44
  const fields = axles.map(axle => {
    const raw = range(H + 1, j => range(2 * W + 1, i => sheet.hit([3, hub + (j - 12) * STEP, axle + (i - W) * STEP], [-1, 0, 0])?.[0] ?? 0))
    const top = Math.max(...raw.flat()), low = top - .075
    const around = (grid, i, j, n, f) => f(range(2 * n + 1, b => range(2 * n + 1, a => grid[clamp(j + b - n, 0, H)][clamp(i + a - n, 0, 2 * W)])).flat())
    let field = raw.map((row, j) => row.map((_, i) => Math.max(low, around(raw, i, j, 2, list => Math.max(...list)))))
    for (let pass = 0; pass < 4; pass++) field = field.map((row, j) => row.map((_, i) => around(field, i, j, 1, list => list.reduce((a, b) => a + b) / list.length)))
    return field
  })
  return {
    hit([, y, z]) {
      const end = z < 0 ? 0 : 1, u = clamp((z - axles[end]) / STEP + W, 0, 2 * W - .001), v = clamp((y - hub) / STEP + 12, 0, H - .001)
      const i = Math.floor(u), j = Math.floor(v), f = fields[end]
      return [lerp(lerp(f[j][i], f[j][i + 1], u - i), lerp(f[j + 1][i], f[j + 1][i + 1], u - i), v - j), y, z]
    },
  }
}
// Aba de uma roda: `lift(r)` diz quanto ela sai a `r` metros do cubo.
function flare(out, { side, fit }, { reach, lift, outline, material, bevel }) {
  const { hub: HUB, arch: ARCH, raise } = fit
  for (const end of [-1, 1]) {
    const AXLE = Math.abs(fit.axles[end < 0 ? 0 : 1])
    // Fora dos ângulos onde há chapa, a última leitura boa continua valendo.
    const wall = (across, up) => {
      const far = Math.max(Math.hypot(across, up), .4), k = far / (Math.hypot(across, up) || 1)
      const p = side.hit([3, HUB + Math.max(up * k, -.06), end * AXLE + across * k], [-1, 0, 0])
      return p && p[0] > .6 ? p[0] : .76
    }
    const at = (turn, r) => {
      const across = Math.cos(turn) * r, up = Math.sin(turn) * r
      return [wall(across, up) + lift(r, across, up), HUB + up + raise(across, up), end * AXLE + across]
    }
    out[material].join(both(patch({
      at, u: [84, deg(-24), deg(204)], v: [16, ARCH - .004, reach], bevel, depth: .05, away: () => [1, 0, 0],
      cut: (turn, r) => {
        const across = Math.cos(turn) * r, up = Math.sin(turn) * r
        // Atrás da roda de trás a chapa acaba mais alta.
        const { low: { front, rear, door } } = fit.side, low = across * end > 0 ? (end > 0 ? rear : front) : door
        return Math.min(r - ARCH, up + low, outline ? outline(across, up) : reach - .006 - r)
      },
    })))
  }
}
const FLARES = {
  rubber(out, tools) {
    flare(out, tools, { reach: .434, material: "preto", bevel: .004, lift: curve([[.345, .032], [.385, .034], [.41, .022], [.43, .009]]) })
  },
  "bolt-on"(out, tools) {
    const { side, fit: { hub: HUB, raise, axles } } = tools
    const lift = curve([[.345, .048], [.385, .05], [.408, .044], [.436, .011], [.48, .008]])
    flare(out, tools, { reach: .482, material: "pintura", bevel: .003, lift })
    const bolts = new Soup()
    for (const end of [-1, 1]) for (let a = -4; a <= 184; a += 23.5) {
      const AXLE = Math.abs(axles[end < 0 ? 0 : 1])
      const across = Math.cos(deg(a)) * .456, up = Math.sin(deg(a)) * .456
      const p = side.hit([3, HUB + Math.max(up, -.06), end * AXLE + across], [-1, 0, 0])
      if (!p || p[0] < .6 || (across > 0 && up < .03 * end)) continue
      const head = lathe([[.0085, -.004], [.0085, .003], [.006, .0062], [0, .0066]], 10)
      bolts.join(head.place(([x, y, z]) => [p[0] + .009 + z, HUB + up + raise(across, up) + y, end * AXLE + across - x]))
    }
    out.cromado.join(both(bolts))
  },
  box(out, tools) {
    const outline = blob(tools.fit.side.box, .03)
    flare(out, tools, { reach: .62, material: "pintura", bevel: .016, outline, lift: () => .056 })
  },
}

/* ---------- capô ---------- */
// Recorte entre os dois vincos, da grade até o para-brisa, em [x, z].
const bonnet = half => blob([...half, ...half.slice(1, -1).reverse().map(([x, z]) => [-x, z])], .012)
const up = () => [0, 1, 0]
function overHood(top, lift, cut, extra = {}) {
  return patch({
    at: (x, z) => { const y = top(x, z); return [x, y + lift(x, z), z] },
    u: [40, -.7, .7], v: [48, -1.96, -.76], cut, away: up, bevel: 0, depth: 0, ...extra,
  })
}
// Tomada de ar com a boca para a frente: `high(t)` da boca (0) ao fim (1).
function scoop(out, top, { x = 0, from, to, wide, tall, material = "pintura" }) {
  const N = 26, rows = span(22, 0, 1).map(t => {
    const z = lerp(from, to, t), half = wide / 2 * lerp(1, .93, t), h = tall * (1 - smooth((t - .15) / .85)) + .001
    return span(N, -1, 1).map(a => {
      const across = Math.sign(a) * Math.abs(a) ** .8 * half
      return [x + across, top(x + across, z) + h * (1 - Math.abs(a) ** 5), z]
    })
  })
  const skin = new Soup()
  skin.grid(rows.map(row => [...row].reverse()))
  out[material].join(skin)
  // Beiço da boca e o fundo escuro um palmo para dentro.
  const lipAt = rows[0], inner = lipAt.map(p => [x + (p[0] - x) * .93, lerp(top(p[0], from) + .004, p[1], .86), from + .004])
  const deep = inner.map(p => [p[0], p[1], from + .07])
  const lip = new Soup()
  lip.grid([lipAt, inner].map(r => [...r].reverse()))
  out[material].join(lip)
  const dark = new Soup(), base = inner.map(p => [p[0], top(p[0], from) + .002, from + .004])
  dark.grid([inner, deep].map(r => [...r].reverse()))
  dark.grid([deep, deep.map(p => [p[0], top(p[0], from + .07) - .004, p[2]])].map(r => [...r].reverse()))
  dark.grid([base, deep.map((p, i) => [p[0], base[i][1], p[2]])])
  out.tela.join(dark)
}
const HOODS = {
  bulge(out, { top }) {
    const h = (x, z) => {
      const t = clamp((z + 1.86) / .98), half = lerp(.17, .27, t)
      const wide = 1 - smooth((Math.abs(x) - half * .62) / (half * .5)), long = smooth(t / .3) * smooth((1 - t) / .16)
      return .036 * wide * long
    }
    out.pintura.join(overHood(top, (x, z) => h(x, z) + .0006, (x, z) => h(x, z) - .0014))
  },
  vented(out, { top }) {
    const hole = blob([[.155, -1.50], [.31, -1.54], [.365, -1.24], [.2, -1.20]], .012), rim = (x, z) => hole(Math.abs(x), z)
    out.pintura.join(overHood(top, () => .009, (x, z) => Math.min(rim(x, z) + .024, -rim(x, z)), { bevel: .005, depth: .012, u: [210, -.44, .44], v: [110, -1.6, -1.14] }))
    out.preto.join(overHood(top, () => .0022, (x, z) => rim(x, z) + .008, { u: [60, -.44, .44], v: [24, -1.6, -1.14] }))
    const slats = new Soup()
    for (const t of [.12, .32, .52, .72, .92]) {
      const z = lerp(-1.53, -1.215, t), a = lerp(.152, .196, t), b = lerp(.316, .362, t)
      slats.join(solid(span(8, a, b).map(x => [[z - .021, .003], [z + .019, .0115], [z + .021, .009], [z - .017, .0005]].map(([d, h]) => [x, top(x, z) + h, d]))))
    }
    out.pintura.join(both(slats))
  },
  scoop(out, { top }) {
    scoop(out, top, { from: -1.5, to: -.98, wide: .42, tall: .068 })
  },
  carbon(out, { top, fit }) {
    out.carbono.join(overHood(top, () => .0034, bonnet(fit.hood), { bevel: .0016, depth: .006, u: [54, -.7, .7], v: [48, -1.96, -.78] }))
    for (const x of [-.36, .36]) {
      const y = top(x, -1.78)
      out.cromado.join(lathe([[.021, 0], [.021, .003], [.017, .005], [0, .005]], 22).place(([a, b, c]) => [x + a, y + .0035 + c, -1.78 - b]))
      out.cromado.join(tube([[x, y, -1.78], [x, y + .026, -1.78]], .0042, 8))
      out.preto.join(tube(bend([[x + .008, y + .013, -1.78], [x + .05, y + .012, -1.77], [x + .1, y + .008, -1.74]], .02), .0014, 6))
    }
  },
  blower(out, { top }) {
    const z = -1.32, y = top(0, z)
    out.preto.join(overHood(top, () => .004, blob([[-.15, -1.56], [.15, -1.56], [.15, -1.1], [-.15, -1.1]], .02), { bevel: .003, depth: .008 }))
    out.aluminio.join(plus(roundedBox([.25, .05, .42], .012), [0, y + .025, z]))
    // Corpo com aletas, os dois rotores aparecendo na curva de cima.
    out.aluminio.join(solid(span(1, -.19, .19).map(d => range(28, i => {
      const a = i / 28 * Math.PI * 2, wide = .118 * Math.sign(Math.cos(a)) * Math.abs(Math.cos(a)) ** .7, tall = .07 * Math.sign(Math.sin(a)) * Math.abs(Math.sin(a)) ** .8
      return [wide, y + .112 + tall, z + d]
    }))))
    for (const d of span(9, -.17, .17)) out.aluminio.join(plus(roundedBox([.25, .118, .008], .003), [0, y + .11, z + d]))
    // Caixa das borboletas, virada para a frente.
    const hat = [[-.12, .13, .02], [-.05, .15, .055], [.08, .13, .05], [.17, .11, .02]]
    out.cromado.join(solid(hat.map(([d, half, h]) => range(24, i => {
      const a = i / 24 * Math.PI * 2
      return [half * Math.sign(Math.cos(a)) * Math.abs(Math.cos(a)) ** .5, y + .205 + h * .3 + (.028 + h * .55) * Math.sign(Math.sin(a)) * Math.abs(Math.sin(a)) ** .5, z + d]
    }))))
    for (const x of [-.082, 0, .082]) {
      const face = lathe([[.039, -.03], [.039, .008], [.034, .012], [.032, .006]], 22).place(([a, b, c]) => [x + a, y + .214 + b, z - .125 - c])
      out.cromado.join(face)
      out.refletor.join(lathe([[.0325, .004], [0, .004]], 22).place(([a, b, c]) => [x + a, y + .214 + b, z - .124 - c]))
    }
    // Polias e correia.
    for (const [h, r] of [[.112, .05], [.0, .036]]) {
      out.aluminio.join(lathe([[0, .046], [r * .8, .046], [r, .044], [r, .012], [r * .7, .01]], 26).place(([a, b, c]) => [a, y + h + b, z - .19 - c]))
    }
    const belt = [], teeth = 40
    for (let i = 0; i < teeth; i++) {
      const a = i / teeth * Math.PI * 2, high = Math.sin(a) > 0
      belt.push([(high ? .054 : .04) * Math.cos(a), y + (high ? .112 : 0) + (high ? .054 : .04) * Math.sin(a), z - .222])
    }
    const strap = new Soup()
    const wide = belt.map(p => [p[0], p[1], p[2] - .014]), thin = belt.map(p => [p[0], p[1], p[2] + .014])
    strap.grid([wide, thin], true)
    out.preto.join(strap)
  },
}

/* ---------- aerofólios ---------- */
// Perfil de asa em [z, y], do bordo de ataque para trás, com o nariz na origem.
function airfoil(chord, thick, tilt, camber = .09) {
  const c = Math.cos(deg(tilt)), s = Math.sin(deg(tilt)), n = 12
  const half = t => thick * 2.6 * (.2969 * Math.sqrt(t) - .126 * t - .3516 * t * t + .2843 * t ** 3 - .1 * t ** 4)
  const line = t => -camber * chord * 4 * t * (1 - t) * .5
  const top = range(n, i => { const t = (i / (n - 1)) ** 1.6; return [t * chord, line(t) + half(t)] })
  const under = range(n - 1, i => { const t = (1 - (i + .0) / (n - 1)) ** 1.6; return [t * chord, line(t) - half(t)] })
  return [...top, ...under].map(([z, y]) => [z * c - y * s, z * s + y * c])
}
function wing(section, half, at, bow = 0, n = 24) {
  return solid(span(n, -half, half).map(x => section.map(([z, y]) => [x, at[1] + y - bow * (x / half) ** 2, at[2] + z])))
}
const WINGS = {
  ducktail(out, { top }) {
    out.pintura.join(solid(span(56, -.675, .675).map(x => {
      const k = Math.max(1 - Math.abs(x / .675) ** 7, .02), base = top(clamp(x, -.69, .69), 1.76), back = .085 * k - .028 * (x / .675) ** 2
      return [
        [1.70, top(x, 1.70) + .002], [1.77, base + .02 * k], [1.82, base + .048 * k], [1.80 + back, base + .082 * k],
        [1.804 + back, base + .072 * k], [1.835, base + .012 * k], [1.812, base - .05], [1.72, base - .06],
      ].map(([z, y]) => [x, y, z])
    })))
  },
  street(out, { top }) {
    out.pintura.join(solid(span(56, -.615, .615).map(x => {
      const t = Math.abs(x / .615), y = top(x, 1.40), back = 1.615 - .07 * t ** 3
      return [[1.428, y + .001], [1.47, y + .009], [1.54, y + .012], [back, y + .012], [back + .004, y + .003], [1.55, y - .02], [1.45, y - .05]]
        .map(([z, h]) => [x, h, z])
    })))
  },
  hatch(out, { top }) {
    const y0 = top(0, 1.40)
    // A lâmina fica solta do teto, presa só pelas pontas.
    out.pintura.join(solid(span(48, -.625, .625).map(x => {
      const y = lerp(y0 + .075, top(x, 1.40) + .068, smooth((Math.abs(x) - .3) / .32))
      return airfoil(.27, .03, 5, -.02).map(([z, h]) => [x, y + h, 1.45 + z - .03 * (x / .625) ** 2])
    })))
    for (const side of [-1, 1]) {
      out.pintura.join(solid(span(10, .5, .628).map(a => {
        const x = side * a, y = top(x, 1.40)
        return [[1.43, y - .012], [1.47, y + .074], [1.60, y + .078], [1.655, y + .066], [1.60, y - .03], [1.50, y - .065]].map(([z, h]) => [x, h, z])
      })))
    }
    out.preto.join(solid(span(30, -.56, .56).map(x => {
      const y = lerp(y0 + .075, top(x, 1.40) + .068, smooth((Math.abs(x) - .3) / .32)) + .022, z = 1.712 - .03 * (x / .625) ** 2
      return [[z, y], [z + .006, y + .026], [z + .011, y + .026], [z + .008, y - .004]].map(([d, h]) => [x, h, d])
    })))
  },
  gt(out, { top }) {
    const at = [0, 1.655, 1.47], half = .735
    out.carbono.join(wing(airfoil(.255, .03, 9), half, at, .012))
    out.carbono.join(solid(span(24, -half, half).map(x => [[.243, .03], [.25, .058], [.254, .058], [.253, .028]].map(([z, y]) => [x, at[1] + y - .012 * (x / half) ** 2, at[2] + z]))))
    for (const side of [-1, 1]) {
      const x = side * (half + .004)
      out.preto.join(slab([[1.43, 1.60], [1.415, 1.66], [1.45, 1.725]], [[1.70, 1.585], [1.755, 1.66], [1.755, 1.755]], x, .007))
      const foot = side * .36, y = top(foot, 1.33)
      out.aluminio.join(slab(
        [[1.30, y - .004], [1.33, y + .03], [1.43, 1.56], [1.53, 1.662]],
        [[1.385, y - .02], [1.385, y + .03], [1.485, 1.555], [1.615, 1.668]], foot, .009))
      out.aluminio.join(plus(roundedBox([.05, .008, .12], .003), [foot, y + .001, 1.345]))
    }
  },
  clothesline(out, { top }) {
    const high = 1.93, z = 1.52, half = .76
    out.pintura.join(wing(airfoil(.2, .028, 7), half, [0, high, z - .06], .008))
    out.pintura.join(wing(airfoil(.13, .02, 16), half, [0, high - .16, z + .02], .008))
    for (const side of [-1, 1]) {
      out.pintura.join(slab([[z - .1, high - .2], [z - .11, high - .05], [z - .07, high + .055]], [[z + .17, high - .215], [z + .2, high - .05], [z + .19, high + .075]], side * (half + .004), .008))
      const x = side * .44, y = top(x, 1.32)
      out.cromado.join(tube([[x, y, 1.32], [x, high - .01, z]], .011, 10))
      out.cromado.join(tube([[x, top(x, .98), .98], [x, high - .2, z - .055]], .008, 10))
      out.preto.join(plus(roundedBox([.05, .012, .05], .004), [x, y + .003, 1.32]))
      out.preto.join(plus(roundedBox([.05, .012, .05], .004), [x, top(x, .98) + .003, .98]))
    }
    out.preto.join(tube([[-.44, high - .28, 1.455], [0, high - .292, 1.455], [.44, high - .28, 1.455]], .0024, 6))
    // Os pregadores ficaram do último dono.
    for (const [x, key] of [[-.27, "refletor"], [-.21, "aluminio"], [.12, "refletor"], [.3, "aluminio"]]) {
      out[key].join(plus(roundedBox([.011, .062, .016], .003), [x, high - .306, 1.455]))
    }
  },
}

/* ---------- teto ---------- */
const ROOFS = {
  rack(out, { top }) {
    const along = [.12, 1.12], y = z => top(.5, z) + .062
    const rails = new Soup()
    rails.join(tube(bend([[.5, y(.12) - .05, .06], [.5, y(.12), .12], [.5, y(.6), .6], [.5, y(1.12), 1.12], [.5, y(1.12) - .05, 1.18]], .05), .0125, 10))
    rails.join(tube(bend([[.49, y(.12) + .08, .2], [.49, y(.6) + .08, .6], [.49, y(1.12) + .08, 1.08]], .05), .009, 8))
    for (const z of [.2, .64, 1.08]) {
      rails.join(tube([[.495, y(z), z], [.49, y(z) + .08, z]], .008, 8))
      rails.join(plus(roundedBox([.05, .055, .07], .008), [.5, top(.5, z) + .022, z]))
    }
    out.preto.join(both(rails))
    for (const z of span(7, along[0] + .06, along[1] - .04)) out.preto.join(tube([[-.5, y(z), z], [.5, y(z), z]], .0095, 8))
    for (const z of [.2, 1.08]) out.preto.join(tube([[-.49, y(z) + .08, z], [.49, y(z) + .08, z]], .009, 8))
  },
  scoop(out, { top }) {
    scoop(out, top, { from: .2, to: .62, wide: .34, tall: .075 })
    for (const x of [-.055, .055]) out.pintura.join(plus(roundedBox([.007, .066, .06], .002), [x, top(x, .23) + .032, .235]))
  },
  lamps(out, { top }) {
    const z = .16, y = top(0, z)
    out.preto.join(tube(bend([[-.56, top(.56, z) - .01, z + .02], [-.54, y + .035, z], [.54, y + .035, z], [.56, top(.56, z) - .01, z + .02]], .05), .012, 10))
    for (const x of [-.405, -.135, .135, .405]) {
      lamp(out, [x, y + .108, z - .03], .083, .08)
      out.preto.join(plus(roundedBox([.018, .07, .018], .004), [x, y + .045, z + .012]))
    }
  },
}

const SLOTS = { front: FRONTS, rear: REARS, skirts: SKIRTS, flares: FLARES, hood: HOODS, wing: WINGS, roof: ROOFS }

// Em que grupo de medidas cada peça de cima se apoia.
const PERCH = { ducktail: "lid", street: "edge", hatch: "edge", gt: "tall", clothesline: "tall", rack: "rack" }

// `fit` são as medidas do carro. Sem ele, valem as do Hatch 03.
function build(parts, fit = HATCH) {
  // O que sai do lugar quando a peça entra não conta como chapa.
  const fixed = parts.filter(({ name }) => !/_(Wing|Guard|Plate|Fog)/.test(name))
  const metal = new Sheet(fixed, fit.metal), cover = new Sheet(fixed, fit.cover)
  const flank = fit.side.materials.join() === fit.cover.join() ? cover : new Sheet(fixed, fit.side.materials)
  const side = fit.side.even ? evened(flank, fit) : flank
  const above = (x, z) => cover.hit([x, 4, z], [0, -1, 0])?.[1] ?? .8
  const front = contour(metal, fit, fit.front, -1, HATCH.front.limit), rear = contour(metal, fit, fit.rear, 1, HATCH.rear.limit)
  const sill = ([x, y, z]) => [x + Math.sign(x) * fit.side.dx, y + fit.side.dy, z * fit.side.half / HATCH.side.half]
  const list = [], groups = []
  for (const [slot, styles] of Object.entries(SLOTS)) for (const [style, fill] of Object.entries(styles)) {
    const out = Object.fromEntries(Object.keys(MATERIALS).map(k => [k, new Soup()])), children = [], name = `${slot}_${style}`
    if (slot === "skirts") fill(apart(out, sill), { fit })
    else if (slot === "wing" || slot === "roof") {
      const { dz, dy, wide, long = 1, bow = () => 0, top = above } = fit[PERCH[style]] ?? fit.roof
      const place = (x, z) => [x * wide, z * long + dz - bow(Math.abs(x * wide))]
      fill(apart(out, ([x, y, z]) => [x * wide, y + dy, place(x, z)[1]]), { fit, top: (x, z) => top(...place(x, z)) - dy })
    } else fill(out, { front, rear, side, top: above, fit })
    for (const [material, soup] of Object.entries(out)) {
      if (!soup.triangles.length) continue
      children.push(list.length)
      const part = { name: `${name}_${material}`, material, ...soup.bake(50) }
      if (!part.positions.every(Number.isFinite) || !part.normals.every(Number.isFinite)) throw Error(part.name)
      list.push(part)
    }
    groups.push({ name, translation: [0, 0, 0], children })
  }
  const materials = Object.fromEntries(Object.entries(MATERIALS).map(([k, color]) => [k, k === "friso" ? { color, metalness: 1, roughness: .16 } : { color, metalness: 0, roughness: .5 }]))
  return { parts: list, groups, materials }
}

module.exports = { build, HATCH }
