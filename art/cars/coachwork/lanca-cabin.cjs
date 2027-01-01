// Interior do Treta Lança Dez: painel preto com a faixa prateada de porta a porta, dois
// mostradores fundos de aro vermelho, rádio entre duas saídas de ar em pé, três botões
// redondos embaixo, e bancos concha. Referências no README.

const { lerp, smooth, add, range, span, roundedBox, lathe, tube, frame, turnX, Soup } = require("../hatch-v3/shapes.cjs")
const stock = require("../hatch-v3/cabin.cjs")
const { save, windows, fascia, binnacle, boxVent, tunnel, both, soupOf } = require("./interior.cjs")
const { stamped } = require("./details.cjs")
const { dense, curve } = require("./skin.cjs")
const { CLASH } = require("./treta.cjs")
const outer = require("./lanca.cjs")

const { skin, onScreen, side, loop, chain, lines } = outer
const X = -.365, EYE = [X, 1.190, .265]
const belt = curve([[-1.0, .945], [-.74, .962], [-.30, .986], [.235, 1.018], [.90, 1.050], [1.30, 1.064], [1.70, 1.070]])
// O rádio e as saídas de ar ficam em pé na frente do painel, um pouco virados para cima.
const STACK = { at: [0, .893, -.452], tilt: -13 }
const stack = frame(STACK.at, STACK.tilt)

/* ---------- casca ---------- */
const rev = path => [...path].reverse()
const { glassSide, glassTop, glassFoot, roofLine, roofRear, aftSide, aftFoot } = lines
const sash = side(span(40, 1.640, -.930).map(z => [z, belt(z) - .02]), .05)
const regions = [
  { from: "screen", material: "panel", outline: loop(chain(rev(glassTop), rev(glassSide), rev(glassFoot))), holes: [lines.shieldPane] },
  { from: "top", material: "lining", outline: loop([...rev(glassTop), ...roofLine, ...roofRear.slice(1)]) },
  { from: "roofside", material: "panel", pair: true, outline: [...glassSide, ...roofLine, ...aftSide, ...sash], holes: [lines.doorGlass, lines.rearGlass, lines.rearSail] },
  { from: "hatch", material: "panel", outline: loop(chain(rev(roofRear), aftSide, aftFoot)), holes: [lines.aftPane] },
]
const panes = [
  { name: "Front", from: "screen", outline: lines.shieldPane },
  { name: "Side", from: "side", outline: lines.doorGlass, wide: .013 },
  { name: "Side", from: "side", outline: lines.rearGlass, wide: .012 },
  { name: "Side", from: "side", outline: lines.rearSail, wide: .010 },
  { name: "Rear", from: "hatch", outline: lines.aftPane },
]
const wipers = { L: [-.60, .60], R: [.04, .54] }
const base = x => onScreen([[x, 1.030], [x, 1.031]])[0]
const up = onScreen([[0, 1.030], [0, 1.30]])
const extras = windows(skin, {
  front: lines.shieldPane, rear: lines.aftPane, screen: k => k ? up[up.length - 1] : up[0], wipers,
  side: { points: [...lines.doorGlass, ...lines.rearGlass], opening: [1.000, 1.360, -.56, 1.20], slopes: [-.02, .46, .78, .62], post: [.215, .410] },
})

