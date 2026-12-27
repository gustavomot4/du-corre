// Interior do Folga Fuzuê: painel de lata na cor do carro, dois mostradores redondos,
// alavanca comprida saindo do chão, volante de barra larga e forro bege no teto.
// Referências no README.

const { lerp, smooth, add, range, span, Soup, roundedBox, lathe, tube, frame } = require("../hatch-v3/shapes.cjs")
const { save, windows, fascia, tunnel, knob } = require("./interior.cjs")
const { corners } = require("./skin.cjs")
const { LETTER } = require("./folga.cjs")
const outer = require("./fuzue.cjs")

const { hull, egg, onSide, onFace, onBack, onTop, chain, rev, centre, roofLine, shieldHalf, backHalf, doorPane, rearPane, panes, BELT } = outer
const X = -.300, EYE = [X, 1.180, .225], FACE = -.474

/* ---------- casca ---------- */
// Teto, colunas e portas são uma peça só: do vidro da frente ao de trás, até a linha do friso.
const low = z => BELT(z) + .014
const cowl = onFace([[0, 1.036], [.20, 1.032], [.40, 1.014], [.52, .998]], .02)
const sash = [...cowl, ...onSide(span(40, -.590, 1.17).map(z => [z, low(z)]), 1), ...onBack([[.505, .975], [.42, .994], [.25, 1.030], [0, 1.046]], .02)]
const neck = (a, b, look) => centre(a, b, look, 3)
const foot = rev(sash), last = path => path[path.length - 1]
const outline = chain(roofLine, backHalf, neck(last(backHalf), foot[0], [0, -1, -1]), foot, neck(last(foot), last(shieldHalf), [0, -1, .4]), rev(shieldHalf)).slice(0, -1)
const regions = [{ from: egg, material: "lining", halved: true, pair: true, outline, holes: [doorPane, rearPane] }]
const glass = [
  { name: "Front", from: "screen", outline: panes.screen, wide: .036 },
  { name: "Side", from: "side", outline: doorPane, wide: .016 },
  { name: "Side", from: "side", outline: rearPane, wide: .016 },
  { name: "Rear", from: "hatch", outline: panes.hatch, wide: .036 },
]
const wipers = { L: [-.40, .40], R: [.06, .38] }
const base = x => onFace([[x, 1.082 - .12 * x * x], [x + 1e-4, 1.082 - .12 * x * x]], 1)[0]
const up = onFace([[1e-4, 1.085], [1e-4, 1.32]])
const extras = windows(hull, {
  front: panes.screen, rear: panes.hatch, screen: k => k ? last(up) : up[0], wipers,
  side: { points: [...doorPane, ...rearPane], opening: [.965, 1.305, -.50, 1.07], slopes: [-.12, .82, .72, .80], post: [.316, .408] },
})

