// Interior do Folga Gole GTI: painel reto de prateleira, caixa de instrumentos
// com as teclas penduradas dos lados, volante de quatro botões e bancos de
// abas altas. Referências no README.

const { lerp, smooth, add, range, span, Soup, roundedBox, lathe, tube, bend, frame } = require("../hatch-v3/shapes.cjs")
const { vent } = require("../hatch-v3/cabin.cjs")
const { save, windows, fascia, binnacle, knob, tunnel } = require("./interior.cjs")
const { LETTER } = require("./folga.cjs")
const outer = require("./gole.cjs")

const { skin, belt, screen, onScreen, side, loop, chain, lines } = outer
const X = -.34, EYE = [X, 1.160, .25]
const STACK = { at: [0, .672, -.440], tilt: -7 }
const stack = frame(STACK.at, STACK.tilt)

/* ---------- casca ---------- */
const rev = path => [...path].reverse()
const { glassSide, glassTop, glassFoot, roofLine, roofRear, hatchSide } = lines
const cut = hatchSide.findIndex(p => p[1] < .99), edge = hatchSide.slice(0, cut + 1), tailEnd = edge[edge.length - 1]
const sash = side([[tailEnd[2] - .02, tailEnd[1] - .02], ...span(30, 1.5, -.72).map(z => [z, belt(z) - .02])], .05)
const lidFoot = span(20, tailEnd[0], 0).slice(1).map(x => skin.at("rear", [x, tailEnd[1]]))
const regions = [
  { from: "screen", material: "panel", outline: loop(chain(rev(glassTop), rev(glassSide), rev(glassFoot))), holes: [lines.shieldPane] },
  { from: "top", material: "lining", outline: loop([...rev(glassTop), ...roofLine, ...roofRear.slice(1)]) },
  { from: "roofside", material: "panel", pair: true, outline: [...glassSide, ...roofLine, ...edge, ...sash], holes: [lines.doorGlass, lines.vent, lines.rearPane] },
  { from: "hatch", material: "panel", outline: loop([...rev(roofRear), ...edge, ...lidFoot]), holes: [lines.lidPane] },
]
const panes = [
  { name: "Front", from: "screen", outline: lines.shieldPane },
  { name: "Side", from: "side", outline: lines.doorGlass, wide: .013 },
  { name: "Side", from: "side", outline: lines.vent, wide: .013 },
  { name: "Side", from: "side", outline: lines.rearPane },
  { name: "Rear", from: "hatch", outline: lines.lidPane },
]
const wipers = { L: [-.50, .60], R: [.06, .52] }
const base = x => onScreen([[x, .980], [x, .981]])[0]
const up = onScreen([[0, .980], [0, 1.2]])
const extras = windows(skin, {
  front: lines.shieldPane, rear: lines.lidPane, screen: k => k ? up[up.length - 1] : up[0], wipers,
  side: { points: [...lines.doorGlass, ...lines.vent, ...lines.rearPane], opening: [.95, 1.292, -.65, 1.40], slopes: [-.165, .72, .985, .59], post: [.352, .572] },
})