/* ---------- painel ---------- */
const WHEEL = {
  at: [X, .905, -.290], tilt: -24, radius: .186, figure: CLASH, spokes: [-4, 184, 262, 278], wide: .046, drill: .5,
  pad: range(12, i => { const a = i / 12 * Math.PI * 2; return [.076 * Math.cos(a), .074 * Math.sin(a) - .002, .018] }),
}
const GEAR = [.012, .480, -.185]
const face = curve([[.56, -.560], [.68, -.492], [.795, -.480], [.820, -.462], [.840, -.455], [.925, -.470], [.95, -.50]])
// A faixa desce das pontas até o meio, por baixo do rádio, e sobe de novo.
const droop = x => .803 + .046 * (Math.abs(x) / .74) ** 1.4
function dashboard(out) {
  // Dentro do capelinho o painel afunda, para os mostradores aparecerem inteiros.
  const dip = (x, z) => .080 * smooth((.214 - Math.abs(x - X)) / .03) * smooth((-.488 - z) / .05) * smooth((z + .80) / .10)
  const at = (x, [z, y]) => [x, y - dip(x, z), z - .060 * Math.abs(x / .72) ** 2.2 * smooth((z + .85) / .35) + .150 * Math.abs(x / .72) ** 2.2 * smooth((-.78 - z) / .32)]
  const on = (soup, x, y, z) => soup.place(p => add(at(x + p[0], [z, y + p[1]]), [0, 0, p[2]]))
  const flat = (outline, high, depth = .012) => soupOf(stamped({ outline: dense(outline, .008, true), rise: () => high, depth, step: .03, bevel: .003 }))
  fascia(out, {
    profile: [[-1.12, .958], [-1.02, .984], [-.90, .996], [-.74, .996], [-.60, .982], [-.520, .962], [-.470, .925], [-.455, .840], [-.478, .795], [-.490, .680], [-.56, .585], [-.72, .530]],
    radius: .034, half: .765, split: .842, at,
  })
  const ribbon = new Soup()
  ribbon.grid(span(70, -.762, .762).map(x => span(6, 1, -1).map(t => {
    const y = droop(x) + t * lerp(.0185, .0255, Math.abs(x) / .76)
    return at(x, [face(y) + .004 + .0085 * (1 - t ** 4), y])
  })))
  out.silver.join(ribbon)
  // E continua na porta da frente, até o puxador.
  out.silver.join((() => {
    const soup = new Soup()
    soup.grid(span(22, -.455, .030).map(z => span(5, 1, -1).map(t => [.7245 - .007 * (1 - t ** 4), lerp(.858, .886, smooth((z + .46) / .48)) + t * .0250 * (1 - .78 * smooth((z + .24) / .27)), z])))
    return both(soup)
  })())

  // Portas de vidro elétrico. A biblioteca só tem a manivela, então o forro daqui é de
  // outro tipo, sem ela, e leva painel liso, puxador cromado, botões e porta-trecos.
  for (const [from, to, rest, keys] of [[-.64, .2135, .30, 2], [.4425, 1.0, .30, 1]]) {
    const middle = (from + to) / 2, arm = middle + .02, high = belt(arm) - .1, pull = keys === 2 ? .078 : from + .040, soft = new Soup(), shiny = new Soup(), dark = new Soup()
    soft.join(roundedBox([.012, .176, to - from + .012], .0055, 1).place(p => add(p, [.7350, high - .155, middle])))
    soft.join(roundedBox([.052, .088, (to - from) * .78], .016, 2).place(p => add(p, [.7230, .350, arm])))
    dark.join(roundedBox([.010, .046, .116], .0045, 1).place(p => add(p, [.7270, high - .004, pull])))
    shiny.join(roundedBox([.010, .017, .088], .005, 2).place(p => add(p, [.7200, high - .002, pull])))
    dark.join(roundedBox([.046, .012, rest * .52], .005, 1).place(p => add(p, [.7180, high - .1935, arm - rest * .17])))
    out.panel.join(both(soft)); out.chrome.join(both(shiny)); out.black.join(both(dark))
    for (const k of range(keys, i => i)) out.panel.join(both(roundedBox([.015, .009, .026], .003, 1).place(p => add(p, [.7180, high - .1860, arm - rest * .28 + k * .036]))))
  }

  // Vivo do forro na emenda do teto com a coluna e com o para-brisa, onde passava um fio de luz.
  const tucked = ([x, y, z]) => [x * .972, y - .019, z + .004]
  out.lining.join(both(tube([...glassSide.slice(-5, -1), ...roofLine.slice(0, 9)].map(tucked), .0115, 8)))
  out.lining.join(both(tube(glassTop.filter((_, i) => i % 6 === 0).map(tucked), .0065, 8)))

  // Mostradores: um capelinho só, e dentro dele dois copos fundos de aro prateado e vermelho.
  binnacle(out, { x: X, y: .898, z: -.486, back: -.79, wide: .218, high: .166, square: 2.7, lean: .038, thick: .950 })
  const dials = frame(plan.cluster.at, plan.cluster.tilt)
  for (const s of [-1, 1]) {
    const cup = p => dials(add(p, [s * .066, 0, 0]))
    out.silver.join(lathe([[.0655, .018], [.0650, .026], [.0615, .027], [.0590, .020]], 48).place(cup))
    out.black.join(lathe([[.0590, .0200], [.0552, .0010]], 48).place(cup))
    out.alert.join(lathe([[.0566, .0030], [.0556, .0044], [.0540, .0030]], 48).place(cup))
  }
  const column = frame(WHEEL.at, WHEEL.tilt)
  out.black.join(lathe([[.046, -.22], [.048, -.10], [.042, -.054], [0, -.050]], 30).place(column))
  for (const s of [-1, 1]) out.black.join(tube([[s * .03, .01, -.085], [s * .1, .012, -.08], [s * .168, .016, -.065]], t => lerp(.0065, .0105, t), 8).place(column))

  // Ar nas pontas, tampa do airbag, porta-luvas e os botões do lado do motorista.
  for (const s of [-1, 1]) boxVent(out, p => add(at(s * .662 + p[0], [-.462, .905]), [0, p[1], p[2]]), [.104, .064], 5)
  out.dash.join(on(roundedBox([.330, .012, .016], .006, 3), .395, .925, -.474))
  out.panel.join(on(roundedBox([.430, .130, .022], .024, 4), .395, .698, -.488))
  out.black.join(on(roundedBox([.096, .022, .012], .008), .395, .742, -.475))
  for (const i of range(3, k => k)) out.black.join(on(roundedBox([.026, .040, .012], .006, 3), -.655 + i * .034, .742, -.482))

  // Miolo de cima: rádio largo entre as duas saídas de ar em pé.
  const put = (soup, x, y, z = 0) => soup.place(p => stack(add(p, [x, y, z])))
  out.panel.join(put(roundedBox([.372, .130, .060], .018, 4), 0, 0, -.022))
  for (const s of [-1, 1]) boxVent(out, p => stack(add(p, [s * .148, .002, .008])), [.056, .100], 6)
  out.gloss.join(put(roundedBox([.212, .110, .012], .006, 2), 0, .002, .008))
  out.black.join(put(roundedBox([.150, .056, .004], .004, 2), 0, .016, .0135))
  for (const s of [-1, 1]) {
    out.black.join(put(lathe([[.0125, 0], [.0122, .010], [.0105, .012], [0, .012]], 26), s * .090, -.030, .013))
    out.chrome.join(put(lathe([[.0140, 0], [.0140, .003], [.0125, .004]], 26), s * .090, -.030, .013))
    for (const y of [.040, .024, .008]) out.panel.join(put(roundedBox([.020, .0115, .006], .002, 1), s * .090, y, .0145))
  }
  for (const i of range(6, k => k)) out.panel.join(put(roundedBox([.0210, .0120, .006], .002, 1), -.0600 + i * .024, -.030, .0145))
  out.alert.join(put(roundedBox([.024, .010, .006], .002, 1), 0, -.0560, .0110))

  // Ar-condicionado: três botões de aro cromado numa peça só, embaixo da faixa.
  const climate = frame([0, .731, -.478], -10), set = (soup, x, y, z = 0) => soup.place(p => climate(add(p, [x, y, z])))
  out.black.join(set(roundedBox([.226, .074, .034], .030, 5), 0, 0, -.006))
  for (const x of [-.068, 0, .068]) {
    out.chrome.join(set(lathe([[.0285, 0], [.0285, .006], [.0250, .008]], 36), x, 0, .010))
    out.black.join(set(lathe([[.0250, 0], [.0240, .016], [.0215, .018], [0, .018]], 36), x, 0, .010))
    out.mark.join(set(roundedBox([.0024, .012, .001], .0004, 1), x, .012, .0283))
  }
  out.black.join(set(roundedBox([.170, .050, .016], .010, 3), 0, -.076, -.012))

  // Console: desce do painel até a alavanca, com a chapa prateada e a grade das marchas.
  const slope = new Soup()
  slope.grid([[-.500, .680], [-.440, .600], [-.370, .520], [-.300, .474], [-.240, .462]].map(([z, y]) => [[-.108, y - .09], [-.106, y - .010], [-.098, y], [.098, y], [.106, y - .010], [.108, y - .09]].map(([x, h]) => [x, h, z])))
  out.panel.join(slope)
  tunnel(out, { gear: GEAR, from: -.46, to: .34, wide: .218 })
  out.silver.join(roundedBox([.132, .012, .196], .006, 3).place(p => add(p, [GEAR[0], .460, GEAR[2] + .006])))
  out.black.join(roundedBox([.108, .012, .136], .006, 3).place(p => add(p, [GEAR[0], .463, GEAR[2] - .010])))
  out.stitch.join(tube(range(36, i => { const a = i / 36 * Math.PI * 2; return [GEAR[0] + .0490 * Math.cos(a), .4712, GEAR[2] - .010 + .0600 * Math.sin(a)] }), .0014, 5, true))
  for (const z of [.050, .134]) {
    const cup = p => add([p[0], p[2], -p[1]], [.052, .455, z])
    out.silver.join(lathe([[.0395, .000], [.0390, .005], [.0355, .005]], 32).place(cup)); out.gloss.join(lathe([[.0356, .004], [0, .003]], 28).place(cup))
  }
  out.vinyl.join(roundedBox([.176, .086, .270], .024, 4).place(p => add(p, [0, .520, .345])))
  // Pedais de alumínio, e a chapa furada de descansar o pé.
  const plate = (far, w, h, x0, tall) => {
    const press = p => add(turnX(-38)(p), [X + far, .4, -.655])
    out.chrome.join(roundedBox([w, h, .004], .0018, 2).place(([x, y, z]) => press([x, y, z + .0086])))
    for (const x of x0) for (const y of tall) out.rubber.join(lathe([[.0046, 0], [.0040, .0022], [0, .0026]], 10).place(p => press(add(p, [x * w, y * h, .0104]))))
  }
  plate(.09, .038, .092, [-.28, .28], [-.33, -.11, .11, .33]); plate(-.015, .056, .046, [-.30, 0, .30], [-.24, .24]); plate(-.115, .056, .046, [-.30, 0, .30], [-.24, .24])
  plate(-.220, .050, .150, [-.28, .28], [-.38, -.19, 0, .19, .38])
}

