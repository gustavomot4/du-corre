// Rolê Topázio Seis: cupê de seis cilindros de 1978, com o teto que desce até a
// tampa, quatro lanternas redondas num painel preto, faixas no capô e na lateral e
// para-choques cromados. Medidas e fotos de referência no README. Metros, +X à
// direita, +Y para cima, frente em -Z.

const path = require("node:path")
const { clamp, smooth, lerp, add, range, span, roundedBox, lathe, tube } = require("../hatch-v3/shapes.cjs")
const { Skin, Mesh, curve, folded, rounded, welded, view, around, dense, flow, corners, rails, arc, flipped } = require("./skin.cjs")
const { Car, sheet, lining, well, wheels, stamped, emblem, ring, seat, tyre, brake, barrel, bowl, wiper, plate, mirror } = require("./details.cjs")
const { ARROW } = require("./seta.cjs")

const WHEELS = sheet("topazio")
const AXLES = [WHEELS.front, WHEELS.rear], HUB = WHEELS.front.r
const ARCH = .365, SILL = .300, LOW = .490

/* ---------- volume ---------- */
// O ombro sobe devagar até a porta, dá a cintura e incha em cima da roda de trás.
const shoulder = curve([[-2.0, .792], [-1.7, .826], [-1.3, .854], [-.8, .878], [-.2, .892], [.45, .900], [.95, .916], [1.35, .926], [1.7, .908], [2.1, .866], [2.35, .828], [2.55, .800]])
const beltY = z => shoulder(z) + .013
const plan = curve([[-2.02, .776], [-1.85, .808], [-1.6, .832], [-1.2, .846], [-.6, .848], [.4, .848], [1.0, .856], [1.45, .862], [1.9, .850], [2.3, .826], [2.58, .800]])
const under = curve([[.15, -.100], [.24, -.066], [.32, -.038], [.42, -.016], [.55, -.002], [.64, 0], [1.4, 0]])
const over = t => -.075 * Math.log(1 + Math.exp((t - .012) / .050))
const lip = curve([[-.4, 0], [-.02, 0], [.015, .004], [.05, .011], [.09, .012], [.4, .012]])
const flank = (y, z) => {
  let x = plan(z) + under(y) + over(y - shoulder(z))
  for (const w of AXLES) if (Math.abs(z - w.z) < .50) x += lip(.443 - Math.hypot(z - w.z, y - HUB)) * smooth((y - .2) / .1)
  return x
}
// Capô comprido, com um vinco alto no meio, entre as duas faixas.
const spine = curve([[-2.02, .768], [-1.98, .786], [-1.94, .801], [-1.86, .820], [-1.7, .844], [-1.45, .868], [-1.15, .890], [-.85, .908], [-.62, .918]])
// Perto do para-brisa ele chega mais plano, na altura da cintura da porta.
const hood = (x, z) => spine(z) - (lerp(.010, .030, smooth((z + 1.95) / .5)) - .023 * smooth((z + 1.35) / .65)) * (x / .70) ** 2 - .006 * smooth((x - .012) / .030)
const trunk = curve([[1.45, .955], [1.80, .917], [2.1, .888], [2.35, .863], [2.46, .853], [2.53, .850]])
const deck = (x, z) => trunk(z) - .030 * (x / .62) ** 2
const top = (x, z) => z < .5 ? lerp(hood(x, z), shoulder(z) + .03, smooth((z + .68) / .12)) : lerp(shoulder(z) + .03, deck(x, z), smooth((z - 1.30) / .15))
// A frente cai para dentro, de cima para baixo; a traseira é quase em pé.
const face = folded([[.2, -1.72], [.30, -1.79], [.42, -1.865], [.54, -1.925], [.800, -1.978], [.825, -1.975], [1.2, -1.90]], .012)
const back = folded([[.2, 2.30], [.30, 2.36], [.42, 2.44], [.53, 2.500], [.80, 2.518], [.86, 2.510], [1.2, 2.45]], .012)
const bow = x => .050 * (x / .8) ** 2, stern = x => .030 * (x / .8) ** 2

// Cabine: para-brisa deitado, teto curto e o vidro de trás na mesma descida da tampa.
const ridge = curve([[-.6, 1.17], [-.30, 1.280], [-.19, 1.312], [0, 1.338], [.25, 1.352], [.45, 1.348], [.65, 1.324], [.85, 1.277], [1.05, 1.211], [1.22, 1.146], [1.5, 1.058], [1.9, .95]])
const cabinSide = (y, z) => .752 - .470 * (y - .905) - .085 * smooth((z - .65) / 1.1) + .006 * Math.sin(Math.PI * clamp((y - .9) / .38))
const screen = (x, y) => -.655 + (y - .915) * 1.18 + lerp(.095, .036, clamp((y - .915) / .39)) * (x / .62) ** 2 - .012 * Math.sin(Math.PI * clamp((y - .915) / .39))
const aft = (x, y) => 1.80 - (y - .925) * 2.70 - lerp(.10, .05, clamp((y - .925) / .21)) * (x / .55) ** 2