/* ---------- painel ---------- */
const WHEEL = { at: [X, .885, -.235], tilt: -26, radius: .200, figure: LETTER, spokes: [186, 354], wide: .050, pad: [[-.100, .034, .016], [.100, .034, .016], [.086, -.046, .020], [-.086, -.046, .020]] }
const GEAR = [0, .405, -.185]
const DIALS = { at: [X, .893, FACE + .003], tilt: -2 }
function dashboard(out) {
  const at = (x, [z, y]) => [x, y, z - .030 * (x / .6) ** 2 * smooth((z + .72) / .2)]
  const face = (soup, x, y, z = 0) => soup.place(p => add(at(x + p[0], [FACE, y + p[1]]), [0, 0, p[2] + z]))
  // Almofada preta em cima, lata pintada na frente.
  fascia(out, {
    profile: [[-.640, 1.018], [-.585, 1.012], [-.500, .996], [-.462, .984], [-.452, .970], [-.458, .958], [FACE, .954], [FACE, .780], [-.486, .762], [-.56, .752]],
    radius: .010, half: .592, split: .955, at, hard: "pintura",
  })
  // Bandeja vazada embaixo, com o friso dela.
  out.black.join(roundedBox([1.14, .006, .10], .002, 1).place(p => add(p, [0, .742, -.545])))
  for (const y of [.944, .790]) out.chrome.join(face(roundedBox([.64, .0040, .005], .001, 1), .245, y, .002))

  // Os dois mostradores, cada um no seu furo da lata, com aro cromado.
  // Faixa de lata pintada embaixo do vidro da porta, por cima do forro.
  for (const s of [-1, 1]) out.pintura.grid(span(40, -.560, .345).map(z => [[.020, .066], [.030, .062], [.030, .010]].map(([d, h]) => { const y = BELT(z) + h, [x] = hull.at("side", [-z, y]); return [s * (x - d), y, z] }).sort((a, b) => s * (a[1] - b[1]))))
  const dial = frame(DIALS.at, DIALS.tilt)
  out.black.join(roundedBox([.332, .128, .012], .005, 2).place(p => dial(add(p, [0, 0, -.0075]))))
  const rim = corners([[-.168, -.066], [.168, -.066], [.168, .066], [-.168, .066]], .026, 12)
  out.chrome.join(tube(rim.map(([x, y]) => [x, y, .001]), .0048, 10, true).place(dial))
  for (const x of [-.066, .066]) out.chrome.join(lathe([[.0590, 0], [.0600, .007], [.0575, .010], [.0548, .007], [.0540, .001]], 48).place(([a, b, c]) => dial([x + a, b, c])))
  // Teclas de um lado e do outro, e o cinzeiro.
  for (const [x, y] of [[X - .205, .915], [X - .205, .855], [X + .200, .915], [X + .200, .855]]) {
    out.black.join(face(knob(.0135, .020), x, y))
    out.mark.join(face(roundedBox([.007, .0016, .002], .0006, 1), x, y, .0205))
  }
  // Alto-falante gradeado no meio e o rádio embaixo dele.
  out.black.join(face(roundedBox([.150, .070, .006], .004), .062, .906))
  for (const i of range(13, k => k)) out.chrome.join(face(roundedBox([.142, .0017, .005], .0006, 1), .062, .906 + (i - 6) * .0050, .003))
  out.chrome.join(face(roundedBox([.176, .050, .010], .004), .062, .832))
  out.gloss.join(face(roundedBox([.168, .042, .012], .003), .062, .832, .001))
  for (const x of [-.071, .071]) out.chrome.join(face(knob(.0110, .022), .062 + x, .832, .006))
  for (const i of range(5, k => k)) out.black.join(face(roundedBox([.0170, .0070, .010], .002, 1), .062 - .038 + i * .019, .8160, .006))
  // Porta-luvas de tampa preta, com o puxador e o nome em relevo.
  out.panel.join(face(roundedBox([.300, .128, .012], .012, 3), .375, .867, .001))
  out.chrome.join(face(knob(.0140, .016), .375, .815, .006))
  for (let i = 0; i < 6; i++) out.chrome.join(face(roundedBox([.0040, .018, .003], .001, 1).place(([x, y, z]) => [x + y * .28, y, z]), .440 + i * .011, .905, .008))
  out.chrome.join(face(roundedBox([.074, .0024, .003], .001, 1), .464, .891, .008))
  // Alça do carona.
  out.black.join(tube([[.27, .975, -.455], [.285, .986, -.425], [.465, .984, -.432], [.480, .973, -.468]], .0085, 10))

  const column = frame(WHEEL.at, WHEEL.tilt)
  out.black.join(lathe([[.030, -.24], [.034, -.10], [.040, -.052], [0, -.050]], 28).place(column))
  out.black.join(tube([[-.03, .008, -.075], [-.10, .020, -.070], [-.165, .034, -.055]], t => lerp(.0052, .0085, t), 8).place(column))
  // Túnel com a alavanca do aquecimento, e a roldana do ar entre os bancos.
  tunnel(out, { gear: GEAR, from: -.215, to: -.155, wide: .11, end: .95 })
  for (const s of [-1, 1]) {
    out.chrome.join(tube([[s * .062, .405, .165], [s * .062, .450, .145], [s * .062, .492, .115]], .0042, 8))
    out.alert.join(roundedBox([.018, .030, .012], .005).place(p => add(p, [s * .062, .500, .110])))
  }
}

const plan = {
  regions, panes: glass, wipers, dashboard, extras: { ...extras, dash: "#ffe9b8", cloth: "ribbed" }, onScreen: base,
  eye: EYE, wheel: WHEEL, gear: GEAR, lever: 1.35, handbrake: [0, .440, .16], inner: [0, 1.268, -.130], stalk: [0, 1.332, -.300], visor: -.150, lamp: .38,
  cluster: { at: frame(DIALS.at, DIALS.tilt)([0, 0, 0]), tilt: DIALS.tilt },
  radio: { at: [.062, .8395, FACE + .0078], tilt: 0 },
  mirror: { at: [.812, 1.015, -.455], size: [.060, .046], root: [.625, .945, -.520], material: "chrome", round: .95, arm: "chrome", thick: [.008, .010] },
  hood: [-.60, .78, -.62],
  doors: { belt: low, cards: [[-.585, .360, "door"], [.360, 1.16, "side"]], post: .362, floor: .262, slim: .076 },
  seats: { x: X, drop: -.040, slide: .02, bolster: [.020, .030], headrest: "pad", width: .46 },
  rear: { z: .56, drop: -.010, width: 1.04, shelf: [.880, 1.03, 1.20, .010], slim: .14 },
  spots: { copo: [-.030, 1.095, -.520], pillar: [-.520, 1.020, -.46], trio: [.250, 1.020, -.500] },
  colors: { dash: "#17181a", panel: "#1c1d1f", lining: "#cfc7b4", trim: "#141517", fabric: "#26272a", insert: "#2e2f33", vinyl: "#202124", carpet: "#1a1a1b", alert: "#c9c2b0" },
}

module.exports = folder => save("fuzue", hull, plan, outer.parts, folder)
