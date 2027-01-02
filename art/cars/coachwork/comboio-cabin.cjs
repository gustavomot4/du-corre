// Interior do Folga Comboio: a cabine avançada, com o motorista em cima da roda da frente.
// Painel preto estreito com três relógios, volante grande e quase deitado, alavanca que sai
// do chão, freio de mão de puxar embaixo do painel, lata pintada à mostra e três fileiras de
// bancos. Referências em generated/carros/comboio/notas.md.

const { lerp, smooth, add, sub, scale, unit, cross, range, span, Soup, roundedBox, lathe, tube, bend, frame, turnX } = require("../hatch-v3/shapes.cjs")
const stock = require("../hatch-v3/cabin.cjs")
const cockpit = require("../hatch-v3/cockpit.cjs")
const strip = require("./strip.cjs")
const { save, windows, fascia, roundVent, knob, both } = require("./interior.cjs")
const { corners, dense } = require("./skin.cjs")
const { LETTER } = require("./folga.cjs")
const outer = require("./comboio.cjs")

const { hull, panes, onSide, onScreen, chain, rev, loop, box, lines, flank } = outer
const { brow, eave, hook, seam, noseView, tailView, HATCH, SCREEN } = lines
const X = -.420, FLOOR = .565, EYE = [X, 1.570, -.980], FACE = -1.840
const last = path => path[path.length - 1]

/* ---------- casca ---------- */
// Lata pintada de canto a canto, com a borracha dos vidros, e o forro claro no teto.
// Da linha do ombro para baixo a lata é lisa por dentro: folhas simples, e não o casco.
const LOWEST = 1.228, FRONT = -1.985
const post = onSide([[FRONT, LOWEST], [-1.958, 1.262], [-1.930, 1.290], [-1.875, 1.40], [-1.795, 1.60]])
const foot = (from, far, at) => [...hull.drape(from, span(40, 0, at[0]).slice(0, -1).map(x => [x, LOWEST, far(x, LOWEST)])), at]
const noseFoot = foot(noseView, outer.front, post[0])
const noseSide = [...post, eave[0]], footSide = onSide([[FRONT, LOWEST], [1.69, LOWEST]], .05)
const sternSide = onSide([[1.69, LOWEST], [1.69, 1.60]], .05)
const sternFoot = foot(tailView, outer.tail, sternSide[0])
const sides = [panes.Door, panes.Side1, panes.Side2, panes.Side3, panes.Side4]
const regions = [
  { from: noseView, material: "silver", outline: loop(chain(brow, rev(noseSide), rev(noseFoot))), holes: [panes.Front] },
  { from: "side", material: "silver", pair: true, outline: chain(noseSide, eave, rev(sternSide), rev(footSide)).slice(0, -1), holes: sides },
  { from: tailView, material: "silver", outline: loop(chain(rev(hook), rev(sternSide), rev(sternFoot))), holes: [panes.Rear, panes.Corner, outer.flipped(panes.Corner)] },
  { from: "top", material: "lining", outline: loop(chain(brow, eave, hook)) },
]
const glass = [
  { name: "Front", from: SCREEN, outline: panes.Front, wide: .026 },
  ...sides.map(outline => ({ name: "Side", from: "side", outline, wide: .020 })),
  { name: "Side", from: tailView, outline: panes.Corner, wide: .018 },
  { name: "Rear", from: HATCH, outline: panes.Rear, wide: .022 },
]
const wipers = { L: [-.400, .48], R: [.245, .46] }
const base = x => onScreen([[x, 1.300], [x, 1.301]], 1)[0]
const up = onScreen([[0, 1.300], [0, 1.60]])
const extras = windows(hull, {
  front: panes.Front, rear: panes.Rear, screen: k => k ? last(up) : up[0], wipers,
  side: { points: sides.flat(), opening: [1.310, 1.672, -1.815, 1.640], slopes: [-1.668, 2.20, 1.63, 2.0], post: [-.925, -.765] },
})

