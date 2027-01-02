// Volantes da oficina. Cada um nasce no plano XY, de frente para o motorista (+Z), com o
// cubo na origem. O jogo põe o escolhido no lugar do de fábrica, em qualquer carro.

const { lerp, clamp, smooth, add, scale, range, span, roundedBox, lathe, tube } = require("../hatch-v3/shapes.cjs")
const { TURN, circle, ball, shift, loop, rim, crossed, dashed, plate, disc, slot, spin } = require("./forms.cjs")

const UP = Math.PI / 2
const near = (a, b) => Math.abs(((a - b) % TURN + TURN * 1.5) % TURN - Math.PI)
// Apoio dos dedões: o aro engorda às dez e às duas.
const grips = (w, h, more = .0035, at = .52, wide = .3) => a => {
  const k = Math.max(smooth(1 - near(a, at) / wide), smooth(1 - near(a, Math.PI - at) / wide))
  return [w + more * k, h + more * .8 * k]
}
// O cubo: cano até a coluna, coroa com parafusos Allen e o botão da buzina.
function hub(out, { z, r = .045, bolts = 6, crown = "brushed", button = "gloss", ring = "chrome", mark }) {
  out.black.join(lathe([[.030, -.105], [.046, -.092], [.050, z - .012], [.048, z - .003]], 36))
  out[crown].join(lathe([[r + .002, z - .004], [r + .003, z - .001], [r + .002, z + .002], [.030, z + .0035]], 48))
  for (const [x, y] of range(bolts, i => circle(bolts, r - .0075, 0, UP)[i])) {
    out.steel.join(lathe([[.0044, 0], [.0044, .0028], [.0036, .0036], [.0024, .0036]], 14).place(p => add(p, [x, y, z + .0025])))
    out.black.join(lathe([[.0024, .0016], [0, .0014]], 6).place(p => add(p, [x, y, z + .0032])))
  }
  out[ring].join(lathe([[.0292, z + .002], [.0298, z + .0085], [.0278, z + .0105], [.0262, z + .0092]], 40))
  out[button].join(lathe([[.0264, z + .004], [.0262, z + .0098], [.021, z + .0125], [.011, z + .0142], [0, z + .0148]], 40))
  mark?.(out, z)
}
// O cometa da Dois Gumes: duas lâminas cruzadas no botão da buzina.
const blades = key => (out, z) => {
  for (const s of [-1, 1]) {
    const edge = [[-.0158, -.0012], [.0085, -.0016], [.0168, .0008], [.0085, .0018], [-.0158, .0014]]
    out[key].join(plate({ outline: spin(s * .62, edge), depth: .0012, bevel: .0002, step: .004, tight: .003, bend: (x, y) => z + .0146 - (x * x + y * y) * 9 }))
  }
}
// Raio de chapa do cubo até o aro. `half(r)` é a meia largura, `sunk(r)`, o quanto a chapa
// afunda, e `cuts`, os furos, todos desenhados com o raio deitado em +X.
function spoke(out, key, angle, { from = .028, to, half, sunk, cuts = [], depth = .0042 }) {
  const rows = span(14, from, to), side = s => rows.map(r => [r, s * half(r)])
  const edge = [...side(-1), ...side(1).reverse()], turn = list => spin(angle, list)
  out[key].join(plate({ outline: turn(edge.map(p => [...p, .0005])), holes: cuts.map(turn), depth, bend: (x, y) => sunk(Math.hypot(x, y)), step: .012, tight: .0055 }))
}
// A costura por dentro do aro, com a emenda do couro.
function sewn(out, ring, key = "stitch", every = 1) {
  crossed(out[key], ring, { every, wide: .19 })
}

