// Interior do Rolê Seta: painel cinza de curva mole, saídas de ar redondas, três
// botões giratórios e o volante de três raios. Referências no README.

const { lerp, smooth, add, range, span, Soup, roundedBox, lathe, tube, frame, tiltX } = require("../hatch-v3/shapes.cjs")
const { save, windows, fascia, binnacle, roundVent, knob, tunnel } = require("./interior.cjs")
const outer = require("./seta.cjs")

const { skin, belt, screen, onScreen, side, loop, behind, lines } = outer
const X = -.35, EYE = [X, 1.172, .26]
const STACK = { at: [0, .70, -.418], tilt: -10 }
const stack = frame(STACK.at, STACK.tilt)

/* ---------- casca ---------- */
const rev = path => [...path].reverse()
// Por dentro o vidro aparece até mais perto da borda que por fora.
const { corners } = require("./skin.cjs")
const shield = onScreen(corners([[-.490, 1.276], [-.22, 1.300], [.22, 1.300], [.490, 1.276], [.565, 1.17], [.612, 1.012], [-.612, 1.012], [-.565, 1.17]], .03))
const { glassSide, glassTop, glassFoot, roofFront, roofRear, shoulderEnd, hatchSide } = lines
const tailEnd = hatchSide[hatchSide.length - 1]
const sash = side([[tailEnd[2] - .02, tailEnd[1]], ...span(30, 1.45, -.70).map(z => [z, Math.min(belt(z) - .02, z > 1.1 ? .965 : 2)])], .05)
const lidFoot = skin.drape("hatch", behind(span(20, tailEnd[0], 0).map(x => [x, tailEnd[1]]))).slice(1)
const regions = [
  { from: "screen", material: "panel", outline: loop([...rev(glassTop), ...rev(glassSide).slice(1), ...rev(glassFoot).slice(1)]), holes: [shield] },
  { from: "top", material: "lining", outline: loop([...rev(glassTop), ...roofFront, ...roofRear.slice(1)]) },
  { from: "roofside", material: "panel", pair: true, outline: [...glassSide, ...roofFront, ...shoulderEnd.slice(1), ...hatchSide.slice(1), ...sash], holes: [lines.windowGlass, lines.quarterGlass] },
  { from: "hatch", material: "panel", outline: loop([...rev(roofRear), ...shoulderEnd.slice(1), ...hatchSide.slice(1), ...lidFoot]), holes: [lines.lidInner] },
]
const panes = [
  { name: "Front", from: "screen", outline: shield },
  { name: "Side", from: "side", outline: lines.windowGlass },
  { name: "Side", from: "side", outline: lines.quarterGlass },
  { name: "Rear", from: "hatch", outline: lines.lidInner },
]
const wipers = { L: [-.50, .62], R: [.06, .52] }
const base = x => onScreen([[x, .992], [x, .993]])[0]
const up = onScreen([[0, .992], [0, 1.2]])
const extras = windows(skin, {
  front: shield, rear: lines.lidInner, screen: k => k ? up[up.length - 1] : up[0], wipers,
  side: { points: [...lines.windowGlass, ...lines.quarterGlass], opening: [.93, 1.335, -.52, 1.12], slopes: [0, .59, .70, .5], post: [.30, .51] },
})

