// Interior do Toca Coroa 2.0: o painel preto alto e reto, com a faixa prateada que corre de
// uma saída de ar à outra, a tela na placa preta do meio, o relógio digital ao lado das
// saídas, o ar de dois botões cromados e os bancos de couro claro. Referências no README.

const { lerp, smooth, add, span, Soup, roundedBox, lathe, tube, frame } = require("../hatch-v3/shapes.cjs")
const { save, windows, fascia, binnacle, boxVent, tunnel, both, soupOf } = require("./interior.cjs")
const { stamped } = require("./details.cjs")
const { Mesh, corners, dense } = require("./skin.cjs")
const { BURROW } = require("./toca.cjs")
const outer = require("./coroa.cjs")

const { skin, belt, onScreen, side, loop, chain, lines } = outer
const X = -.365, EYE = [X, 1.165, .262]
const STACK = { at: [0, .765, -.440], tilt: -10 }
const stack = frame(STACK.at, STACK.tilt)

/* ---------- casca ---------- */
const rev = path => [...path].reverse()
const { glassSide, glassTop, glassFoot, roofLine, aftTop, aftSide, aftFoot } = lines
const sash = side(span(40, 1.79, -1.03).map(z => [z, Math.min(belt(z), 1.104 - .08 * Math.max(0, z - 1.26)) - .02]), .05)
const regions = [
  { from: "screen", material: "panel", outline: loop(chain(rev(glassTop), rev(glassSide), rev(glassFoot))), holes: [lines.shieldPane] },
  { from: "top", material: "lining", outline: loop([...rev(glassTop), ...roofLine, ...aftTop]) },
  { from: "hatch", material: "panel", outline: loop(chain(rev(aftTop), aftSide, aftFoot)), holes: [lines.aftPane] },
]
// As colunas são claras como o teto, mas ficam no lugar quando a dieta tira o forro.
const pillars = out => out.lining.join(both(soupOf(skin.panel(new Mesh(), {
  from: "roofside", outline: [...glassSide, ...roofLine, ...aftSide, ...sash], holes: [lines.doorGlass, lines.rearGlass, lines.quarterGlass],
  gap: 0, bevel: 0, wall: false, turn: 14, sink: .02, step: .06,
}))))
const panes = [
  { name: "Front", from: "screen", outline: lines.shieldPane },
  { name: "Side", from: "side", outline: lines.doorGlass, wide: .013 },
  { name: "Side", from: "side", outline: lines.rearGlass, wide: .012 },
  { name: "Side", from: "side", outline: lines.quarterGlass, wide: .010 },
  { name: "Rear", from: "hatch", outline: lines.aftPane },
]
const wipers = { L: [-.62, .62], R: [.06, .52] }
const base = x => onScreen([[x, 1.012], [x, 1.013]])[0]
const up = onScreen([[0, 1.012], [0, 1.28]])
const extras = windows(skin, {
  front: lines.shieldPane, rear: lines.aftPane, screen: k => k ? up[up.length - 1] : up[0], wipers,
  side: { points: [...lines.doorGlass, ...lines.rearGlass], opening: [.940, 1.342, -.71, 1.17], slopes: [-.05, .36, .90, .70], post: [.120, .310] },
})

