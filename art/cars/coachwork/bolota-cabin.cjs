// Interior do Folga Gole Bolota: painel redondo de uma peça só, capelinho em arco,
// miolo preto saltado com o ar e o rádio, volante de três raios e tecido azulado.
// Referências no README.

const { lerp, smooth, add, range, span, roundedBox, lathe, tube, frame } = require("../hatch-v3/shapes.cjs")
const { save, windows, fascia, binnacle, boxVent, knob, tunnel } = require("./interior.cjs")
const { LETTER } = require("./folga.cjs")
const outer = require("./bolota.cjs")

const { skin, onScreen, side, loop, chain, lines } = outer
const X = -.345, EYE = [X, 1.160, .25], BELT = .912
const STACK = { at: [0, .742, -.410], tilt: -7 }
const stack = frame(STACK.at, STACK.tilt)

/* ---------- casca ---------- */
const rev = path => [...path].reverse()
const { glassSide, glassTop, glassFoot, roofLine, roofRear, gateSide } = lines
const edge = [...gateSide, ...side([[1.600, .950], [1.600, .895]], .02)], tailEnd = edge[edge.length - 1]
const sash = side([[tailEnd[2] - .02, tailEnd[1] - .02], ...span(30, 1.50, -.80).map(z => [z, BELT - .02])], .05)
// O forro do lado passa um dedo da tampa, para o canto não mostrar o céu.
const brim = side(edge.map(([, y, z]) => [z + .012 + .012 * smooth((y - .99) / .06), y - .002]), 1)
const lidFoot = span(20, tailEnd[0], 0).slice(1).map(x => skin.at("rear", [x, tailEnd[1]]))
const regions = [
  { from: "screen", material: "panel", outline: loop(chain(rev(glassTop), rev(glassSide), rev(glassFoot))), holes: [lines.shieldPane] },
  { from: "top", material: "lining", outline: loop([...rev(glassTop), ...roofLine, ...roofRear.slice(1)]) },
  { from: "roofside", material: "panel", pair: true, outline: [...glassSide, ...roofLine, ...brim, ...sash], holes: [lines.doorGlass, lines.rearPane] },
  { from: "hatch", material: "panel", outline: loop([...rev(roofRear), ...edge.slice(1), ...lidFoot]), holes: [lines.lidPane] },
]
const panes = [
  { name: "Front", from: "screen", outline: lines.shieldPane },
  { name: "Side", from: "side", outline: lines.doorGlass, wide: .014 },
  { name: "Side", from: "side", outline: lines.rearPane },
  { name: "Rear", from: "hatch", outline: lines.lidPane },
]
const wipers = { L: [-.56, .60], R: [.06, .54] }
const base = x => onScreen([[x, .985], [x, .986]])[0]
const up = onScreen([[0, .985], [0, 1.22]])
const extras = windows(skin, {
  front: lines.shieldPane, rear: lines.lidPane, screen: k => k ? up[up.length - 1] : up[0], wipers,
  side: { points: [...lines.doorGlass, ...lines.rearPane], opening: [.922, 1.297, -.50, 1.325], slopes: [-.13, .50, 1.045, .98], post: [.328, .470] },
})

