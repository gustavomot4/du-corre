// Interior do Xodó Dobro Trilha 1.8: painel alto de dois tons, com o miolo prateado, o rádio
// num bloco em cima, duas saídas de ar redondas com o pisca-alerta entre elas, três botões
// redondos de ar e o câmbio espetado no console do painel, na altura da mão. Na frente do
// carona, uma prateleira aberta com a alça prateada. Referências no README.

const { clamp, lerp, smooth, add, range, span, Soup, roundedBox, lathe, tube, bend, frame, turnX } = require("../hatch-v3/shapes.cjs")
const { save, windows, fascia, binnacle, roundVent, knob, both, soupOf } = require("./interior.cjs")
const { stamped } = require("./details.cjs")
const { Mesh, corners, dense } = require("./skin.cjs")
const { HEART } = require("./xodo.cjs")
const outer = require("./dobro.cjs")

const { skin, chin, onScreen, side, sideRing, loop, chain, T, lines } = outer
const rev = path => [...path].reverse()
const X = -.355, EYE = [X, 1.474, .085], FLOOR = .280, SLIM = -.072, SEAT = { drop: .200, slide: -.150 }
// A cintura sobe de um degrau só, na coluna entre as portas.
const belt = z => lerp(1.008, 1.128, smooth((z + .08) / .34))
const STACK = { at: [0, .990, -.498], tilt: -11 }
const stack = frame(STACK.at, STACK.tilt)

/* ---------- casca ---------- */
const { glassSide, glassTop, glassFoot, shieldPane, drip, roofDrop, shoulderDrop, roofRear, root, gateEdge, column, columnAt, edge, COPE } = lines
const LOW = 1.100
const cope = T.lay([T.x(edge(COPE), COPE), T.z(columnAt(COPE), COPE)])
const sash = side([...span(60, columnAt(LOW), -.900).map(z => [z, Math.min(LOW, belt(z) - .02)]), [-.905, 1.08], [-.908, 1.175]], .05)
const [HULL, LOFT, POST, TAIL] = outer.looks
const panesSide = [lines.paneFront, lines.paneA, lines.paneB, lines.paneQuarter].map(p => sideRing(p))
const regions = [
  { from: "screen", material: "panel", outline: loop(chain(rev(glassTop), rev(glassSide), rev(glassFoot))), holes: [shieldPane] },
  { from: LOFT, material: "lining", outline: loop(chain(rev(glassTop), [drip[0]], drip, roofDrop, roofRear)) },
  { from: HULL, material: "panel", pair: true, outline: chain(glassSide, drip, roofDrop, shoulderDrop, cope, rev(column(LOW, COPE)), sash, root).slice(0, -1), holes: panesSide },
  { from: POST, material: "panel", pair: true, outline: chain(column(LOW, COPE), rev(cope), rev(gateEdge(LOW, COPE)), T.lay([T.x(edge(LOW), LOW), T.z(columnAt(LOW), LOW)])).slice(0, -1) },
  { from: TAIL, material: "panel", outline: loop(chain(T.lay([[0, LOW], T.x(edge(LOW), LOW)]), gateEdge(LOW, COPE), rev(shoulderDrop), roofRear)), holes: lines.rearPanes },
]
const panes = [
  { name: "Front", from: "screen", outline: shieldPane },
  { name: "Side", from: "side", outline: panesSide[0], wide: .018 },
  { name: "Side", from: "side", outline: panesSide[1], wide: .012 },
  { name: "Side", from: "side", outline: panesSide[2], wide: .012 },
  { name: "Side", from: "side", outline: panesSide[3], wide: .016 },
  ...lines.rearPanes.map(outline => ({ name: "Rear", from: TAIL, outline, wide: .016 })),
]
const wipers = { L: [-.62, .58], R: [.04, .56] }
const base = x => onScreen([[x, 1.240 - .05 * x * x], [x, 1.241 - .05 * x * x]])[0]
const up = onScreen([[0, 1.240], [0, 1.66]])
const extras = windows(skin, {
  front: shieldPane, rear: lines.rearPanes.flat(), screen: k => k ? up[up.length - 1] : up[0], wipers,
  side: { points: panesSide.flat(), opening: [1.042, 1.690, -.705, 1.845], slopes: [-.40, 1.10, 1.9, 0], post: [.170, .320] },
})