const body = (x, y, z) => {
  const stand = rounded(x - flank(y, z), y - top(x, z), .020)
  const ends = z < 0 ? face(y) + bow(x) - z : z - back(y) + stern(x)
  return rounded(rounded(stand, ends, z < 0 ? .038 : .034), .240 - y, .012)
}
const cabin = (x, y, z) => {
  const across = rounded(x - cabinSide(y, z), y - ridge(z) + .024 * (x / .5) ** 2, .048)
  const ends = Math.max((screen(x, y) - z) / 1.55, (z - aft(x, y)) / 2.88)
  return rounded(rounded(across, ends, .022), .845 - y, .01)
}
// Atrás da janela a coluna escorre macia para dentro do para-lama.
const melt = (x, z) => lerp(.014, .090, smooth((z - .82) / .50) * smooth((x - .56) / .10))
const skin = new Skin((x, y, z) => welded(body(x, y, z), cabin(x, y, z), melt(x, z)))

// Para-choques: lâminas cromadas que abraçam os cantos.
const blade = y => .020 * ((y - .485) / .050) ** 2
const slab = (reach, r) => new Skin((x, y, z) => rounded(rounded(x - .868 + blade(y), reach(x, y, z), r), Math.max(y - .534, .436 - y), .016))
const chinLine = y => -2.040 + blade(y) * 1.4, heelLine = y => 2.572 - blade(y) * 1.4
const chin = slab((x, y, z) => chinLine(y) + .060 * (x / .8) ** 2 - z, .085)
const heel = slab((x, y, z) => z - heelLine(y) + .036 * (x / .8) ** 2, .085)

const car = new Car("topazio", WHEELS)

/* ---------- linhas de corte ---------- */
const nose = around({ end: -1, straight: .690, pivot: -1.70, turn: .10 })
const tail = around({ end: 1, straight: .700, pivot: 2.30, turn: .10 })
const foreside = view([-1, -.7, .55]), hindside = view([-1, -.6, -.45])
const side = (path, step) => skin.trace("side", path, step)
const above = (path, step) => skin.trace("top", path, step)
const ahead = path => path.map(([x, y]) => [x, y, face(y) + bow(x)])
const behind = path => path.map(([x, y]) => [x, y, back(y) - stern(x)])
const onNose = (path, step = .014) => skin.drape(nose, ahead(dense(path, step)))
const onTail = (path, step = .014) => skin.drape(tail, behind(dense(path, step)))
const onScreen = path => skin.drape("screen", dense(path, .014).map(([x, y]) => [x, y, screen(x, y)]))
const onAft = path => skin.drape("hatch", dense(path, .014).map(([x, y]) => [x, y, aft(x, y)]))
// Dá a volta no canto. SIDE marca a ponta que cai na lateral, onde a chapa disser.
const SIDE = .9
const across = (look, y, a, b) => dense([a, b].map(([x, z]) => [look.flat(x === SIDE ? side([[z, y], [z, y + 1e-5]], 1)[0] : [x, y, z])[0], y]), .012).map(q => skin.at(look, q))
const rev = path => [...path].reverse()
const loop = path => [...path, ...rev(flipped(path))].filter((p, i, all) => {
  const q = all[(i + 1) % all.length]
  return Math.hypot(p[0] - q[0], p[1] - q[1], p[2] - q[2]) > 1e-5
})
const chain = (...parts) => parts.flatMap((p, i) => i ? p.slice(1) : p)
const turn = y => Math.asin((y - HUB) / ARCH) * 180 / Math.PI
const rim = (w, from, to, n = 40) => side(arc(w.z, HUB, ARCH, from, to, n), 1)
const reach = y => Math.sqrt(ARCH ** 2 - (y - HUB) ** 2)
const [f, r] = [WHEELS.front.z, WHEELS.rear.z]
const strip = (a, b, y) => side([[a, y], [b, y]])

// Frente: os piscas, os faróis e a grade moram numa abertura só.
const EYE = { low: .556, high: .780, edge: -1.815 }
const eyeTop = onNose([[0, EYE.high], [.690, EYE.high]])
const eyeBrow = across(nose, EYE.high, [.690, -2.0], [SIDE, EYE.edge])
const eyeSide = side([[EYE.edge, EYE.high], [EYE.edge, EYE.low]])
const eyeFoot = across(nose, EYE.low, [SIDE, EYE.edge], [0, -2.0])
const cheek = eyeFoot.findIndex(p => p[0] <= .700 && p[2] < -1.8)
const eyeEnd = eyeTop[eyeTop.length - 1]
const hoodSeam = above([[eyeEnd[0], eyeEnd[2]], [.708, -1.80], [.728, -.760]])
const hoodRear = above(flow([[.728, -.760], [.5, -.785], [.25, -.800], [0, -.805]]))

