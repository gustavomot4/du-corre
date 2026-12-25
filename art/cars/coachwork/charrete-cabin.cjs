// Interior do Rolê Charrete 1.6/S: painel baixo e reto, almofadado em cima, caixa
// de instrumentos de cantos redondos, volante de dois raios com a buzina larga e
// bancos de encosto cheio. Referências no README.

const { lerp, smooth, add, range, span, roundedBox, lathe, tube, frame } = require("../hatch-v3/shapes.cjs")
const { save, windows, fascia, binnacle, boxVent, knob, tunnel } = require("./interior.cjs")
const { ARROW } = require("./seta.cjs")
const outer = require("./charrete.cjs")

const { skin, belt, onScreen, side, loop, chain, lines } = outer
const X = -.33, EYE = [X, 1.128, .235]
const STACK = { at: [0, .645, -.418], tilt: -9 }
const stack = frame(STACK.at, STACK.tilt)

/* ---------- casca ---------- */
const rev = path => [...path].reverse()
const { glassSide, glassTop, glassFoot, roofLine, aftTop, aftSide, aftFoot } = lines
const sash = side(span(32, 1.44, -.575).map(z => [z, belt(z) - .02]), .05)
const regions = [
  { from: "screen", material: "panel", outline: loop(chain(rev(glassTop), rev(glassSide), rev(glassFoot))), holes: [lines.shieldPane] },
  { from: "top", material: "lining", outline: loop([...rev(glassTop), ...roofLine, ...rev(aftTop).slice(1)]) },
  { from: "roofside", material: "panel", pair: true, outline: [...glassSide, ...roofLine, ...aftSide, ...sash], holes: [lines.doorGlass, lines.vent, lines.rearPane] },
  { from: "hatch", material: "panel", outline: loop(chain(aftTop, aftSide, aftFoot)), holes: [lines.aftPane] },
]
const panes = [
  { name: "Front", from: "screen", outline: lines.shieldPane },
  { name: "Side", from: "side", outline: lines.doorGlass, wide: .013 },
  { name: "Side", from: "side", outline: lines.vent, wide: .013 },
  { name: "Side", from: "side", outline: lines.rearPane },
  { name: "Rear", from: "hatch", outline: lines.aftPane },
]
const wipers = { L: [-.47, .52], R: [.05, .48] }
const base = x => onScreen([[x, .952], [x, .953]])[0]
const up = onScreen([[0, .952], [0, 1.2]])
const extras = windows(skin, {
  front: lines.shieldPane, rear: lines.aftPane, screen: k => k ? up[up.length - 1] : up[0], wipers,
  side: { points: [...lines.doorGlass, ...lines.vent, ...lines.rearPane], opening: [.90, 1.236, -.50, 1.16], slopes: [-.115, 1.13, .94, .85], post: [.392, .486] },
})