/* ---------- painel ---------- */
const WHEEL = { at: [X, .893, -.30], tilt: -22, radius: .186, figure: LETTER, spokes: [-10, 190, -52, 232], wide: .040, pad: [.150, .100], buttons: true }
const GEAR = [0, .445, -.16]
function dashboard(out) {
  const at = (x, [z, y]) => [x, y, z - .018 * (x / .7) ** 2 * smooth((z + .8) / .3)]
  // Prateleira do lado do carona: o perfil recua embaixo da tampa.
  fascia(out, {
    profile: [[-.80, .965], [-.775, .925], [-.72, .915], [-.475, .910], [-.452, .895], [-.450, .800], [-.468, .785], [-.470, .660], [-.52, .575], [-.66, .53]],
    radius: .014, half: .715, split: .792, at,
  })
  // Friso vermelho da versão, de porta a porta.
  out.alert.join(roundedBox([.62, .0035, .004], .001, 1).place(p => add(at(.385 + p[0], [-.449, .806 + p[1]]), [0, 0, p[2]])))
  binnacle(out, { x: X, y: .898, z: -.468, back: -.72, wide: .205, high: .138, square: 8, lean: .012, thick: .965 })
  // Teclas satélite: duas caixas penduradas nas pontas do capelinho.
  for (const s of [-1, 1]) {
    out.dash.join(roundedBox([.058, .112, .10], .008, 3).place(p => add(p, [X + s * .232, .948, -.502])))
    for (const [i, y] of span(3, .986, .912).entries()) {
      out.black.join(roundedBox([.046, .0205, .012], .003).place(p => add(p, [X + s * .232, y, -.450])))
      out[i === 0 && s > 0 ? "alert" : "mark"].join(roundedBox([.010, .003, .002], .0008, 1).place(p => add(p, [X + s * .232, y + .003, -.4432])))
    }
  }
  vent(out, p => add(at(-.620, [-.451, .850]), p), .125, .062)
  vent(out, p => add(at(.620, [-.451, .850]), p), .125, .062)
  for (const x of [.045, .180]) vent(out, p => add(at(x, [-.451, .850]), p), .125, .062)
  // Prateleira aberta e porta-luvas.
  out.black.join(roundedBox([.40, .052, .012], .006).place(p => add(at(.40 + p[0], [-.4685, .752 + p[1]]), [0, 0, p[2]])))
  out.panel.join(roundedBox([.42, .010, .050], .004).place(p => add(at(.40 + p[0], [-.452, .722 + p[1]]), [0, 0, p[2]])))
  out.panel.join(roundedBox([.40, .100, .020], .006).place(p => add(at(.40 + p[0], [-.480, .662 + p[1]]), [0, 0, p[2]])))
  out.black.join(roundedBox([.060, .020, .012], .004).place(p => add(at(.40 + p[0], [-.466, .690 + p[1]]), [0, 0, p[2]])))

  const column = frame(WHEEL.at, WHEEL.tilt)
  out.black.join(roundedBox([.082, .070, .15], .012, 3).place(p => column(add(p, [0, -.004, -.125]))))
  for (const s of [-1, 1]) out.black.join(tube([[s * .03, .01, -.085], [s * .1, .014, -.08], [s * .165, .022, -.065]], t => lerp(.0065, .009, t), 8).place(column))

  // Console: rádio, comandos deslizantes do ar, isqueiro e cinzeiro.
  const put = (soup, x, y, z = 0) => soup.place(p => stack(add(p, [x, y, z])))
  out.panel.join(put(roundedBox([.236, .33, .14], .010, 3), 0, -.035, -.070))
  out.gloss.join(put(roundedBox([.186, .056, .02], .003), 0, .078))
  for (const x of [-.076, .076]) out.chrome.join(put(knob(.0118, .024), x, .080))
  for (const i of range(6, k => k)) out.panel.join(put(roundedBox([.0165, .0075, .008], .002, 1), -.0475 + i * .019, .0585, .009))
  out.gloss.join(put(roundedBox([.200, .070, .010], .003), 0, .002))
  for (const [y, x] of [[.018, -.045], [-.014, .040]]) {
    out.black.join(put(roundedBox([.150, .006, .003], .001, 1), 0, y, .006))
    out.black.join(put(roundedBox([.011, .020, .020], .003), x, y, .013))
    out.mark.join(put(roundedBox([.0022, .013, .002], .0008, 1), x, y, .0235))
  }
  out.black.join(put(roundedBox([.110, .042, .012], .005), -.030, -.068, .002))
  out.chrome.join(put(knob(.0105, .012), .070, -.068))
  out.black.join(put(roundedBox([.18, .070, .008], .005), 0, -.140, .001))
  tunnel(out, { gear: GEAR, from: -.42, to: .16 })
}

const plan = {
  regions, panes, wipers, dashboard, extras: { ...extras, dash: "#ff3b24" }, onScreen: base,
  eye: EYE, wheel: WHEEL, gear: GEAR, handbrake: [.02, .455, .2], inner: [0, 1.232, -.12], stalk: [0, 1.285, -.300], visor: -.12,
  cluster: { at: [X, .960, -.578], tilt: -11 },
  radio: { at: stack([0, .0845, .0108]), tilt: STACK.tilt },
  mirror: { at: [.822, .957, -.515], size: [.070, .054], root: [.705, .940, -.60], material: "pintura", round: .35 },
  hood: [-.80, .62],
  doors: { belt: z => belt(z) + .006, cards: [[-.78, .425, "door"], [.44, 1.37, "side"]], post: .46, floor: .26 },
  seats: { x: X, drop: -.035, bolster: [.060, .085], headrest: "frame", width: .51 },
  rear: { z: .64, drop: -.035, width: 1.20, shelf: [.965, 1.27, 1.725] },
  spots: { copo: [-.055, .978, -.575], pillar: [-.585, 1.020, -.50], trio: [.110, .960, -.53] },
  colors: { dash: "#1f2124", panel: "#26282c", lining: "#b0aca2", trim: "#1b1c1f", fabric: "#2f3238", insert: "#2f3238", vinyl: "#1f2023", carpet: "#1a1b1d", alert: "#b3181c" },
}

module.exports = folder => save("gole", skin, plan, outer.parts, folder)