const glassSide = onScreen([[.672, .928], [.530, 1.284]])
const glassTop = onScreen(flow([[.530, 1.284], [.4, 1.298], [.2, 1.306], [0, 1.308]]))
const glassFoot = onScreen([[0, .928], [.672, .928]])
const shieldPane = onScreen(corners([[-.506, 1.276], [.506, 1.276], [.642, .950], [-.642, .950]], .05))
const hinge = glassSide[0]
const cowlEnd = above([[.728, -.760], [hinge[0] + .003, hinge[2]]])

const aftSide = onAft([[.495, 1.116], [.572, .936]])
const aftTop = onAft(flow([[0, 1.138], [.2, 1.136], [.38, 1.128], [.495, 1.116]]))
const aftFoot = onAft([[.572, .936], [0, .936]])
const aftPane = onAft(corners([[-.472, 1.112], [.472, 1.112], [.546, .948], [-.546, .948]], .04))

// Portas compridas, com o quebra-vento na ponta, e nenhuma coluna no meio.
const shutTop = [-.628, beltY(-.628)], postTop = [.552, beltY(.552)]
const shut = side(flow([shutTop, [-.640, .74], [-.637, .56], [-.622, .42], [-.600, SILL]]))
const post = side(flow([postTop, [.556, .74], [.553, .56], [.540, .42], [.522, SILL]]))
const waist = side(span(60, shutTop[0], postTop[0]).map(z => [z, beltY(z)]))
const PILLAR = side(chain([postTop, [.552, 1.1], [.548, 1.262]], [[.548, 1.262], [-.110, 1.262]], flow([[-.110, 1.262], [-.165, 1.252], [-.215, 1.214]]), [[-.215, 1.214], [-.525, .915]]))
// Da base da coluna ao canto da porta: o para-lama sobe até ali.
const ledge = side([shutTop, [-.525, .915]])
const FRAME = chain(PILLAR, rev(ledge))
const doorFrame = rev(chain(rev(waist), side([shutTop], 1), rev(FRAME))).slice(0, -1)
const doorGlass = side(dense(corners([[-.205, .928, .008], [.526, .930, .008], [.524, 1.238, .010], [-.110, 1.238, .045], [-.205, 1.150, .008]], .01), .016))
const vent = side(dense(corners([[-.462, .926, .008], [-.235, .928, .008], [-.235, 1.142, .008]], .01), .016))
const rearOpening = side(dense(corners([[.574, .920, .010], [1.080, .934, .045], [1.142, .966, .025], [1.050, 1.040, .03], [.900, 1.140, .06], [.715, 1.232, .10], [.570, 1.262, .010]], .02), .016))
const rearPane = side(dense(corners([[.592, .940, .008], [1.070, .953, .035], [1.106, .972, .02], [1.036, 1.026, .03], [.888, 1.122, .06], [.704, 1.212, .09], [.590, 1.238, .008]], .02), .016))

const DRIP = .500
const roofLine = above([[DRIP, glassTop[0][2] + .008], [DRIP, aftSide[0][2] - .008]])
// Atrás: o painel preto das lanternas vai quase de canto a canto.
const PANEL = { low: .560, high: .790, edge: .784 }
const LID = .660
const lidFront = above(flow([[0, 1.835], [.3, 1.828], [.600, 1.790]]))
const lidEnd = lidFront[lidFront.length - 1]
const lidSide = above([[lidEnd[0], lidEnd[2]], [.626, 2.10], [LID, 2.465]])
const lidDown = onTail([[LID, .812], [LID, PANEL.high]])
const lampOver = onTail([[LID, PANEL.high], [PANEL.edge, PANEL.high]])
const lampSide = onTail([[PANEL.edge, PANEL.high], [PANEL.edge, LOW]])

/* ---------- chapa ---------- */
const PAINT = { gap: .0048, bevel: .0022, depth: .014 }
const paint = car.mesh("pintura")
const lips = AXLES.map(w => skin.trace("side", rails(arc(w.z, HUB, .375, -4, 184, 60), [-.004, .004], .02), 1))
const roll = (from, to) => skin.trace("side", rails(span(60, from, to).map(z => [z, shoulder(z)]), [-.120, -.085, -.060, -.040, -.022, -.006, .006], .03), 1)
// Onde a coluna derrete no para-lama a curva é dupla: malha mais fina ali.
const hip = span(28, 1.02, 1.92).flatMap(z => span(7, .600, .800).map(x => above([[x, z], [x, z + 1e-4]], 1)[0]))
const crease = skin.trace("top", rails([[0, -1.93], [0, -.84]], [-.044, -.034, -.022, -.012, 0, .012, .022, .034, .044], .03), 1)
skin.panel(paint, { ...PAINT, from: "hoodFront", outline: loop(chain(eyeTop, hoodSeam, hoodRear)), seeds: crease, step: .06 })

const fender = chain(rev(hoodSeam), eyeBrow, eyeSide, eyeFoot.slice(0, cheek + 1), onNose([[eyeFoot[cheek][0], EYE.low], [eyeFoot[cheek][0], LOW]]), across(nose, LOW, [eyeFoot[cheek][0], -2.1], [SIDE, -1.76]),
  side([[-1.76, LOW], [f - reach(LOW), LOW]]), rev(rim(WHEELS.front, turn(SILL), 180 - turn(LOW))), strip(f + reach(SILL), -.600, SILL), rev(shut), ledge, [hinge, hinge], rev(cowlEnd))
