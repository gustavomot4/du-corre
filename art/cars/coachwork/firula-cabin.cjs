// Interior da Firula 26: painel comprido e redondo, miolo em escudo que afina para baixo,
// visor com capuz próprio em cima e o pisca-alerta oval na frente dele.
// Referências no README.

const { lerp, smooth, add, range, span, roundedBox, lathe, tube, frame } = require("../hatch-v3/shapes.cjs")
const { save, windows, fascia, binnacle, boxVent, tunnel, soupOf } = require("./interior.cjs")
const { stamped, ring } = require("./details.cjs")
const { corners, dense } = require("./skin.cjs")
const outer = require("./firula.cjs")

const { skin, onScreen, side, above, loop, chain, lines, FLOURISH } = outer
const X = -.350, EYE = [X, 1.165, .25]
// A beirada dos vidros sobe para trás, e o forro das portas vai junto.
const belt = z => Math.min(.900 + .064 * (z + .55), .985)
const STACK = { at: [0, .762, -.402], tilt: -11 }
const stack = frame(STACK.at, STACK.tilt)

/* ---------- casca ---------- */
const rev = path => [...path].reverse()
const { glassSide, glassTop, glassFoot, roofLine, roofRear, gateSide } = lines
const edge = [...gateSide.filter(([x, y, z]) => y > .992 && z < 1.56), ...side([[1.568, .962], [1.568, .905]], .02)], tailEnd = edge[edge.length - 1]
const sash = side([[tailEnd[2] - .02, tailEnd[1] - .005], ...span(30, 1.46, -.79).map(z => [z, Math.min(belt(z), 1.36 - .3 * z) - .02])], .05)
// O forro do lado passa um dedo da tampa, para o canto não mostrar o céu.
const brim = side(edge.map(([, y, z]) => [z + .012 + .012 * smooth((y - 1.00) / .06), y - .002]), 1)
// A calha com pontos bem juntos: o teto e o lado dobram na mesma linha, sem deixar fresta.
const drip = above([glassTop[0], ...roofLine].map(([x, , z]) => [x, z]), .010).slice(1)
const lidFoot = span(20, tailEnd[0], 0).slice(1).map(x => skin.at("rear", [x, tailEnd[1]]))
const regions = [
  { from: "screen", material: "panel", outline: loop(chain(rev(glassTop), rev(glassSide), rev(glassFoot))), holes: [lines.shieldPane] },
  { from: "top", material: "lining", outline: loop([...rev(glassTop), ...drip, ...roofRear.slice(1)]) },
  { from: "roofside", material: "panel", pair: true, outline: [...glassSide, ...drip, ...brim, ...sash], holes: [lines.doorGlass, lines.rearPane] },
  { from: "hatch", material: "panel", outline: loop([...rev(roofRear), ...edge.slice(1), ...lidFoot]), holes: [lines.lidPane] },
]
const panes = [
  { name: "Front", from: "screen", outline: lines.shieldPane },
  { name: "Side", from: "side", outline: lines.doorGlass, wide: .014 },
  { name: "Side", from: "side", outline: lines.rearPane },
  { name: "Rear", from: "hatch", outline: lines.lidPane },
]
const wipers = { L: [-.56, .60], R: [.06, .54] }
const base = x => onScreen([[x, 1.000], [x, 1.001]])[0]
const up = onScreen([[0, 1.000], [0, 1.24]])
const extras = windows(skin, {
  front: lines.shieldPane, rear: lines.lidPane, screen: k => k ? up[up.length - 1] : up[0], wipers,
  side: { points: [...lines.doorGlass, ...lines.rearPane], opening: [.915, 1.320, -.545, .980], slopes: [-.14, .62, .86, .55], post: [.400, .535] },
})