/* ---------- painel ---------- */
const WHEEL = { at: [X, .885, -.300], tilt: -24, radius: .188, figure: LETTER, spokes: [-14, 194, 270], wide: .052, pad: [[-.082, .046, .026], [.082, .046, .026], [.052, -.058, .026], [-.052, -.058, .026]] }
const GEAR = [0, .445, -.17]
function dashboard(out) {
  // Dentro do capelinho o painel afunda, para os mostradores aparecerem inteiros.
  const dip = (x, z) => .055 * smooth((.205 - Math.abs(x - X)) / .03) * smooth((-.470 - z) / .05) * smooth((z + .82) / .10)
  const at = (x, [z, y]) => [x, y - dip(x, z), z - .045 * Math.abs(x / .7) ** 2.6 * smooth((z + .8) / .3)]
  const on = (soup, x, y, z) => soup.place(p => add(at(x + p[0], [z, y + p[1]]), [0, 0, p[2]]))
  fascia(out, {
    profile: [[-.93, .952], [-.80, .962], [-.62, .950], [-.480, .915], [-.436, .860], [-.442, .800], [-.462, .775], [-.470, .650], [-.54, .570], [-.68, .530]],
    radius: .038, half: .735, split: .792, at,
  })
  binnacle(out, { x: X, y: .866, z: -.458, back: -.78, wide: .208, high: .173, square: 3.1, lean: .034, thick: .950 })
  // Saídas de ar das pontas e, do lado de quem dirige, o quadro das teclas.
  for (const s of [-1, 1]) boxVent(out, p => add(at(s * .632 + p[0], [-.440, .858]), [0, p[1], p[2]]), [.094, .060], 5)
  out.black.join(on(roundedBox([.104, .070, .014], .012, 3), -.632, .772, -.452))
  for (const x of [-.656, -.608]) {
    out.panel.join(on(roundedBox([.040, .040, .012], .005), x, .772, -.444))
    out[x > -.63 ? "alert" : "mark"].join(on(roundedBox([.012, .003, .002], .0008, 1), x, .780, -.4372))
  }
  // Porta-luvas embaixo de um vão raso, com a maçaneta no meio.
  out.black.join(on(roundedBox([.400, .040, .012], .012, 3), .385, .812, -.442))
  out.panel.join(on(roundedBox([.420, .125, .022], .014, 3), .385, .712, -.466))
  out.black.join(on(roundedBox([.074, .020, .012], .006), .385, .752, -.452))

  const column = frame(WHEEL.at, WHEEL.tilt)
  out.black.join(lathe([[.046, -.23], [.048, -.10], [.042, -.054], [0, -.050]], 30).place(column))
  for (const s of [-1, 1]) out.black.join(tube([[s * .03, .01, -.085], [s * .1, .012, -.08], [s * .168, .016, -.065]], t => lerp(.0065, .0105, t), 8).place(column))

  // Miolo preto: ar em cima, rádio, três comandos deslizantes e cinzeiro.
  const put = (soup, x, y, z = 0) => soup.place(p => stack(add(p, [x, y, z])))
  out.black.join(put(roundedBox([.232, .335, .13], .022, 4), 0, -.022, -.058))
  for (const x of [-.054, .054]) boxVent(out, p => stack(add(p, [x, .104, .006])), [.092, .060], 5)
  out.gloss.join(put(roundedBox([.190, .056, .012], .004), 0, .030, .003))
  for (const x of [-.078, .078]) out.black.join(put(knob(.0115, .018), x, .034, .008))
  for (const i of range(6, k => k)) out.panel.join(put(roundedBox([.0165, .0075, .008], .002, 1), -.0475 + i * .019, .0115, .011))
  out.gloss.join(put(roundedBox([.190, .074, .008], .005), 0, -.046, .005))
  for (const [y, x] of [[-.024, -.050], [-.046, .034], [-.068, -.010]]) {
    out.black.join(put(roundedBox([.140, .005, .003], .001, 1), 0, y, .010))
    out.black.join(put(roundedBox([.012, .014, .018], .003), x, y, .016))
    out.mark.join(put(roundedBox([.0022, .009, .002], .0008, 1), x, y, .0258))
  }
  out.panel.join(put(roundedBox([.150, .050, .014], .010, 3), 0, -.132, .003))
  out.black.join(put(roundedBox([.050, .008, .010], .003, 1), 0, -.117, .009))
  tunnel(out, { gear: GEAR, from: -.40, to: .10 })
}

const plan = {
  regions, panes, wipers, dashboard, extras: { ...extras, dash: "#8fe28a" }, onScreen: base,
  eye: EYE, wheel: WHEEL, gear: GEAR, handbrake: [.02, .455, .2], inner: [0, 1.236, -.200], stalk: [0, 1.292, -.395], visor: -.165,
  cluster: { at: [X, .957, -.576], tilt: -12 },
  radio: { at: stack([0, .0350, .0098]), tilt: STACK.tilt },
  mirror: { at: [.880, .965, -.612], size: [.070, .046], root: [.745, .945, -.640], material: "pintura", round: .85 },
  hood: [-.86, .80, -.80],
  doors: { belt: () => BELT + .004, cards: [[-.80, .4235, "door"], [.4265, 1.36, "side"]], post: .44, floor: .26 },
  seats: { x: X, drop: -.030, bolster: [.030, .044], headrest: "pad", width: .50 },
  rear: { z: .64, drop: -.030, width: 1.20, shelf: [.945, 1.24, 1.62] },
  spots: { copo: [-.055, .985, -.640], pillar: [-.600, 1.020, -.56], trio: [.200, .975, -.600] },
  colors: { dash: "#26282b", panel: "#2f3135", lining: "#b4b1a9", trim: "#1b1c1f", fabric: "#2d3036", insert: "#4a5678", vinyl: "#26282b", carpet: "#1a1b1d", alert: "#c41a1c" },
}

module.exports = folder => save("bolota", skin, plan, outer.parts, folder)