car.pair("pintura", mesh => skin.panel(mesh, { ...PAINT, from: foreside, outline: fender, seeds: [...lips[0], ...roll(-1.76, -.66)], step: .04 }))
skin.panel(paint, { ...PAINT, from: nose, outline: loop(chain(rev(eyeFoot.slice(cheek)), onNose([[eyeFoot[cheek][0], EYE.low], [eyeFoot[cheek][0], LOW], [0, LOW]]))) })
car.pair("pintura", mesh => skin.panel(mesh, { ...PAINT, from: "shoulder", outline: chain(waist, post, strip(.522, -.600, SILL), rev(shut)), seeds: roll(-.61, .54), step: .04 }))

const quarter = chain(glassSide, roofLine, aftSide, lidSide, lidDown, lampOver, lampSide, across(tail, LOW, [PANEL.edge, 2.6], [SIDE, 2.36]), side([[2.36, LOW], [r + reach(LOW), LOW]]),
  rim(WHEELS.rear, turn(LOW), 180 - turn(SILL)), strip(r - reach(SILL), .522, SILL), rev(post), PILLAR, [hinge])
car.pair("pintura", mesh => skin.panel(mesh, { ...PAINT, from: hindside, outline: quarter, holes: [rearOpening], most: 9000, seeds: [...lips[1], ...roll(.57, 2.40), ...hip], step: .04 }))

skin.panel(paint, { ...PAINT, from: "top", outline: loop(chain(rev(glassTop), roofLine, rev(aftTop))), step: .07 })
skin.panel(paint, { ...PAINT, from: "hatch", outline: loop(chain(rev(aftFoot), rev(lidFront))) })
skin.panel(paint, { ...PAINT, from: "hatch", outline: loop(chain(lidFront, lidSide, lidDown, onTail([[LID, PANEL.high], [0, PANEL.high]]))), step: .05 })
skin.panel(paint, { ...PAINT, from: tail, outline: loop(onTail([[0, PANEL.low], [PANEL.edge, PANEL.low], [PANEL.edge, LOW], [0, LOW]])) })

// Saias por baixo dos para-choques, e a soleira entre as rodas.
const FOOT = .268
const slots = [onNose(corners([[.250, .336], [.520, .336], [.520, .392], [.250, .392]], .012))]
const apron = (look, on, w, end) => loop(chain(on([[0, LOW], [.68, LOW]]), across(look, LOW, [.68, end * 2.7], [SIDE, w.z + end * reach(LOW)]), rim(w, ...(end < 0 ? [180 - turn(LOW), 180 - turn(FOOT)] : [turn(LOW), turn(FOOT)]), 14),
  across(look, FOOT, [SIDE, w.z + end * reach(FOOT)], [0, end * 2.7])))
skin.panel(paint, { ...PAINT, from: nose, outline: apron(nose, onNose, WHEELS.front, -1), holes: [slots[0], flipped(slots[0])], step: .05 })
skin.panel(paint, { ...PAINT, from: tail, outline: apron(tail, onTail, WHEELS.rear, 1), step: .05 })
car.pair("preto", mesh => skin.panel(mesh, { from: nose, outline: slots[0], gap: .001, bevel: 0, sink: .035, depth: -.034 }))
for (const y of [.350, .364, .378]) car.pair("preto", () => tube(onNose([[.252, y], [.518, y]]).map(p => add(p, [0, 0, .010])), .0042, 6))
car.pair("pintura", mesh => skin.panel(mesh, { ...PAINT, from: "side", sink: -.003, depth: .018, step: .06, outline: chain(strip(f + reach(SILL), r - reach(SILL), SILL), rim(WHEELS.rear, 180 - turn(SILL), 180 - turn(.250), 5), strip(r - reach(.250), f + reach(.250), .250), rim(WHEELS.front, turn(.250), turn(SILL), 5)) }))