/* ---------- medidas da cabine ---------- */
const WHEEL = {
  at: [X, 1.205, -1.440], tilt: -48, radius: .205, figure: LETTER, spokes: [-3, 183], wide: .040,
  pad: [[-.088, .046, .012], [.088, .046, .012], [.080, -.058, .014], [-.080, -.058, .014]],
}
const GEAR = [.030, FLOOR + .002, -1.500], BRAKE = [-.130, .655, -1.600]
const DIALS = { at: [X, 1.172, FACE + .010], tilt: -6 }
const SEATS = { x: -X, drop: .375, slide: -1.250, width: .47 }
const BENCHES = 1.4201 // a largura que diz à biblioteca que os bancos de trás são os daqui
const WALL = -.800 // divisória atrás dos bancos da frente
// Caixas das rodas: a da frente leva o banco em cima e a de trás, a ponta do último banco.
const HUMPS = [{ z: [-1.560, -.840], x: .455, high: .745 }, { z: [.785, 1.625], x: .495, high: .785 }]

const inner = (y, z) => flank(y, z) - .024
const humpPath = ({ z: [a, b], high }) => bend([[a, FLOOR - .01], [a + .05, high], [b - .05, high], [b, FLOOR - .01]], .10, 6)
// Até onde a caixa de roda sobe em cada ponto do comprimento. Dali para baixo é lado de fora.
const humpAt = z => {
  for (const hump of HUMPS) {
    const path = humpPath(hump), i = path.findIndex(p => p[0] >= z)
    if (i > 0) return lerp(path[i - 1][1], path[i][1], (z - path[i - 1][0]) / (path[i][0] - path[i - 1][0]))
  }
  return FLOOR - .01
}
const at3 = (soup, p) => soup.place(q => add(q, p))
// Folha fina que acompanha a lateral, entre duas alturas, a `deep` da lata.
const sheet = (soup, [z0, z1], [y0, y1], deep) => {
  const ring = corners([[z0, y0], [z1, y0], [z1, y1], [z0, y1]], .03, 5), at = ([z, y], k) => [inner(y, z) - k, y, z]
  const mid = [(z0 + z1) / 2, (y0 + y1) / 2], pull = k => ring.map(p => p.map((v, i) => lerp(v, mid[i], k)))
  soup.grid([ring.map(p => at(p, 0)), ring.map(p => at(p, deep * .7)), pull(.012).map(p => at(p, deep))], true)
  const rows = span(5, 0, 1).map(t => pull(.012).map(p => at(p.map((v, i) => lerp(v, mid[i], t)), deep)))
  soup.grid(rows, true)
}

