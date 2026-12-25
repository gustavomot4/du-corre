// Interior do Rolê Corça: painel escuro em cima e claro embaixo, com o console
// em forma de escudo, duas saídas de ar com o alerta no meio e três botões do ar.
// Referências no README.

const { lerp, smooth, add, range, span, roundedBox, lathe, tube, frame } = require("../hatch-v3/shapes.cjs")
const { save, windows, fascia, binnacle, boxVent, knob, tunnel } = require("./interior.cjs")
const { stamped, loose } = require("./details.cjs")
const { corners, dense, rails } = require("./skin.cjs")
const outer = require("./corca.cjs")

const { skin, belt, onScreen, side, loop, behind, lines } = outer
const X = -.355, EYE = [X, 1.190, .205]
const STACK = { at: [0, .800, -.468], tilt: -13 }
const stack = frame(STACK.at, STACK.tilt)

/* ---------- casca ---------- */
const rev = path => [...path].reverse()
// Por dentro o vidro aparece até mais perto da borda que por fora.
const shield = onScreen(corners([[-.505, 1.318], [-.22, 1.340], [.22, 1.340], [.505, 1.318], [.580, 1.19], [.628, 1.022], [-.628, 1.022], [-.580, 1.19]], .03))
const { glassSide, glassTop, glassFoot, roofFront, roofRear, lidShoulder, lidEdge } = lines
const tailEnd = lidEdge[lidEdge.length - 1]
const sash = side([[tailEnd[2] - .02, tailEnd[1]], ...span(30, 1.66, -.86).map(z => [z, belt(z) - .024 - .075 * smooth((z - 1.38) / .16)])], .05)
const lidFoot = skin.drape("hatch", behind(span(20, tailEnd[0], 0).map(x => [x, tailEnd[1]]))).slice(1)
const sidePanes = [lines.paneFront, lines.paneRear, lines.paneQuarter]
const regions = [
  { from: "screen", material: "panel", outline: loop([...rev(glassTop), ...rev(glassSide).slice(1), ...rev(glassFoot).slice(1)]), holes: [shield] },
  { from: "top", material: "lining", outline: loop([...rev(glassTop), ...roofFront, ...roofRear.slice(1)]) },
  { from: "roofside", material: "panel", pair: true, outline: [...glassSide, ...roofFront, ...lidShoulder.slice(1), ...lidEdge.slice(1), ...sash], holes: sidePanes },
  { from: "hatch", material: "panel", outline: loop([...rev(roofRear), ...lidShoulder.slice(1), ...lidEdge.slice(1), ...lidFoot]), holes: [lines.lidPane] },
]
const panes = [
  { name: "Front", from: "screen", outline: shield },
  ...sidePanes.map(outline => ({ name: "Side", from: "side", outline })),
  { name: "Rear", from: "hatch", outline: lines.lidPane },
]
const wipers = { L: [-.52, .64], R: [.06, .54] }
const base = x => onScreen([[x, 1.006], [x, 1.007]])[0]
const up = onScreen([[0, 1.006], [0, 1.24]])
const extras = windows(skin, {
  front: shield, rear: lines.lidPane, screen: k => k ? up[up.length - 1] : up[0], wipers,
  side: { points: sidePanes.flat(), opening: [.965, 1.352, -.55, 1.36], slopes: [-.13, .82, .87, .80], post: [.225, .355] },
})

/* ---------- painel ---------- */
const WHEEL = { at: [X, .925, -.365], tilt: -23, radius: .187, figure: outer.ARROW, spokes: [14, 166, 270], wide: .060, pad: [[-.100, .062, .035], [.100, .062, .035], [.092, -.020, .05], [.052, -.080, .035], [-.052, -.080, .035], [-.092, -.020, .05]] }
const GEAR = [0, .445, -.215]

