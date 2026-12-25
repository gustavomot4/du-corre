// Interior do Rolê Topázio Seis: tudo preto, painel largo e reto com a almofada em
// cima, dois mostradores redondos e fundos, volante de três raios de metal furado e
// console no chão. Referências no README.

const { lerp, smooth, add, range, span, roundedBox, lathe, tube, frame } = require("../hatch-v3/shapes.cjs")
const { save, windows, fascia, binnacle, boxVent, knob, tunnel } = require("./interior.cjs")
const { ARROW } = require("./seta.cjs")
const outer = require("./topazio.cjs")

const { skin, belt, onScreen, side, loop, chain, lines } = outer
const X = -.36, EYE = [X, 1.140, .285]
const STACK = { at: [0, .650, -.408], tilt: -9 }
const stack = frame(STACK.at, STACK.tilt)

/* ---------- casca ---------- */
const rev = path => [...path].reverse()
const { glassSide, glassTop, glassFoot, roofLine, aftTop, aftSide, aftFoot } = lines
const sash = side(span(32, 1.66, -.520).map(z => [z, belt(z) - .02]), .05)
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
const wipers = { L: [-.50, .55], R: [.06, .50] }
const base = x => onScreen([[x, .952], [x, .953]])[0]
const up = onScreen([[0, .952], [0, 1.2]])
const extras = windows(skin, {
  front: lines.shieldPane, rear: lines.aftPane, screen: k => k ? up[up.length - 1] : up[0], wipers,
  side: { points: [...lines.doorGlass, ...lines.vent, ...lines.rearPane], opening: [.925, 1.240, -.46, 1.10], slopes: [-.115, 1.20, .94, .85], post: [.526, .592] },
})