/* ---------- portas, divisória e carga ---------- */
const bins = out => Object.fromEntries(Object.keys(out).map(k => [k, new Soup()]))
const wall = (y, z, k = 0) => [inner(y, z) - .012 - k, y, z]
// Forro de vinil cinza das portas, com o apoio de braço, e os dois painéis do salão.
function cards(out) {
  const half = bins(out)
  sheet(half.vinyl, [-1.800, -.930], [.800, 1.205], .012)
  sheet(half.insert, [-1.700, -1.010], [.985, 1.150], .016)
  half.black.join(at3(roundedBox([.050, .044, .300], .018, 3), wall(.945, -1.220, .024)))
  sheet(half.vinyl, [-.740, .480], [.700, 1.200], .012)
  sheet(half.vinyl, [.560, 1.660], [.790, 1.200], .012)
  for (const k in half) out[k].join(both(half[k]))
}
function doors(out) {
  // Puxador e manivela ficam na lata da porta, com forro ou sem.
  const half = bins(out)
  const crank = wall(1.050, -1.600, .004)
  half.chrome.join(lathe([[.026, 0], [.024, .008], [.010, .016], [0, .017]], 24).place(([x, y, z]) => add([-z, y, x], crank)))
  half.chrome.join(tube([[-.014, 0, 0], [-.024, -.030, .045], [-.026, -.052, .090]], .0062, 8).place(p => add(p, crank)))
  half.black.join(lathe([[0, .036], [.0115, .034], [.013, .018], [.010, 0]], 16).place(([x, y, z]) => add([-.026 - z, y - .052, x + .090], crank)))
  const pull = wall(1.088, -1.050, .004)
  half.black.join(at3(roundedBox([.010, .052, .130], .005, 2), pull))
  half.chrome.join(at3(roundedBox([.012, .018, .096], .006, 2), add(pull, [-.012, .004, 0])))
  // Soleira da janela e a borracha que corre nela.
  half.trim.join(tube(span(16, -1.820, -.930).map(z => wall(1.268, z, -.008)), .0075, 8))
  // Caixas das rodas.
  for (const hump of HUMPS) {
    const path = humpPath(hump), { x, high } = hump
    half.rubber.grid(path.map(([z, y]) => [[x + .02 * (high - y), y], [lerp(x, .85, .5), y], [.852, y]].map(([p, q]) => [p, q, z])))
    half.rubber.grid(path.map(([z, y]) => [[x + .02 * (high - y), y, z], [x + .02 * (high - FLOOR), FLOOR - .01, z]]))
  }
  for (const k in half) out[k].join(both(half[k]))

  // A lata de baixo da linha do ombro: dos lados, na frente e atrás.
  const low = span(7, FLOOR - .01, LOWEST + .012), skirt = new Soup()
  const along = [...span(22, FRONT, 1.700), ...HUMPS.flatMap(h => humpPath(h).map(p => p[0]))].sort((a, b) => a - b)
  skirt.grid(along.map(z => low.map(v => { const y = Math.max(v, humpAt(z) - .010); return [inner(y, z), y, z] })))
  out.silver.join(both(skirt))
  for (const [far, k, at] of [[outer.front, .022, post[0]], [outer.tail, -.022, sternSide[0]]]) {
    const rim = y => Math.min(inner(y, at[2]), at[0]), x = (y, t) => Math.sin(t * Math.PI / 2) * rim(y)
    out.silver.grid(span(36, -1, 1).map(t => low.map(y => [x(y, t), y, Math.abs(t) > .999 ? at[2] : far(Math.abs(x(y, t)), y) + k])))
  }

  // Divisória de lata, com o volume do estepe atrás do banco do carona.
  const bulge = (x, y) => .105 * smooth((.335 - Math.hypot(x - .400, y - .905)) / .05)
  const hug = y => inner(Math.max(y, .6), WALL)
  out.silver.grid(span(26, FLOOR - .01, 1.245).map(y => span(46, -1, 1).map(t => [t * hug(y), y, WALL + bulge(t * hug(y), y)])))
  out.silver.join(roundedBox([1.66, .030, .034], .012, 3).place(p => add(p, [0, 1.245, WALL])))
  // Caixão de lata debaixo dos bancos da frente.
  for (const s of [-1, 1]) out.silver.join(roundedBox([.60, .225, .44], .020, 3).place(p => add(p, [s * .420, .665, -1.075])))
  out.silver.join(roundedBox([.30, .215, .42], .016, 3).place(p => add(p, [.020, .655, -1.065])))
}
// Degrau da tampa do motor, atrás do último banco. O tampo vem da biblioteca, como bagagito.
const DECK = [[1.270, FLOOR], [1.285, .955], [1.310, .975], [1.945, .975]]
const deck = (soup, path, by = 0) => soup.grid(path.map(([z, y]) => {
  const wide = Math.min(inner(y, Math.min(z, 1.60)), z > 1.85 ? .70 : .9), out = HUMPS[1].x + .008
  // Por fora da caixa de roda o degrau nasce em cima dela.
  return [-wide, -out, -out + .006, 0, out - .006, out, wide].map(x => [x, y + by + (y === FLOOR && Math.abs(x) >= out ? HUMPS[1].high - FLOOR - .012 : 0), z])
}))

