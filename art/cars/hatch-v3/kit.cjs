// Peças de lataria do Hatch 03 que o jogador compra: para-choques, saias, abas,
// capôs, aerofólios e teto. Metros, +X à direita, +Y para cima, frente em -Z.
// Cada peça nasce em cima da carroceria pronta: raios medem a chapa, o desenho
// acompanha a curva dela e as beiradas descem até encostar nela (`seat`), para
// nada ficar solto no ar nem aberto por dentro. road.cjs chama build() com as
// peças de fora, e coachwork/encaixe.cjs confere o resultado.
// O nó de cada uma é `<vaga>_<estilo>`, como nas fichas de game/data/parts.

const {
  lerp, clamp, smooth, add, sub, scale, dot, cross, unit, range, span, deg, Soup, roundedBox, lathe, tube, bend, turnX,
} = require("./shapes.cjs")

const MATERIALS = {
  pintura: "#a3141c", preto: "#141517", carbono: "#1b1c1f", tela: "#08090a", cromado: "#d9dcdf", friso: "#d9dcdf",
  aluminio: "#aeb4ba", lampada: "#f4f6f8", refletor: "#8d1118", cone: "#2f3138", led: "#5b8cff", lona: "#17181b",
  vinil: "#141416",
}
// Rodas em ±1,245 m, com a borda da caixa a este raio. No alto, a pista levanta
// a chapa em até 32 mm (bodyPoint em road.cjs).
// Opcionais: `lift`, para carro alto (ver build), `skip`, um padrão com as peças que não se
// desenham, e `own`, as que só este carro tem ou que entram no lugar das comuns.
const HATCH = {
  // Rodas da frente e de trás, altura do cubo e raio da caixa.
  axles: [-1.245, 1.245], hub: .29, arch: .347,
  raise: (across, up) => .032 * clamp((.48 - Math.hypot(across, up)) / .12) * clamp(up / .21),
  cover: ["pintura"], metal: ["pintura", "caixaRoda"],
  // `bar` é do que o para-choque é feito, quando `metal` traz também o forro.
  // Volta de cada para-choque (ver contour), alturas do desenho para as do carro e
  // a janela da placa. `tuck` é quanto a barra de baixo entra até deixar de ser
  // para-choque. Atrás, `open` é a metade do vão por onde sai o escape e `rise`, a
  // altura da borda pintada nele, quando não serve a do desenho. `fin` é quanto as
  // aletas do difusor passam do assoalho, .03 quando não diz.
  front: { straight: .45, turn: .36, back: -1.65, limit: 1.012, tuck: .1, heights: [.26, .3, .34, .38, .42, .46], y: y => y },
  rear: {
    straight: .45, turn: .3, back: 1.6, limit: .918, tuck: .1, heights: [.34, .38, .42, .46], y: y => y, open: .5,
    plate: [[0, .435], [.215, .435], [.215, .305], [0, .305]],
  },
  // `foot` é a altura do pé da porta, onde a saia começa.
  // `low` é até onde a aba desce: na frente da roda dianteira, atrás da de trás e
  // do lado da porta, a partir do cubo.
  side: {
    foot: .335, materials: ["pintura"], low: { front: .085, rear: .015, door: .112 },
    // Recorte da aba larga em volta do cubo. `even` alisa frisos e degraus da
    // lataria embaixo das abas.
    box: [[-.445, -.13], [-.445, .30], [-.335, .415], [.335, .415], [.445, .30], [.445, -.13]], even: false,
  },
  // Metade do capô entre os vincos, da grade ao para-brisa, em [x, z].
  hood: [[0, -1.925], [.405, -1.905], [.44, -1.84], [.47, -1.7], [.535, -1.4], [.60, -1.05], [.635, -.86], [.5, -.832], [0, -.822]],
  // Quanto anda e estreita o que vai em pé sobre o teto e deitado nele. Na picape,
  // `top(x, z)` diz a altura de onde ele se apoia, no lugar da chapa, e `rack`
  // encurta o bagageiro com `long`.
  // `deck` diz de onde a tampa do porta-malas começa, no sedã.
  tall: { dz: 0, dy: 0, wide: 1 }, roof: { dz: 0, dy: 0, wide: 1 },
}
const mix = (a, b, t) => a.map((v, i) => lerp(v, b[i], t))
const plus = (soup, at) => soup.place(p => add(p, at))
const both = soup => soup.join(mirror(soup))