/* ---------- painel ---------- */
const WHEEL = { at: [X, .900, -.285], tilt: -24, radius: .186, figure: BURROW, spokes: [2, 178, 258, 282], wide: .044, pad: [[-.066, .052, .040], [.066, .052, .040], [.052, -.050, .040], [-.052, -.050, .040]] }
const GEAR = [0, .470, -.185]
function dashboard(out) {
  pillars(out)
  // Alto e reto de ponta a ponta. Em frente aos mostradores ele afunda, e no fundo acompanha o pé do vidro.
  const dip = (x, z) => .070 * smooth((.190 - Math.abs(x - X)) / .03) * smooth((-.482 - z) / .05) * smooth((z + .76) / .10)
  const at = (x, [z, y]) => [x, y - dip(x, z) + .002 * (x / .72) ** 2 * smooth((-.95 - z) / .2) - .012 * smooth((Math.abs(x) - .45) / .25) * smooth((y - .84) / .08) * smooth((z + 1.08) / .2), z + .100 * (x / .72) ** 2 * smooth((-.90 - z) / .25) - .075 * Math.abs(x / .72) ** 2.4 * smooth((z + .85) / .35)]
  const on = (soup, x, y, z) => soup.place(p => add(at(x + p[0], [z, y + p[1]]), [0, 0, p[2]]))
  const flat = (outline, high, depth = .012) => soupOf(stamped({ outline: dense(outline, .008, true), rise: () => high, depth, step: .03, bevel: .003 }))
  fascia(out, {
    profile: [[-1.172, .9775], [-1.05, .983], [-.90, .984], [-.72, .976], [-.58, .956], [-.490, .926], [-.455, .886], [-.452, .800], [-.478, .775], [-.486, .655], [-.56, .570], [-.72, .530]],
    radius: .034, half: .742, split: .800, at,
  })
  // A costura que corre no topo macio, e a faixa prateada de porta a porta, com as saídas nas pontas.
  const run = (into, a, b, section) => into.grid(span(Math.ceil((b - a) / .02), a, b).map(x => section.map(([y, d]) => at(x, [-.452 + d, y]))))
  out.silver.join(both((() => { const soup = new Soup(); run(soup, .128, .742, [[.846, -.004], [.846, .006], [.843, .009], [.801, .009], [.798, .006], [.798, -.004]]); return soup })()))
  out.black.join(both((() => { const soup = new Soup(); run(soup, .128, .742, [[.852, .002], [.8465, .003]]); run(soup, .128, .742, [[.7975, .003], [.791, .001]]); return soup })()))
  for (const s of [-1, 1]) {
    out.silver.join(on(roundedBox([.138, .096, .020], .020, 4), s * .630, .836, -.448))
    boxVent(out, p => add(at(s * .630 + p[0], [-.4375, .836]), [0, p[1], p[2]]), [.104, .064], 5)
  }

  // Capelinho largo dos dois mostradores, com o aro cromado de cada um.
  binnacle(out, { x: X, y: .884, z: -.478, back: -.78, wide: .200, high: .168, square: 2.9, lean: .036, thick: .950 })
  const column = frame(WHEEL.at, WHEEL.tilt), face = frame([X, .9585, -.5835], -12)
  for (const s of [-1, 1]) out.chrome.join(lathe([[.0560, -.002], [.0572, .004], [.0552, .0052], [.0545, .001]], 44).place(p => face(add(p, [s * .066, 0, .002]))))
  out.black.join(lathe([[.046, -.22], [.048, -.10], [.042, -.054], [0, -.050]], 30).place(column))
  for (const s of [-1, 1]) out.black.join(tube([[s * .03, .01, -.085], [s * .1, .012, -.08], [s * .168, .016, -.065]], t => lerp(.0065, .0105, t), 8).place(column))
  // O V prateado do raio de baixo e as teclas dos raios do lado giram com o volante: ficam no aro.

  // Tampa do airbag, porta-luvas e os comandos à esquerda do volante.
  out.dash.join(on(roundedBox([.360, .050, .012], .018, 4), .410, .902, -.470))
  out.panel.join(on(roundedBox([.430, .118, .022], .022, 4), .395, .706, -.484))
  out.black.join(on(roundedBox([.090, .020, .012], .007), .395, .746, -.471))
  for (const [i, x] of [-.655, -.620, -.585].entries()) out.black.join(on(roundedBox([.030, .024, .010], .004, 2), x, .742 - i * .001, -.474))

  // Miolo: uma torre só, com as duas saídas em cima, a tela e o ar embaixo.
  const put = (soup, x, y, z = 0) => soup.place(p => stack(add(p, [x, y, z])))
  const tower = corners([[-.136, .158, .018], [.136, .158, .018], [.134, .030, .04], [.112, -.172, .026], [-.112, -.172, .026], [-.134, .030, .04]], .03, 6)
  out.panel.join(put(flat(rev(tower), .006, .14), 0, 0))
  for (const x of [-.070, .046]) boxVent(out, p => stack(add(p, [x, .118, .004])), [.106, .050], 4)
  // Relógio digital azul, à direita das saídas.
  out.gloss.join(put(roundedBox([.030, .046, .008], .004, 2), .119, .118, .006))
  for (const [x, tall] of [[-.0085, 1], [-.0035, 1], [.0035, 1], [.0085, 1]]) for (const s of [-1, 1]) out.blue.join(put(roundedBox([.0010, .0040 * tall, .001], .0003, 1), .119 + x, .118 + s * .0026, .0103))
  out.blue.join(put(roundedBox([.0010, .0010, .001], .0003, 1), .119, .1195, .0103)); out.blue.join(put(roundedBox([.0010, .0010, .001], .0003, 1), .119, .1165, .0103))

  // Tela de seis polegadas na placa preta brilhante, com dois botões e as teclas do lado.
  const plate = corners([[-.124, .084, .010], [.124, .084, .010], [.120, -.030, .016], [-.120, -.030, .016]], .02, 5)
  out.gloss.join(put(flat(rev(plate), .0095), 0, 0))
  out.black.join(put(roundedBox([.146, .086, .004], .004, 2), 0, .030, .0095))
  out.blue.join(put(roundedBox([.138, .078, .001], .0005, 1), 0, .030, .0117))
  out.gloss.join(put(roundedBox([.138, .050, .001], .0005, 1), 0, .016, .0124))
  for (const x of [-.045, 0, .045]) out.silver.join(put(roundedBox([.036, .010, .001], .0005, 1), x, .000, .0130))
  for (const s of [-1, 1]) {
    for (const y of [.066, .048, .030, .012]) out.black.join(put(roundedBox([.026, .013, .005], .003, 2), s * .098, y, .0100))
    out.chrome.join(put(lathe([[.0120, 0], [.0120, .004], [.0108, .005]], 28), s * .098, -.012, .0095)); out.black.join(put(lathe([[.0106, 0], [.0100, .011], [0, .012]], 28), s * .098, -.012, .0095))
  }
  // Pisca-alerta à esquerda e o aviso do airbag à direita, embaixo da placa.
  out.alert.join(put(roundedBox([.030, .014, .006], .003, 2), -.086, -.050, .0065)); out.black.join(put(roundedBox([.030, .014, .006], .003, 2), .086, -.050, .0065))
  // Ar automático: visor azul entre dois botões de aro cromado.
  out.gloss.join(put(roundedBox([.098, .036, .006], .005, 2), 0, -.086, .0070))
  out.blue.join(put(roundedBox([.082, .021, .001], .0005, 1), 0, -.086, .0104))
  for (const s of [-1, 1]) {
    out.chrome.join(put(lathe([[.0260, 0], [.0255, .007], [.0225, .009]], 40), s * .081, -.092, .0055))
    out.black.join(put(lathe([[.0222, 0], [.0212, .018], [.0190, .020], [0, .020]], 40), s * .081, -.092, .0055))
    out.mark.join(put(roundedBox([.0018, .0090, .001], .0004, 1), s * .081, -.080, .0262))
  }
  for (const x of [-.038, -.013, .013, .038]) out.black.join(put(roundedBox([.022, .012, .006], .003, 2), x, -.119, .0060))
  out.black.join(put(roundedBox([.170, .030, .010], .008, 3), 0, -.149, .0035))

  // Console: a grade prateada da alavanca do automático, dois porta-copos e o apoio claro.
  tunnel(out, { from: -.47, to: .34, wide: .218 })
  out.silver.join(roundedBox([.136, .010, .190], .012, 3).place(p => add(p, [GEAR[0], .457, GEAR[2]])))
  out.gloss.join(roundedBox([.116, .010, .166], .008, 3).place(p => add(p, [GEAR[0], .4595, GEAR[2]])))
  // P, R, N e D marcados ao lado do trilho.
  for (const [i, z] of [-.060, -.022, .016, .054].entries()) out[i === 3 ? "mark" : "silver"].join(roundedBox([.0070, .0010, .0035], .0004, 1).place(p => add(p, [GEAR[0] - .048, .4650, GEAR[2] + z])))
  for (const z of [.005, .090]) {
    const cup = p => add([p[0], p[2], -p[1]], [.048, .455, z])
    out.chrome.join(lathe([[.0405, .000], [.0400, .005], [.0365, .005]], 32).place(cup)); out.gloss.join(lathe([[.0366, .004], [0, .003]], 28).place(cup))
  }
  out.vinyl.join(roundedBox([.176, .080, .250], .024, 4).place(p => add(p, [0, .520, .300])))
  // Puxador prateado curvo em cima de cada apoio das portas, com as pontas dentro do forro.
  for (const [a, b] of [[-.50, -.22], [.44, .72]]) out.silver.join(both(tube(span(14, 0, 1).map(t => [.696 - .034 * Math.sin(t * Math.PI) ** .6, lerp(.778, .800, t) + (a > 0 ? .040 : 0), lerp(a, b, t)]), .0065, 10)))
}