/* ---------- painel ---------- */
function dashboard(out) {
  // Barriga macia que avança no meio, onde fica o console.
  const at = (x, [z, y]) => {
    const wide = Math.abs(x) / .735, low = .040 * smooth((Math.abs(x) - .44) / .3)
    const belly = .030 * (1 - smooth(Math.abs(x) / .34)) * smooth((.90 - y) / .1)
    return [x, y - low * smooth((y - .6) / .3), z + belly * .4 - .060 * wide * wide * smooth((z + .8) / .3)]
  }
  fascia(out, {
    profile: [[-.84, .975], [-.80, .950], [-.70, .960], [-.55, .955], [-.455, .915], [-.420, .85], [-.432, .77], [-.462, .67], [-.53, .58], [-.66, .53]],
    radius: .05, half: .735, split: .80, at,
  })
  binnacle(out, { x: X, y: .922, z: -.452, back: -.73, wide: .196, high: .140, square: 2.5, lean: .040 })
  // Saídas de ar das pontas, redondas e viradas para quem está sentado.
  for (const x of [-.632, -.062, .062, .632]) roundVent(out, p => add(at(x, [-.424, .868]), [p[0], p[1], p[2] + .004]), .043)
  // Porta-luvas com a fresta em volta e o puxador.
  const front = (x, y) => at(x, [lerp(-.462, -.432, (y - .67) / .1), y])
  out.panel.join(roundedBox([.43, .15, .03], .014).place(([x, y, z]) => add(front(.405 + x, .715 + y), [0, 0, z - .002])))
  out.gloss.join(roundedBox([.10, .022, .012], .006).place(([x, y, z]) => add(front(.405 + x, .765 + y), [0, 0, z + .014])))
  out.gloss.join(tube(span(30, -.70, .70).map(x => add(at(x, [-.4225, .800]), [0, 0, .001])), .003, 6))

  const column = frame(WHEEL.at, WHEEL.tilt)
  out.panel.join(tube([[0, 0, -.045], [0, 0, -.11], [0, -.004, -.2]], t => lerp(.038, .054, t), 18).place(column))
  for (const s of [-1, 1]) out.black.join(tube([[s * .03, .01, -.075], [s * .1, .014, -.07], [s * .165, .022, -.055]], t => lerp(.0065, .009, t), 8).place(column))

  // Console: duas saídas redondas, rádio, três comandos do ar e teclas.
  const put = (soup, x, y, z = 0) => soup.place(p => stack(add(p, [x, y, z])))
  out.panel.join(put(roundedBox([.262, .34, .15], .03, 4), 0, -.045, -.075))
  out.gloss.join(put(roundedBox([.186, .056, .02], .004), 0, .062))
  for (const x of [-.076, .076]) out.black.join(put(knob(.0125, .026), x, .068))
  for (const i of range(6, k => k)) out.panel.join(put(roundedBox([.0165, .0075, .008], .002, 1), -.0475 + i * .019, .0425, .009))
  out.dash.join(put(roundedBox([.24, .074, .012], .02, 4), 0, -.028))
  for (const x of [-.078, 0, .078]) {
    out.black.join(put(knob(.0245, .024), x, -.028))
    out.panel.join(put(roundedBox([.0065, .042, .010], .003), x, -.028, .024))
    out.mark.join(put(roundedBox([.0028, .012, .002], .0008, 1), x, -.0135, .0295))
  }
  for (const [i, key] of ["black", "alert", "black"].entries()) out[key].join(put(roundedBox([.046, .021, .012], .006), -.056 + i * .056, -.092, .003))
  out.black.join(put(roundedBox([.16, .05, .01], .008), 0, -.150, .001))
  tunnel(out, { gear: GEAR, from: -.40, to: .28 })
  for (const z of [.05, .13]) out.black.join(lathe([[.034, .012], [.037, .014], [.037, .008], [.032, -.02], [0, -.02]], 24).place(([x, y, w]) => [x - .045, .445 + w, z + y]))
}

const WHEEL = { at: [X, .912, -.31], tilt: -23, radius: .184, figure: outer.ARROW, spokes: [8, 172, 270], wide: .052, pad: [.165, .125] }
const GEAR = [0, .445, -.17]
const plan = {
  regions, panes, wipers, dashboard, extras: { ...extras, dash: "#ff9e4d" }, onScreen: base,
  eye: EYE, wheel: WHEEL, gear: GEAR, handbrake: [.02, .455, .2], inner: [0, 1.272, -.11], stalk: [0, 1.318, -.215], visor: -.10,
  cluster: { at: [X, .984, -.570], tilt: -12 },
  radio: { at: stack([0, .0685, .0108]), tilt: STACK.tilt },
  mirror: { at: [.822, .992, -.548], size: [.084, .055], root: [.705, .932, -.60], material: "trimOutside", round: .85 },
  hood: [-.82, .62],
  doors: { belt: z => belt(z) - .004, cards: [[-.78, .405, "door"], [.42, 1.43, "side"]], post: .43, floor: .27 },
  seats: { x: X, drop: -.02, headrest: "pad" },
  rear: { z: .70, width: 1.22, shelf: [.985, 1.33, 1.60] },
  spots: { copo: [-.088, 1.010, -.575], pillar: [-.592, 1.045, -.49], trio: [0, .996, -.53] },
  colors: { dash: "#3d4147", panel: "#6a6e74", lining: "#a9a69e", trim: "#2b2d31", fabric: "#4a4e56", insert: "#4a4e56", vinyl: "#3a3d42" },
}

module.exports = folder => save("seta", skin, plan, outer.parts, folder)
