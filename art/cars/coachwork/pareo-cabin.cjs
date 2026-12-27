// Interior do Xodó Páreo Fogo: painel redondo que desce em onda do capelinho, miolo
// prata com o rádio em cima e duas saídas de ar em leque, e bancos azuis.
// Referências no README.

const { lerp, smooth, add, range, span, roundedBox, lathe, tube, frame } = require("../hatch-v3/shapes.cjs")
const { save, windows, fascia, binnacle, boxVent, tunnel, soupOf } = require("./interior.cjs")
const { stamped } = require("./details.cjs")
const { corners, dense } = require("./skin.cjs")
const { HEART } = require("./xodo.cjs")
const outer = require("./pareo.cjs")

const { skin, onScreen, side, loop, chain, lines } = outer
const X = -.345, EYE = [X, 1.180, .25], BELT = .918
const STACK = { at: [0, .775, -.408], tilt: -10 }
const stack = frame(STACK.at, STACK.tilt)

/* ---------- casca ---------- */
const rev = path => [...path].reverse()
const { glassSide, glassTop, glassFoot, roofLine, roofRear, gateSide } = lines
const edge = [...gateSide, ...side([[1.512, .955], [1.512, .895]], .02)], tailEnd = edge[edge.length - 1]
const sash = side([[tailEnd[2] - .02, tailEnd[1] - .02], ...span(30, 1.44, -.68).map(z => [z, BELT - .02])], .05)
// O forro do lado passa um dedo da tampa, para o canto não mostrar o céu.
const brim = side(edge.map(([, y, z]) => [z + .012 + .012 * smooth((y - 1.02) / .06), y - .002]), 1)
const lidFoot = span(20, tailEnd[0], 0).slice(1).map(x => skin.at("rear", [x, tailEnd[1]]))
const regions = [
  { from: "screen", material: "panel", outline: loop(chain(rev(glassTop), rev(glassSide), rev(glassFoot))), holes: [lines.shieldPane] },
  { from: "top", material: "lining", outline: loop([...rev(glassTop), ...roofLine, ...roofRear.slice(1)]) },
  { from: "roofside", material: "panel", pair: true, outline: [...glassSide, ...roofLine, ...brim, ...sash], holes: [lines.doorGlass, lines.rearGlass] },
  { from: "hatch", material: "panel", outline: loop([...rev(roofRear), ...edge.slice(1), ...lidFoot]), holes: [lines.lidPane] },
]
const panes = [
  { name: "Front", from: "screen", outline: lines.shieldPane },
  { name: "Side", from: "side", outline: lines.doorGlass, wide: .014 },
  { name: "Side", from: "side", outline: lines.rearGlass, wide: .014 },
  { name: "Rear", from: "hatch", outline: lines.lidPane },
]
const wipers = { L: [-.54, .58], R: [.06, .52] }
const base = x => onScreen([[x, 1.030], [x, 1.031]])[0]
const up = onScreen([[0, 1.030], [0, 1.27]])
const extras = windows(skin, {
  front: lines.shieldPane, rear: lines.lidPane, screen: k => k ? up[up.length - 1] : up[0], wipers,
  side: { points: [...lines.doorGlass, ...lines.rearGlass], opening: [.930, 1.322, -.45, .965], slopes: [-.14, .62, .86, 1.20], post: [.170, .365] },
})