function dashboard(out) {
  const at = (x, [z, y]) => {
    // Lá no fundo ele acompanha o pé do para-brisa, que volta nas pontas.
    const wide = Math.abs(x) / .735, deep = smooth((-z - .78) / .2), low = .034 * smooth((Math.abs(x) - .44) / .3) * (1 - deep)
    return [x, y - low * smooth((y - .6) / .3) + .006 * deep * wide, z + lerp(-.055 * smooth((z + .95) / .35), .135, deep) * wide * wide]
  }
  fascia(out, {
    profile: [[-1.00, .985], [-.94, .966], [-.84, .980], [-.62, .978], [-.515, .942], [-.474, .87], [-.480, .79], [-.505, .69], [-.565, .59], [-.70, .53]],
    radius: .05, half: .735, split: .782, at,
  })
  // Ressalto comprido no alto, do capelinho até a porta do passageiro.
  out.dash.join(tube(span(28, .05, .69).map(x => at(x, [-.565, .968])), .010, 8))
  binnacle(out, { x: X, y: .937, z: -.507, back: -.80, wide: .204, high: .146, square: 2.2, lean: .046 })
  for (const x of [-.640, .640]) boxVent(out, p => add(at(x, [-.470, .872]), [p[0], p[1], p[2] + .002]), [.066, .074])
  // Porta-luvas com a fresta em volta e o puxador oval.
  const front = (x, y) => at(x, [lerp(-.505, -.480, (y - .69) / .1), y])
  out.panel.join(roundedBox([.44, .150, .03], .012).place(([x, y, z]) => add(front(.415 + x, .700 + y), [0, 0, z + .001])))
  out.gloss.join(lathe([[.052, -.004], [.050, .004], [.040, .001], [0, -.006]], 36).place(([x, y, z]) => add(front(.300 + x, .722 + y * .44), [0, 0, z + .017])))
  out.gloss.join(tube(span(30, -.70, .70).map(x => add(at(x, [-.4795, .782]), [0, 0, .001])), .003, 6))

  const column = frame(WHEEL.at, WHEEL.tilt)
  out.panel.join(tube([[0, 0, -.045], [0, 0, -.11], [0, -.004, -.2]], t => lerp(.038, .054, t), 18).place(column))
  for (const s of [-1, 1]) out.black.join(tube([[s * .03, .01, -.075], [s * .1, .014, -.07], [s * .165, .022, -.055]], t => lerp(.0065, .009, t), 8).place(column))

  // Escudo do meio: largo e redondo em cima, estreito embaixo.
  const put = (soup, x, y, z = 0) => soup.place(p => stack(add(p, [x, y, z])))
  const crest = corners([[-.122, -.170, .035], [.122, -.170, .035], [.136, .02, .2], [.152, .115, .1], [.128, .205, .07], [-.128, .205, .07], [-.152, .115, .1], [-.136, .02, .2]], .03, 8)
  const outline = dense(crest, .012, true)
  const swell = (x, y) => .012 - .55 * x * x - .10 * Math.max(y - .10, 0)
  out.dash.join(put(loose(stamped({ outline, rise: swell, depth: .13, step: .03, bevel: .006 })), 0, 0))
  const seam = rails(crest, [-.0045], .012, true).map(([x, y]) => [x, y, swell(x, y) - .004])
  out.gloss.join(put(tube(seam, .0028, 6, true), 0, 0))
  // Porta-objetos no alto, com a boca em arco.
  out.black.join(put(roundedBox([.196, .046, .02], .020, 4), 0, .152, .001))
  out.dash.join(put(roundedBox([.180, .012, .022], .005), 0, .130, .003))
  for (const x of [-.0565, .0565]) boxVent(out, p => stack(add(p, [x, .078, .010])), [.082, .060])
  out.alert.join(put(roundedBox([.022, .066, .012], .004), 0, .078, .016))
  out.mark.join(put(lathe([[.0045, 0], [.0045, .001], [0, .001]], 3), 0, .078, .022))
  out.black.join(put(roundedBox([.196, .040, .018], .004), 0, .017, .004))
  out.panel.join(put(roundedBox([.190, .004, .014], .0015, 1), 0, -.0045, .010))
  out.gloss.join(put(roundedBox([.186, .056, .02], .004), 0, -.036, .006))
  for (const x of [-.076, .076]) out.black.join(put(knob(.0125, .026), x, -.030, .006))
  for (const i of range(6, k => k)) out.panel.join(put(roundedBox([.0165, .0075, .008], .002, 1), -.0475 + i * .019, -.0555, .015))
  for (const x of [-.068, 0, .068]) {
    out.black.join(put(knob(.0215, .022), x, -.112, .008))
    out.panel.join(put(roundedBox([.006, .037, .009], .003), x, -.112, .031))
    out.mark.join(put(roundedBox([.0026, .011, .002], .0008, 1), x, -.099, .0355))
  }
  tunnel(out, { gear: GEAR, from: -.43, to: .24 })
  for (const x of [-.05, .05]) out.black.join(roundedBox([.05, .012, .05], .004).place(p => add(p, [x, .455, -.33])))
  for (const z of [.0, .08]) out.black.join(lathe([[.034, .012], [.037, .014], [.037, .008], [.032, -.02], [0, -.02]], 24).place(([x, y, w]) => [x - .045, .445 + w, z + y]))
}

const plan = {
  regions, panes, wipers, dashboard, extras: { ...extras, dash: "#ff9e4d" }, onScreen: base,
  eye: EYE, wheel: WHEEL, gear: GEAR, handbrake: [.02, .455, .15], inner: [0, 1.306, -.225], stalk: [0, 1.350, -.335], visor: -.19,
  cluster: { at: [X, 1.000, -.625], tilt: -12 },
  radio: { at: stack([0, -.0295, .0168]), tilt: STACK.tilt },
  mirror: { at: [.892, .998, -.560], size: [.086, .056], root: [.735, .955, -.60], material: "trimOutside", round: .85 },
  hood: [-.90, .62, -1.07],
  doors: { belt: z => belt(z) - .004, cards: [[-.80, .27, "door"], [.27, 1.135, "door"], [1.135, 1.67, "side"]], post: .28, floor: .27 },
  seats: { x: X, drop: -.005, slide: -.055, headrest: "pad" },
  rear: { z: .72, width: 1.24, shelf: [.950, 1.37, 1.62, .03] },
  spots: { copo: [-.095, 1.028, -.625], pillar: [-.600, 1.078, -.545], trio: [0, 1.044, -.600] },
  colors: { dash: "#383c41", panel: "#62666c", lining: "#a9a69e", trim: "#26282c", fabric: "#474c54", insert: "#4b515c", vinyl: "#373a40" },
}

module.exports = folder => save("corca", skin, plan, outer.parts, folder)