/* ---------- faixas ---------- */
// Adesivo preto rente à tinta, cortado em cada fresta para não fazer ponte.
const FILM = { gap: 0, bevel: 0, wall: false, sink: -.0013 }
const film = (from, outline, holes = [], step = .045) => car.pair("serigrafia_Decal", mesh => skin.panel(mesh, { ...FILM, from, outline, holes, step }))
{
  const [near, wide] = [[.018, .400], [.018, .440]], first = EYE.high + .008
  const start = onNose([[near[0], first], [near[1], first]]), end = above(span(20, wide[1], wide[0]).map(x => [x, hoodRear.reduce((a, p) => Math.abs(p[0] - x) < Math.abs(a[0] - x) ? p : a)[2] - .008]), .03)
  const edge = (a, b) => above([[a, start[0][2] + .03], [b, -.812]], .03)
  film("hoodFront", [...start, ...edge(near[1], wide[1]).slice(0, -1), ...end, ...rev(edge(near[0], wide[0])).slice(1)])
}
const BAND = { low: .398, high: .492 }
const band = (from, to, over = .0013) => car.pair("serigrafia_Decal", mesh => skin.panel(mesh, { ...FILM, sink: -over, from: "side", outline: [...side(from), ...side(to)], step: .03 }))
const lean = (path, by) => path.map(([z, y]) => [z + by, y])
const shutAt = y => shut.reduce((a, p) => Math.abs(p[1] - y) < Math.abs(a[1] - y) ? p : a)[2], postAt = y => post.reduce((a, p) => Math.abs(p[1] - y) < Math.abs(a[1] - y) ? p : a)[2]
const edgeOf = (at, by, high = BAND.high) => [BAND.low, lerp(BAND.low, high, .5), high].map(y => [at(y) + by, y])
band(edgeOf(shutAt, .005), rev(edgeOf(postAt, -.005)))
const HEM = ARCH + .010, hem = y => Math.sqrt(HEM ** 2 - (y - HUB) ** 2)
band(edgeOf(postAt, .005), rev(edgeOf(y => r - hem(y), 0)))
// Atrás da roda ela fica inteira na saia, abaixo da fresta.
band(edgeOf(y => r + hem(y), 0, LOW - .006), rev(edgeOf(() => 2.32, 0, LOW - .006)), .0028)
// Contorno fino por cima das duas caixas de roda.
for (const w of AXLES) {
  const from = Math.asin((BAND.high + .004 - HUB) / HEM) * 180 / Math.PI
  film("side", [...side(arc(w.z, HUB, HEM, from, 180 - from, 40), 1), ...rev(side(arc(w.z, HUB, HEM + .020, from, 180 - from, 40), 1))])
}
// O nome no vão entre a roda e a porta: letras de forma, lidas dos dois lados.
{
  const w = .064, h = .094, b = .0205, m = h / 2
  const glyphs = {
    S: [[0, 0], [w, 0], [w, m + b / 2], [b, m + b / 2], [b, h - b], [w, h - b], [w, h], [0, h], [0, m - b / 2], [w - b, m - b / 2], [w - b, b], [0, b]],
    E: [[0, 0], [w, 0], [w, b], [b, b], [b, m - b / 2], [w * .86, m - b / 2], [w * .86, m + b / 2], [b, m + b / 2], [b, h - b], [w, h - b], [w, h], [0, h]],
    I: [[0, 0], [b * 1.15, 0], [b * 1.15, h], [0, h]],
  }
  const words = [..."SEIS"], long = words.reduce((s, k) => s + Math.max(...glyphs[k].map(p => p[0])) + .013, -.013), middle = (f + hem(.445) + shutAt(.445)) / 2
  for (const right of [true, false]) {
    let x = 0
    for (const key of words) {
      const outline = side(dense(corners(glyphs[key], .005, 3).map(([u, v]) => [right ? middle + long / 2 - x - u : middle - long / 2 + x + u, BAND.low + v]), .012, true), 1)
      const mesh = skin.panel(new Mesh(), { ...FILM, from: "side", outline })
      car.put("serigrafia_Decal", right ? mesh : mesh.mirrored())
      x += Math.max(...glyphs[key].map(p => p[0])) + .013
    }
  }
}

/* ---------- para-choques ---------- */
// A lâmina da frente sai quando a oficina põe um para-choque fechado.
const guard = (part, end, stop, line, curveBy, tag) => {
  const look = { end, straight: .70, pivot: end < 0 ? -1.90 : 2.44, turn: .12 }
  const over = around({ ...look, dive: .35 }), plain = around(look)
  const front = path => part.drape(plain, dense(path, .016).map(([x, y]) => [x, y, line(y) - end * curveBy * (x / .8) ** 2]))
  const flat = path => part.trace("side", path, .016)
  const middle = y => chain(front([[0, y], [.78, y]]), flat([[end * (Math.abs(line(y)) - .16), y], [stop, y]]))
  const inner = end < 0 ? [[.842, stop], [.830, -1.80], [.800, -1.885], [.700, -1.935], [0, -1.972]] : [[.842, stop], [.830, 2.36], [.800, 2.440], [.700, 2.482], [0, 2.508]]
  part.panel(car.mesh("friso" + tag), { from: over, outline: loop(chain(middle(.445), part.trace("side", span(8, .445, .526).map(y => [stop, y]), 1), part.trace("top", inner, .02))), gap: .002, bevel: .002, depth: .03, step: .05, most: 7000 })
}
guard(chin, -1, -1.735, chinLine, .060, "_Guard")
guard(heel, 1, 2.300, heelLine, .036, "")