/* ---------- bancos ---------- */
// Almofada simples, para os bancos que o motorista quase não vê: a caixa de vinil e o
// tecido estufado por cima dela.
const pad = (out, w, l, d, place) => {
  out.vinyl.join(roundedBox([w, d, l], .034, 3).place(([x, y, z]) => place([x, y + d / 2, z + l / 2])))
  out.insert.grid(span(14, -1, 1).map(u => span(14, -1, 1).map(v => {
    const edge = Math.min(1 - Math.abs(u) ** 8, 1 - Math.abs(v) ** 6), seam = .004 * Math.exp(-(((Math.abs(v * 2.5) % 1 - .5) / .12) ** 2))
    return place([u * w * .40, d - .004 + .014 * edge ** .5 - seam * edge, l / 2 + v * l * .44])
  })))
}
const bench = (out, { x, width, y, z, long = .46, tall = .56, heads = [], make = pad }) => {
  make(out, width, long, .13, ([u, h, v]) => [x + u, y + h + .03 * (1 - v / long), z + v])
  const lean = p => add(turnX(-72)(p), [x, y + .055, z + long - .03])
  make(out, width, tall, .085, lean)
  for (const u of heads) {
    out.vinyl.join(roundedBox([.25, .075, .15], .034, 3).place(p => lean(add(p, [u, .045, tall + .125]))))
    for (const s of [-.05, .05]) out.chrome.join(tube([[u + s, .042, tall - .02], [u + s, .042, tall + .07]], .006, 6).place(lean))
  }
}
const stitched = (out, w, l, d, place) => stock.cushion(out, w, l, d, .010, l > .5 ? 7 : 5, place)
// Tudo o que a dieta tira de uma vez: os bancos do salão e o pedaço do meio do banco do
// carona, os forros e a borracha do chão.
function furniture(out) {
  cards(out)
  deck(out.carpet, DECK.slice(0, 3))
  for (const [z0, z1, step] of [[-1.960, -1.300, .034], [-.700, .600, .050]]) {
    for (let z = z0; z < z1; z += step) out.rubber.join(roundedBox([z0 < -1 ? .90 : 1.05, .004, .010], .0018, 1).place(p => add(p, [0, FLOOR + .001, z])))
  }
  bench(out, { x: .035, width: .285, y: .775, z: -1.450, long: .50, tall: .50, make: stitched })
  // Salão: o banco do meio, com a passagem do lado da porta de carga, e o de trás, inteiro.
  bench(out, { x: -.170, width: 1.16, y: .775, z: -.060, heads: [-.36, .36] })
  out.black.join(roundedBox([1.06, .030, .40], .010, 2).place(p => add(p, [-.170, .758, .165])))
  for (const u of [-.66, .32]) for (const z of [.010, .320]) out.black.join(tube([[u, FLOOR, z], [u, .76, z]], .014, 8))
  bench(out, { x: 0, width: 1.42, y: .775, z: .800, heads: [-.44, .44] })
  out.silver.join(roundedBox([1.06, .205, .40], .012, 2).place(p => add(p, [0, .665, 1.030])))
}

