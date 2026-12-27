// Peças que só um carro tem (D-122). O `<carro>-kit.cjs` diz quais em `own`, com o
// nome `<vaga>_<estilo>` da ficha em game/data/parts, e kit.cjs desenha junto com as
// outras. Metros, +X à direita, +Y para cima, frente em -Z.
const { lerp, add, range, span, Soup, roundedBox, lathe, tube, bend } = require("../hatch-v3/shapes.cjs")

const at = (soup, p) => soup.place(q => add(q, p))
const both = f => { for (const s of [-1, 1]) f(s) }

/* ---------- som ---------- */
// Alto-falante virado para trás, com a borda para fora da tábua. O cone vai no
// material `cone`, que o jogo mexe com a música (game/godot/cars/boombox.gd).
function driver(out, [x, y, z], r, { ring = true, bolts = 8 } = {}) {
  const high = .16 * r + .012, put = (key, profile, n = 40) => out[key].join(at(lathe(profile, n), [x, y, z]))
  put("aluminio", [[r, 0], [r, high], [r * .985, high + .004], [r * .90, high + .004], [r * .885, high]])
  // Borda de borracha, meia rosca entre o aro e o cone.
  put("preto", [...span(8, 0, Math.PI)].map(a => [r * (.81 + .075 * Math.cos(a)), high - .002 + r * .055 * Math.sin(a)]))
  put("cone", [[r * .735, high - .002], [r * .33, high - r * .15], [r * .31, high - r * .13], [r * .24, high - r * .085], [r * .13, high - r * .055], [0, high - r * .045]])
  for (const i of range(bolts, i => i)) {
    const a = (i + .5) / bolts * Math.PI * 2
    out.preto.join(at(lathe([[.0055, 0], [.0055, .003], [.003, .004], [0, .004]], 6), [x + r * .943 * Math.cos(a), y + r * .943 * Math.sin(a), z + high + .003]))
  }
  if (ring) put("led", [[r * 1.055, 0], [r * 1.055, .007], [r * 1.0, .007]], 48)
}
// Corneta: boca retangular que afunila até a garganta.
function horn(out, [x, y, z], wide, tall) {
  const ring = (w, h, d, r) => [[1, 1], [-1, 1], [-1, -1], [1, -1]].flatMap(([a, b], k) =>
    span(4, k, k + 1).map(t => { const q = t * Math.PI / 2; return [a * (w / 2 - r) + r * Math.cos(q), b * (h / 2 - r) + r * Math.sin(q), d] }))
  const soup = new Soup(), rows = [ring(wide, tall, 0, .012), ring(wide, tall, .046, .012), ring(wide - .012, tall - .012, .050, .010),
    ...span(6, 0, 1).map(t => ring(lerp(wide - .022, .045, Math.sqrt(t)), lerp(tall - .022, .040, t ** .7), lerp(.047, .006, t), lerp(.010, .018, t)))]
  soup.grid(rows, true)
  out.aluminio.join(at(soup, [x, y, z]))
  out.preto.join(at(lathe([[.036, .0055], [.036, .0065], [0, .0065]], 20), [x, y, z]))
}
function tweeter(out, p, r = .046) {
  out.cromado.join(at(lathe([[r, 0], [r, .012], [r * .9, .016], [r * .55, .008]], 28), p))
  out.preto.join(at(lathe([[r * .55, .008], [r * .42, .012], [r * .2, .020], [0, .022]], 24), p))
}