/* ---------- painel ---------- */
const WHEEL = { at: [X, .862, -.292], tilt: -24, radius: .190, figure: ARROW, spokes: [-14, 194], wide: .052, pad: [.205, .092] }
const GEAR = [0, .445, -.12]
function dashboard(out) {
  const at = (x, [z, y]) => [x, y, z - .014 * (x / .7) ** 2 * smooth((z + .8) / .3)]
  fascia(out, {
    profile: [[-.74, .915], [-.70, .893], [-.62, .888], [-.452, .884], [-.424, .866], [-.422, .830], [-.440, .816], [-.440, .640], [-.50, .560], [-.62, .52]],
    radius: .016, half: .700, split: .822, at,
  })
  // Friso claro de porta a porta, embaixo da almofada.
  out.chrome.join(roundedBox([.60, .0035, .004], .001, 1).place(p => add(at(.385 + p[0], [-.4395, .806 + p[1]]), [0, 0, p[2]])))
  binnacle(out, { x: X, y: .862, z: -.436, back: -.66, wide: .222, high: .132, square: 5, lean: .016, thick: .960 })
  // Interruptores ao lado do volante: faróis à esquerda, desembaçador à direita.
  for (const [x, y] of [[X - .275, .785], [X + .262, .785], [X + .262, .752]]) {
    out.black.join(roundedBox([.044, .026, .014], .004).place(p => add(at(x + p[0], [-.437, y + p[1]]), [0, 0, p[2]])))
    out.mark.join(roundedBox([.010, .003, .002], .0008, 1).place(p => add(at(x + p[0], [-.4295, y + .004 + p[1]]), [0, 0, p[2]])))
  }
  // Saídas de ar: duas juntas no meio e uma em cada ponta.
  for (const x of [-.052, .052]) boxVent(out, p => add(at(x, [-.440, .778]), p), [.092, .050], 5)
  for (const x of [-.640, .640]) boxVent(out, p => add(at(x, [-.440, .775]), p), [.075, .050], 5)
  // Porta-luvas com a trava redonda.
  out.panel.join(roundedBox([.41, .128, .020], .008).place(p => add(at(.375 + p[0], [-.440, .712 + p[1]]), [0, 0, p[2]])))
  out.black.join(roundedBox([.41, .0035, .004], .001, 1).place(p => add(at(.375 + p[0], [-.4315, .780 + p[1]]), [0, 0, p[2]])))
  out.chrome.join(knob(.0115, .010).place(p => add(at(.375, [-.430, .752]), p)))

  const column = frame(WHEEL.at, WHEEL.tilt)
  out.black.join(roundedBox([.086, .072, .15], .014, 3).place(p => column(add(p, [0, -.004, -.125]))))
  for (const s of [-1, 1]) out.black.join(tube([[s * .03, .01, -.085], [s * .1, .014, -.08], [s * .165, .022, -.065]], t => lerp(.0065, .009, t), 8).place(column))

  // Console: rádio, ar em três botões de correr, isqueiro e cinzeiro.
  const put = (soup, x, y, z = 0) => soup.place(p => stack(add(p, [x, y, z])))
  out.panel.join(put(roundedBox([.226, .29, .12], .012, 3), 0, -.045, -.060))
  out.gloss.join(put(roundedBox([.186, .056, .02], .003), 0, .058))
  for (const x of [-.076, .076]) out.chrome.join(put(knob(.0118, .024), x, .060))
  for (const i of range(6, k => k)) out.panel.join(put(roundedBox([.0165, .0075, .008], .002, 1), -.0475 + i * .019, .0385, .009))
  out.gloss.join(put(roundedBox([.196, .066, .010], .003), 0, -.016))
  for (const [y, x] of [[.004, -.050], [-.016, .030], [-.036, -.010]]) {
    out.black.join(put(roundedBox([.150, .005, .003], .001, 1), 0, y, .006))
    out.black.join(put(roundedBox([.012, .013, .020], .003), x, y, .013))
    out.mark.join(put(roundedBox([.0022, .009, .002], .0008, 1), x, y, .0235))
  }
  out.black.join(put(roundedBox([.110, .040, .012], .005), -.030, -.084, .002))
  out.chrome.join(put(knob(.0105, .012), .070, -.084))
  tunnel(out, { gear: GEAR, from: -.40, to: .14, end: .95 })
}

const plan = {
  regions, panes, wipers, dashboard, extras: { ...extras, dash: "#ff9a3c" }, onScreen: base,
  eye: EYE, wheel: WHEEL, gear: GEAR, handbrake: [.02, .455, .2], inner: [0, 1.204, -.120], stalk: [0, 1.258, -.224], visor: -.085,
  cluster: { at: [X, .927, -.548], tilt: -11 },
  radio: { at: stack([0, .0645, .0108]), tilt: STACK.tilt },
  mirror: { at: [.812, .930, -.468], size: [.074, .049], root: [.712, .905, -.545], material: "trimOutside", round: .30 },
  hood: [-.645, .62, -.60],
  doors: { belt: z => belt(z) + .004, cards: [[-.74, .425, "door"], [.45, 1.22, "side"]], post: .46, floor: .255 },
  seats: { x: X, drop: -.055, bolster: [.028, .040], headrest: "pad", width: .49 },
  rear: { z: .56, drop: -.050, width: 1.14, shelf: [.945, 1.06, 1.475, .012] },
  spots: { copo: [-.055, .940, -.535], pillar: [-.560, .985, -.44], trio: [.110, .925, -.49] },
  colors: { dash: "#1d1e21", panel: "#232428", lining: "#b8b2a4", trim: "#1a1b1e", fabric: "#3a3431", insert: "#5a4a44", vinyl: "#201f20", carpet: "#1c1a1a", alert: "#b3181c" },
}

module.exports = folder => save("charrete", skin, plan, outer.parts, folder)