const WHEELS = {
  // Três raios de alumínio escovado com rasgos compridos, couro furado e ponto cruzado.
  sport(out) {
    const radius = .172, dish = -.034, path = loop(radius), ring = rim(path, grips(.0150, .0158))
    out.leather.join(ring.soup); sewn(out, ring)
    const sunk = r => dish * smooth((radius - .008 - r) / .105)
    const half = r => lerp(.027, .0165, smooth((r - .03) / .11)) + .007 * smooth((r - .145) / .02)
    const cuts = [slot([.066, 0], [.094, 0], .0085, .0078), slot([.114, 0], [.140, 0], .0070, .0066)]
    for (const a of [0, Math.PI, -UP]) spoke(out, "brushed", a, { to: radius - .004, half, sunk, cuts })
    hub(out, { z: dish, mark: blades("mark") })
  },
  // Aro laminado: duas madeiras com um filete escuro, rebites e raios polidos com furos.
  wood(out) {
    const radius = .184, dish = -.040, path = loop(radius), thick = () => [.0112, .0128]
    const ring = rim(path, thick, { square: 2.05, sides: 20 })
    out.wood.join(ring.soup)
    for (const turn of [UP, -UP]) for (const k of [-.34, .34]) {
      out.inlay.join(tube(range(ring.n, i => ring.at(i, turn + k, -.0004)), .0011, 5, true))
    }
    out.chrome.join(tube(range(ring.n, i => ring.at(i, Math.PI, -.0005)), .0024, 6, true))
    for (const i of range(24, k => k * 4 + 2)) {
      const p = ring.at(i, UP, -.0002)
      out.brass.join(lathe([[.0031, 0], [.0024, .0011], [0, .0015]], 12).place(q => add(p, q)))
    }
    const sunk = r => dish * smooth((radius - .006 - r) / .115), half = r => lerp(.0235, .0125, smooth((r - .03) / .12)) + .009 * smooth((r - .158) / .018)
    const cuts = [[.064, .0090], [.088, .0079], [.110, .0069], [.130, .0060], [.148, .0052]].map(([x, r]) => disc(r, 22, x))
    for (const a of [0, Math.PI, -UP]) spoke(out, "chrome", a, { to: radius - .003, half, sunk, cuts, depth: .0036 })
    hub(out, { z: dish, bolts: 9, crown: "chrome", button: "wood", ring: "brass" })
  },
  // Base reta de camurça, miolo de carbono, botões e as luzes de troca em cima.
  race(out) {
    const radius = .168, flat = -.124, dish = -.016, path = loop(radius, { flat }), ring = rim(path, grips(.0158, .0168, .0045, .30, .42), { square: 2.5 })
    out.suede.join(ring.soup); sewn(out, ring, "mark")
    out.yellow.join(rim(loop(radius), () => [.0163, .0173], { square: 2.5, from: UP - .085, to: UP + .085 }).soup)
    const face = [[-.158, .034, .012], [-.108, .036, .02], [-.072, .060, .016], [.072, .060, .016], [.108, .036, .02], [.158, .034, .012], [.158, -.026, .012], [.104, -.030, .02], [.060, -.060, .02], [.050, -.120, .008], [-.050, -.120, .008], [-.060, -.060, .02], [-.104, -.030, .02], [-.158, -.026, .012]]
    const sunk = (x, y) => dish * smooth((.160 - Math.abs(x)) / .05) * smooth((y + .124) / .04)
    const window = s => [[s * .030, -.064, .008], [s * .033, -.104, .006], [s * .006, -.104, .006], [s * .006, -.064, .006]]
    out.carbon.join(plate({ outline: face, holes: [window(1), window(-1)], depth: .006, bevel: .0012, bend: sunk, step: .012 }))
    hub(out, { z: dish + .003, r: .040, crown: "red", button: "gloss", mark: blades("mark") })
    const at = (x, y) => [x, y, sunk(x, y) + .003]
    const buttons = [["alert", -.122, .016], ["yellow", -.098, .030], ["mark", .098, .030], ["blue", .122, .016], ["gloss", -.122, -.012], ["gloss", .122, -.012], ["lime", -.096, 0], ["alert", .096, 0]]
    for (const [key, x, y] of buttons) {
      out.steel.join(shift(lathe([[.0092, 0], [.0092, .0022], [.0078, .0030], [.0074, .0016]], 20), at(x, y)))
      out[key].join(shift(lathe([[.0072, 0], [.0070, .0058], [.0056, .0072], [0, .0078]], 20), at(x, y)))
    }
    for (const x of [-.058, .058]) {
      out.gloss.join(shift(lathe([[.0135, 0], [.0125, .008], [.0105, .0098], [0, .0102]], 24), at(x, -.030)))
      out.mark.join(shift(roundedBox([.0016, .0085, .0012], .0004, 1), add(at(x, -.030), [0, .0050, .0102])))
    }
    // Barra de luzes, do verde ao vermelho.
    out.gloss.join(shift(roundedBox([.104, .0125, .010], .004, 2), [0, .0505, dish + .0065]))
    for (const [i, key] of ["lime", "lime", "lime", "yellow", "yellow", "alert", "alert"].entries()) {
      out[key].join(shift(ball(.0034, 12), [-.0402 + i * .0134, .0505, dish + .0112]))
    }
    // Borboletas atrás dos raios.
    for (const s of [-1, 1]) out.carbon.join(plate({
      outline: [[s * .070, .030], [s * .118, .044], [s * .140, .030], [s * .137, -.012], [s * .116, -.030], [s * .070, -.016]].map(p => [...p, .010]), depth: .0032, bend: () => dish - .026, step: .02,
    }))
  },
  // Elos soldados, um deitado e um em pé, mais grossos, com os raios de vergalhão.
  chain(out) {
    const radius = .158, links = 24, dish = -.045
    for (let i = 0; i < links; i++) {
      const a = i / links * TURN, away = [Math.cos(a), Math.sin(a), 0], along = [-Math.sin(a), Math.cos(a), 0]
      const side = i % 2 ? [0, 0, 1] : away, middle = scale(away, radius)
      out.chrome.join(tube(range(22, k => {
        const b = k / 22 * TURN, c = Math.cos(b)
        return add(middle, add(scale(along, Math.sign(c) * Math.abs(c) ** .78 * .0268), scale(side, Math.sin(b) * .0138)))
      }), .0062, 9, true))
      // O pingo de solda.
      if (i % 2) out.steel.join(ball(.0052, 10).place(([x, y, z]) => add(add(middle, scale(away, .0052)), [x, y, z * .6])))
    }
    for (const angle of [.52, Math.PI - .52, -UP]) {
      const rod = r => [r * Math.cos(angle), r * Math.sin(angle), dish * smooth((radius - r) / .11)]
      out.chrome.join(tube(span(10, .026, radius - .008).map(rod), .0068, 12))
      out.chrome.join(ball(.0098, 16).place(p => add(rod(radius - .010), p)))
    }
    hub(out, { z: dish, crown: "chrome", button: "alert" })
  },
  // Copa funda de quem anda de lado: camurça, costura amarela e três raios pretos vazados.
  dish(out) {
    const radius = .174, dish = -.082, path = loop(radius), ring = rim(path, grips(.0152, .0160, .003))
    out.suede.join(ring.soup); sewn(out, ring, "yellow")
    out.yellow.join(rim(path, () => [.0156, .0164], { from: UP - .07, to: UP + .07 }).soup)
    const sunk = r => dish * smooth((radius - .004 - r) / .10)
    const half = r => lerp(.032, .0175, smooth((r - .03) / .10)) + .010 * smooth((r - .15) / .02)
    const cuts = [[[.060, -.0165, .005], [.122, -.0062, .003], [.122, .0062, .003], [.060, .0165, .005]]]
    for (const a of [0, Math.PI, -UP]) spoke(out, "satin", a, { to: radius - .003, half, sunk, cuts, depth: .0046 })
    hub(out, { z: dish, crown: "satin", button: "gloss", ring: "satin", mark: blades("yellow") })
  },
  // Dos anos 1970: aro fino, três raios escovados de rasgo duplo e a buzina de almofada.
  classic(out) {
    const radius = .186, dish = -.052, path = loop(radius), ring = rim(path, () => [.0118, .0132])
    out.leather.join(ring.soup)
    out.leather.join(tube(range(ring.n, i => ring.at(i, Math.PI + .5, -.0006)), .0012, 5, true))
    const sunk = r => dish * smooth((radius - .004 - r) / .12), half = r => lerp(.0290, .0190, smooth((r - .03) / .12))
    const pair = (x0, x1, y) => [slot([x0, y], [x1, y], .0038), slot([x0, -y], [x1, -y], .0038)]
    const cuts = [...pair(.082, .104, .0098), ...pair(.120, .144, .0088)]
    for (const a of [0, Math.PI, -UP]) spoke(out, "brushed", a, { to: radius - .003, half, sunk, cuts, depth: .0036 })
    out.black.join(lathe([[.030, -.105], [.046, -.092], [.056, dish - .012], [.056, dish - .002]], 36))
    out.leather.join(lathe([[.0560, dish], [.0570, dish + .010], [.0530, dish + .019], [.0420, dish + .0235], [.0290, dish + .0245]], 48))
    out.chrome.join(lathe([[.0300, dish + .0235], [.0300, dish + .0275], [.0280, dish + .0285], [.0262, dish + .0265]], 40))
    out.red.join(lathe([[.0266, dish + .0262], [.0180, dish + .0275], [0, dish + .0282]], 36))
    for (const t of range(3, i => i / 3 * TURN + UP)) out.mark.join(shift(roundedBox([.0024, .0150, .0010], .0004, 1).place(([x, y, z]) => [x * Math.cos(t) - (y + .0105) * Math.sin(t), x * Math.sin(t) + (y + .0105) * Math.cos(t), z]), [0, 0, dish + .0281]))
  },
  // Espuma grossa dos anos 1980, com uma buzina redonda em cada raio.
  four(out) {
    const radius = .180, dish = -.030, path = loop(radius), ring = rim(path, grips(.0162, .0172, .003, .42, .36))
    out.leather.join(ring.soup); sewn(out, ring, "stitch", 2)
    const sunk = (x, y) => dish * smooth((radius - .012 - Math.hypot(x, y)) / .09)
    const arm = (s, t) => [[s * .046, t * .060, .016], [s * .118, t * .090, .020], [s * .158, t * .084, .010], [s * .168, t * .050, .010], [s * .112, t * .038, .020], [s * .072, t * .010, .016]]
    const body = [...arm(1, 1), ...[...arm(1, -1)].reverse(), ...arm(-1, -1), ...[...arm(-1, 1)].reverse()]
    const pad = plate({ outline: body, depth: .016, bevel: .004, bend: (x, y) => sunk(x, y) + .004 - 1.1 * (x * x + y * y), step: .012, tight: .006 })
    out.panel.join(pad)
    out.black.join(lathe([[.030, -.105], [.046, -.092], [.052, dish - .010], [.052, dish]], 36))
    for (const s of [-1, 1]) for (const t of [-1, 1]) {
      const at = [s * .102, t * .0625, sunk(.102, .0625) + .004]
      out.chrome.join(shift(lathe([[.0185, .003], [.0188, .0080], [.0172, .0096], [.0160, .0080]], 30), at))
      out.gloss.join(shift(lathe([[.0162, .005], [.0155, .0098], [.0110, .0116], [0, .0122]], 28), at))
      out.mark.join(shift(tube(span(14, -2.2, 2.2).map(a => [.0052 * Math.sin(a), -.0052 * Math.cos(a) * -1 - .0012, .0124]), .0007, 4), at))
    }
    out.red.join(shift(roundedBox([.106, .0046, .003], .0012, 1), [0, -.0305, dish + .0105]))
    hub(out, { z: dish + .006, r: .034, bolts: 0, crown: "chrome", button: "gloss", mark: blades("mark") })
  },
  // Tarugo de alumínio torneado, de carro que pula: cinco pás em redemoinho e meia-lua de couro.
  billet(out) {
    const radius = .168, dish = -.040, path = loop(radius), ring = rim(path, () => [.0118, .0135])
    out.chrome.join(ring.soup)
    out.cream.join(rim(path, grips(.0146, .0162, .003, .30, .3), { from: Math.PI * 1.06, to: Math.PI * 1.94 }).soup)
    const sunk = r => dish * smooth((radius - .004 - r) / .11)
    for (const t of range(5, i => i / 5 * TURN + UP)) {
      const swirl = r => .62 * ((r - .03) / (radius - .03)) ** 1.25, wide = r => lerp(.0165, .0085, smooth((r - .03) / .09)) + .010 * smooth((r - .135) / .03)
      const edge = s => span(18, .030, radius - .004).map(r => { const a = t + swirl(r) + s * wide(r) / r; return [r * Math.cos(a), r * Math.sin(a), .0005] })
      out.chrome.join(plate({ outline: [...edge(-1), ...edge(1).reverse()], depth: .0072, bevel: .0016, bend: (x, y) => sunk(Math.hypot(x, y)), step: .012, tight: .0055 }))
    }
    hub(out, { z: dish + .002, bolts: 5, crown: "chrome", button: "chrome", ring: "chrome", mark: blades("gloss") })
  },
  // Moderno, todo de fibra: carbono em cima e embaixo, couro dos lados e a fita vermelha.
  carbon(out) {
    const radius = .174, flat = -.136, dish = -.026, path = loop(radius, { flat }), thick = grips(.0150, .0160, .004, .38, .34)
    const low = Math.PI * 1.17, high = .92
    out.leather.join(rim(path, thick, { square: 2.4, from: TURN - (low - Math.PI), to: high }).soup)
    out.leather.join(rim(path, thick, { square: 2.4, from: Math.PI - high, to: low }).soup)
    const ring = rim(path, (a) => thick(a).map(v => v - .0006), { square: 2.4 })
    out.lacquer.join(ring.soup)
    const sides = rim(path, thick, { square: 2.4 }), held = i => { const a = (Math.atan2(path[i % sides.n][1], path[i % sides.n][0]) + TURN) % TURN; return a < high || a > TURN - (low - Math.PI) || (a > Math.PI - high && a < low) }
    for (let i = 0; i < sides.n; i++) if (held(i) && held(i + 1)) for (const s of [-1, 1]) {
      out.red.join(tube([sides.at(i, Math.PI - s * .19, .0004), sides.at(i + 1, Math.PI + s * .19, .0004)], .00075, 4))
    }
    out.red.join(rim(loop(radius), a => thick(a).map(v => v + .0004), { square: 2.4, from: UP - .05, to: UP + .05 }).soup)
    const sunk = (x, y) => dish * smooth((radius - .010 - Math.hypot(x, y)) / .09)
    const arm = s => [[s * .050, .036, .014], [s * .100, .030, .020], [s * .166, .036, .008], [s * .170, -.020, .008], [s * .112, -.016, .018], [s * .066, -.050, .018], [s * .040, -.128, .006]]
    const gap = s => [[s * .084, .016, .005], [s * .140, .018, .005], [s * .142, -.004, .005], [s * .088, -.002, .006]]
    const leg = [[-.020, -.066, .006], [.020, -.066, .006], [.014, -.116, .004], [-.014, -.116, .004]]
    out.satin.join(plate({ outline: [...arm(1), ...[...arm(-1)].reverse()], holes: [gap(1), gap(-1), leg], depth: .010, bevel: .0026, bend: sunk, step: .012, tight: .006 }))
    out.leather.join(lathe([[.0500, dish - .002], [.0505, dish + .012], [.0450, dish + .0195], [.0300, dish + .0225], [0, dish + .0235]], 48).place(([x, y, z]) => [x * 1.10, y * .96 - .002, z]))
    out.red.join(dashed(circle(72, .0462, dish + .0192).map(([x, y, z]) => [x * 1.10, y * .96 - .002, z]).concat([[.0462 * 1.10, -.002, dish + .0192]])))
    out.black.join(lathe([[.030, -.105], [.046, -.092], [.050, dish - .010], [.050, dish]], 36))
    blades("steel")(out, dish + .0092)
    for (const s of [-1, 1]) for (const [i, key] of ["gloss", "gloss", "alert"].entries()) {
      out[key].join(shift(roundedBox([.011, .0085, .005], .002, 2), [s * (.072 + i * .0135), .024, sunk(.072 + i * .0135, .024) + .007]))
    }
  },
}

module.exports = { WHEELS }
