// Interior do Rolê Moleza 2.0: o bloco do motorista, alto e inteiro, que junta os
// mostradores e o meio do painel e acaba numa parede grossa do lado do carona,
// volante de raios caídos e bancos de veludo cinza. Referências no README.

const { lerp, smooth, add, sub, range, span, roundedBox, lathe, tube, bend, frame } = require("../hatch-v3/shapes.cjs")
const { corners, dense } = require("./skin.cjs")
const { stamped } = require("./details.cjs")
const { save, windows, boxVent, knob, tunnel, both, soupOf } = require("./interior.cjs")
const { ARROW } = require("./seta.cjs")
const outer = require("./moleza.cjs")

const { skin, belt, onScreen, side, loop, chain, lines } = outer
const X = -.33, EYE = [X, 1.160, .25]

/* ---------- casca ---------- */
const rev = path => [...path].reverse()
const { glassSide, glassTop, glassFoot, roofLine, aftTop, aftSide, aftFoot } = lines
const sash = side(span(34, 1.46, -.70).map(z => [z, belt(z) - .02]), .05)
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
const wipers = { L: [-.49, .58], R: [.06, .52] }
const base = x => onScreen([[x, .972], [x, .973]])[0]
const up = onScreen([[0, .972], [0, 1.25]])
const extras = windows(skin, {
  front: lines.shieldPane, rear: lines.aftPane, screen: k => k ? up[up.length - 1] : up[0], wipers,
  side: { points: [...lines.doorGlass, ...lines.vent, ...lines.rearPane], opening: [.868, 1.252, -.66, 1.19], slopes: [-.160, .765, .897, .946], post: [.456, .572] },
})

/* ---------- painel ---------- */
const WHEEL = {
  at: [X, .872, -.288], tilt: -23, radius: .190, figure: ARROW, spokes: [-9, 189, -50, 230], wide: .034,
  pad: [[-.112, -.006, .012], [0, .060, .03], [.112, -.006, .012], [.066, -.088, .016], [-.066, -.088, .016]],
}
const GEAR = [0, .445, -.13]
// A frente do bloco é um plano só, deitado para longe do motorista. Nele, `y` é a
// altura de verdade, para conferir com as fotos.
const FRONT = { at: [0, .80, -.462], tilt: -8 }
const plane = frame(FRONT.at, FRONT.tilt), face = (x, y, z = 0) => plane([x, y - .80, z])
const on = (soup, x, y, z = 0) => soup.place(p => plane(add(p, [x, y - .80, z])))

// Contorno fechado andado para dentro. Sentido horário, visto do motorista.
const inset = (path, k) => path.map((p, i) => {
  const a = path[(i + path.length - 1) % path.length], b = path[(i + 1) % path.length], l = Math.hypot(b[0] - a[0], b[1] - a[1])
  return [p[0] + (b[1] - a[1]) / l * k, p[1] - (b[0] - a[0]) / l * k]
})
const closed = (points, r, step = .012) => dense(corners(points, r, 7), step, true)
const BLOCK = closed([[-.655, .715], [-.655, .990, .035], [-.25, 1.011, .5], [.150, .996, .040], [.170, .86, .2], [.166, .72, .2], [.138, .604], [-.132, .604], [-.140, .715]], .012)
const box = (x, y, w, h, r) => closed([[x - w, y - h], [x - w, y + h], [x + w, y + h], [x + w, y - h]], r)
// Abertura dos mostradores, que estreita até o fundo.
const DIALS = box(X, .913, .186, .072, .018), SUNK = .062
const deeper = ([x, y]) => [X + (x - X) * .90, .908 + (y - .913) * .87]

function block(out) {
  // Pala que avança em cima e quase some embaixo.
  const lip = y => lerp(.012, .046, smooth((y - .74) / .22))
  const shell = t => BLOCK.map(([x, y]) => {
    const [, high, near] = face(x, y, lip(y) - .010)
    return [x, high - Math.max(0, high - .912) * .9 * (1 - smooth(t / .80)), lerp(-.78, near, t)]
  })
  const edge = (k, z) => inset(BLOCK, k).map(([x, y]) => face(x, y, lip(y) + z))
  out.dash.grid([...span(12, 0, 1).map(shell), edge(.003, -.003), edge(.010, 0), edge(.017, -.003), edge(.020, -.010), inset(BLOCK, .021).map(([x, y]) => face(x, y, -.004))], true)
  const plate = stamped({ outline: inset(BLOCK, .018).map(([x, y]) => [x, y - .80]), holes: [DIALS.map(([x, y]) => [x, y - .80])], rise: () => 0, step: .04, depth: .006, bevel: .001 })
  out.panel.join(soupOf(plate).place(plane))
  // Poço dos mostradores.
  const [near, far] = [DIALS.map(([x, y]) => face(x, y)), DIALS.map(deeper).map(([x, y]) => face(x, y, -SUNK))]
  out.black.grid([near, far], true)
  out.black.fan(far)
}

