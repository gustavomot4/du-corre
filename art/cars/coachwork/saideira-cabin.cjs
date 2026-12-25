// Interior da Folga Saideira: cabine de dois lugares, com a parede logo atrás dos
// bancos e o estepe atrás do carona. Painel cinza de uma peça, com os comandos na
// moldura dos instrumentos. Referências no README.

const { lerp, smooth, add, range, span, roundedBox, tube, frame } = require("../hatch-v3/shapes.cjs")
const { vent } = require("../hatch-v3/cabin.cjs")
const { save, windows, fascia, binnacle, knob, tunnel } = require("./interior.cjs")
const { LETTER } = require("./folga.cjs")
const outer = require("./saideira.cjs")

const { skin, belt, wall, onScreen, side, loop, chain, lines } = outer
const X = -.34, EYE = [X, 1.160, .20]
const STACK = { at: [0, .672, -.440], tilt: -7 }
const stack = frame(STACK.at, STACK.tilt)

/* ---------- casca ---------- */
const rev = path => [...path].reverse()
const { glassSide, glassTop, glassFoot, roofLine, roofRear, cabEdge, cabFoot, cabLook } = lines
const foot = cabEdge[cabEdge.length - 1]
const sash = side([[foot[2] - .02, foot[1] - .02], ...span(24, .60, -.72).map(z => [z, belt(z) - .02])], .05)
const regions = [
  { from: "screen", material: "panel", outline: loop(chain(rev(glassTop), rev(glassSide), rev(glassFoot))), holes: [lines.shieldPane] },
  { from: "top", material: "lining", outline: loop([...rev(glassTop), ...roofLine, ...roofRear.slice(1)]) },
  { from: "roofside", material: "panel", pair: true, outline: [...glassSide, ...roofLine, ...cabEdge, ...sash], holes: [lines.doorGlass, lines.vent] },
  { from: cabLook, material: "panel", outline: loop(chain(rev(roofRear), cabEdge, cabFoot)), holes: [lines.cabPane] },
]
const panes = [
  { name: "Front", from: "screen", outline: lines.shieldPane },
  { name: "Side", from: "side", outline: lines.doorGlass, wide: .013 },
  { name: "Side", from: "side", outline: lines.vent, wide: .013 },
  { name: "Rear", from: cabLook, outline: lines.cabPane },
]
const wipers = { L: [-.50, .60], R: [.06, .52] }
const base = x => onScreen([[x, .980], [x, .981]])[0]
const up = onScreen([[0, .980], [0, 1.2]])
const extras = windows(skin, {
  front: lines.shieldPane, rear: lines.cabPane, screen: k => k ? up[up.length - 1] : up[0], wipers,
  // Só a janela da porta: não há coluna no meio nem caimento atrás.
  side: { points: [...lines.doorGlass, ...lines.vent], opening: [.95, 1.292, -.65, .35], slopes: [-.165, .72, 2, 0], post: [.40, .41] },
})