/* ---------- painel ---------- */
function dashboard(out) {
  doors(out)
  // O topo vai até o vidro e faz a curva dele; a frente é quase reta.
  const at = (x, [z, y]) => [x, y, z + .150 * Math.abs(x / .76) ** 2.5 * smooth((-1.86 - z) / .22) - .012 * (x / .78) ** 2]
  const face = (soup, x, y, z = 0) => soup.place(p => add(at(x + p[0], [FACE, y + p[1]]), [0, 0, p[2] + z]))
  fascia(out, {
    profile: [[-2.100, 1.262], [-2.000, 1.272], [-1.900, 1.274], [-1.852, 1.268], [FACE + .006, 1.248], [FACE, 1.225], [FACE - .002, 1.085], [-1.868, 1.050], [-1.960, 1.036]],
    radius: .014, half: .806, split: 1.045, at, hard: "dash",
  })
  // Quadro dos três relógios: dois do jogo e, do lado deles, o do combustível.
  const dial = frame(DIALS.at, DIALS.tilt)
  out.panel.join(roundedBox([.500, .148, .020], .010, 3).place(p => dial(add(p, [.074, 0, -.0110]))))
  out.black.join(roundedBox([.318, .124, .012], .006, 2).place(p => dial(add(p, [0, 0, -.0066]))))
  for (const x of [-.066, .066]) out.black.join(lathe([[.0610, -.002], [.0618, .010], [.0590, .014], [.0556, .010], [.0546, .0010]], 48).place(([a, b, c]) => dial([x + a, b, c])))
  const fuel = p => dial(add(p, [.222, 0, 0]))
  out.black.join(lathe([[.0500, -.002], [.0506, .010], [.0480, .014], [.0452, .010], [.0444, .0016], [0, .0014]], 44).place(fuel))
  for (const [a, long] of [[150, .010], [120, .006], [90, .010], [60, .006], [30, .010]]) {
    const c = Math.cos(a * Math.PI / 180), s = Math.sin(a * Math.PI / 180)
    out.mark.join(roundedBox([long, .0020, .0010], .0004, 1).place(([x, y, z]) => fuel([c * (.0360 + x) - s * y, s * (.0360 + x) + c * y, .0024 + z])))
  }
  out.alert.join(tube([[0, 0, .0044], [-.014, .029, .0044]], .0012, 6).place(fuel))
  out.black.join(lathe([[.0060, 0], [.0055, .006], [0, .0066]], 16).place(fuel))
  // Alavancas corrediças do ar e teclas.
  out.panel.join(face(roundedBox([.118, .112, .012], .008, 2), -.050, 1.166, .002))
  for (const i of range(3, k => k)) {
    out.black.join(face(roundedBox([.092, .0065, .004], .002, 1), -.050, 1.198 - i * .032, .0080))
    out[i ? "mark" : "alert"].join(face(roundedBox([.010, .017, .014], .003, 1), -.078 + i * .026, 1.198 - i * .032, .0140))
  }
  // Rádio no meio, com a moldura e os dois botões, e o cinzeiro embaixo.
  out.panel.join(face(roundedBox([.212, .070, .014], .007, 2), .135, 1.182, .002))
  out.gloss.join(face(roundedBox([.186, .050, .016], .004, 2), .135, 1.182, .004))
  for (const s of [-1, 1]) out.chrome.join(face(knob(.0115, .022), .135 + s * .077, 1.182, .012))
  for (const i of range(5, k => k)) out.black.join(face(roundedBox([.0175, .0070, .008], .002, 1), .097 + i * .019, 1.1640, .0120))
  out.black.join(face(roundedBox([.110, .034, .014], .006, 2), .135, 1.112, .002))
  out.chrome.join(face(roundedBox([.040, .0055, .006], .002, 1), .135, 1.120, .010))
  out.alert.join(face(roundedBox([.022, .022, .014], .004, 2), .222, 1.112, .002))
  // Porta-luvas de tampa grande, com o trinco, e a alça do carona em cima.
  out.panel.join(face(roundedBox([.380, .136, .014], .014, 3), .458, 1.158, .001))
  out.black.join(face(knob(.0150, .014), .458, 1.112, .008))
  out.black.join(tube(bend([[.330, 1.262, -1.875], [.335, 1.300, -1.862], [.585, 1.300, -1.866], [.590, 1.262, -1.880]], .018), .0095, 10))
  // Ar redondo nas pontas.
  for (const s of [-1, 1]) roundVent(out, p => add(at(s * .722 + p[0], [FACE, 1.172 + p[1]]), [0, 0, p[2] + .008]), .040)

  // Coluna comprida até o chão, alavanca da seta e os pedais que sobem do assoalho.
  const column = frame(WHEEL.at, WHEEL.tilt)
  out.black.join(lathe([[.030, -.800], [.030, -.200], [.040, -.150], [.044, -.060], [0, -.052]], 28).place(column))
  out.black.join(lathe([[.075, -.780], [.070, -.740], [.034, -.700]], 28).place(column))
  out.black.join(tube([[-.03, .004, -.085], [-.10, .012, -.080], [-.185, .024, -.062]], t => lerp(.0052, .0085, t), 8).place(column))
  out.black.join(tube([[.03, .004, -.085], [.10, .012, -.080], [.165, .020, -.066]], t => lerp(.0052, .0080, t), 8).place(column))
  for (const x of [X - .135, X + .020]) {
    out.black.join(tube([[x, FLOOR - .01, -1.900], [x, .650, -1.868], [x, .735, -1.850]], .0085, 8))
    out.rubber.join(roundedBox([.066, .058, .014], .006, 2).place(p => add(turnX(-34)(p), [x, .742, -1.842])))
  }
  out.rubber.join(roundedBox([.056, .160, .012], .005, 2).place(p => add(turnX(-40)(p), [X + .165, .640, -1.868])))
  // Frente pintada por dentro, na frente do tapete em pé, e a guarnição embaixo do painel.
  out.silver.grid([[.700, -1.948], [.870, -1.972], [1.040, -1.985]].map(([y, z]) => span(12, -1, 1).map(t => [t * (inner(y, z) + .010), y, z])))
  out.rubber.join(roundedBox([1.64, .018, .040], .008, 2).place(p => add(p, [0, .700, -1.942])))
}