/* ---------- vidros ---------- */
const PANE = { gap: 0, bevel: 0, wall: false }
const RUBBER = { gap: .002, bevel: .002, depth: .012 }
const CHROME = [[-.002, -.0065], [.0045, -.0055], [.006, 0], [.0045, .0055], [-.002, .0065]]
const shield = loop(chain(rev(glassTop), rev(glassSide), rev(glassFoot)))
const aftGlass = loop(chain(aftTop, aftSide, aftFoot))
for (const [from, outline, pane, edge] of [["screen", shield, shieldPane, onScreen(corners([[-.520, 1.288], [.520, 1.288], [.660, .938], [-.660, .938]], .045))], ["hatch", aftGlass, aftPane, onAft(corners([[-.484, 1.122], [.484, 1.122], [.560, .941], [-.560, .941]], .04))]]) {
  skin.panel(car.mesh("trim"), { ...RUBBER, from, outline, holes: [pane], sink: 0 })
  skin.panel(car.mesh("vidroEscuro"), { ...PANE, from, outline: pane, sink: .006 })
  skin.moulding(car.mesh("friso"), edge, CHROME, { closed: true, up: [0, 1, .1] })
}
car.pair("trim", mesh => skin.panel(mesh, { ...RUBBER, from: "roofside", outline: doorFrame, holes: [doorGlass, vent], sink: .002 }))
car.pair("trim", mesh => skin.panel(mesh, { ...RUBBER, from: "roofside", outline: rearOpening, holes: [rearPane], sink: .001 }))
for (const pane of [doorGlass, vent, rearPane]) car.pair("vidroEscuro", mesh => skin.panel(mesh, { ...PANE, from: "side", outline: pane, sink: .007 }))
const FILLET = [[-.002, -.0055], [.0045, -.0045], [.006, 0], [.0045, .0045], [-.002, .0055]]
car.pair("friso", mesh => skin.moulding(mesh, side(span(50, -.540, .548).map(z => [z, beltY(z) + .001])), FILLET))
car.pair("friso", mesh => skin.moulding(mesh, rearOpening, FILLET, { closed: true, up: [0, 1, .2] }))
car.pair("friso", mesh => skin.moulding(mesh, side([[-.222, .932], [-.222, 1.160]]), FILLET, { up: [0, 0, 1] }))

// Grelhas entre o capô e o para-brisa.
skin.panel(car.mesh("preto"), { from: "top", outline: loop(chain(rev(hoodRear), cowlEnd, rev(glassFoot))), gap: .003, bevel: .001, depth: .01, sink: .004 })

/* ---------- faróis, piscas e grade ---------- */
const HEAD = { x: .611, y: .668, r: .088 }
const bezel = onNose(corners([[.500, EYE.low + .003], [.722, EYE.low + .003], [.722, EYE.high - .004], [.500, EYE.high - .004]], .010))
car.pair("preto", mesh => skin.panel(mesh, { from: nose, outline: bezel, holes: [onNose(ring(HEAD.r + .007, 40, [HEAD.x, HEAD.y]))], gap: .002, bevel: .003, depth: .045, sink: .014 }))
// Fundo escuro na emenda do farol com o pisca.
car.pair("preto", mesh => skin.panel(mesh, { from: nose, outline: onNose([[.700, EYE.low + .003], [.752, EYE.low + .003], [.752, EYE.high - .006], [.700, EYE.high - .006]]), gap: .001, bevel: 0, sink: .024, depth: -.020 }))
const headZ = face(HEAD.y) + bow(HEAD.x) + .020
const facing = (at, z0) => ([x, y, z]) => [at[0] - x, at[1] + y, z0 - z]
for (const s of [1, -1]) {
  const at = [s * HEAD.x, HEAD.y]
  car.put("friso", lathe([[HEAD.r + .010, -.020], [HEAD.r + .010, .002], [HEAD.r + .007, .009], [HEAD.r + .002, .010], [HEAD.r - .003, .002], [HEAD.r - .003, -.012]], 44).place(facing(at, headZ)))
  car.put("lens", lathe([[HEAD.r, 0], [HEAD.r * .93, .008], [HEAD.r * .78, .015], [HEAD.r * .55, .021], [HEAD.r * .28, .0245], [0, .0255]], 44).place(facing(at, headZ)))
  bowl(car, s, { at: [HEAD.x, HEAD.y, headZ + .006], way: [0, 0, -1], size: [HEAD.r - .002, HEAD.r - .002], deep: .055 })
}
// Pisca de dois andares, com moldura cromada, dando a volta no canto.
const FLASH = { in: .730, low: EYE.low + .003, high: EYE.high - .011, edge: EYE.edge - .003 }
const wrapped = (low, high, by = 0) => chain(onNose([[FLASH.in + by, low], [FLASH.in + by, high]]), across(nose, high, [FLASH.in + by, -2.0], [SIDE, FLASH.edge - by]), side([[FLASH.edge - by, high], [FLASH.edge - by, low]]), across(nose, low, [SIDE, FLASH.edge - by], [FLASH.in + by, -2.0])).slice(0, -1)
const FLASHES = [[FLASH.low + .012, .6615], [.6745, FLASH.high - .012]].map(([low, high]) => wrapped(low, high, .011))
car.pair("friso", mesh => skin.panel(mesh, { from: nose, outline: wrapped(FLASH.low, FLASH.high), holes: FLASHES, gap: .001, bevel: .0015, depth: .016, sink: -.0015, step: .03 }))
for (const path of FLASHES) car.pair("pisca", mesh => skin.panel(mesh, { from: nose, outline: path, gap: .001, bevel: .003, depth: .010, sink: .003, step: .03 }))
// Grade preta: colmeia funda, três travessas e quatro colunas.
const MOUTH = { x: .492, low: EYE.low + .003, high: EYE.high - .004 }
const mouth = onNose(corners([[-MOUTH.x, MOUTH.low], [MOUTH.x, MOUTH.low], [MOUTH.x, MOUTH.high], [-MOUTH.x, MOUTH.high]], .008))
skin.panel(car.mesh("preto"), { from: nose, outline: mouth, gap: .001, bevel: 0, sink: .062, depth: -.061 })
const COLUMNS = span(4, -.470, .470), ROWS = [MOUTH.low + .014, MOUTH.low + .076, MOUTH.high - .076, MOUTH.high - .016]
const bar = (material, [x0, x1], y, [high, deep], into) => car.put(material, roundedBox([x1 - x0, high, deep], .003, 1).place(([x, v, z]) => {
  const at = (x0 + x1) / 2 + x
  return [at, y + v, face(y) + bow(at) + into + z]
}))
for (let i = 0; i + 1 < COLUMNS.length; i++) {
  const cell = [COLUMNS[i], COLUMNS[i + 1]]
  for (const y of ROWS) { bar("preto", cell, y, [.014, .030], .024); bar("friso", cell, y, [.0035, .004], .0075) }
  for (const y of span(15, MOUTH.low + .022, MOUTH.high - .022)) bar("preto", cell, y, [.0042, .012], .044)
}
for (const x of COLUMNS) car.put("preto", roundedBox([.016, MOUTH.high - MOUTH.low - .010, .030], .004).place(([u, v, z]) => {
  const y = (MOUTH.low + MOUTH.high) / 2 + v
  return [x + u, y, face(y) + bow(x) + .024 + z]
}))
const badge = (at, tilt, end, size) => {
  const c = Math.cos(tilt), s = Math.sin(tilt), { metal, dark } = emblem(ARROW, size)
  const place = ([x, y, z]) => [at[0] + x * end, at[1] + y * c + z * s, at[2] + end * (z * c - y * s)]
  car.put("friso", metal.place(place)); car.put("serigrafia", dark.place(place))
}
badge([0, .668, face(.668) + .010], -.20, -1, .040)