/* ---------- painel ---------- */
const WHEEL = { at: [X, 1.060, -.440], tilt: -30, radius: .190, figure: HEART, spokes: [14, 166, 232, 308], wide: .050, pad: [[-.086, .046, .030], [.086, .046, .030], [.060, -.064, .030], [-.060, -.064, .030]] }
const GEAR = [0, .760, -.368], CLUSTER = { at: [X, 1.0780, -.650], tilt: -18 }, BRAKE = [0, .556, .090]
const END = .795
function dashboard(out) {
  // As pontas descem até a cintura da porta, para não aparecerem pelo vidro. Dentro do
  // capelinho o painel afunda.
  const dip = (x, z) => .142 * smooth((lerp(.150, .207, clamp((z + .76) / .15)) - Math.abs(x - X)) / .03) * smooth((-.530 - z) / .05) * smooth((z + .775) / .07)
  const at = (x, [z, y]) => {
    const t = Math.abs(x) / END, fall = smooth((Math.abs(x) - .700) / .095)
    return [x, y - dip(x, z) - .030 * t ** 2.4 * smooth((-.72 - z) / .22) - Math.max(0, y - 1.000) * .92 * fall, z + .095 * t ** 2.2 * smooth((-.86 - z) / .2) - .050 * t ** 2.4 * smooth((z + .8) / .3)]
  }
  const on = (soup, x, y, z) => soup.place(p => add(at(x + p[0], [z, y + p[1]]), [0, 0, p[2]]))
  const flat = (outline, high, depth = .012, holes = []) => soupOf(stamped({ outline: dense(outline, .008, true), holes, rise: () => high, depth, step: .03, bevel: .003 }))
  fascia(out, {
    profile: [[-1.085, 1.1740], [-.95, 1.1660], [-.72, 1.1480], [-.595, 1.122], [-.512, 1.078], [-.497, 1.022], [-.508, .962], [-.526, .936], [-.538, .810], [-.60, .700], [-.74, .640]],
    radius: .045, half: END, split: .950, at, columns: 130,
  })
  // Saia escura do pé do para-brisa até embaixo do painel, para os cantos não mostrarem a rua.
  const foot = [...rev(glassFoot).map(([x, y, z]) => [-x, y, z]), ...glassFoot.slice(1)]
  const skirt = [[.014, .010], [.120, .070]].map(([down, aft]) => foot.map(([x, y, z]) => [x * .985, y - down, z + aft]))
  out.panel.grid(skirt); out.panel.grid(rev(skirt))
  // Forro do canto, entre o painel e o pé da coluna, que esconde o para-lama.
  const corner = [0, .09, .30].map((down, i) => [add(root[0], [-.004, 0, .110]), ...root].map(([x, y, z]) => [x - .022 - i * .006, y - down + .004, z + .012]))
  for (const sheet of [corner, rev(corner)]) { const soup = new Soup(); soup.grid(sheet); out.panel.join(both(soup)) }
  // Capelinho largo e baixo, com a moldura prateada dos mostradores.
  const HOOD = { x: X, y: 1.008, z: -.516, wide: .228, high: .200 }
  binnacle(out, { ...HOOD, back: -1.02, square: 2.7, lean: .040, thick: .930 })
  const arch = (k, n = 44) => range(n + 1, i => { const a = Math.PI - i / n * Math.PI, c = Math.cos(a), s = Math.sin(a); return [X + Math.sign(c) * Math.abs(c) ** (2 / 2.7) * (HOOD.wide - k), HOOD.y + s ** (2 / 2.7) * (HOOD.high - k), HOOD.z - .034 * (1 - s) + .0035] })
  const ring = (k, lift) => arch(k).map(p => add(p, [0, 0, lift]))
  out.silver.grid([ring(.004, -.004), ring(.006, .0035), ring(.018, .0035), ring(.021, -.008)]); out.silver.grid(rev([ring(.004, -.004), ring(.006, .0035), ring(.018, .0035), ring(.021, -.008)]))
  const dials = frame(CLUSTER.at, CLUSTER.tilt)
  for (const s of [-1, 1]) out.silver.join(lathe([[.0592, -.006], [.0592, .0015], [.0575, .0032], [.0552, .0015], [.0552, -.004]], 52).place(p => dials(add(p, [s * .066, 0, 0]))))

  // Saídas de ar redondas com aro prateado: uma em cada ponta e duas no miolo.
  const vent = (place, r) => { roundVent(out, place, r); out.silver.join(lathe([[r * 1.13, -.004], [r * 1.26, .001], [r * 1.25, .0075], [r * 1.14, .0105], [r * 1.10, .004]], 44).place(place)) }
  for (const s of [-1, 1]) vent(p => add(at(s * .655 + p[0] * .98, [-.5000, 1.010 + p[1]]), [0, 0, p[2]]), .0400)
  // Alto-falante de furinhos embaixo delas.
  for (const s of [-1, 1]) for (const i of range(5, k => k)) for (const j of range(4, k => k)) out.black.join(on(lathe([[.0038, .0016], [0, .0016]], 8), s * (.660 + (i - 2) * .0135 + (j % 2) * .0067), .905 - j * .0115, -.5290))
  const light = p => add(at(-.655 + p[0], [-.5360, .842 + p[1]]), [0, 0, p[2]])
  out.black.join(lathe([[.0290, -.006], [.0285, .006], [.0235, .008], [.0215, .0180], [0, .0195]], 32).place(light))
  out.mark.join(roundedBox([.0022, .0130, .001], .0004, 1).place(p => light(add(p, [0, .012, .0198]))))

  // Lado do carona: a prateleira aberta, a alça prateada na frente dela e o porta-luvas.
  out.black.join(on(flat(corners([[-.205, -.030], [.205, -.030], [.205, .032], [-.205, .032]], .020, 6), .0016, .010), .385, 1.008, -.5000))
  const bar = [[.165, 1.018, -.507], [.178, 1.026, -.470], [.230, 1.031, -.452], [.385, 1.033, -.448], [.540, 1.030, -.456], [.592, 1.024, -.476], [.604, 1.016, -.514]]
  out.silver.join(tube(bar, .0105, 14))
  out.panel.join(on(roundedBox([.420, .118, .022], .020, 4), .385, .862, -.5320))
  out.black.join(on(roundedBox([.096, .022, .012], .007), .385, .905, -.5200))

  const column = frame(WHEEL.at, WHEEL.tilt)
  out.black.join(lathe([[.048, -.22], [.050, -.10], [.044, -.054], [0, -.050]], 30).place(column))
  for (const s of [-1, 1]) out.black.join(tube([[s * .03, .01, -.085], [s * .1, .012, -.08], [s * .172, .016, -.065]], t => lerp(.0065, .0105, t), 8).place(column))

  // Miolo: o bloco do rádio em cima, as duas saídas de ar com o botão vermelho no meio e os
  // três botões redondos do ar, tudo numa moldura prateada.
  const put = (soup, x, y, z = 0) => soup.place(p => stack(add(p, [x, y, z])))
  const face = corners([[-.122, .086, .020], [.122, .086, .020], [.128, .010, .06], [.108, -.118, .020], [-.108, -.118, .020], [-.128, .010, .06]], .03, 6)
  out.silver.join(put(flat(rev(face), .0070, .10), 0, 0))
  // O bloco do rádio sai do tampo, com a tampa arredondada por cima.
  const pod = corners([[-.112, .162, .030], [.112, .162, .030], [.120, .090, .008], [-.120, .090, .008]], .03, 7)
  out.dash.join(put(flat(rev(pod), .0140, .20), 0, 0))
  out.black.join(put(roundedBox([.188, .056, .012], .005, 2), 0, .1230, .0120))
  out.gloss.join(put(roundedBox([.110, .030, .006], .003, 2), .004, .1300, .0180))
  for (const i of range(6, k => k)) out.panel.join(put(roundedBox([.0150, .0085, .006], .002, 1), -.0400 + i * .0175, .1050, .0180))
  for (const s of [-1, 1]) { out.chrome.join(put(lathe([[.0120, 0], [.0120, .0050], [.0108, .0060]], 26), s * .0760 + .002, .1290, .0170)); out.black.join(put(lathe([[.0110, 0], [.0104, .0130], [.0090, .0140], [0, .0140]], 26), s * .0760 + .002, .1290, .0170)) }
  for (const s of [-1, 1]) vent(p => stack(add(p, [s * .0670, .0400, .0080])), .0360)
  out.alert.join(put(roundedBox([.0200, .0240, .012], .004, 2), 0, .0420, .0090))
  for (const [a, b] of [[[-.0050, -.0035], [.0050, -.0035]], [[.0050, -.0035], [0, .0050]], [[0, .0050], [-.0050, -.0035]]]) out.mark.join(tube([[a[0], a[1], 0], [b[0], b[1], 0]], .0007, 5).place(p => stack(add(p, [0, .0420, .0153]))))
  for (const x of [-.0680, 0, .0680]) {
    out.black.join(put(knob(.0235, .0200), x, -.0420, .0080))
    out.chrome.join(put(lathe([[.0262, .000], [.0266, .0030], [.0245, .0036]], 30), x, -.0420, .0075))
    out.mark.join(put(roundedBox([.0022, .0130, .001], .0004, 1), x, -.0320, .0283))
    for (const k of range(7, i => i)) { const a = (k - 3) * .62; out.mark.join(put(roundedBox([.0026, .0026, .001], .0004, 1), x + .0315 * Math.sin(a), -.0420 + .0315 * Math.cos(a), .0073)) }
  }
  for (const i of range(4, k => k)) out.black.join(put(roundedBox([.0380, .0160, .008], .003, 2), (i - 1.5) * .0440, -.0935, .0080))

  // Console do câmbio, que sai do painel e desce até o túnel.
  const nose = bend([[-.600, .830], [-.505, .826], [-.462, .760], [-.288, .758], [-.270, .722], [-.335, .600], [-.392, .470], [-.400, FLOOR]], .030, 6), rib = [-.094, -.090, -.080, 0, .080, .090, .094]
  const inset = x => smooth((Math.abs(x) - .078) / .016) * .010
  const rows = rib.map(x => nose.map(([z, y]) => [x, y - inset(x), z - inset(x)]))
  out.panel.grid(rows); for (const s of [0, rows.length - 1]) { const ringSide = [...rows[s], [rib[s], FLOOR, -.62]]; out.panel.fan(s ? ringSide : rev(ringSide)); out.panel.fan(s ? rev(ringSide) : ringSide) }
  out.silver.join(flat(corners([[-.074, -.084], [.074, -.084], [.074, .078], [-.074, .078]], .020, 6), .0040).place(p => add([p[0], p[2], -p[1]], [GEAR[0], .7585, GEAR[2]])))

  // Entre os bancos: caixa baixa com dois porta-copos e o freio de mão.
  out.panel.join(roundedBox([.172, .230, .560], .020, 4).place(p => add(p, [0, .434, .060])))
  for (const z of [-.160, .245]) {
    const cup = p => add([p[0], p[2], -p[1]], [0, .5490, z])
    out.black.join(lathe([[.0415, .000], [.0410, .006], [.0370, .006]], 32).place(cup)); out.gloss.join(lathe([[.0371, .004], [0, .003]], 28).place(cup))
  }
  // Os bancos vão no alto, em cima de caixas de lata, e o de trás em cima de um degrau.
  for (const s of [-1, 1]) out.black.join(roundedBox([.400, .330, .420], .018, 2).place(p => add(p, [s * X, .438, .040 + SEAT.slide])))
  out.carpet.join(roundedBox([1.300, .300, .430], .020, 2).place(p => add(p, [0, .430, .850])))

  // Forro das portas: maçaneta, puxador, botões do vidro e porta-trecos.
  for (const [from, to] of [[-.855, .165], [.190, 1.070]]) {
    const arm = (from + .16 + Math.min(to - .07, 1)) / 2 + .02, high = belt(arm) - .1, wide = p => [p[0] - SLIM, p[1], p[2]]
    out.silver.join(both(roundedBox([.010, .018, .070], .005, 2).place(p => wide(add(p, [.6860, high - .020, arm - .190])))))
    out.black.join(both(tube([[.676, high - .206, arm + .070], [.654, high - .150, arm + .084], [.653, high - .090, arm + .094], [.690, high - .040, arm + .100]], t => .0110 + .0030 * Math.sin(Math.PI * t), 12).place(wide)))
    out.black.join(both(roundedBox([.046, .010, .094], .004, 1).place(p => wide(add(p, [.672, high - .1935, arm - .100])))))
    for (const i of range(from < 0 ? 2 : 1, k => k)) out.panel.join(both(roundedBox([.016, .010, .026], .003, 1).place(p => wide(add(p, [.672, high - .1870, arm - .118 + i * .036])))))
    out.panel.join(both(roundedBox([.054, .110, (to - from) * .74], .016, 2).place(p => wide(add(p, [.684, .375, arm + .02])))))
  }
  // A grade preta de água entre o capô e o vidro: aqui vem inteira, e não recortada.
  out.trimOutside.join(soupOf(skin.panel(new Mesh(), { from: "top", outline: lines.cowl, gap: 0, bevel: 0, wall: false, sink: .006, step: .05 })))
}