function dashboard(out) {
  const at = (x, [z, y]) => [x, y, z - .016 * (x / .7) ** 2 * smooth((z + .8) / .3)]
  const run = (from, to, profile, split) => {
    const line = bend(profile, .020), rows = span(Math.ceil((to - from) / .03), from, to).map(x => line.map(p => at(x, p)))
    const top = line.filter(([, y]) => y > split).length
    if (top) out.dash.grid(rows.map(r => r.slice(0, top)))
    out.panel.grid(rows.map(r => r.slice(Math.max(top - 1, 0))))
  }
  // Lado do carona: mais baixo e mais fundo, almofadado até a tampa do porta-luvas.
  // O mesmo perfil fecha o vão entre o bloco e a porta do motorista.
  const LOW = [[-.80, .922], [-.76, .912], [-.66, .908], [-.505, .902], [-.474, .880], [-.468, .818], [-.482, .806], [-.488, .688], [-.535, .600], [-.66, .55]]
  run(.120, .712, LOW, .812)
  run(-.712, -.640, LOW, .812)
  // Embaixo do bloco, o protetor dos joelhos.
  run(-.645, -.120, [[-.50, .760], [-.466, .735], [-.470, .665], [-.520, .590], [-.66, .55]], 9)
  block(out)
  out.panel.join(roundedBox([.475, .110, .020], .008).place(p => add(at(.428 + p[0], [-.488, .748 + p[1]]), [0, 0, p[2]])))
  out.black.join(roundedBox([.082, .026, .010], .005).place(p => add(at(.428 + p[0], [-.4755, .782 + p[1]]), [0, 0, p[2]])))
  out.chrome.join(knob(.0085, .010).place(p => add(at(.428, [-.472, .782]), p)))
  boxVent(out, p => add(at(.610 + p[0], [-.470, .853 + p[1]]), [0, 0, p[2]]), [.112, .052], 5)
  // Cabeceira do painel, rente à porta.
  out.dash.join(roundedBox([.030, .285, .090], .012, 3).place(p => add(at(.700, [-.500, .752]), p)))

  // Bloco: ar na ponta e no meio, por cima do rádio.
  const vent = (x, y, size, slats) => boxVent(out, p => plane(add(p, [x, y - .80, 0])), size, slats)
  vent(-.585, .938, [.080, .052], 5)
  for (const x of [-.050, .052]) vent(x, .938, [.090, .054], 5)
  // Farol no botão redondo e duas teclas embaixo dele.
  out.black.join(on(lathe([[.027, 0], [.0275, .004], [.025, .006], [.019, .006], [.017, .020], [0, .022]], 34), -.585, .866))
  out.mark.join(on(roundedBox([.0022, .012, .002], .0008, 1), -.585, .875, .0215))
  for (const y of [.806, .768]) {
    out.black.join(on(roundedBox([.074, .030, .012], .004), -.585, y, .002))
    out.mark.join(on(roundedBox([.012, .003, .002], .0008, 1), -.585, y + .005, .0088))
  }
  // Filetes que riscam o pé do bloco, dos dois lados da coluna.
  for (const y of [.742, .755]) out.black.join(on(roundedBox([.36, .003, .003], .001, 1), -.33, y, .001))

  out.gloss.join(on(roundedBox([.190, .058, .02], .003), 0, .866))
  for (const x of [-.078, .078]) out.chrome.join(on(knob(.0118, .024), x, .868))
  for (const i of range(6, k => k)) out.panel.join(on(roundedBox([.0165, .0075, .008], .002, 1), -.0475 + i * .019, .8465, .009))
  // Ar: três botões de girar numa régua preta.
  out.gloss.join(on(roundedBox([.204, .054, .010], .003), 0, .800))
  for (const x of [-.066, 0, .066]) {
    out.black.join(on(lathe([[.0205, .003], [.0200, .007], [.0155, .009], [.0145, .022], [0, .023]], 28), x, .799, .002))
    out.mark.join(on(roundedBox([.0022, .010, .002], .0008, 1), x, .806, .0250))
  }
  // Relógio, a tecla vermelha do pisca-alerta e o isqueiro.
  out.gloss.join(on(roundedBox([.070, .034, .010], .003), -.064, .744))
  out.black.join(on(roundedBox([.030, .034, .012], .004), .004, .744))
  out.alert.join(on(roundedBox([.022, .026, .010], .003), .004, .744, .006))
  out.black.join(on(roundedBox([.030, .034, .012], .004), .042, .744))
  out.mark.join(on(roundedBox([.010, .003, .002], .0008, 1), .042, .750, .0068))
  out.chrome.join(on(knob(.0105, .012), .084, .744))
  out.black.join(on(roundedBox([.196, .058, .012], .006), 0, .682, .001))
  out.panel.join(on(roundedBox([.050, .008, .010], .003, 2), 0, .700, .008))

  const column = frame(WHEEL.at, WHEEL.tilt)
  out.black.join(roundedBox([.088, .074, .17], .012, 3).place(p => column(add(p, [0, -.004, -.135]))))
  for (const s of [-1, 1]) out.black.join(tube([[s * .03, .01, -.085], [s * .1, .014, -.08], [s * .165, .022, -.065]], t => lerp(.0070, .0095, t), 8).place(column))

  // Console: nicho aberto na frente da alavanca, entre duas abas que descem.
  const tower = frame([0, .532, -.428], -12), slot = closed([[-.089, -.066], [-.089, .052], [.089, .052], [.089, -.066]], .008)
  out.panel.join(soupOf(stamped({ outline: closed([[-.125, -.090], [-.125, .085], [.125, .085], [.125, -.090]], .014), holes: [slot], rise: () => 0, step: .04, depth: .13, bevel: .003 })).place(tower))
  out.black.fan(slot.map(([x, y]) => tower([x, y, -.110])))
  out.panel.join(roundedBox([.176, .005, .100], .002, 1).place(p => tower(add(p, [0, .012, -.054]))))
  for (const s of [-1, 1]) out.panel.join(roundedBox([.024, .150, .060], .010, 3).place(p => tower(add(p, [s * .112, -.010, .020]))))
  tunnel(out, { gear: GEAR, from: -.44, to: .16, end: .98 })
  cards(out)
}
// Portas: puxador inclinado até o apoio de braço, segundo tecido embaixo e o
// refletor vermelho de quem abre a porta de noite.
function cards(out) {
  const handle = [[.672, .742, -.455], [.650, .716, -.425], [.640, .630, -.335], [.642, .552, -.262], [.656, .524, -.205]]
  out.dash.join(both(tube(bend(handle, .05, 6), .0155, 12)))
  out.insert.join(both(roundedBox([.010, .088, .34], .004).place(p => add(p, [.684, .452, .175]))))
  out.alert.join(both(roundedBox([.008, .034, .074], .002).place(p => add(p, [.680, .345, .352]))))
}