/* ---------- medir a chapa ---------- */
// Caixas dentro de caixas, para cada raio testar poucos triângulos.
function grouped(triangles) {
  const boxes = triangles.map(t => ({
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
  return split(boxes)
}
class Sheet {
  constructor(parts, materials) {
    this.triangles = []
    for (const { name, material, positions: P, indices } of parts) {
      if (!materials.includes(material) || name.includes("Wheel")) continue
      for (let i = 0; i < indices.length; i += 3) {
        this.triangles.push([0, 1, 2].map(k => Array.from(P.subarray(indices[i + k] * 3, indices[i + k] * 3 + 3))))
      }
    }
    this.root = grouped(this.triangles)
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
// quina quebrada em `bevel` metros. A borda ganha uma parede de `depth` metros ou,
// onde `seat(u, v, ponto)` devolve pontos, uma que passa por eles até a lataria.
function patch({ at, u, v, cut, bevel = .004, depth = .03, seat = () => null, away = p => sub(p, [0, .55, clamp(p[2], -1.2, 1.2)]) }) {
  const soup = new Soup(), us = span(...u), vs = span(...v)
  const points = us.map(a => vs.map(b => at(a, b)))
  const nodes = points.map((row, i) => row.map((p, j) => {
    const along = sub(points[Math.min(i + 1, us.length - 1)][j], points[Math.max(i - 1, 0)][j])
    const over = sub(row[Math.min(j + 1, vs.length - 1)], row[Math.max(j - 1, 0)])
    const n = unit(cross(along, over))
    return { p, n: dot(n, away(p)) > 0 ? n : scale(n, -1), d: cut(us[i], vs[j], p), q: [us[i], vs[j]] }
  }))
  const between = (a, b, level) => {
    const t = (level - a.d) / (b.d - a.d)
    return { p: mix(a.p, b.p, t), n: unit(mix(a.n, b.n, t)), d: level, q: mix(a.q, b.q, t) }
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
    const wall = e => [sunk(e, bevel), ...(seat(...e.q, e.p) ?? [sunk(e, depth)])], [one, two] = [wall(a), wall(b)]
    // Medido antes do chanfro: ele é fundo o bastante para virar a parede do avesso.
    const outwards = sub(a.p, inner.p), back = add(scale(unit(outwards), .4), scale(inner.n, -1))
    for (let i = 0; i + 1 < Math.max(one.length, two.length); i++) {
      const [ta, ba] = [i, i + 1].map(k => one[Math.min(k, one.length - 1)]), [tb, bb] = [i, i + 1].map(k => two[Math.min(k, two.length - 1)])
      face(ta, tb, bb, i ? back : outwards); face(ta, bb, ba, i ? back : outwards)
    }
  }
  for (let i = 0; i + 1 < nodes.length; i++) for (let j = 0; j + 1 < nodes[0].length; j++) {
    const [a, b, c, d] = [nodes[i][j], nodes[i + 1][j], nodes[i + 1][j + 1], nodes[i][j + 1]]
    // Nas peças que cruzam o meio do carro, um lado é o espelho do outro.
    if (us[i] + us[i + 1] < -1e-9 && u[1] === -u[2]) { triangle([a, b, d]); triangle([b, c, d]) } else { triangle([a, b, c]); triangle([a, c, d]) }
  }
  return soup
}

/* ---------- a volta do para-choque ---------- */
// `s` corre por fora do carro na altura do para-choque: 0 no meio, positivo à
// direita, em metros. `o` é quanto o ponto sai dessa linha.
function contour(sheet, bar, fit, { straight, turn, back, limit, tuck, heights, y: high }, out, drawn) {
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
  const hit = (s, y, on = sheet) => {
    const { from, way } = aim(s)
    return on.hit([from[0], y, from[1]], [way[0], 0, way[1]])
  }
  const N = 160, twin = list => list.map((v, i) => (v + list[N - i]) / 2)
  let line = span(N, -limit, limit).map(s => {
    const { from, way } = aim(s)
    const found = heights.map(y => hit(s, y)).filter(Boolean)
    const reach = Math.min(...found.map(p => (p[0] - from[0]) * way[0] + (p[2] - from[1]) * way[1]))
    return [from[0] + way[0] * reach, from[1] + way[1] * reach]
  })
  for (let pass = 0; pass < 3; pass++) {
    line = line.map((p, i) => i && i < N ? p.map((v, k) => (line[i - 1][k] + 2 * v + line[i + 1][k]) / 4) : p)
  }
  // Os dois lados iguais, mesmo quando um raio passa rente a uma fresta.
  line = line.map(([x, z], i) => [(x - line[N - i][0]) / 2, (z + line[N - i][1]) / 2])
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
  const at = (s, up, o) => {
    const { c, n } = drawnRead(s)
    return [c[0] + n[0] * o, up, c[1] + n[1] * o]
  }
  const point = (s, y, o) => at(s, high(y), o)
  const recess = (s, up, on) => {
    const p = hit(s * pace, up, on), { c, n } = drawnRead(s)
    return p ? (p[0] - c[0]) * n[0] + (p[2] - c[1]) * n[1] : -9
  }
  // Barra de baixo do para-choque em cada ponto da volta: a altura mais baixa que
  // ainda tem chapa por perto da linha, sem contar o forro.
  let edge = span(N, -drawn, drawn).map(s => span(60, .14, .44).find(up => recess(s, up, bar) > -tuck) ?? null)
  edge = edge.map((v, i) => v ?? edge.slice(i).find(Boolean) ?? edge.slice(0, i).reverse().find(Boolean) ?? .3)
  const even = list => {
    list = twin(list).map((_, i, list) => list.slice(Math.max(i - 3, 0), i + 4).sort((a, b) => a - b)).map(near => near[near.length >> 1])
    for (let pass = 0; pass < 6; pass++) list = list.map((v, i) => (list[Math.max(i - 1, 0)] + 2 * v + list[Math.min(i + 1, N)]) / 4)
    return s => {
      const k = clamp((s + drawn) / (2 * drawn)) * N, i = Math.min(Math.floor(k), N - 1)
      return lerp(list[i], list[i + 1], k - i)
    }
  }
  const hem = even(edge), foot = even(span(N, -drawn, drawn).map((s, i) => clamp(recess(s, edge[i] + .008, bar), -tuck, .02)))
  // Quanto a chapa recua dessa linha a cada altura do carro. Abaixo da barra vale
  // a leitura dela.
  const skin = (s, up) => up < hem(s) + .008 ? foot(s) : Math.max(recess(s, up), -tuck - .1)
  // Onde a chapa começa a recuar para baixo do carro.
  const brow = even(span(N, -drawn, drawn).map((s, i) => span(60, edge[i], edge[i] + .2).find(up => recess(s, up, bar) > -.022) ?? edge[i]))
  const low = up => .118 + (up - high(.118)) / (high(.5) - high(.118)) * .382
  // Distância até a caixa de roda deste lado do carro.
  const clear = ([x, y, z]) => {
    const across = Math.abs(z) - Math.abs(fit.axles[out < 0 ? 0 : 1]), up = y - fit.hub
    return Math.hypot(across, up - fit.raise(across, up)) - (fit.arch + .015)
  }
  // Caminho da borda até a lataria: na altura dela ou, abaixo da barra, para dentro
  // e depois até a barra. Perto da caixa de roda procura a chapa que ainda existe.
  const seat = (s, up) => {
    const under = up < hem(s) + .008, y = under ? hem(s) + .008 : up, side = Math.sign(s) || 1
    let to = null
    for (let back = 0; back < .2 && !to; back += .006) {
      const own = s - side * back, p = hit(own * pace, y, under ? bar : sheet)
      if (p && recess(own, y, under ? bar : sheet) > (under ? -tuck - .04 : -.3) && clear(p) > -.012) to = p
    }
    const { n } = drawnRead(s)
    to = to ? [to[0] - n[0] * .003, y, to[2] - n[1] * .003] : at(s, y, skin(s, up) - .003)
    return under ? [at(s, up + .003, Math.min(foot(s), 0) * .3 - .001), to] : [to]
  }
  // Até onde a volta vai a esta altura sem entrar na caixa de roda.
  const end = (up, o, room = 0) => span(200, drawn, .4).find(s => clear(at(s, up, o)) > room) ?? .4
  return { limit: drawn, point, at, skin, seat, hem, brow, high, low, read: drawnRead, clear, end }
}

// Lâmina que corre em volta: `ring(s)` devolve pontos [o, altura no carro].
function blade(line, from, to, n, ring) {
  if (from === -to) return both(blade(line, 0, to, n / 2, ring))
  return solid(span(n, from, to).map(s => ring(s).map(([o, up]) => line.at(s, up, o))))
}
// Peça de um lado ao outro do carro, com mais cortes perto das pontas.
const across = (half, n, ring) => both(solid(span(n, 0, 1).map(t => ring(half * Math.sin(t * Math.PI / 2)))))

// Casca de para-choque. `shape(y)` é o quanto ela sai, `holes` recorta até o fundo
// escuro, `bare`, até a chapa do carro, e
// `bottom(s)` é a borda de baixo.
function shell(out, line, { top, bottom, shape, holes = [], flare = .012, material = "pintura", rows = 36, columns = 128, bare = () => -1 }) {
  const { limit } = line, low = Math.min(...span(60, 0, limit).map(bottom)) - .012
  const at = (s, y) => {
    const blend = smooth((y - top + .06) / .055), spread = flare * smooth((Math.abs(s) - limit + .17) / .15)
    // Onde a chapa recua muito a casca termina reta, e a parede faz a prateleira.
    return line.point(s, y, lerp(shape(y, Math.abs(s)) + spread, Math.max(line.skin(s, line.high(y)), -.025) + .006, blend))
  }
  const outer = (s, y, p) => Math.min(top - y, y - bottom(Math.abs(s)), limit - .004 - Math.abs(s), line.clear(p))
  out[material].join(patch({
    at, u: [columns, -limit, limit], v: [rows, low, top + .012], bevel: .005, depth: .03,
    cut: (s, y, p) => Math.min(outer(s, y, p), -bare(Math.abs(s), y), ...holes.map(hole => -hole(Math.abs(s), y))),
    // A boca e os dutos param no fundo escuro; o resto fecha na lataria.
    seat: (s, y, p) => Math.min(outer(s, y, p), -bare(Math.abs(s), y)) < Math.min(1, ...holes.map(hole => -hole(Math.abs(s), y))) ? line.seat(s, line.high(y)) : [line.point(s, y, behind(line, s, y) - .004)],
  }))
}
// Fundo escuro atrás dos recortes.
const behind = (line, s, y) => Math.max(.004, line.skin(s, line.high(y)) + .006)
function backing(out, line, { from, to, reach, material = "tela", hole }) {
  out[material].join(patch({
    at: (s, y) => line.point(s, y, behind(line, s, y)),
    u: [160, -reach, reach], v: [26, from, to], bevel: 0, depth: 0,
    cut: (s, y) => hole(Math.abs(s), y) + .008,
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
  // Queixo de borracha preso na barra do para-choque que veio no carro.
  lip(out, { front }) {
    const far = front.end(.24, .02, .01)
    out.preto.join(blade(front, -far, far, 120, s => {
      const k = 1 - smooth((Math.abs(s) - far + .3) / .3), hem = front.hem(s), o = front.skin(s, hem + .02), foot = front.skin(s, hem)
      const reach = foot + .010 + .040 * k, fall = .012 + .046 * k
      return [[o - .008, hem + .022], [o + .004, hem + .020], [Math.max(o, foot) + .008, hem], [reach - .006, hem - fall + .014], [reach, hem - fall + .006], [reach - .003, hem - fall], [foot - .03, hem - fall + .004], [foot - .03, hem + .008]]
    }))
  },
  sport(out, { front }) {
    const mouth = blob([[0, .43], [.225, .43], [.385, .285], [.43, .185], [0, .185]], .016)
    const duct = blob([[.62, .31], [.80, .33], [.835, .225], [.66, .2]], .014)
    shell(out, front, { top: .5, bottom: () => .125, shape: chin, holes: [mouth, duct] })
    backing(out, front, { from: .15, to: .47, reach: .5, hole: mouth })
    backing(out, front, { from: .17, to: .36, reach: .9, hole: duct, material: "preto" })
    for (const s of [-.735, .735]) lampOn(out, front, s, .262, .036)
    const far = front.end(front.high(.125), .06, .008)
    out.preto.join(blade(front, -far, far, 110, s => {
      const k = 1 - smooth((Math.abs(s) - far + .33) / .33)
      return [[.01, .137], [.05, .135], [.056 + .022 * k, .126], [.056 + .022 * k, .119], [.01, .118]].map(([o, y]) => [o, front.high(y)])
    }))
  },
  race(out, { front }) {
    const mouth = blob([[0, .438], [.33, .438], [.42, .3], [.47, .175], [0, .175]], .016)
    const duct = blob([[.58, .40], [.68, .415], [.745, .19], [.62, .175]], .012)
    const deep = curve([[.12, .06], [.18, .058], [.26, .036], [.34, .026], [.43, .03], [.47, .02]])
    shell(out, front, { top: .505, bottom: () => .118, shape: deep, holes: [mouth, duct], flare: .02 })
    backing(out, front, { from: .14, to: .48, reach: .56, hole: mouth })
    backing(out, front, { from: .15, to: .44, reach: .8, hole: duct, material: "preto" })
    const far = front.end(front.high(.112), .07, .008)
    out.carbono.join(blade(front, -far, far, 120, s => {
      const reach = .064 + .068 * (1 - smooth((Math.abs(s) - far + .36) / .36))
      return [[.01, .121], [reach - .006, .121], [reach, .116], [reach - .006, .109], [.01, .109]].map(([o, y]) => [o, front.high(y)])
    }))
    for (const side of [-1, 1]) {
      const foot = front.point(side * .3, .114, .112), high = front.point(side * .29, .235, deep(.235) - .004)
      out.aluminio.join(tube([foot, high], .005, 8))
      // Aletas que empurram o ar para fora da roda.
      for (const [low, long] of [[.235, .17], [.33, .15]]) {
        const tail = front.end(front.high(low + .05), .05, .012), from = tail - long
        out.carbono.join(solid(span(14, 0, 1).map(t => {
          const s = side * (from + long * t), y = low + .05 * t ** 1.4, root = deep(y), reach = root + .004 + .052 * smooth(t * 2.4) * (1 - .35 * t)
          return [[root - .012, y + .002], [reach, y + .005], [reach, y - .001], [root - .012, y - .005]].map(([o, h]) => front.point(s, h, o))
        })))
      }
    }
  },
  // Quebra-mato: os tubos seguem o nariz do carro, e os braços entram nele.
  bullbar(out, { front, nose }) {
    const rise = front.high(.3) - .3, r = .021
    const z = Math.min(...span(8, 0, .4).flatMap(x => [.28, .36, .44, .52, .6].map(y => nose(x, y + rise)))) - .062
    const put = points => points.map(([x, y, d]) => [x, y + rise, d === undefined ? z : Math.min(z + d, nose(Math.abs(x), y + rise) - .034)])
    out.friso.join(tube(bend(put([[-.46, .235, .06], [-.4, .3, 0], [-.36, .66, .035], [.36, .66, .035], [.4, .3, 0], [.46, .235, .06]]), .09, 8), r, 14))
    out.friso.join(tube(bend(put([[-.405, .27, .012], [-.38, .245, 0], [.38, .245, 0], [.405, .27, .012]]), .05, 5), r * .8, 12))
    out.friso.join(tube(put([[-.375, .475, .018], [.375, .475, .018]]), r * .72, 12))
    for (const side of [-1, 1]) {
      // Laterais que abraçam os faróis.
      const loop = put([[side * .385, .5, .02], [side * .60, .5, .09], [side * .70, .46, .2], [side * .72, .35, .24], [side * .60, .27, .1], [side * .4, .29, .01]])
      out.friso.join(tube(bend(loop, .08, 6), r * .8, 12))
      // Braço chapado até a longarina, e um tubo que segura a ponta da lateral.
      const arm = .3 + rise, into = nose(.3, arm) + .03
      out.preto.join(plus(roundedBox([.03, .085, into - z], .006), [side * .3, arm, (into + z) / 2]))
      const [x, y, d] = loop[2]
      out.friso.join(tube([[x, y, d], [x - side * .03, y - .02, nose(Math.abs(x) - .03, y - .02) + .02]], r * .6, 10))
      lamp(out, [side * .185, .55 + rise, z - .012], .078, .075)
      out.preto.join(plus(roundedBox([.016, .1, .02], .004), [side * .185, .5 + rise, z + .03]))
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
const plateHole = fit => fit.rear.plate ? blob(fit.rear.plate, .016) : undefined
const vent = blob([[.735, .40], [.775, .405], [.79, .27], [.75, .262]], .01)
// Casca pintada com o vão do escape aberto no meio, até `open`.
function tailShell(out, rear, fit, deep) {
  const { open, rise } = fit.rear, up = rise ? rear.low(rise) : .285
  const bottom = curve([[open, up], [open + .13, deep], [2, deep]])
  // `plain`: sem a boca de ar do canto, onde a quina do para-choque de fábrica apareceria.
  shell(out, rear, { top: .5, bottom, shape: tail, holes: fit.rear.plain ? [] : [vent], bare: plateHole(fit), columns: 112 })
  if (!fit.rear.plain) backing(out, rear, { from: .25, to: .42, reach: .86, hole: vent, material: "preto" })
  reflectors(out, rear)
  return rear.high(up)
}
const REARS = {
  // Uma ponteira de plástico em cada canto, colada na barra do para-choque.
  apron(out, { rear: whole, valance }) {
    const rear = valance ?? whole
    const far = Math.min(...[.25, .32, .40].map(up => rear.end(up, .03, .012))) - .03
    // Uma altura só de ponta a ponta: seguir a chapa torce a peça na quina.
    const crest = Math.min(...span(24, .36, far).map(rear.brow)) + .05
    for (const side of [-1, 1]) {
      out.pintura.join(solid(span(48, .36, far).map(a => {
        const s = side * a, k = Math.min(smooth((a - .36) / .2), 1 - .8 * smooth((a - far + .2) / .2)), hem = rear.hem(s), top = crest
        const o = up => span(6, -.045, .045).reduce((sum, d) => sum + rear.skin(s + d, up), 0) / 7, foot = o(hem)
        const reach = Math.max(o(top - .03), foot) + .004 + .026 * k, low = hem - .01 - .078 * k
        return [[o(top) - .006, top + .001], [o(top) + .002, top], [o(top - .03) + .004 + .012 * k, top - .03], [reach, lerp(hem, low, .3)], [reach - .002, low + .01], [reach - .012, low], [foot - .02, low + .006], [foot - .006, hem + .012]]
          .map(([d, up]) => rear.at(s, up, d))
      })))
    }
  },
  sport(out, { rear, fit }) {
    const edge = tailShell(out, rear, fit, .165), half = fit.rear.open + .05
    // Miolo preto que entra por baixo do para-choque, com aletas.
    const low = edge - .042, inner = up => lerp(.002, tail(.29) - .004, smooth((up - low) / .055))
    out.preto.join(patch({
      at: (s, up) => rear.at(s, up, inner(up)), u: [64, -half - .01, half + .01], v: [10, low - .004, edge + .02], bevel: .003,
      cut: (s, up) => Math.min(up - low, edge + .016 - up, half - Math.abs(s)), seat: (s, up) => up < edge ? rear.seat(s, up) : null,
    }))
    for (const x of [-.3, -.18, -.06, .06, .18, .3]) {
      const rows = [low + .002, low + .02, edge + .004]
      out.preto.join(solid(rows.map(up => [[x - .005, -.006], [x + .005, -.006], [x + .005, .014], [x - .005, .014]].map(([s, o]) => rear.at(s, up, inner(up) + o)))))
    }
  },
  diffuser(out, { rear, fit, under }) {
    const edge = tailShell(out, rear, fit, .155), half = fit.rear.open + .05
    // O assoalho liso segue até perto da borda pintada e sobe até ela.
    const rim = s => rear.at(s, edge + .004, tail(.29) - .006), start = rim(0)[2] - .22
    const floor = Math.min(...span(6, 0, .45).flatMap(x => span(8, start, rim(0)[2] - .02).map(z => under(x, z)))) - .006
    const ramp = (s, t) => {
      const [x, y, z] = rim(s)
      return [lerp(s * .94, x, t), lerp(floor, y, t * t), lerp(start, z, t)]
    }
    out.carbono.join(solid(span(18, 0, 1).map(t => [...span(24, -half, half).map(s => ramp(s, t)), ...span(24, half, -half).map(s => add(ramp(s, t), [0, .006, 0]))])))
    for (const k of [-1, -.62, -.22, .22, .62, 1]) {
      const s = k * (half - .006), ts = span(10, .08, 1), at = ts.map(t => ramp(s, t))
      out.carbono.join(solid(at.map(([x, y, z], i) => {
        const fall = Math.min(.012 + .055 * smooth(ts[i] * 1.4), y - floor + (fit.rear.fin ?? .03))
        return [[x - .0035, y + .003, z], [x + .0035, y + .003, z], [x + .0035, y - fall, z + .004], [x - .0035, y - fall, z + .004]]
      })))
    }
    // Luz de neblina no meio, como nos monopostos, dentro da casca.
    const y = edge + .022, [, , z] = rear.at(0, y, tail(rear.low(y)))
    out.preto.join(plus(roundedBox([.1, .032, .03], .008), [0, y, z - .006]))
    out.refletor.join(plus(roundedBox([.082, .02, .012], .005), [0, y, z + .007]))
  },
}
function reflectors(out, rear) {
  for (const side of [-1, 1]) out.refletor.join(patch({
    at: (s, y) => rear.point(side * s, y, tail(y) + .005), u: [14, .44, .66], v: [6, .33, .39], bevel: .002, depth: .008,
    cut: blob([[.47, .372], [.635, .372], [.625, .352], [.47, .352]], .004),
  }))
}

/* ---------- lados ---------- */
// Soleira do carro, do pé da porta até a barra, entre as duas caixas de roda.
// `out(z)` é o ponto mais saltado dela e `skin`, a chapa em cada altura.
function rocker(sheet, { axles, hub, arch, side: { foot, ends = [axles[0] + arch + .012, axles[1] - arch - .012] } }) {
  const read = (up, z) => sheet.hit([3, up, clamp(z, ends[0] + .004, ends[1] - .004)], [-1, 0, 0])?.[0] ?? 0
  const most = read(foot - .02, 0), hem = Math.max(...[-.5, 0, .5].map(z => span(80, .14, .34).find(up => read(up, z) > most - .06) ?? .25)) + .004
  let line = span(60, ...ends).map(z => Math.max(...span(8, hem, foot - .006).map(up => read(up, z))))
  for (let pass = 0; pass < 6; pass++) line = line.map((v, i) => (line[Math.max(i - 1, 0)] + 2 * v + line[Math.min(i + 1, 60)]) / 4)
  const out = z => { const k = clamp((z - ends[0]) / (ends[1] - ends[0])) * 60, i = Math.min(Math.floor(k), 59); return lerp(line[i], line[i + 1], k - i) }
  // Distância até a ponta mais próxima: a caixa de roda acima do cubo, reta abaixo.
  const room = (up, z) => Math.min(...axles.map(axle => Math.hypot(z - axle, Math.max(up - hub, 0)) - arch - .008))
  return { foot, hem, ends, out, room, skin: (up, z) => { const x = read(clamp(up, hem, foot + .02), z); return x > out(z) - .07 ? x : out(z) - .012 } }
}
// Folha da saia: do pé da porta até `low`, saindo `shape(t)` da soleira. A borda
// fecha nela em toda a volta.
function apronOf(sill, { low, shape, swell = () => 0, hole, bevel = .004 }) {
  const { foot, hem, ends, out, room, skin } = sill, tall = foot - low, up = t => lerp(foot, low, t)
  const at = (z, t) => {
    const own = out(z) + shape(t) + swell(z)
    return [lerp(skin(up(t), z) + .003, own, smooth(t * tall / .018)), up(t), z]
  }
  const edge = (z, t) => Math.min(room(up(t), z), tall * t - .001, tall * (1 - t))
  return { at, sheet: patch({
    at, u: [132, ends[0] - .01, ends[1] + .01], v: [30, 0, 1], bevel, depth: .024, away: () => [1, 0, 0],
    cut: (z, t) => hole ? Math.min(edge(z, t), -hole(z, t)) : edge(z, t),
    // A folga é maior que o recorte da malha nos cantos, senão uma beirada fica aberta.
    seat: (z, t) => edge(z, t) < .008 ? [[skin(up(t), z) - .003, Math.max(up(t), hem), z]] : null,
  }) }
}
// Perfil [quanto sai da soleira, altura] puxado de uma roda à outra.
const along = (sill, profile, { trim = 0, swell = () => 0, n = 60 } = {}) => both(solid(span(n, sill.ends[0] + trim, sill.ends[1] - trim).map(z =>
  profile.map(([o, up]) => [sill.out(z) + o + swell(z), up, z]))))
const SKIRTS = {
  street(out, { sill }) {
    const { sheet } = apronOf(sill, { low: sill.hem - .07, shape: curve([[0, .004], [.3, .012], [.62, .026], [.88, .034], [1, .026]]) })
    out.pintura.join(both(sheet))
  },
  sport(out, { sill }) {
    const low = sill.hem - .105, [, last] = sill.ends, swell = z => .014 * smooth((z - .3) / .4) + .008 * smooth((-z - .55) / .25)
    // Entrada de ar falsa antes da roda de trás.
    const hole = blob([[last - .42, .40], [last - .15, .32], [last - .11, .66], [last - .22, .70]], .02)
    const { at, sheet } = apronOf(sill, { low, swell, hole, shape: curve([[0, .004], [.18, .016], [.36, .020], [.62, .042], [.86, .058], [1, .050]]) })
    out.pintura.join(both(sheet))
    out.tela.join(both(patch({
      at: (z, t) => add(at(z, t), [-.020, 0, 0]), u: [24, last - .47, last - .06], v: [14, .24, .78], bevel: 0, depth: 0, away: () => [1, 0, 0],
      cut: (z, t) => hole(z, t) + .03,
    })))
    out.preto.join(along(sill, [[-.03, low + .008], [.052, low + .006], [.068, low - .002], [.068, low - .010], [-.03, low - .010]], { trim: .012, swell }))
  },
  blade(out, { sill }) {
    const low = sill.hem - .028, { sheet } = apronOf(sill, { low, shape: curve([[0, .004], [.4, .010], [.85, .014], [1, .008]]) })
    out.preto.join(both(sheet))
    const swell = z => .018 * smooth((z + .84) / 1.4)
    out.carbono.join(along(sill, [[-.06, low + .005], [.078, low + .003], [.088, low - .003], [.078, low - .009], [-.06, low - .009]], { trim: .014, swell }))
    const last = sill.ends[1] - .02, x = sill.out(last) + .078 + swell(last)
    out.carbono.join(both(slab([[last - .24, low - .006], [last - .13, low + .07], [last - .09, low + .10]], [[last, low - .006], [last - .004, low + .085], [last - .01, low + .118]], x, .007)))
    const rods = new Soup()
    for (const z of span(3, sill.ends[0] + .18, sill.ends[1] - .36)) rods.join(tube([[sill.out(z) + .008, low + .05, z], [sill.out(z) + .070 + swell(z), low - .004, z]], .0045, 8))
    out.aluminio.join(both(rods))
  },
}

// Lateral em volta das rodas sem os frisos: a leitura de cada ponto sobe até a
// parte mais saltada por perto e é amaciada. Responde como uma Sheet.
function evened(sheet, { axles, hub }) {
  const STEP = .02, W = 36, H = 44
  const fields = axles.map(axle => {
    const raw = range(H + 1, j => range(2 * W + 1, i => sheet.hit([3, hub + (j - 12) * STEP, axle + (i - W) * STEP], [-1, 0, 0])?.[0] ?? 0))
    // Onde não há chapa, embaixo dela e na caixa de roda, vale a de cima.
    const top = Math.max(...raw.flat()), low = top - .30
    for (let j = H - 1; j >= 0; j--) raw[j].forEach((x, i) => { if (x < low) raw[j][i] = raw[j + 1][i] })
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
function flare(out, { side, flank, fit }, { reach, lift, outline, material, bevel, fine = 1 }) {
  const { hub: HUB, arch: ARCH, raise } = fit
  for (const end of [-1, 1]) {
    const AXLE = Math.abs(fit.axles[end < 0 ? 0 : 1])
    // Fora dos ângulos onde há chapa, a última leitura boa continua valendo.
    const wall = (across, up) => {
      const far = Math.max(Math.hypot(across, up), .4), k = far / (Math.hypot(across, up) || 1)
      const p = side.hit([3, HUB + Math.max(up * k, -.06), end * AXLE + across * k], [-1, 0, 0])
      return p && p[0] > .45 ? p[0] : .76
    }
    const at = (turn, r) => {
      const across = Math.cos(turn) * r, up = Math.sin(turn) * r
      return [wall(across, up) + lift(r, across, up), HUB + up + raise(across, up), end * AXLE + across]
    }
    out[material].join(both(patch({
      at, u: [Math.round(132 * fine), deg(-24), deg(204)], v: [Math.round(18 * fine), ARCH - .004, reach], bevel, depth: .05, away: () => [1, 0, 0],
      // Na boca da caixa de roda a aba dobra para dentro; no resto, desce até a chapa.
      seat: (turn, r) => {
        if (r < ARCH + .004) {
          // Um pouco para dentro da beira da caixa.
          const p = flank.hit([3, HUB + Math.max(Math.sin(turn) * (ARCH + .03), -.06), end * AXLE + Math.cos(turn) * (ARCH + .03)], [-1, 0, 0]), [x, y, z] = at(turn, r)
          return [[Math.min(x - .05, (p && p[0] > .5 ? p[0] : 9) - .03), y, z]]
        }
        // Abaixo da barra da lataria ela volta até a chapa mais próxima acima.
        const [, y, z] = at(turn, r), out = wall(Math.cos(turn) * r, Math.sin(turn) * r)
        for (let up = 0; up < .08; up += .004) {
          const p = flank.hit([3, y + up, z], [-1, 0, 0])
          if (p && p[0] > out - .16) return [[p[0] - .003, y + up, z]]
        }
        return [[out - .02, y, z]]
      },
      cut: (turn, r) => {
        const across = Math.cos(turn) * r, up = Math.sin(turn) * r
        // Atrás da roda de trás a chapa acaba mais alta.
        const { low: { front, rear, door }, tail = 1 } = fit.side, low = across * end > 0 ? (end > 0 ? rear : front) : door
        return Math.min(r - ARCH, up + low, outline && end > 0 ? tail - across : 1, outline ? outline(across, up) : reach - .006 - r)
      },
    })))
  }
}
// As abas foram desenhadas para bocas de até 40 cm. Nas maiores, todas as medidas andam junto.
const wider = ({ fit }) => Math.max(0, fit.arch - .40)
const FLARES = {
  rubber(out, tools) {
    const wide = wider(tools), lift = curve([[.345, .032], [.385, .034], [.41, .022], [.43, .009]])
    flare(out, tools, { reach: .434 + wide, material: "preto", bevel: .004, lift: r => lift(r - wide) })
  },
  "bolt-on"(out, tools) {
    const { side, fit: { hub: HUB, raise, axles } } = tools
    const wide = wider(tools), ring = .456 + wide, high = curve([[.345, .048], [.385, .05], [.408, .044], [.436, .011], [.48, .008]])
    const lift = r => high(r - wide)
    flare(out, tools, { reach: .482 + wide, material: "pintura", bevel: .003, lift })
    const bolts = new Soup()
    for (const end of [-1, 1]) for (let a = -4; a <= 184; a += 23.5) {
      const AXLE = Math.abs(axles[end < 0 ? 0 : 1])
      const across = Math.cos(deg(a)) * ring, up = Math.sin(deg(a)) * ring
      const p = side.hit([3, HUB + Math.max(up, -.06), end * AXLE + across], [-1, 0, 0]), { front, rear, door } = tools.fit.side.low
      // Só onde a aba existe.
      if (!p || p[0] < .45 || up < .022 - (across * end > 0 ? (end > 0 ? rear : front) : door)) continue
      const head = lathe([[.0085, -.004], [.0085, .003], [.006, .0062], [0, .0066]], 10)
      bolts.join(head.place(([x, y, z]) => [p[0] + lift(ring) + z, HUB + up + raise(across, up) + y, end * AXLE + across - x]))
    }
    out.cromado.join(both(bolts))
  },
  box(out, tools) {
    const outline = blob(tools.fit.side.box, .03)
    flare(out, tools, { reach: .62, material: "pintura", bevel: .016, outline, lift: () => .056, fine: 1.7 })
  },
}

/* ---------- capô ---------- */
const up = () => [0, 1, 0]
// Os capôs foram desenhados no do Hatch 03: `reach` leva o z do desenho ao mesmo
// ponto do capô do carro.
const reach = ({ hood }) => {
  const [from, to] = [hood[0][1], hood[hood.length - 1][1]], drawn = HATCH.hood, [a, b] = [drawn[0][1], drawn[drawn.length - 1][1]]
  return z => lerp(from, to, (z - a) / (b - a))
}
function overHood({ top, fit }, lift, cut, extra = {}) {
  const place = reach(fit)
  return patch({
    at: (x, z) => { const y = top(x, place(z)); return [x, y + lift(x, z), place(z)] },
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
  bulge(out, tools) {
    const h = (x, z) => {
      const t = clamp((z + 1.86) / .98), half = lerp(.17, .27, t)
      const wide = 1 - smooth((Math.abs(x) - half * .62) / (half * .5)), long = smooth(t / .3) * smooth((1 - t) / .16)
      return .036 * wide * long
    }
    out.pintura.join(overHood(tools, (x, z) => h(x, z) + .0006, (x, z) => h(x, z) - .0014))
  },
  vented(out, tools) {
    const { top, fit } = tools, place = reach(fit)
    const hole = blob([[.155, -1.50], [.31, -1.54], [.365, -1.24], [.2, -1.20]], .012), rim = (x, z) => hole(Math.abs(x), z)
    out.pintura.join(overHood(tools, () => .009, (x, z) => Math.min(rim(x, z) + .024, -rim(x, z)), { bevel: .005, depth: .012, u: [210, -.44, .44], v: [110, -1.6, -1.14] }))
    out.preto.join(overHood(tools, () => .0022, (x, z) => rim(x, z) + .008, { u: [60, -.44, .44], v: [24, -1.6, -1.14] }))
    const slats = new Soup()
    for (const t of [.12, .32, .52, .72, .92]) {
      const z = place(lerp(-1.53, -1.215, t)), a = lerp(.152, .196, t), b = lerp(.316, .362, t)
      slats.join(solid(span(8, a, b).map(x => [[z - .015, .003], [z + .013, .0095], [z + .015, .007], [z - .012, .0005]].map(([d, h]) => [x, top(x, z) + h, d]))))
    }
    out.pintura.join(both(slats))
  },
  scoop(out, { top, fit }) {
    const place = reach(fit)
    scoop(out, top, { from: place(-1.5), to: place(-.98), wide: .42, tall: .068 })
  },
  // Uma folha de carbono sobre o capô inteiro, com o recorte que ele já tem.
  carbon(out, { top, fit, bonnet }) {
    const front = fit.hood[0][1] + .15
    out.carbono.join(bonnet(.0028))
    for (const x of [-(fit.pins ?? .36), fit.pins ?? .36]) {
      const y = top(x, front)
      out.cromado.join(lathe([[.021, -.014], [.021, .003], [.017, .005], [0, .005]], 22).place(([a, b, c]) => [x + a, y + .0035 + c, front - b]))
      out.cromado.join(tube([[x, y, front], [x, y + .026, front]], .0042, 8))
      out.preto.join(tube(bend([[.008, .013, 0], [.05, .012, .01], [.1, .008, .04]], .02).map(([a, b, c]) => [x + Math.sign(x) * a, y + b, front + c]), .0014, 6))
    }
  },
  blower(out, tools) {
    const { top, fit } = tools, z = reach(fit)(-1.32), y = top(0, z)
    out.preto.join(overHood(tools, () => .004, blob([[-.15, -1.56], [.15, -1.56], [.15, -1.1], [-.15, -1.1]], .02), { bevel: .003, depth: .008 }))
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
      out.aluminio.join(lathe([[0, .046], [r * .8, .046], [r, .044], [r, .012], [r * .7, -.004]], 26).place(([a, b, c]) => [a, y + h + b, z - .19 - c]))
    }
    const belt = [], teeth = 40
    for (let i = 0; i < teeth; i++) {
      const a = i / teeth * Math.PI * 2, high = Math.sin(a) > 0
      belt.push([(high ? .054 : .04) * Math.cos(a), y + (high ? .112 : 0) + (high ? .054 : .04) * Math.sin(a), z - .222])
    }
    const strap = new Soup(), core = [0, y + .056]
    const loop = (d, by) => belt.map(([a, b, c]) => { const k = 1 - by / Math.hypot(a - core[0], b - core[1]); return [a * k, core[1] + (b - core[1]) * k, c + d] })
    strap.grid([loop(-.014, 0), loop(.014, 0), loop(.014, .004), loop(-.014, .004), loop(-.014, 0)], true)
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
  // Rabo de pato colado na tampa, logo abaixo do vidro.
  ducktail(out, { lid, rim, top, fit }) {
    if (fit.deck) {
      // No sedã ele nasce em cima da tampa do porta-malas e sobe na ponta dela.
      out.pintura.join(across(rim.half, 34, x => {
        const k = Math.max((1 - Math.abs(x / rim.half) ** 6) ** .6, .06), e = rim.edge(x), y = z => top(x, z), last = y(e - .004)
        return [
          [e - .170, y(e - .170) - .006], [e - .166, y(e - .166) + .0015], [e - .100, y(e - .100) + .002 + .012 * k], [e - .035, y(e - .035) + .002 + .046 * k],
          [e + .010 * k, last + .002 + .084 * k], [e + .018 * k, last + .002 + .077 * k], [e + .006 * k, last + .001 + .014 * k], [e, last - .010], [e - .03, y(e - .03) - .012],
        ].map(([z, h]) => [x, h, z])
      }))
      return
    }
    const { half, line, back } = lid
    out.pintura.join(across(half, 34, x => {
      const k = Math.max((1 - Math.abs(x / half) ** 6) ** .6, .06), y = line(x)
      const spot = fall => [back(x, y - fall), y - fall], [a, b, c] = [spot(.006), spot(.045), spot(.085)]
      const z = lerp(c[0] + .006, Math.max(a[0] + .104, c[0] + .060), k)
      return [
        [a[0] - .012, a[1] - .004], [a[0] + .002, a[1] + .002], [lerp(a[0], z, .45), a[1] + .014 * k], [z - .012, a[1] + .046 * k], [z, a[1] + .048 * k],
        [z + .003, a[1] + .048 * k - .010], [lerp(b[0], z, .5), b[1] + .012 * k], [c[0] + .003, c[1]], [c[0] - .014, c[1]], [b[0] - .014, b[1]],
      ].map(([d, h]) => [x, h, d])
    }))
  },
  // Beiço na ponta do teto.
  street(out, { rim, top }) {
    const { half, edge } = rim
    out.pintura.join(across(half, 34, x => {
      const k = Math.max((1 - Math.abs(x / half) ** 6) ** .6, .06), e = edge(x), y = z => top(x, z), last = y(e - .004)
      return [
        [e - .095, y(e - .095) - .006], [e - .092, y(e - .092) + .0015], [e - .055, y(e - .055) + .002 + .008 * k], [e - .01, y(e - .01) + .003 + .012 * k],
        [e + .096 * k, last + .002 + .018 * k], [e + .100 * k + .001, last + .006 * k], [e + .006, last - .016], [e - .02, y(e - .02) - .012],
      ].map(([z, h]) => [x, h, z])
    }))
  },
  // Lâmina sobre o vidro traseiro, em cima de dois pés que nascem no teto.
  hatch(out, { rim, top, fit }) {
    // Na tampa do porta-malas ela fica mais para a frente, para não passar do carro.
    const edge = x => rim.edge(x) - (fit.deck ? .12 : 0), half = Math.min(rim.half, rim.wide * .94), crown = top(0, edge(0) - .004) + .072
    const high = x => crown - .014 * (x / half) ** 2, nose = x => edge(0) - .035 - .03 * (x / half) ** 2
    out.pintura.join(solid(span(48, -half, half).map(x => airfoil(.25, .03, 5, -.02).map(([z, h]) => [x, high(x) + h, nose(x) + z]))))
    for (const [from, to] of [[half - .034, half], [half * .34, half * .34 + .022]]) for (const side of [-1, 1]) {
      out.pintura.join(solid(span(6, from, to).map(a => {
        const x = side * a, e = edge(x), y = high(x)
        return [[e - .115, top(x, e - .115) - .004], [e - .055, y - .004], [e + .02, y + .012], [e + .150, y + .016], [e + .165, y + .004], [e + .02, y - .034], [e - .004, top(x, e - .004) - .006], [e - .06, top(x, e - .06) - .008]]
          .map(([z, h]) => [x, h, z])
      })))
    }
    out.preto.join(solid(span(30, -half + .06, half - .06).map(x => {
      const z = nose(x) + .243, y = high(x) + .026
      return [[z - .004, y - .008], [z, y + .024], [z + .005, y + .024], [z + .004, y - .010]].map(([d, h]) => [x, h, d])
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
      out.cromado.join(tube([[x, top(x, .98), .98], [x, high - .2, lerp(1.32, z, (high - .2 - y) / (high - .01 - y))]], .008, 10))
      out.preto.join(plus(roundedBox([.05, .012, .05], .004), [x, y + .003, 1.32]))
      out.preto.join(plus(roundedBox([.05, .012, .05], .004), [x, top(x, .98) + .003, .98]))
    }
    const post = lerp(1.32, z, (high - .28 - top(.44, 1.32)) / (high - .01 - top(.44, 1.32)))
    out.preto.join(tube([[-.44, high - .28, post], [0, high - .292, post], [.44, high - .28, post]], .0024, 6))
    // Os pregadores ficaram do último dono.
    for (const [x, key] of [[-.27, "refletor"], [-.21, "aluminio"], [.12, "refletor"], [.3, "aluminio"]]) {
      out[key].join(plus(roundedBox([.011, .062, .016], .003), [x, high - .306, post]))
    }
  },
}

Object.assign(WINGS, require("./wings.cjs")({ across, solid, slab, airfoil }))

/* ---------- teto ---------- */
const ROOFS = {
  rack(out, { top }) {
    const along = [.12, 1.12], y = z => top(.5, z) + .062
    const rails = new Soup()
    rails.join(tube(bend([[.5, top(.5, .05) - .006, .05], [.5, y(.12), .12], [.5, y(.6), .6], [.5, y(1.12), 1.12], [.5, top(.5, 1.19) - .006, 1.19]], .05), .0125, 10))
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

// Em que grupo de medidas cada peça em pé sobre o carro se apoia.
const PERCH = { gt: "tall", clothesline: "tall", rack: "rack" }

/* ---------- medidas do teto, da tampa e do capô ---------- */
// Curva que passa pelos valores lidos, sem os degraus deles.
function eased(half, value, n = 48) {
  let list = span(n, -half, half).map(value)
  for (let pass = 0; pass < 8; pass++) list = list.map((v, i) => (list[Math.max(i - 1, 0)] + 2 * v + list[Math.min(i + 1, n)]) / 4)
  return x => { const k = clamp((x + half) / (2 * half)) * n, i = Math.min(Math.floor(k), n - 1); return lerp(list[i], list[i + 1], k - i) }
}
// Onde a pintura do teto acaba atrás: `edge(x)` é o z dessa ponta. No sedã a busca
// começa na tampa do porta-malas (`deck`), que é onde o aerofólio dele vai.
// `half` é até onde a peça de cada carro vai para o lado, quando a quina não serve.
function roofRim(cover, { from = .1, least = 1.2, half: lid } = {}) {
  const read = (x, z) => cover.hit([x, 4, z], [0, -1, 0])?.[1] ?? 0
  const end = x => {
    let last = null, crown = 0
    for (let z = from; z < 2.3; z += .005) {
      const y = read(x, z)
      crown = Math.max(crown, y)
      if (y > least && y > crown - .085) last = z
      else if (last !== null && z - last > .02) break
    }
    return last
  }
  const middle = end(.05), wide = span(60, .72, .3).find(x => (end(x) ?? 0) > middle - .12 && read(x, middle - .12) > read(0, middle - .12) - .06) - .012, half = lid ?? wide
  return { half, wide, edge: eased(Math.max(half, lid && least < 1 ? 0 : wide), x => Math.min(end(Math.abs(x)), middle + .02) - .006) }
}
// Chapa da tampa logo abaixo do vidro, ou o alto da tampa da caçamba.
function hatchLid(cover, limit = {}) {
  const back = (x, y) => { const p = cover.hit([x, y, 4], [0, 0, -1]); return p && p[2] > .9 ? p[2] : null }
  // A pintura mais alta que ainda continua a de baixo, sem contar as colunas.
  const top = x => {
    const a = Math.min(Math.abs(x), .46) * Math.sign(x)
    let y = limit.from ?? .84
    while (y < 1.6 && back(a, y + .005) > back(a, y) - .02) y += .005
    return y
  }
  const half = limit.half ?? span(60, .74, .4).find(x => [.01, .05, .09].every(fall => back(x, top(x) - fall))) - .012
  if (!Number.isFinite(half)) throw Error("Lid has no paint to hold a spoiler: give its `half` in the kit")
  const line = eased(half, x => top(Math.abs(x)) - .003)
  return { half, line, back: (x, y) => back(x, y) ?? back(x * .97, y) }
}
// O painel do capô, solto do resto da pintura, inchado em `by` metros.
function bonnetOf(parts, fit, cover) {
  const key = p => p.map(v => Math.round(v * 5e3)).join(), z = reach(fit)(-1.4), at = cover.hit([.06, 4, z], [0, -1, 0])
  const faces = parts.filter(p => p.material === "pintura" && !/_|Wheel/.test(p.name)).flatMap(({ positions: P, indices: I }) =>
    range(I.length / 3, i => [0, 1, 2].map(k => Array.from(P.subarray(I[i * 3 + k] * 3, I[i * 3 + k] * 3 + 3)))))
  const next = new Map(), push = (k, i) => next.has(k) ? next.get(k).push(i) : next.set(k, [i])
  faces.forEach((t, i) => t.forEach(p => push(key(p), i)))
  const far = t => { const m = scale(t.reduce(add), 1 / 3); return Math.hypot(...sub(m, at)) }
  const seen = new Set([faces.reduce((best, t, i) => far(t) < far(faces[best]) ? i : best, 0)])
  for (const i of seen) for (const p of faces[i]) for (const j of next.get(key(p))) seen.add(j)
  const panel = [...seen].map(i => faces[i]), normals = new Map()
  for (const t of panel) {
    const n = cross(sub(t[1], t[0]), sub(t[2], t[0]))
    for (const p of t) normals.set(key(p), add(normals.get(key(p)) ?? [0, 0, 0], n))
  }
  const reachZ = Math.max(...panel.flat().map(p => p[2])) - Math.min(...panel.flat().map(p => p[2]))
  // No Hatch 03 a pintura é uma malha só: ali vale o recorte entre os vincos.
  if (reachZ > 1.5) return null
  return by => { const soup = new Soup(); for (const t of panel) soup.tri(...t.map(p => add(p, scale(unit(normals.get(key(p))), by)))); return soup }
}

// Vidro de trás: anda de `t` = 0, embaixo, a 1, em cima. `at(x, t, by)` é um ponto
// `by` metros para fora dele e `half(t)`, a metade da largura que ele tem ali.
function paneOf(parts) {
  const glass = new Sheet(parts, [...new Set(parts.map(p => p.material))].filter(m => /^vidro/.test(m)))
  glass.triangles = glass.triangles.filter(t => t.every(p => p[2] > .3) && Math.abs(unit(cross(sub(t[1], t[0]), sub(t[2], t[0])))[0]) < .5)
  if (!glass.triangles.length) return null
  const points = glass.triangles.flat().filter(p => Math.abs(p[0]) < .06)
  const foot = points.reduce((a, b) => a[1] < b[1] ? a : b), head = points.reduce((a, b) => a[1] > b[1] ? a : b)
  const up = unit([0, head[1] - foot[1], head[2] - foot[2]]), out = [0, -up[2], up[1]], long = Math.hypot(head[1] - foot[1], head[2] - foot[2])
  const own = new Sheet([], [])
  own.root = grouped(glass.triangles)
  const line = (x, t) => add([x, foot[1], foot[2]], scale(up, t * long)), hit = (x, t) => own.hit(add(line(x, t), scale(out, .5)), scale(out, -1))
  const reach = span(40, 0, 1).map(t => { const k = clamp(t, .012, .988); return span(160, .8, 0).find(x => hit(x, k)) ?? 0 })
  const half = t => { const k = clamp(t) * 40, i = Math.min(Math.floor(k), 39); return lerp(reach[i], reach[i + 1], k - i) }
  const at = (x, t, by = 0) => {
    // Na beira do vidro vale a altura de um pouco para dentro.
    const k = clamp(t, .012, .988), limit = Math.max(half(k) - .012, 0), p = hit(clamp(x, -limit, limit), k)
    return add(line(x, t), scale(out, (p ? dot(sub(p, line(x, k)), out) : 0) + by))
  }
  return { at, half, up, out, long }
}
// A pintura do teto e das colunas acima de `low(z)`, inchada em `by` metros.
function canopyOf(parts) {
  const key = p => p.map(v => Math.round(v * 5e3)).join()
  const faces = parts.filter(p => p.material === "pintura" && !/_|Wheel/.test(p.name)).flatMap(({ positions: P, indices: I }) =>
    range(I.length / 3, i => [0, 1, 2].map(k => Array.from(P.subarray(I[i * 3 + k] * 3, I[i * 3 + k] * 3 + 3)))))
  return (low, by) => {
    const normals = new Map(), soup = new Soup()
    const near = faces.filter(t => t.some(p => p[1] > low(p[2]) - .1))
    for (const t of near) {
      const n = cross(sub(t[1], t[0]), sub(t[2], t[0]))
      for (const p of t) normals.set(key(p), add(normals.get(key(p)) ?? [0, 0, 0], n))
    }
    for (const t of near) {
      // Corta cada triângulo na linha de baixo.
      const over = t.map(p => p[1] - low(p[2])), ring = t.flatMap((p, i) => {
        const j = (i + 1) % 3, q = t[j], grown = (a, b, k) => add(mix(a, b, k), scale(unit(mix(unit(normals.get(key(a))), unit(normals.get(key(b))), k)), by))
        const keep = over[i] >= 0 ? [grown(p, p, 0)] : []
        return over[i] >= 0 !== over[j] >= 0 ? [...keep, grown(p, q, over[i] / (over[i] - over[j]))] : keep
      })
      for (let i = 1; i + 1 < ring.length; i++) soup.tri(ring[0], ring[i], ring[i + 1])
    }
    return soup
  }
}

// `fit` são as medidas do carro. Sem ele, valem as do Hatch 03.
// Carro alto: as buscas de beira de para-choque e de soleira têm altura fixa. `fit.lift` diz
// quanto o carro desce para ser medido. As peças nascem nele assim e sobem junto depois.
// Todas as medidas do `fit` valem com o carro baixo, menos as de `own`, na altura de verdade.
const raised = (list, by) => by ? list.map(part => ({ ...part, positions: part.positions.map((v, i) => i % 3 === 1 ? v + by : v) })) : list
const lowered = (out, by) => Object.fromEntries(Object.entries(out).map(([key, soup]) => {
  const low = { join: other => (soup.join(other.place(([x, y, z]) => [x, y - by, z])), low) }
  return [key, low]
}))
function build(parts, fit = HATCH) {
  const { lift = 0 } = fit
  if (!lift) return fitted(parts, fit)
  const own = Object.fromEntries(Object.entries(fit.own ?? {}).map(([name, fill]) => [name, (out, tools) => fill(lowered(out, lift), tools)]))
  const all = fitted(raised(parts, -lift), { ...fit, own }), up = v => v < 8 ? Math.round((v + lift) * 1e4) / 1e4 : v
  const groups = all.groups.map(group => {
    if (!group.extras) return group
    // O espaço do escape também volta para a altura de verdade.
    const { rear, skirts, rise } = group.extras, rows = Math.round(lift / rise)
    return { ...group, extras: { ...group.extras,
      rear: Object.fromEntries(Object.entries(rear).map(([style, { low, back }]) => [style, { low: low.map(up), back }])),
      skirts: Object.fromEntries(Object.entries(skirts).map(([style, line]) => [style, [...Array(rows).fill(0), ...line]])),
    } }
  })
  return { ...all, parts: raised(all.parts, lift), groups }
}
function fitted(parts, fit) {
  // O que sai do lugar quando a peça entra não conta como chapa.
  const fixed = parts.filter(({ name }) => !/_(Wing|Guard|Plate|Fog)/.test(name))
  const metal = new Sheet(fixed, fit.metal), cover = new Sheet(fixed, fit.cover)
  const flank = fit.side.materials.join() === fit.cover.join() ? cover : new Sheet(fixed, fit.side.materials)
  const side = fit.side.even ? evened(flank, fit) : flank
  const above = (x, z) => cover.hit([x, 4, z], [0, -1, 0])?.[1] ?? .8
  const solids = [...new Set(fixed.map(p => p.material))].filter(m => !/^(vidro|lens)/.test(m)), whole = new Sheet(fixed.filter(p => !/_Pipe/.test(p.name)), solids)
  const under = (x, z) => whole.hit([x, 0, z], [0, 1, 0])?.[1] ?? .3
  const nose = (x, y) => whole.hit([x, y, -4], [0, 0, 1])?.[2] ?? -1.6
  const bar = fit.bar ? new Sheet(fixed, fit.bar) : metal
  const front = contour(metal, bar, fit, fit.front, -1, HATCH.front.limit), rear = contour(metal, bar, fit, fit.rear, 1, HATCH.rear.limit)
  // A volta da chapa embaixo do para-choque, quando ele fica solto acima dela.
  const valance = fit.valance && contour(metal, bar, fit, { ...fit.rear, ...fit.valance }, 1, HATCH.rear.limit)
  const flat = by => overHood({ top: above, fit }, () => by + .0006, blob([...HATCH.hood, ...HATCH.hood.slice(1, -1).reverse().map(([x, z]) => [-x, z])], .012), { bevel: .0016, depth: .006, u: [54, -.7, .7] })
  const tools = {
    front, rear, valance, side, flank, fit, under, nose, top: above, sill: rocker(flank, fit), rim: roofRim(cover, fit.deck ?? fit.rim), lid: hatchLid(cover, fit.lid),
    bonnet: bonnetOf(fixed, fit, cover) ?? flat,
  }
  tools.pane = paneOf(fixed)
  tools.canopy = canopyOf(fixed)
  const list = [], groups = []
  const common = Object.entries(SLOTS).flatMap(([slot, styles]) => Object.entries(styles).map(([style, fill]) => [slot, style, fill]))
  // As que só este carro tem, já com o nome `<vaga>_<estilo>`.
  const own = Object.entries(fit.own ?? {}).map(([name, fill]) => [...name.split("_"), fill])
  // `skip` é o que não faz sentido neste carro. A que o carro tem com o mesmo nome fica no lugar
  // da comum.
  const wanted = common.filter(([slot, style]) => !fit.skip?.test(`${slot}_${style}`) && !fit.own?.[`${slot}_${style}`])
  for (const [slot, style, fill] of [...wanted, ...own]) {
    const out = Object.fromEntries(Object.keys(MATERIALS).map(k => [k, new Soup()])), children = [], name = `${slot}_${style}`
    if (common.some(c => c[2] === fill) && (PERCH[style] || slot === "roof")) {
      const { dz, dy, wide, long = 1, top = above } = fit[PERCH[style]] ?? fit.roof
      const place = (x, z) => [x * wide, z * long + dz]
      fill(apart(out, ([x, y, z]) => [x * wide, y + dy, place(x, z)[1]]), { fit, top: (x, z) => top(...place(x, z)) - dy })
    } else fill(out, tools)
    for (const [material, soup] of Object.entries(out)) {
      if (!soup.triangles.length) continue
      children.push(list.length)
      const part = { name: `${name}_${material}`, material, ...soup.bake(50) }
      if (!part.positions.every(Number.isFinite) || !part.normals.every(Number.isFinite)) throw Error(part.name)
      list.push(part)
    }
    groups.push({ name, translation: [0, 0, 0], children })
  }
  groups.push({ name: "Fit", translation: [0, 0, 0], extras: room(fixed, list) })
  const materials = Object.fromEntries(Object.entries(MATERIALS).map(([k, color]) => [k, k === "friso" ? { color, metalness: 1, roughness: .16 } : { color, metalness: 0, roughness: .5 }]))
  return { parts: list, groups, materials }
}

/* ---------- por onde o escape pode sair ---------- */
// A ponteira é desenhada no jogo (game/godot/cars/exhaust_meshes.gd), que não enxerga
// a lataria. Para cada para-choque de trás vai a altura mais baixa dele e até onde
// ele chega, de 2 em 2 cm a partir de `from`; para cada saia, o quanto ela sai em
// cada altura, de 1 em 1 cm, na frente da roda de trás.
const ROOM = { from: -.64, step: .02, count: 65, low: .06, rise: .01, rows: 26, along: [.61, .79] }
function room(fixed, list) {
  // O forro preto fica de fora: é por ele que o cano sai.
  const body = fixed.filter(p => !/^(preto|caixaRoda|vidro|lens)/.test(p.material) && !/_Pipe|Wheel/.test(p.name))
  const round = v => Math.round(v * 1e4) / 1e4, of = (slot, style) => {
    const own = style ? list.filter(p => p.name.startsWith(`${slot}_${style}_`)) : [], all = [...body, ...own]
    return new Sheet(all, [...new Set(all.map(p => p.material))])
  }
  // Até onde o carro vai para trás; nos curtos, a busca de sempre.
  let tail = 2.26
  for (const { positions: P } of body) for (let i = 2; i < P.length; i += 3) tail = Math.max(tail, P[i])
  const rear = Object.fromEntries(["", ...Object.keys(REARS)].map(style => {
    const sheet = of("rear", style), low = [], back = [], deep = span(Math.round((tail - 1.56) * 100), 1.56, tail)
    // Os raios sobem de centímetro em centímetro e passam por uma beira fina em pé. Onde a peça
    // tem um ponto mais baixo que os raios de perto, vale o ponto.
    const edge = Array(ROOM.count).fill(9)
    for (const { positions: P } of style ? list.filter(p => p.name.startsWith(`rear_${style}_`)) : []) for (let k = 0; k < P.length; k += 3) {
      const i = Math.round((P[k] - ROOM.from) / ROOM.step)
      if (i >= 0 && i < ROOM.count && P[k + 2] > 1.56) edge[i] = Math.min(edge[i], P[k + 1])
    }
    const hit = range(ROOM.count, i => Math.min(...deep.map(z => sheet.hit([ROOM.from + i * ROOM.step, 0, z], [0, 1, 0])?.[1] ?? 9)))
    for (let i = 0; i < ROOM.count; i++) {
      const x = ROOM.from + i * ROOM.step, near = Math.min(...hit.slice(Math.max(i - 1, 0), i + 2))
      const y = edge[i] < near - .001 ? edge[i] : hit[i]
      low.push(round(y))
      back.push(round(Math.max(...span(6, y + .004, y + .07).map(h => sheet.hit([x, h, 4], [0, 0, -1])?.[2] ?? 0))))
    }
    return [style, { low, back }]
  }))
  const skirts = Object.fromEntries(["", ...new Set(list.filter(p => p.name.startsWith("skirts_")).map(p => p.name.split("_")[1]))].map(style => {
    const sheet = of("skirts", style)
    return [style, range(ROOM.rows, i => round(Math.max(...span(6, ...ROOM.along).map(z => sheet.hit([3, ROOM.low + i * ROOM.rise, z], [-1, 0, 0])?.[0] ?? 0))))]
  }))
  return { from: ROOM.from, step: ROOM.step, low: ROOM.low, rise: ROOM.rise, rear, skirts }
}

module.exports = { build, HATCH, solid, patch, shell, backing, behind, blade, blob, curve, lamp, overHood, reach, across, airfoil }