/* ---------- painel ---------- */
const WHEEL = { at: [X, .868, -.262], tilt: -22, radius: .198, figure: ARROW, spokes: [-6, 186, 270], wide: .040, pad: [.092, .080], drill: 3 }
const GEAR = [0, .470, -.075]
function dashboard(out) {
  const at = (x, [z, y]) => [x, y, z - .010 * (x / .7) ** 2 * smooth((z + .8) / .3)]
  fascia(out, {
    profile: [[-.72, .912], [-.66, .900], [-.60, .896], [-.436, .892], [-.404, .872], [-.402, .838], [-.424, .822], [-.424, .650], [-.49, .565], [-.62, .52]],
    radius: .016, half: .715, split: .828, at,
  })
  // Filetes cromados de porta a porta: um embaixo da almofada, outro no pé.
  for (const y of [.812, .668]) out.chrome.join(roundedBox([.62, .0035, .004], .001, 1).place(p => add(at(.390 + p[0], [-.4235, y + p[1]]), [0, 0, p[2]])))
  binnacle(out, { x: X, y: .858, z: -.408, back: -.65, wide: .232, high: .140, square: 4.4, lean: .012, thick: .955 })
  // Botões de puxar, redondos e cromados: faróis de um lado, limpador do outro.
  for (const [x, y] of [[X - .272, .782], [X - .272, .738], [X + .262, .782], [X + .262, .738]]) out.chrome.join(knob(.0125, .026).place(p => add(at(x, [-.422, y]), p)))
  // Ar nas pontas e duas saídas no meio, por cima do rádio.
  for (const x of [-.054, .054]) boxVent(out, p => add(at(x, [-.422, .786]), p), [.094, .042], 4)
  for (const x of [-.655, .655]) boxVent(out, p => add(at(x, [-.422, .775]), p), [.066, .050], 5)
  // Porta-luvas largo, com a faixa preta brilhante e o nome da versão em relevo.
  out.panel.join(roundedBox([.42, .118, .020], .008).place(p => add(at(.390 + p[0], [-.424, .738 + p[1]]), [0, 0, p[2]])))
  out.gloss.join(roundedBox([.40, .034, .006], .002, 1).place(p => add(at(.390 + p[0], [-.4125, .770 + p[1]]), [0, 0, p[2]])))
  out.chrome.join(knob(.0125, .012).place(p => add(at(.390, [-.414, .722]), p)))
  for (let i = 0; i < 6; i++) out.chrome.join(roundedBox([.0032, .016, .003], .001, 1).place(([x, y, z]) => add(at(.500 + i * .009 + x + y * .25, [-.4095, .770 + y]), [0, 0, z])))

  const column = frame(WHEEL.at, WHEEL.tilt)
  out.black.join(lathe([[.040, -.21], [.044, -.10], [.040, -.052], [0, -.050]], 30).place(p => column(add(p, [0, 0, 0]))))
  for (const s of [-1, 1]) out.chrome.join(tube([[s * .03, .01, -.085], [s * .1, .014, -.08], [s * .165, .022, -.065]], t => lerp(.0050, .0062, t), 8).place(column))

  // No meio: rádio de dois botões, ar em alavancas e cinzeiro.
  const put = (soup, x, y, z = 0) => soup.place(p => stack(add(p, [x, y, z])))
  out.panel.join(put(roundedBox([.236, .30, .12], .010, 3), 0, -.040, -.060))
  out.gloss.join(put(roundedBox([.196, .058, .02], .003), 0, .058))
  out.chrome.join(put(roundedBox([.204, .066, .012], .003), 0, .058, -.002))
  for (const x of [-.080, .080]) out.chrome.join(put(knob(.0130, .026), x, .060))
  for (const i of range(5, k => k)) out.black.join(put(roundedBox([.0190, .0095, .010], .002, 1), -.044 + i * .022, .0385, .009))
  out.gloss.join(put(roundedBox([.204, .054, .010], .003), 0, -.020))
  for (const [y, x] of [[-.008, -.046], [-.032, .038]]) {
    out.black.join(put(roundedBox([.158, .005, .003], .001, 1), 0, y, .006))
    out.chrome.join(put(roundedBox([.010, .016, .020], .003), x, y, .013))
  }
  out.black.join(put(roundedBox([.130, .046, .012], .005), 0, -.088, .002))
  out.chrome.join(put(roundedBox([.040, .005, .006], .002, 1), 0, -.072, .010))
  tunnel(out, { gear: GEAR, from: -.38, to: .20, end: 1.00 })
  // Console baixo em volta da alavanca, com o relógio redondo na frente.
  out.panel.join(roundedBox([.168, .070, .44], .016, 3).place(p => add(p, [0, .418, -.035])))
  const dial = frame([0, .492, -.232], -38)
  out.black.join(lathe([[.044, -.07], [.046, .002], [.042, .008], [.038, .004]], 34).place(dial))
  out.chrome.join(lathe([[.0385, .003], [.0365, .006], [.0345, .003]], 34).place(dial))
  out.gloss.join(lathe([[.035, .001], [0, .001]], 30).place(dial))
  for (let i = 0; i < 12; i++) out.mark.join(roundedBox([i % 3 ? .0014 : .0026, .006, .0012], .0004, 1).place(([x, y, z]) => {
    const a = i / 12 * Math.PI * 2, h = y + .0275
    return dial([x * Math.cos(a) + h * Math.sin(a), h * Math.cos(a) - x * Math.sin(a), z + .002])
  }))
  for (const [a, long] of [[.9, .017], [-1.05, .024]]) out.mark.join(roundedBox([.0022, long, .0012], .0004, 1).place(([x, y, z]) => {
    const h = y + long / 2
    return dial([x * Math.cos(a) + h * Math.sin(a), h * Math.cos(a) - x * Math.sin(a), z + .003])
  }))
}

const plan = {
  regions, panes, wipers, dashboard, extras: { ...extras, dash: "#cfe3c8", cloth: "ribbed" }, onScreen: base,
  eye: EYE, wheel: WHEEL, gear: GEAR, handbrake: [.115, .440, .22], inner: [0, 1.222, -.105], stalk: [0, 1.276, -.200], visor: -.055,
  cluster: { at: [X, .927, -.520], tilt: -10 },
  radio: { at: stack([0, .0640, .0108]), tilt: STACK.tilt },
  mirror: { at: [.880, .965, -.430], size: [.074, .056], root: [.775, .915, -.470], material: "chrome", round: .85 },
  hood: [-.645, .62, -.60],
  doors: { belt: z => belt(z) + .004, cards: [[-.72, .550, "door"], [.560, 1.24, "side"]], post: .552, floor: .262 },
  seats: { x: X, drop: -.045, slide: .03, bolster: [.024, .034], headrest: "pad", width: .52 },
  rear: { z: .66, drop: -.050, width: 1.20, shelf: [.935, 1.16, 1.70, .012] },
  spots: { copo: [-.055, .944, -.520], pillar: [-.585, .985, -.42], trio: [.110, .930, -.475] },
  colors: { dash: "#17181a", panel: "#1c1d20", lining: "#2b2b2d", trim: "#151618", fabric: "#1b1b1d", insert: "#232326", vinyl: "#19191b", carpet: "#161617", alert: "#b3181c" },
}

module.exports = folder => save("topazio", skin, plan, outer.parts, folder)