const plan = {
  regions, panes, wipers, dashboard, extras: { ...extras, dash: "#ff4a32", cloth: "ribbed" }, onScreen: base,
  eye: EYE, wheel: WHEEL, gear: GEAR, lever: .80, handbrake: [-.066, .455, .170], inner: [0, 1.306, -.262], stalk: [0, 1.346, -.392], visor: -.205,
  cluster: { at: [X, .9760, -.604], tilt: -12 },
  radio: { at: stack([0, .0165, .0160]), tilt: STACK.tilt },
  mirror: { at: [.950, 1.048, -.640], size: [.098, .060], root: [.792, .985, -.690], material: "pintura", arm: "trimOutside", round: .70, thick: [.034, .028] },
  hood: [-1.03, .70, -1.10],
  doors: { belt: z => belt(z) + .006, cards: [[-.800, .2835, "power"], [.2825, 1.256, "power"], [1.252, 1.52, "side"]], post: .300, floor: .245, slim: -.050 },
  seats: { x: X, drop: -.030, slide: .006, bolster: [.050, .070], headrest: "pad", width: .53 },
  rear: { z: .70, drop: -.030, width: 1.30, shelf: [1.058, 1.24, 1.62, .030], slim: -.05 },
  spots: { copo: [-.085, 1.010, -.600], pillar: [-.668, 1.060, -.600], trio: [.290, 1.014, -.622] },
  colors: { silver: "#8b8f95", dash: "#2a2c30", panel: "#35383d", lining: "#4b4d52", trim: "#1b1c1f", fabric: "#232429", insert: "#2c2e34", vinyl: "#1f2023", carpet: "#131415", alert: "#d0241c", stitch: "#55585e" },
}

// Banco concha: a biblioteca desenha almofada e encosto, e aqui entram as abas do ombro e
// o pescoço que emenda o encosto na cabeça. Só vale enquanto este carro é gravado, e só no
// encosto da frente, que é o único de 62 cm.
const { cushion } = stock
function shell(out, width, length, depth, bolster, channels, place) {
  cushion(out, width, length, depth, bolster, channels, place)
  if (length !== .62) return
  for (const s of [-1, 1]) {
    out.vinyl.join(roundedBox([.082, .135, .285], .040, 3).place(p => place(add(p, [s * .212, .052, .415]))))
    out.vinyl.join(roundedBox([.070, .120, .300], .034, 3).place(p => place(add(p, [s * .222, .046, .160]))))
  }
  out.vinyl.join(roundedBox([.300, .078, .210], .038, 3).place(p => place(add(p, [0, .030, .640]))))
  out.black.join(roundedBox([.110, .020, .034], .010, 3).place(p => place(add(p, [0, .064, .665]))))
}

module.exports = folder => {
  stock.cushion = shell
  try { save("lanca", skin, plan, outer.parts, folder) } finally { stock.cushion = cushion }
}