const plan = {
  regions, panes, wipers, dashboard, extras: { ...extras, dash: "#bfe6c4", cloth: "ribbed" }, onScreen: base,
  eye: EYE, wheel: WHEEL, gear: GEAR, handbrake: [.02, .455, .2], inner: [0, 1.228, -.125], stalk: [0, 1.284, -.262], visor: -.095,
  cluster: { at: face(X, .908, -SUNK + .002), tilt: FRONT.tilt },
  radio: { at: face(0, .8725, .0108), tilt: FRONT.tilt },
  mirror: { at: [.846, .916, -.530], size: [.072, .050], root: [.738, .872, -.610], material: "pintura", round: .30, thick: [.026, .032] },
  hood: [-.735, .62, -.80],
  doors: { belt: z => belt(z) + .006, cards: [[-.74, .445, "door"], [.47, 1.33, "side"]], post: .49, floor: .250 },
  seats: { x: X, drop: -.030, bolster: [.032, .046], headrest: "pad", width: .51 },
  rear: { z: .62, drop: -.040, width: 1.20, shelf: [.930, 1.13, 1.50, .012] },
  spots: { copo: [.050, 1.058, -.560], pillar: [-.575, 1.020, -.480], trio: [.345, .948, -.535] },
  colors: { dash: "#222327", panel: "#292a2e", lining: "#9a978f", trim: "#18191b", fabric: "#53555d", insert: "#4e5058", vinyl: "#35363c", carpet: "#1a1b1d", alert: "#b3181c" },
}

module.exports = folder => save("moleza", skin, plan, outer.parts, folder)