/* ---------- lanternas ---------- */
const LAMPS = [.503, .690], LAMP = { y: .676, r: .073 }
const rounds = [-1, 1].flatMap(s => LAMPS.map(x => [s * x, LAMP.y]))
const plaque = onTail(corners([[-PANEL.edge + .001, PANEL.low], [PANEL.edge - .001, PANEL.low], [PANEL.edge - .001, PANEL.high], [-PANEL.edge + .001, PANEL.high]], .014))
skin.panel(car.mesh("serigrafia"), { from: tail, outline: plaque, holes: rounds.map(c => onTail(ring(LAMP.r + .004, 40, c), .02)), gap: .005, bevel: .002, depth: .040, sink: .005 })
// Cada uma tem aro cromado, anéis no vidro e um miolo: luz de freio na de fora e
// marcha a ré na de dentro.
const lampZ = x => back(LAMP.y) - stern(x) - .006
for (const [i, x] of LAMPS.entries()) {
  const place = ([u, v, z]) => [x + u, LAMP.y + v, lampZ(x) + z], R = LAMP.r, core = i ? .040 : .030
  car.pair("friso", () => lathe([[R + .010, -.012], [R + .010, .006], [R + .006, .012], [R, .012], [R - .004, .004], [R - .004, -.02]], 44).place(place))
  const rings = span(5, R - .003, core + .001).flatMap((d, k) => [[d, .004 + k * .0022], [d - .0025, .0075 + k * .0022]])
  car.pair("lanterna", () => lathe([...rings, [core, .012]], 44).place(place))
  car.pair(i ? "brake" : "lanternaBranca", () => lathe([[core, .010], [core - .002, .017], [core * .5, .0205], [0, .0215]], 36).place(place))
}
badge([0, LAMP.y, lampZ(0) + .002], .04, 1, .046)

/* ---------- miudezas ---------- */
const gutter = chain(onScreen([[.686, .940], [.548, 1.270]]).map(p => skin.drape("roofside", [add(p, [.006, 0, .010])])[0]),
  side(flow([[-.150, 1.290], [0, 1.298], [.30, 1.303], [.55, 1.297], [.74, 1.262], [.93, 1.168], [1.10, 1.052], [1.20, .985]]), .02))