const plan = {
  regions, panes: glass, wipers, dashboard, extras: { ...extras, dash: "#ffe2a6" }, onScreen: base,
  eye: EYE, wheel: WHEEL, gear: GEAR, lever: 1.75, gaiter: "rubber", handbrake: BRAKE, inner: [0, 1.700, -1.640], stalk: [0, 1.792, -1.735], visor: -1.600, lamp: -.980,
  cluster: { at: frame(DIALS.at, DIALS.tilt)([0, 0, .0006]), tilt: DIALS.tilt },
  radio: { at: [.135, 1.1905, FACE + .0126], tilt: 0 },
  mirror: { at: [.985, 1.420, -1.715], size: [.074, .112], root: [.822, 1.262, -1.700], material: "trimOutside", round: .30, thick: [.011, .009] },
  hood: [-1.900, 1.190, -9],
  // Os forros são os daqui: os da biblioteca são altos demais para quem tem o chão a 56 cm.
  doors: { belt: () => 1.270, cards: [[-1.930, -1.9299, "bare"], [1.3000, 1.3001, "bare"]], post: -.880, floor: FLOOR, slim: -.130 },
  rear: { z: .580, width: BENCHES, shelf: [.975, 1.310, 1.945, 0], slim: -.130 },
  seats: { x: SEATS.x, drop: SEATS.drop, slide: SEATS.slide, bolster: [.018, .024], headrest: "pad", width: SEATS.width },
  spots: { copo: [-.150, 1.346, -1.930], pillar: [-.700, 1.440, -1.800], trio: [.130, 1.318, -1.890] },
  colors: {
    silver: "#d3d2ca", dash: "#1d1e20", panel: "#292a2d", lining: "#c9c6bb", trim: "#141517", fabric: "#6d7177", insert: "#7b7f86", vinyl: "#4b4f55", carpet: "#37383b",
    rubber: "#2a2b2d", alert: "#c8301f", leather: "#17181a",
  },
}