/* ---------- painel ---------- */
const WHEEL = { at: [X, .892, -.298], tilt: -24, radius: .187, figure: FLOURISH, spokes: [-8, 188, 252, 288], wide: .046, pad: [[-.080, .050, .042], [.080, .050, .042], [.050, -.064, .036], [-.050, -.064, .036]] }
const GEAR = [0, .450, -.17]
function dashboard(out) {
  // Dentro do capelinho o painel afunda, para os mostradores aparecerem inteiros.
  const dip = (x, z) => .055 * smooth((.205 - Math.abs(x - X)) / .03) * smooth((-.470 - z) / .05) * smooth((z + .84) / .10)
  const at = (x, [z, y]) => [x, y - dip(x, z), z - .060 * Math.abs(x / .7) ** 2.4 * smooth((z + .8) / .3)]
  const on = (soup, x, y, z) => soup.place(p => add(at(x + p[0], [z, y + p[1]]), [0, 0, p[2]]))
  fascia(out, {
    profile: [[-1.00, .962], [-.82, .974], [-.62, .962], [-.480, .924], [-.434, .868], [-.440, .806], [-.462, .780], [-.470, .655], [-.54, .572], [-.68, .530]],
    radius: .042, half: .735, split: .800, at,
  })
  binnacle(out, { x: X, y: .874, z: -.458, back: -.80, wide: .216, high: .174, square: 2.5, lean: .036, thick: .950 })
  for (const s of [-1, 1]) boxVent(out, p => add(at(s * .632 + p[0], [-.440, .864]), [0, p[1], p[2]]), [.088, .064], 5)
  // Tampa do airbag do carona, em meia-lua, e o porta-luvas embaixo.
  const flat = (outline, high, depth = .012) => soupOf(stamped({ outline: dense(outline, .008, true), rise: () => high, depth, step: .03, bevel: .003 }))
  out.panel.join(on(flat(corners([[-.150, -.052], [.150, -.052], [.165, .035], [.080, .056], [-.080, .056], [-.165, .035]], .034, 6), .014, .02), .375, .858, -.442))
  out.panel.join(on(roundedBox([.400, .122, .022], .024, 4), .385, .714, -.466))
  out.black.join(on(roundedBox([.074, .018, .012], .007), .385, .756, -.453))
  // Regulagem do farol e do brilho, ao lado do volante.
  out.black.join(on(roundedBox([.070, .046, .014], .016, 3), -.630, .778, -.452))
  for (const x of [-.646, -.614]) out.mark.join(on(roundedBox([.010, .003, .002], .0008, 1), x, .784, -.4442))

  const column = frame(WHEEL.at, WHEEL.tilt)
  out.black.join(lathe([[.046, -.23], [.048, -.10], [.042, -.054], [0, -.050]], 30).place(column))
  for (const s of [-1, 1]) out.black.join(tube([[s * .03, .01, -.085], [s * .1, .012, -.08], [s * .168, .016, -.065]], t => lerp(.0065, .0105, t), 8).place(column))

  // Visor com capuz, no alto do painel, e o pisca-alerta oval na frente.
  binnacle(out, { x: 0, y: .926, z: -.535, back: -.80, wide: .122, high: .082, square: 2.4, lean: .030, thick: .93 })
  out.gloss.join(roundedBox([.150, .040, .008], .004, 2).place(([x, y, z]) => [x, .965 + y - z * .2, -.590 + z]))
  for (const [x, w] of [[-.046, .030], [-.004, .022], [.040, .034]]) out.mark.join(roundedBox([w, .0042, .002], .0008, 1).place(([a, b, c]) => [x + a, .970 + b, -.5852 + c]))
  out.alert.join(on(roundedBox([.058, .012, .030], .006, 4), 0, .946, -.502))

  // Miolo: ar em cima, rádio, e o ar-condicionado num oval com o botão redondo embaixo.
  const put = (soup, x, y, z = 0) => soup.place(p => stack(add(p, [x, y, z])))
  const shield = corners([[-.122, .152], [.122, .152], [.124, .010], [.104, -.110], [.050, -.176], [-.050, -.176], [-.104, -.110], [-.124, .010]], .048, 7)
  out.silver.join(put(flat(rev(shield), .006, .12), 0, 0, 0))
  for (const s of [-1, 1]) boxVent(out, p => stack(add(p, [s * .054, .100, .008])), [.090, .066], 6)
  out.gloss.join(put(roundedBox([.194, .058, .012], .005), 0, .022, .005))
  for (const x of [-.080, .080]) out.black.join(put(lathe([[0, .012], [.010, .012], [.0115, .009], [.012, .001]], 24), x, .025, .010))
  for (const i of range(6, k => k)) out.panel.join(put(roundedBox([.0155, .0070, .008], .002, 1), -.045 + i * .018, .0025, .013))
  const oval = corners([[-.092, -.026], [.092, -.026], [.080, -.096], [.030, -.128], [-.030, -.128], [-.080, -.096]], .026, 6)
  out.black.join(put(flat(rev(oval), .011), 0, 0, 0))
  out.gloss.join(put(roundedBox([.078, .034, .008], .004, 2), 0, -.056, .009))
  out.alert.join(put(roundedBox([.020, .003, .002], .0008, 1), .010, -.054, .0138))
  for (const s of [-1, 1]) for (const y of [-.045, -.067]) out.panel.join(put(roundedBox([.026, .015, .008], .005, 2), s * .064, y, .010))
  for (const [x, y] of [[-.054, -.094], [-.028, -.100], [.028, -.100], [.054, -.094]]) out.panel.join(put(roundedBox([.021, .015, .008], .005, 2), x, y, .010))
  out.panel.join(put(lathe([[.0165, 0], [.0160, .010], [.012, .013], [0, .0135]], 26), 0, -.104, .010))
  tunnel(out, { gear: GEAR, from: -.40, to: .10 })
}

const plan = {
  regions, panes, wipers, dashboard, extras: { ...extras, dash: "#ffd9a0" }, onScreen: base,
  eye: EYE, wheel: WHEEL, gear: GEAR, handbrake: [.02, .455, .2], inner: [0, 1.252, -.200], stalk: [0, 1.310, -.395], visor: -.165,
  cluster: { at: [X, .963, -.578], tilt: -12 },
  radio: { at: stack([0, .0270, .0118]), tilt: STACK.tilt },
  mirror: { at: [.878, .945, -.612], size: [.074, .044], root: [.752, .905, -.640], material: "trimOutside", round: .85 },
  hood: [-.86, .80, -.80],
  doors: { belt, cards: [[-.80, .4305, "door"], [.4335, 1.36, "side"]], post: .46, floor: .26 },
  seats: { x: X, drop: -.025, bolster: [.036, .052], headrest: "pad", width: .50 },
  rear: { z: .64, drop: -.025, width: 1.20, shelf: [.962, 1.22, 1.60] },
  spots: { copo: [-.080, 1.042, -.700], pillar: [-.600, 1.030, -.56], trio: [.200, .985, -.640] },
  colors: { silver: "#565b62", dash: "#26282c", panel: "#32353a", lining: "#b9b7b0", trim: "#1a1b1e", fabric: "#272a30", insert: "#3d4c68", vinyl: "#24262a", carpet: "#191a1c", alert: "#d3231c" },
}

module.exports = folder => save("firula", skin, plan, outer.parts, folder)