/* ---------- painel ---------- */
const WHEEL = { at: [X, .893, -.30], tilt: -22, radius: .190, figure: LETTER, spokes: [-8, 188, -90], wide: .050, pad: [.170, .105] }
const GEAR = [0, .445, -.16]
function dashboard(out) {
  const at = (x, [z, y]) => [x, y, z - .022 * (x / .7) ** 2 * smooth((z + .8) / .3)]
  const on = (x, y, z = -.4505) => p => add(at(x + p[0], [z, y + p[1]]), [0, 0, p[2]])
  fascia(out, {
    profile: [[-.80, .965], [-.775, .930], [-.70, .924], [-.490, .914], [-.452, .880], [-.450, .800], [-.462, .775], [-.470, .660], [-.52, .575], [-.66, .53]],
    radius: .024, half: .715, split: .782, at,
  })
  // Moldura larga e baixa. Os botões moram dentro dela, dos dois lados dos mostradores.
  binnacle(out, { x: X, y: .884, z: -.462, back: -.70, wide: .262, high: .142, square: 9, lean: .016, thick: .97 })
  for (const s of [-1, 1]) {
    out.panel.join(roundedBox([.052, .108, .020], .006, 3).place(p => add(p, [X + s * .212, .948, -.500])))
    for (const y of span(3, .986, .910)) {
      out.black.join(roundedBox([.040, .0215, .012], .003).place(p => add(p, [X + s * .212, y, -.489])))
      out.mark.join(roundedBox([.009, .003, .002], .0008, 1).place(p => add(p, [X + s * .212, y + .003, -.4824])))
    }
  }
  for (const x of [-.640, .640]) vent(out, on(x, .846, -.451), .105, .064)
  for (const x of [.030, .160]) vent(out, on(x, .846, -.451), .120, .064)
  // Porta-luvas com tampa, puxador e o nome da versão.
  out.panel.join(roundedBox([.40, .128, .020], .010, 3).place(on(.41, .688, -.474)))
  out.black.join(roundedBox([.074, .020, .012], .005).place(on(.41, .732, -.4635)))
  out.black.join(roundedBox([.36, .040, .010], .008, 3).place(on(.42, .846, -.4545)))
  out.mark.join(roundedBox([.050, .004, .002], .001, 1).place(on(.560, .846, -.4488)))

  const column = frame(WHEEL.at, WHEEL.tilt)
  out.black.join(roundedBox([.086, .074, .15], .014, 3).place(p => column(add(p, [0, -.004, -.125]))))
  for (const s of [-1, 1]) out.black.join(tube([[s * .03, .01, -.085], [s * .1, .014, -.08], [s * .165, .022, -.065]], t => lerp(.0065, .009, t), 8).place(column))

  // Console: rádio, comandos deslizantes do ar, isqueiro e porta-treco.
  const put = (soup, x, y, z = 0) => soup.place(p => stack(add(p, [x, y, z])))
  out.panel.join(put(roundedBox([.236, .33, .14], .014, 3), 0, -.035, -.070))
  out.gloss.join(put(roundedBox([.186, .056, .02], .003), 0, .078))
  for (const x of [-.076, .076]) out.chrome.join(put(knob(.0118, .024), x, .080))
  for (const i of range(6, k => k)) out.panel.join(put(roundedBox([.0165, .0075, .008], .002, 1), -.0475 + i * .019, .0585, .009))
  out.gloss.join(put(roundedBox([.200, .070, .010], .005), 0, .002))
  for (const [y, x] of [[.018, .030], [-.014, -.052]]) {
    out.black.join(put(roundedBox([.150, .006, .003], .001, 1), 0, y, .006))
    out.black.join(put(roundedBox([.011, .020, .020], .003), x, y, .013))
    out.mark.join(put(roundedBox([.0022, .013, .002], .0008, 1), x, y, .0235))
  }
  out.black.join(put(roundedBox([.110, .042, .012], .005), -.030, -.068, .002))
  out.chrome.join(put(knob(.0105, .012), .070, -.068))
  out.black.join(put(roundedBox([.18, .070, .008], .008), 0, -.140, .001))
  tunnel(out, { gear: GEAR, from: -.42, to: .16, end: .60 })
}

const plan = {
  regions, panes, wipers, dashboard, extras: { ...extras, dash: "#ff9a3c" }, onScreen: base,
  eye: EYE, wheel: WHEEL, gear: GEAR, handbrake: [.02, .455, .2], inner: [0, 1.232, -.12], stalk: [0, 1.285, -.300], visor: -.12, lamp: .30,
  cluster: { at: [X, .955, -.572], tilt: -11 },
  radio: { at: stack([0, .0845, .0108]), tilt: STACK.tilt },
  mirror: { at: [.834, .962, -.515], size: [.070, .054], root: [.705, .940, -.60], material: "pintura", round: .35 },
  hood: [-.80, .705],
  doors: { belt: z => belt(z) + .006, cards: [[-.78, .425, "door"], [.44, .58, "side"]], post: .46, floor: .26 },
  seats: { x: X, drop: -.035, slide: -.045, bolster: [.040, .055], headrest: "pad", width: .51 },
  // Parede da cabine: sobe reta e acompanha a inclinação do vidro.
  back: { at: y => Math.min(.628, wall(y) - .022), low: .24, high: .968, spare: [.355, .545, .470] },
  spots: { copo: [-.010, .968, -.545], pillar: [-.585, 1.020, -.50], trio: [.150, .960, -.53] },
  colors: { dash: "#3a3d43", panel: "#4b4f56", lining: "#b9b6ad", trim: "#1f2124", fabric: "#4d525c", insert: "#717886", vinyl: "#3a3d43", carpet: "#2a2c30", alert: "#b3181c" },
}

module.exports = folder => save("saideira", skin, plan, outer.parts, folder)