/* ---------- o que a dieta mostra ---------- */
// Assoalho de lata com nervuras, da frente até o degrau do motor, e a tampa nua dele.
function floorPan(out) {
  const edge = z => inner(.60, z) + .004, rib = (x, z) => .0075 * smooth(Math.sin(z * 58) * 1.4 + .2) * smooth((edge(z) - .13 - Math.abs(x)) / .03) * (z > -1.30 && z < -.84 ? 0 : 1)
  // Por baixo das caixas de roda não há chão.
  const rows = span(150, -1.960, 1.274).map(z => span(26, -1, 1).map(u => { const x = u * edge(z); return [x, FLOOR + .003 + rib(x, z), z] }))
  const under = ([x, , z]) => HUMPS.some(h => Math.abs(x) > h.x + .010 && z > h.z[0] + .010 && z < h.z[1] - .010)
  out.sheet.grid(rows, false, (i, j) => !(under(rows[i][j]) && under(rows[i][j + 1]) && under(rows[i + 1][j]) && under(rows[i + 1][j + 1])))
  deck(out.sheet, DECK, .002)
  for (const x of [-.44, -.15, .15, .44]) out.sheet.join(roundedBox([.050, .012, .50], .005, 1).place(p => add(p, [x, .980, 1.610])))
  // Manta asfáltica que não quis sair, chicote e as fitas que o seguram.
  for (const [x, z, w, d] of [[.34, -.42, .30, .34], [-.38, .12, .26, .22], [.20, .74, .34, .24]]) out.bitumen.grid(span(8, -d / 2, d / 2).map(c => span(8, -w / 2, w / 2).map(a => [x + a * (1 + .05 * Math.sin(c * 40)), FLOOR + .0125, z + c + .010 * Math.sin(a * 46)])))
  const run = span(30, -.74, 1.24).map(z => [-.500, FLOOR + .018, z])
  out.black.join(tube(run, .0075, 7))
  for (let i = 3; i < run.length; i += 6) out.mark.join(tube([add(run[i], [0, 0, -.006]), add(run[i], [0, 0, .006])], .0086, 8))
}
// Folha de fibra na porta, com rebites e a fita vermelha de puxar.
function doorSkins(out) {
  const half = bins(out), [z0, z1, y0, y1] = [-1.795, -.935, .790, 1.212]
  sheet(half.fibre, [z0, z1], [y0, y1], .014)
  for (const z of span(5, z0 + .035, z1 - .035)) for (const y of [y0 + .030, y1 - .030]) half.steel.join(lathe([[.0060, 0], [.0052, .0022], [0, .0030]], 12).place(([a, b, c]) => add([-c, b, a], wall(y, z, .003))))
  const loop = span(12, 0, 1).map(t => wall(.985 - .022 * Math.sin(t * Math.PI), lerp(-1.33, -1.11, t), .006 + .022 * Math.sin(t * Math.PI)))
  half.harness.grid(loop.map(p => [add(p, [0, -.014, 0]), add(p, [0, .014, 0])]))
  for (const p of [loop[0], loop[12]]) half.steel.join(lathe([[.0090, -.002], [.0080, .003], [0, .004]], 14).place(([a, b, c]) => add([-c, b, a], p)))
  for (const k in half) out[k].join(both(half[k]))
}
// Gaiola de perua: um arco junto da divisória, outro no meio do salão e o último em cima do
// motor, ligados pelo teto, com as pernas da frente descendo pela coluna do para-brisa.
function cage(out) {
  const R = .0190, top = (x, z) => hull.at("top", [x, -z])[1]
  const bar = (path, r = R) => out.cage.join(tube(path, r, 12))
  const head = z => { const x = span(50, .70, .30).find(q => top(q, z) > top(0, z) - .075); return [x - .030, top(x, z) - .056] }
  const side = (y, z) => inner(y, z) - .050, HOOPS = [-.700, .520, 1.560], foot = z => z > 1.3 ? .980 : FLOOR + .006
  const leg = (s, z) => { const [x, y] = head(z); return [[s * Math.min(side(.70, z), z > 1.3 ? .70 : 9), foot(z), z], [s * side(Math.max(.90, foot(z) + .1), z), Math.max(.90, foot(z) + .1), z], [s * side(1.24, z), 1.24, z], [s * x, y, z]] }
  const on = (s, z, y) => { const l = leg(s, z), i = l.findIndex(p => p[1] >= y), a = l[i - 1], b = l[i]; return a.map((v, k) => lerp(v, b[k], (y - a[1]) / (b[1] - a[1]))) }
  for (const z of HOOPS) bar(bend([...leg(-1, z), ...leg(1, z).reverse()], .09, 6), .0205)
  const screen = y => last(onScreen([[.60, y], [.60, y + .001]], 1))[2] + .075
  for (const s of [-1, 1]) {
    // Longarina do teto e a perna da frente, com espuma na altura da cabeça.
    const ends = HOOPS.map(z => { const [x, y] = head(z); return [s * x, y, z] }), [fx, fy] = head(-1.560)
    bar([[s * fx, fy, -1.560], ...ends])
    const front = bend([[s * fx, fy, -1.560], [s * (side(1.66, -1.72) - .030), 1.660, screen(1.66)], [s * (side(1.30, -1.86) - .004), 1.300, screen(1.30)], [s * side(.90, -1.90), .900, -1.890], [s * side(.70, -1.90), FLOOR + .006, -1.880]], .07, 6)
    bar(front)
    out.foam.join(tube(span(6, -1.46, -.84).map(z => { const [x, y] = head(z); return [s * x, y, z] }), .034, 12))
    // Porta: duas barras paralelas. Salão: um X de cada lado.
    for (const y of [.760, .930]) bar([[s * side(y, -1.885), y, -1.885], [s * (side(y, -1.3) - .012), y, -1.300], on(s, HOOPS[0], y)])
    bar([on(s, HOOPS[0], .70), on(s, HOOPS[1], 1.24)]); bar([on(s, HOOPS[0], 1.24), on(s, HOOPS[1], .70)])
    bar([on(s, HOOPS[1], 1.20), on(s, HOOPS[2], 1.06)])
    for (const z of HOOPS) {
      const p = leg(s, z)[0]
      out.cage.join(roundedBox([.105, .006, .105], .003, 1).place(q => add(q, [p[0] - s * .020, foot(z) + .002, z])))
      for (const [x, d] of [[-.038, -.038], [.038, -.038], [-.038, .038], [.038, .038]]) out.steel.join(lathe([[.0085, 0], [.0085, .006], [0, .0066]], 6).place(([a, b, c]) => [p[0] - s * .020 + x + a, foot(z) + .004 + c, z + d - b]))
    }
  }
  // Travessas: no teto, atrás das cabeças e o X do arco do meio.
  const beam = (a, b) => bar([a, b])
  { const [x, y] = head(-1.560); bar([[-x, y, -1.560], [0, top(0, -1.560) - .050, -1.565], [x, y, -1.560]]) }
  beam(on(-1, HOOPS[0], 1.330), on(1, HOOPS[0], 1.330))
  beam(on(-1, HOOPS[1], .66), on(1, HOOPS[1], 1.60)); beam(on(1, HOOPS[1], .66), on(-1, HOOPS[1], 1.60))
  beam([-head(HOOPS[0])[0], head(HOOPS[0])[1], HOOPS[0]], [head(HOOPS[1])[0], head(HOOPS[1])[1], HOOPS[1]])
  // Extintor deitado no chão do salão, preso na divisória.
  const hold = ([a, b, c]) => [.20 + c, FLOOR + .078 + b, -.560 - a]
  out.red.join(lathe([[0, -.150], [.045, -.146], [.056, -.128], [.056, .105], [.046, .134], [.022, .150], [.018, .160]], 30).place(hold))
  out.steel.join(lathe([[.018, .158], [.018, .176], [.024, .178], [.024, .190], [0, .192]], 18).place(hold))
  for (const x of [-.085, .070]) out.steel.join(lathe([[.0570, x - .011], [.0590, x - .010], [.0590, x + .010], [.0570, x + .011]], 30).place(hold))
}