// Paredão de som em pé na caçamba, de costas para a cabine. A base passa entre as
// caixas de roda e a parte larga começa acima delas.
function wall(out, { floor, inner, half, front, step, back, top }) {
  const deep = back - front, middle = (front + back) / 2
  out.preto.join(at(roundedBox([inner * 2, step - floor + .03, deep], .008), [0, (floor + step + .03) / 2, middle]))
  out.preto.join(at(roundedBox([half * 2, top - step, deep], .012), [0, (step + top) / 2, middle]))
  // A tábua da frente é da cor do carro, com um fio de luz em volta.
  const [w, low, high] = [half - .022, step + .022, top - .022]
  out.pintura.join(at(roundedBox([w * 2, high - low, .014], .005), [0, (low + high) / 2, back + .003]))
  const path = [[0, low], [w, low], [w, high], [-w, high], [-w, low], [0, low]].map(([x, y]) => [x, y, back + .008])
  out.led.join(tube(bend(path, .03).slice(0, -1), .0055, 8, true))
  // Quinas de alumínio e cantoneiras, como caixa de show.
  both(s => { for (const z of [front + .004, back - .004]) out.aluminio.join(at(roundedBox([.026, top - step + .004, .026], .004, 1), [s * (half - .010), (step + top) / 2, z])) })
  for (const z of [front + .004, back - .004]) out.aluminio.join(at(roundedBox([half * 2 + .006, .026, .026], .004, 1), [0, top - .010, z]))
  both(s => { for (const y of [step + .03, top - .012]) for (const z of [front + .02, back - .02]) out.cromado.join(at(roundedBox([.062, .062, .062], .012), [s * (half - .026), y - .014, z])) })
  // Três graves, quatro médios e a fileira de cornetas.
  const face = back + .010, tall = high - low, sub = Math.min(w * 2 / 3 / 2 - .016, tall * .245)
  const rows = [low + sub + .028, low + 2 * sub + .028 + tall * .165, high - tall * .125]
  for (const x of [-1, 0, 1]) driver(out, [x * w * 2 / 3 * .985, rows[0], face], sub)
  for (const x of [-1.5, -.5, .5, 1.5]) driver(out, [x * w * .485, rows[1], face], tall * .125, { bolts: 6 })
  for (const x of [-1, 0, 1]) horn(out, [x * w * .655, rows[2], face], w * .43, tall * .155)
  for (const x of [-.5, .5]) tweeter(out, [x * w * .655, rows[2], face])
  both(s => tweeter(out, [s * w * .938, rows[2], face], .034))
  // Módulos na base, com aletas e a luz de ligado.
  both(s => {
    const x = s * inner * .5, y = lerp(floor, step, .52)
    out.aluminio.join(at(roundedBox([inner * .86, .105, .05], .006), [x, y, back + .018]))
    for (const h of span(6, -.040, .040)) out.aluminio.join(at(roundedBox([inner * .86, .005, .064], .002, 1), [x, y + h, back + .020]))
    out.led.join(at(roundedBox([.05, .006, .006], .002, 1), [x, y + .046, back + .052]))
  })
}

/* ---------- caçamba ---------- */
// Capota marítima: lona esticada na beirada da caçamba, com os arcos marcando por
// baixo e os botões em volta.
function cover(out, { half, front, back, edge }) {
  const bows = 5, sag = (x, t) => {
    const k = Math.cos(Math.PI * t * bows), over = 1 - (x / half) ** 4
    return (.012 + .014 * Math.sin(Math.PI * Math.min(Math.max(t, 0), 1)) + .007 * k * k) * over
  }
  const top = (x, t) => { const z = lerp(front, back(x), t); return [x, edge(z) + sag(x, t), z] }
  const across = span(28, -half, half), along = span(60, 0, 1)
  // Folha com espessura: por cima, a bainha que desce em volta e o avesso.
  const cloth = new Soup()
  cloth.grid(along.map(t => across.map(x => top(x, t))))
  cloth.grid(along.map(t => across.map(x => add(top(x, t), [0, -.006, 0]))).reverse())
  const round = [...across.map(x => [x, 0]), ...along.slice(1).map(t => [half, t]), ...[...across].reverse().slice(1).map(x => [x, 1]), ...[...along].reverse().slice(1, -1).map(t => [-half, t])]
  const lip = fall => round.map(([x, t]) => {
    const p = top(x, t), side = Math.abs(x) > half - 1e-6 ? Math.sign(x) : 0, end = t < 1e-6 ? -1 : t > 1 - 1e-6 ? 1 : 0
    return [p[0] + side * (fall ? .008 : 0), p[1] - fall, p[2] + end * (fall ? .008 : 0)]
  })
  const hem = new Soup()
  hem.grid([lip(0), lip(.010), lip(.034)], true)
  out.lona.join(cloth).join(hem)
  const stud = (x, y, z) => out.cromado.join(at(lathe([[.0085, 0], [.0085, .003], [.005, .006], [0, .0065]], 14).place(([a, b, c]) => [a, c, -b]), [x, y, z]))
  both(s => { for (const t of span(9, .04, .96)) { const [x, y, z] = top(s * (half - .022), t); stud(x, y - .001, z) } })
  for (const x of span(8, -half + .07, half - .07)) for (const t of [.018, .982]) { const [a, y, z] = top(x, t); stud(a, y - .001, z) }
}

// Estribo de tubo, preso por baixo da soleira, com borracha onde pisa.
function sidestep(out, { x, y, from, to, inside, under }) {
  both(s => {
    const path = bend([[inside, y + .03, from - .06], [x, y, from + .02], [x, y, to - .02], [inside, y + .03, to + .06]], .07, 6).map(([a, b, c]) => [s * a, b, c])
    out.cromado.join(tube(path, .030, 18))
    for (const k of [.27, .73]) {
      const z = lerp(from, to, k)
      out.preto.join(at(roundedBox([.11, .010, .26], .004), [s * (x - .004), y + .029, z]))
      for (const d of span(7, -.105, .105)) out.preto.join(at(roundedBox([.10, .006, .012], .002, 1), [s * (x - .004), y + .036, z + d]))
    }
    for (const k of [.12, .5, .88]) {
      const z = lerp(from, to, k)
      out.preto.join(tube(bend([[s * x, y, z], [s * (inside + .02), y + .004, z], [s * (inside - .02), under + .012, z]], .03), .013, 10))
    }
  })
}

module.exports = { wall, cover, sidestep, driver, horn, tweeter }