const plan = {
  regions, panes, wipers, dashboard, extras: { ...extras, dash: "#ffc928", cloth: "ribbed" }, onScreen: base,
  eye: EYE, wheel: WHEEL, gear: GEAR, lever: .80, handbrake: BRAKE, inner: [0, 1.580, -.485], stalk: [0, 1.640, -.640], visor: -.470, lamp: .18,
  cluster: CLUSTER,
  radio: { at: stack([.004, .1300, .0218]), tilt: STACK.tilt },
  mirror: { at: [.950, 1.205, -.712], size: [.078, .114], root: [.826, 1.096, -.786], material: "pintura", round: .36, thick: [.017, .015] },
  hood: [-.90, .90, -1.40],
  doors: { belt, cards: [[-.855, .1700, "power"], [.1750, 1.0705, "power"], [1.0710, 1.845, "side"]], post: .245, floor: FLOOR, slim: SLIM },
  seats: { x: X, drop: SEAT.drop, slide: SEAT.slide, bolster: [.028, .040], headrest: "pad", width: .50 },
  rear: { z: .640, drop: .190, width: 1.300, shelf: [1.060, 1.290, 1.945, .050], slim: SLIM },
  bottle: [0, .022, -.170],
  spots: { copo: [-.045, 1.172, -.730], pillar: [-.680, 1.275, -.820], trio: [.300, 1.150, -.690] },
  colors: { silver: "#8b8f93", dash: "#2f3135", panel: "#4a4d52", lining: "#b5b3ac", trim: "#1a1b1e", fabric: "#34363b", insert: "#4a4d54", vinyl: "#2b2d31", carpet: "#1a1b1d", alert: "#d3231c" },
}

module.exports = folder => save("dobro", skin, plan, outer.parts, folder)