car.pair("friso", mesh => skin.moulding(mesh, gutter, [[-.004, -.006], [.007, -.005], [.010, 0], [.007, .005], [-.004, .006]], { up: [1, .4, 0] }))
// Maçaneta cromada: a base, a alça e o botão.
car.pair("friso", () => {
  const p = side([[.440, .776], [.441, .776]], 1)[0], soup = roundedBox([.012, .030, .034], .005).place(q => add(p, [q[0] + .004, q[1], q[2] + .052]))
  soup.join(roundedBox([.013, .018, .148], .006).place(([x, y, z]) => [p[0] + .026 + x - Math.abs(z) * .10, p[1] + y, p[2] + z]))
  soup.join(roundedBox([.030, .016, .016], .004).place(q => add(p, [q[0] + .010, q[1], q[2] - .056])))
  return soup
})
mirror(car, { at: [.880, .965, -.430], size: [.074, .056, .060], root: [.775, .915, -.470], material: "friso", square: 2.3 })
const lay = path => path.map(([x, z]) => above([[x, z], [x, z + 1e-4]], 1)[0])
wiper(car, skin, lay, { from: [-.56, -.535], to: [-.08, -.628], pivot: [-.04, -.700] })
wiper(car, skin, lay, { from: [.04, -.630], to: [.50, -.558], pivot: [.44, -.680] })
plate(car, "PlateFront", { at: [0, .428, chinLine(.485) - .004], end: -1 })
plate(car, "PlateRear", { at: [0, .480, heelLine(.485) + .004], end: 1 })
car.put("cromado_Pipe", tube([[.470, .240, 2.05], [.470, .238, 2.36], [.470, .234, 2.525]], .025, 16))
car.points.Pipe = [.470, .234, 2.525]

/* ---------- rodas ---------- */
wheels(car, (put, size) => {
  const width = .195, bead = .183, w = seat(width)
  tyre(put, { r: size, rim: bead, width })
  brake(put, { rim: bead })
  put("aroLiga", barrel(bead, w - .002))
  put("friso", lathe([[bead + .006, w - .002], [bead + .004, w + .007], [bead - .006, w + .007], [bead - .022, w - .004], [bead - .026, w - .016]], 56))
  // Cinco raios largos, que engrossam para o cubo e para o aro.
  const holes = range(5, i => {
    const a = (i + .5) / 5 * Math.PI * 2
    const gap = corners([[.064, -.015, .010], [.116, -.053, .012], [.140, -.063, .014], [.152, 0, .05], [.140, .063, .014], [.116, .053, .012], [.064, .015, .010]], .012, 5)
    return dense(gap.map(([p, q]) => [Math.cos(a) * p - Math.sin(a) * q, Math.sin(a) * p + Math.cos(a) * q]), .010, true)
  })
  const rise = (x, y) => {
    const d = Math.hypot(x, y)
    return w - .034 + .016 * smooth((.150 - d) / .070) + .010 * smooth((d - .146) / .012)
  }
  put("aroLiga", stamped({ outline: ring(.160, 72), holes, seeds: [.153, .110, .086, .060].flatMap(d => ring(d, Math.round(d * 420))), rise, depth: .026, step: .022, turn: 14, bevel: .003 }))
  put("cubo", lathe([[.158, w - .052], [0, w - .052]], 40))
  for (const p of ring(.050, 5)) put("bolt", lathe([[.0085, w - .024], [.0085, w - .008], [.006, w - .005], [0, w - .005]], 6).place(q => add(q, [p[0], p[1], 0])))
  put("trim", lathe([[.036, w - .024], [.036, w + .002], [.030, w + .007], [.027, w + .007]], 32))
  put("refletor", lathe([[.028, w + .006], [.018, w + .010], [0, w + .011]], 32))
})

/* ---------- escuro por trás ---------- */
const wells = AXLES.map(w => ({ z: w.z, y: HUB, r: ARCH, deep: .46, low: .25 }))
lining(car, skin, { from: -1.78, to: 2.40, floor: .266, inset: .03, wells, open: [{ from: nose, outline: bezel }] })
for (const w of wells) well(car, skin, w)

car.tell({
  wide: .868, rim: .183, tyre: .195, hood: [-.29, 1.235, -.62], exit: [.88, .15, .78], covered: ["_Guard", "_PlateF", "_PlateR"],
  // Carro de 1978: o vidro de trás ainda não tinha desembaçador.
  surface: { defogger: [3.0, 3.1, .1, .036], seats: [.33, 1.0, .33, 1.15], far_window: [.925, 1.24, -.56, 1.14], far_post: [.53, .68], sheet: [-2.06, 4.66] },
  optics: { split: 9, bulb: [HEAD.x, HEAD.y, .060], blinker_bulb: [9, 9] },
})

// Linhas que o interior e as peças da oficina também seguem.
module.exports = {
  skin, chin, heel, car, belt: beltY, screen, spine, onScreen, onAft, side, loop, chain, behind, back, stern, aft,
  lines: { glassSide, glassTop, glassFoot, roofLine, aftTop, aftSide, aftFoot, shieldPane, aftPane, doorGlass, vent, rearPane },
}
if (require.main === module) car.save(process.argv[2] ?? path.resolve(__dirname, "../../../generated/lab"))