/* ---------- painel ---------- */
const WHEEL = { at: [X, .900, -.295], tilt: -24, radius: .187, figure: HEART, spokes: [-4, 184, 270], wide: .060, pad: [[-.070, .062, .040], [.070, .062, .040], [.052, -.062, .034], [-.052, -.062, .034]] }
const GEAR = [0, .455, -.16]
function dashboard(out) {
  const dip = (x, z) => .055 * smooth((.205 - Math.abs(x - X)) / .03) * smooth((-.470 - z) / .05) * smooth((z + .82) / .10)
  // A tampa desce em onda do capelinho para o lado do carona.
  const wave = x => .016 * smooth((x - X - .10) / .45)
  const at = (x, [z, y]) => [x, y - dip(x, z) - wave(x) * smooth((y - .80) / .10), z - .050 * Math.abs(x / .7) ** 2.4 * smooth((z + .8) / .3)]
  const on = (soup, x, y, z) => soup.place(p => add(at(x + p[0], [z, y + p[1]]), [0, 0, p[2]]))
  fascia(out, {
    profile: [[-.88, .990], [-.77, 1.000], [-.61, .982], [-.482, .940], [-.436, .885], [-.440, .820], [-.462, .790], [-.470, .660], [-.54, .575], [-.68, .530]],
    radius: .040, half: .715, split: .810, at,
  })
  binnacle(out, { x: X, y: .888, z: -.456, back: -.78, wide: .222, high: .176, square: 2.7, lean: .036, thick: .950 })
  for (const s of [-1, 1]) boxVent(out, p => add(at(s * .618 + p[0], [-.440, .872]), [0, p[1], p[2]]), [.090, .058], 5)
  // Tampa redonda do airbag do carona e o porta-luvas embaixo.
  out.panel.join(on(roundedBox([.330, .105, .030], .040, 5), .375, .860, -.436))
  out.panel.join(on(roundedBox([.400, .120, .022], .020, 4), .385, .712, -.466))
  out.black.join(on(roundedBox([.080, .018, .012], .006), .385, .756, -.453))
  // Regulagem do farol, ao lado do volante.
  out.black.join(on(roundedBox([.044, .060, .014], .010, 3), -.618, .795, -.452))
  out.mark.join(on(roundedBox([.012, .003, .002], .0008, 1), -.618, .806, -.4442))

  const column = frame(WHEEL.at, WHEEL.tilt)
  out.black.join(lathe([[.046, -.23], [.048, -.10], [.042, -.054], [0, -.050]], 30).place(column))
  for (const s of [-1, 1]) out.black.join(tube([[s * .03, .01, -.085], [s * .1, .012, -.08], [s * .168, .016, -.065]], t => lerp(.0065, .0105, t), 8).place(column))

  // Miolo prata: rádio, ar em leque com o pisca-alerta no meio, e três botões de girar.
  const put = (soup, x, y, z = 0) => soup.place(p => stack(add(p, [x, y, z])))
  const flat = (outline, high) => soupOf(stamped({ outline: dense(outline, .008, true), rise: () => high, depth: .012, step: .03, bevel: .002 }))
  out.silver.join(put(roundedBox([.222, .335, .13], .026, 5), 0, -.022, -.060))
  out.gloss.join(put(roundedBox([.186, .056, .012], .006), 0, .096, .001))
  for (const x of [-.076, .076]) out.black.join(put(lathe([[0, .012], [.010, .012], [.0115, .009], [.012, .001]], 24), x, .098, .006))
  for (const i of range(6, k => k)) out.panel.join(put(roundedBox([.0155, .0070, .008], .002, 1), -.045 + i * .018, .0765, .009))
  for (const i of range(4, k => k)) out.black.join(put(roundedBox([.0245, .0130, .008], .003, 2), -.0405 + i * .027, .0505, .005))
  for (const s of [-1, 1]) {
    const leaf = corners([[s * .096, .030, .016], [s * .036, .012, .010], [s * .014, -.036, .008], [s * .086, -.046, .018]], .006)
    out.black.join(flat(s > 0 ? [...leaf].reverse() : leaf, .008).place(p => stack(p)))
    for (const y of span(5, -.036, .022)) {
      const from = lerp(.020, .040, smooth((y + .036) / .058)), to = lerp(.082, .086, smooth((y + .036) / .058))
      out.panel.join(put(roundedBox([to - from, .0024, .010], .001, 1), s * (from + to) / 2, y + (y > .012 ? -.004 : 0), .008))
    }
  }
  out.alert.join(flat(corners([[-.026, .034], [.026, .034], [0, .004]], .005), .011).place(p => stack(p)).place(p => p))
  for (const x of [-.066, 0, .066]) {
    const big = x ? 1 : .82
    out.black.join(put(lathe([[.0275 * big, .000], [.0275 * big, .007], [.0215 * big, .009], [.0195 * big, .020], [0, .021]], 30), x, x ? -.096 : -.088, .004))
    out.mark.join(put(roundedBox([.0024, .012, .002], .0008, 1), x, (x ? -.096 : -.088) + .010, .0255))
  }
  out.panel.join(put(roundedBox([.130, .030, .014], .008, 3), 0, -.158, .000))
  tunnel(out, { gear: GEAR, from: -.40, to: .10 })
}

const plan = {
  regions, panes, wipers, dashboard, extras: { ...extras, dash: "#ffb35c" }, onScreen: base,
  eye: EYE, wheel: WHEEL, gear: GEAR, handbrake: [.02, .455, .2], inner: [0, 1.292, -.150], stalk: [0, 1.348, -.330], visor: -.115,
  cluster: { at: [X, .972, -.578], tilt: -12 },
  radio: { at: stack([0, .1010, .0078]), tilt: STACK.tilt },
  mirror: { at: [.868, .985, -.533], size: [.074, .046], root: [.722, .955, -.555], material: "trimOutside", round: .5 },
  hood: [-.72, .80, -.70],
  doors: { belt: () => BELT + .004, cards: [[-.69, .2235, "door"], [.2265, 1.1285, "door"], [1.1315, 1.40, "side"]], post: .225, floor: .26 },
  seats: { x: X, drop: -.020, bolster: [.030, .044], headrest: "pad", width: .50 },
  rear: { z: .62, drop: -.020, width: 1.18, shelf: [.945, 1.20, 1.54] },
  spots: { copo: [-.055, 1.010, -.640], pillar: [-.590, 1.060, -.50], trio: [.200, .990, -.600] },
  colors: { silver: "#83878c", dash: "#3a3d41", panel: "#45484d", lining: "#bcb9b1", trim: "#1d1e21", fabric: "#1f3f86", insert: "#2c4a94", vinyl: "#2c2e32", carpet: "#1b1c1e", alert: "#d8331f" },
}

module.exports = folder => save("pareo", skin, plan, outer.parts, folder)