const plan = {
  regions, panes, wipers, dashboard, extras: { ...extras, dash: "#6fb4ff", cloth: "hide" }, onScreen: base,
  eye: EYE, wheel: WHEEL, gear: GEAR, lever: .80, handbrake: [-.072, .452, .150], inner: [0, 1.298, -.270], stalk: [0, 1.345, -.400], visor: -.275,
  cluster: { at: [X, .9585, -.5815], tilt: -12 },
  radio: { at: add(STACK.at, [0, .0560, .0035]), tilt: STACK.tilt },
  mirror: { at: [.922, 1.012, -.742], size: [.098, .060], root: [.785, .940, -.770], material: "pintura", arm: "pintura", round: .85, thick: [.036, .028] },
  hood: [-1.10, .72, -1.20],
  doors: { belt: z => belt(z) + .006, cards: [[-.890, .195, "door"], [.195, 1.262, "door"], [1.262, 1.50, "side"]], post: .222, floor: .235, slim: -.014 },
  seats: { x: X, drop: -.034, slide: .004, bolster: [.040, .060], headrest: "pad", width: .52 },
  rear: { z: .72, drop: -.030, width: 1.28, shelf: [1.040, 1.32, 1.80, .030], slim: -.014 },
  spots: { copo: [-.085, 1.000, -.560], pillar: [-.640, 1.045, -.660], trio: [.290, .962, -.600] },
  colors: { silver: "#9b9ea2", dash: "#1f2023", panel: "#2b2c2f", lining: "#aca79d", trim: "#1b1c1f", fabric: "#8d887e", insert: "#938e84", vinyl: "#918c82", carpet: "#1a1a1b", blue: "#3f86d8", alert: "#c8201c", stitch: "#8f897e" },
}

module.exports = folder => save("coroa", skin, plan, outer.parts, folder)