/* ---------- o que a biblioteca supõe de um carro baixo ---------- */
// Os bancos de trás saem no nó `SeatRear`: o primeiro estofado que ela pede com a largura
// combinada recebe o salão inteiro, e o segundo, nada.
function cushion(out, width, ...rest) {
  if (width !== BENCHES) return factory.cushion(out, width, ...rest)
  if (rest[0] < .5) furniture(out)
}
// Freio de mão de puxar: o punho em T embaixo do painel, e a haste que entra na frente.
function pullBrake(out) {
  out.black.join(tube([[-.062, .352, -.190], [.062, .352, -.190]], .0125, 14))
  out.chrome.join(tube([[0, .352, -.196], [0, .356, -.400]], .0075, 10))
  out.black.join(roundedBox([.046, .034, .030], .008, 2).place(p => add(p, [0, .354, -.214])))
}
// As garrafas de nitro foram feitas para um assoalho a 26 cm do chão, na frente do carona.
const BOTTLE = [.060, FLOOR - .262, -1.170]
function fit(group, spots) {
  factory.fit((name, fill, ...rest) => {
    const moved = name.startsWith("Bottle_") && fill && (out => {
      const own = Object.fromEntries(Object.keys(out).map(k => [k, new Soup()]))
      fill(own)
      for (const k in own) out[k].join(own[k].place(p => add(p, BOTTLE)))
    })
    // O freio hidráulico é de chão: ganha um pé até o assoalho.
    const stood = name === "Handbrake_hydraulic-handbrake" && (out => { fill(out); out.black.join(roundedBox([.060, BRAKE[1] - FLOOR, .120], .008, 2).place(p => add(p, [0, (FLOOR - BRAKE[1]) / 2, -.010]))) })
    group(name, moved || stood || fill, ...rest)
  }, spots)
}
// Os retrovisores da biblioteca miram o olho do motorista do Hatch 03, e o daqui vai sentado
// bem mais alto e mais à frente.
const aimed = (at, seen) => unit(add(unit(sub(EYE, at)), unit(seen)))
// A biblioteca mede do chão da rua: cinto, trilhos dos bancos e forro do porta-malas dela
// descem até 24 cm, que aqui é dentro da roda. O que é da cabine para no assoalho.
function onFloor(...rest) {
  const all = this.triangles.flat(), top = Math.max(...all.map(p => p[1])), wide = Math.max(...all.map(p => Math.abs(p[0]))), low = FLOOR - .013
  if (top < FLOOR && wide < .6) return factory.bake.apply(this, rest) // peça desenhada em volta do próprio eixo
  const kept = new Soup()
  for (const t of this.triangles) if (t.some(p => p[1] > low) && !t.some(p => p[1] < .30)) kept.tri(...t.map(([x, y, z]) => [x, Math.max(y, low), z]))
  return factory.bake.apply(kept, rest)
}
const factory = { bake: Soup.prototype.bake, fit: cockpit.fit, handbrake: stock.handbrake, mirrorNormal: stock.mirrorNormal, cushion: stock.cushion, bare: { ...strip } }

module.exports = folder => {
  // As trocas só valem enquanto este carro é gravado.
  cockpit.fit = fit
  Object.assign(stock, { handbrake: pullBrake, mirrorNormal: aimed, cushion })
  Object.assign(strip, { floorPan, doorSkins, cage })
  Soup.prototype.bake = onFloor
  try { save("comboio", hull, plan, outer.parts, folder) } finally {
    cockpit.fit = factory.fit
    Object.assign(stock, { handbrake: factory.handbrake, mirrorNormal: factory.mirrorNormal, cushion: factory.cushion })
    Object.assign(strip, factory.bare)
    Soup.prototype.bake = factory.bake
  }
}
