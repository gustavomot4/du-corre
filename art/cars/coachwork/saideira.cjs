// Folga Saideira Verão: a picape do Gole, com a frente de faróis finos de 1995,
// caçamba com ripas de madeira, santantônio e o nome da série pintado no lado.
// Medidas e fotos de referência no README. Metros, +X à direita, +Y para cima,
// frente em -Z.

const path = require("node:path")
const { clamp, smooth, lerp, add, sub, scale, cross, unit, range, span, Soup, roundedBox, lathe, tube, bend } = require("../hatch-v3/shapes.cjs")
const { Skin, Mesh, curve, folded, rounded, welded, view, around, dense, flow, corners, rails, arc, flipped, sweep } = require("./skin.cjs")
const { inside, apart } = require("./weave.cjs")
const { Car, sheet, lining, well, wheels, stamped, ring, seat, tyre, brake, barrel, nested, bowl, wiper, plate, mirror } = require("./details.cjs")
const folga = require("./folga.cjs")

const { badge, profile, lean, chamfer, lip, cabinSide, screen } = folga
const WHEELS = sheet("saideira")
const AXLES = [WHEELS.front, WHEELS.rear], HUB = WHEELS.front.r
const ARCH = .34, STRIP = .497, SILL = .303

/* ---------- volume ---------- */
// O vinco do meio nasce no alto do farol e morre no alto da lanterna. O do ombro
// vira a beirada da caçamba.
const mark = folded([[-1.9, .700], [-.77, .746], [.43, .757], [2.15, .828]], .05)
const shoulder = folded([[-1.9, .750], [-.77, .882], [.43, .928], [2.15, .991]], .05)
const beltY = z => shoulder(z) + .017
const plan = curve([[-1.92, .757], [-1.72, .772], [-1.45, .788], [-1.2, .797], [-.9, .803], [1.2, .803], [1.6, .797], [1.9, .782], [2.15, .762]])
const flank = (y, z) => {
  let x = plan(z) + profile(y) - lean(y - mark(z)) - chamfer(y - shoulder(z))
  for (const w of AXLES) if (Math.abs(z - w.z) < .45) x += lip(.417 - Math.hypot(z - w.z, y - HUB)) * smooth((y - .2) / .1)
  return x
}
const spine = curve([[-1.90, .712], [-1.884, .734], [-1.855, .757], [-1.79, .782], [-1.67, .813], [-1.4, .872], [-1.195, .910], [-.825, .957], [-.7, .962]])
const fold = folded([[-.6, 0], [0, 0], [.6, .6]], .010)
const hood = (x, z) => {
  const flat = spine(z) - .010 * (x / .53) ** 2
  return flat - fold(x - .533) * Math.max(0, spine(z) - .012 - shoulder(z)) / .215
}
const top = (x, z) => lerp(hood(x, z), shoulder(z) + .03, smooth((z + .80) / .05))
const face = folded([[.2, -1.80], [.48, -1.862], [.556, -1.886], [.705, -1.872], [.78, -1.852], [1.2, -1.75]], .01)
const back = folded([[.2, 1.95], [.46, 1.978], [.58, 2.010], [.88, 2.092], [.985, 2.113], [1.2, 2.13]], .01)
const bow = x => .034 * (x / .7) ** 2, stern = x => .014 * (x / .7) ** 2
// Rebaixo da tampa da caçamba, onde vai a placa.
const DISH = corners([[-.552, .862], [.552, .862], [.512, .640], [-.512, .640]], .02)
const dish = (x, y) => {
  if (y < .62 || y > .88 || x > .57) return 0
  const far = apart([x, y], DISH)
  return .009 * smooth(.5 + (inside([DISH], [x, y]) ? far : -far) / .016)
}

// Cabine curta: o teto acaba logo atrás da porta e a parede desce inclinada.
const ridge = curve([[-.6, 1.2], [-.33, 1.325], [-.244, 1.348], [-.1, 1.362], [.046, 1.368], [.25, 1.367], [.46, 1.354], [.7, 1.32]])
const CAB = { top: [.482, 1.335], foot: [.652, .950] }
const wall = y => lerp(CAB.foot[0], CAB.top[0], (y - CAB.foot[1]) / (CAB.top[1] - CAB.foot[1]))

const body = (x, y, z) => {
  const stand = rounded(x - flank(y, z), y - top(x, z), .014)
  const ends = z < 0 ? face(y) + bow(x) - z : z - back(y) + stern(x) + dish(x, y)
  return rounded(rounded(stand, ends, z < 0 ? .042 : .032), .235 - y, .012)
}
const cabin = (x, y, z) => {
  const across = rounded(x - cabinSide(y, z), y - ridge(z) + .020 * (x / .5) ** 2, .035)
  const ends = Math.max(screen(x, y) - z, z - wall(y) + .020 * (x / .6) ** 2)
  return rounded(rounded(across, ends, .026), .8 - y, .01)
}
const skin = new Skin((x, y, z) => welded(body(x, y, z), cabin(x, y, z), .008))

// Os para-choques são peças à parte. O de trás é uma barra pintada, com os cantos
// de plástico em cima dela.
const slab = ({ half, tuck, reach, low, high, r }) => new Skin((x, y, z) =>
  rounded(rounded(x - half + tuck(y), reach(x, y, z), r), Math.max(y - high, low - y), .010))
const tuck = folded([[.2, .070], [.235, .055], [.335, .014], [.350, .001], [.7, 0]], .006)
const chinLine = folded([[.2, -1.80], [.235, -1.842], [.338, -1.905], [.352, -1.926], [.42, -1.932], [.7, -1.930]], .006)
const heelLine = folded([[.2, 2.06], [.222, 2.090], [.334, 2.132], [.348, 2.139], [.7, 2.139]], .006)
const chin = slab({ half: .809, tuck, reach: (x, y, z) => chinLine(y) + .042 * (x / .75) ** 2 - z, low: .230, high: .506, r: .075 })
const heel = slab({ half: .809, tuck, reach: (x, y, z) => z - heelLine(y) + .014 * (x / .75) ** 2, low: .215, high: .345, r: .055 })
const block = slab({ half: .809, tuck, reach: (x, y, z) => z - heelLine(y) + .014 * (x / .75) ** 2, low: .33, high: .492, r: .050 })
// Soleira pintada, entre as rodas.
const step = new Skin((x, y, z) => rounded(x - folded([[.15, .770], [.205, .800], [.25, .814], [.34, .818], [.5, .818]], .006)(y), Math.max(y - .342, .200 - y), .010))

const car = new Car("saideira", WHEELS)

/* ---------- linhas de corte ---------- */
const nose = around({ end: -1, straight: .655, pivot: -1.755, turn: .10 })
const foreside = view([-1, -.7, .55]), hindside = view([-1, -.6, -.45])
const tail = around({ end: 1, straight: .625, pivot: 1.86, turn: .12 })
// A parede de trás da cabine, vista por cima da tampa da caçamba.
const cab = view([0, -.42, -1]), cabCorner = view([-1, -.45, -.8])
const side = (path, step) => skin.trace("side", path, step)
const above = (path, step) => skin.trace("top", path, step)
const ahead = path => path.map(([x, y]) => [x, y, face(y) + bow(x)])
const behind = path => path.map(([x, y]) => [x, y, back(y) - stern(x)])
const onNose = (path, step = .014) => skin.drape(nose, ahead(dense(path, step)))
const onTail = (path, step = .014) => skin.drape(tail, behind(dense(path, step)))
const onCab = path => skin.drape(cab, dense(path, .014).map(([x, y]) => [x, y, wall(y)]))
const across = (look, y, a, b) => dense([a, b].map(([x, z]) => [look.flat([x, y, z])[0], y]), .012).map(q => skin.at(look, q))
const rev = path => [...path].reverse()
const loop = path => [...path, ...rev(flipped(path))].filter((p, i, all) => {
  const q = all[(i + 1) % all.length]
  return Math.hypot(p[0] - q[0], p[1] - q[1], p[2] - q[2]) > 1e-5
})
const chain = (...parts) => parts.flatMap((p, i) => i ? p.slice(1) : p)
const turn = y => Math.asin((y - HUB) / ARCH) * 180 / Math.PI
const rim = (w, from, to, n = 40) => side(arc(w.z, HUB, ARCH, from, to, n), 1)
const reach = y => Math.sqrt(ARCH ** 2 - (y - HUB) ** 2)
const lines = folga.lines(skin, { belt: beltY, strip: STRIP, sill: SILL })
const { onScreen, glassSide, glassTop, glassFoot, shieldPane, waist, frame: FRAME, doorFrame, doorGlass, vent, handle } = lines
const shut = chain(lines.shutHigh, lines.shutLow), post = chain(lines.postHigh, lines.postLow)

// Frente: faróis, piscas e grade numa abertura só. O farol abre para baixo.
const EYE = { low: .565, high: .705, edge: -1.772, inner: [.400, .434] }
const eyeTop = onNose([[0, EYE.high], [EYE.inner[1], EYE.high], [.665, EYE.high]])
const eyeBrow = across(nose, EYE.high, [.665, -1.9], [.8, EYE.edge])
const eyeSide = side([[EYE.edge, EYE.high], [EYE.edge, EYE.low]])
const eyeFoot = across(nose, EYE.low, [.8, EYE.edge], [0, -1.9])
const cheek = eyeFoot.findIndex(p => p[0] <= .702 && p[2] < -1.8)
const hoodSeam = above([[eyeTop[eyeTop.length - 1][0], eyeTop[eyeTop.length - 1][2]], [.668, -1.79], [.690, -.850]])
const hoodRear = above(flow([[.690, -.850], [.5, -.873], [.25, -.892], [0, -.898]]))
const hinge = glassSide[0]
const cowlEnd = above([[.690, -.850], [hinge[0] + .003, hinge[2]]])
const strip = (a, b, y = STRIP) => side([[a, y], [b, y]])
const [f, r] = [WHEELS.front.z, WHEELS.rear.z]
const LOW = .492

// Cabine e caçamba.
const DRIP = .533, RAIL = [.690, 2.070]
const roofLine = above([[DRIP, glassTop[0][2] + .006], [DRIP, .446]])
const roofRear = above([[DRIP, .446], [.3, .456], [0, .460]])
const cabEdge = skin.drape(cabCorner, dense([[cabinSide(1.322, .4) - .006, 1.322, wall(1.322) - .020], [cabinSide(.962, .6) - .006, .962, wall(.962) - .020]], .014))
const cabFoot = onCab([[cabEdge[cabEdge.length - 1][0], cabEdge[cabEdge.length - 1][1]], [.6, .958], [0, .958]])
const railZ = cabEdge[cabEdge.length - 1][2] + .016
const railLine = side([[railZ, beltY(railZ)], [RAIL[1], beltY(RAIL[1])]])
const LAMP = { low: .580, high: .875, inner: [.632, .700], edge: [1.940, 2.016] }
const TOP = beltY(2.09), GATE = .462
const inner = y => lerp(LAMP.inner[0], LAMP.inner[1], (y - LAMP.low) / (LAMP.high - LAMP.low))
const edge = y => lerp(LAMP.edge[0], LAMP.edge[1], (y - LAMP.low) / (LAMP.high - LAMP.low))
const gateTop = onTail([[0, TOP], [.706, TOP]])
const gateSide = onTail([[.706, TOP], [LAMP.inner[1], LAMP.high], [LAMP.inner[0], LAMP.low], [.604, GATE]])
const gateFoot = onTail([[.604, GATE], [0, GATE]])
const railEnd = across(tail, TOP, [.706, 2.2], [.8, RAIL[1]])
const lampBrow = across(tail, LAMP.high, [LAMP.inner[1], 2.2], [.8, LAMP.edge[1]])
const lampSide = side([[LAMP.edge[1], LAMP.high], [LAMP.edge[0], LAMP.low]])
const lampFoot = across(tail, LAMP.low, [.8, LAMP.edge[0]], [LAMP.inner[0], 2.2])

/* ---------- vincos ---------- */
const lineOf = (of, offsets, from, to) => skin.trace("side", rails(span(60, from, to).map(z => [z, of(z)]), offsets, .03), 1)
const creases = [...lineOf(mark, [-.010, -.003, .003, .010], -1.76, 2.02), ...lineOf(shoulder, [-.024, -.010, -.003, .003, .008], -1.76, 2.04)]
const flares = AXLES.map(w => skin.trace("side", rails(arc(w.z, HUB, .417, -4, 184, 60), [-.006, 0, .006], .02), 1))
const lips = AXLES.map(w => skin.trace("side", rails(arc(w.z, HUB, .349, -4, 184, 60), [-.004, .004], .02), 1))
const clad = z => skin.trace("side", rails([[z[0], .416], [z[1], .416]], [-.014, 0, .014], .04), 1)
const hoodFold = side => skin.trace("top", rails([[side * .533, -1.82], [side * .533, -.90]], [-.010, -.003, .003, .010], .035), 1)

/* ---------- chapa ---------- */
const PAINT = { gap: .0045, bevel: .0022, depth: .014 }
const paint = car.mesh("pintura")
const louvre = above([[-.36, -.985], [.36, -.985], [.36, -.925], [-.36, -.925], [-.36, -.985]], .03).slice(0, -1)
skin.panel(paint, { ...PAINT, from: "hoodFront", outline: loop(chain(eyeTop, hoodSeam, hoodRear)), holes: [louvre], seeds: [...hoodFold(1), ...hoodFold(-1)], step: .07 })

const fender = chain(rev(hoodSeam), eyeBrow, eyeSide, eyeFoot.slice(0, cheek + 1), onNose([[eyeFoot[cheek][0], EYE.low], [eyeFoot[cheek][0], LOW]]),
  side([[-1.79, LOW], [f - reach(LOW), LOW]]), rev(rim(WHEELS.front, turn(SILL), 180 - turn(LOW))), strip(f + reach(SILL), -.757, SILL), rev(shut), [hinge], rev(cowlEnd))
car.pair("pintura", mesh => skin.panel(mesh, { ...PAINT, from: foreside, outline: fender, seeds: [...creases, ...flares[0], ...lips[0], ...clad([-.90, -.79])] }))
skin.panel(paint, { ...PAINT, from: nose, outline: loop(chain(rev(eyeFoot.slice(cheek)), onNose([[eyeFoot[cheek][0], EYE.low], [eyeFoot[cheek][0], LOW], [0, LOW]]))) })
car.pair("pintura", mesh => skin.panel(mesh, { ...PAINT, from: "shoulder", outline: chain(waist, post, strip(.406, -.757, SILL), rev(shut)), seeds: [...creases, ...clad([-.75, .40])], holes: [handle] }))

// Lateral de trás: coluna, beirada da caçamba e para-lama, numa peça só.
const cap = side(ring(.050, 28, [1.575, .722]))
const quarter = chain(glassSide, roofLine, cabEdge, railLine, rev(railEnd), onTail([[.706, TOP], [LAMP.inner[1], LAMP.high]]), lampBrow, lampSide, lampFoot, onTail([[LAMP.inner[0], LAMP.low], [.610, LOW]]),
  side([[1.93, LOW], [r + reach(LOW), LOW]]), rim(WHEELS.rear, turn(LOW), 180 - turn(SILL)), strip(r - reach(SILL), .406, SILL), rev(post), FRAME, [hinge])
const shell = holes => skin.panel(new Mesh(), { ...PAINT, from: hindside, outline: quarter, holes, most: 9000, seeds: [...creases, ...flares[1], ...lips[1], ...clad([.44, .9])] })
car.put("pintura", shell([cap])).put("pintura", shell([]).mirrored())

const roofFront = above([[0, glassTop[glassTop.length - 1][2] + .008], [.3, glassTop[glassTop.length - 1][2] + .010], [DRIP - .010, glassTop[0][2] + .008]])
skin.panel(paint, { ...PAINT, from: "top", outline: loop(chain(roofFront, above([[DRIP - .010, glassTop[0][2] + .008], [DRIP - .010, .442]]), roofRear)), step: .08 })
const cabGlass = onCab(corners([[-.436, 1.286], [.436, 1.286], [.578, .986], [-.578, .986]], .05))
const cabPane = onCab(corners([[-.412, 1.266], [.412, 1.266], [.546, 1.006], [-.546, 1.006]], .04))
skin.panel(paint, { ...PAINT, from: cab, outline: loop(chain(rev(roofRear), cabEdge, cabFoot)), holes: [cabGlass] })

const dishLine = onTail(rails(DISH, [-.009, -.003, .003, .009], .016, true), 1)
skin.panel(paint, { ...PAINT, from: tail, outline: loop(chain(gateTop, gateSide, gateFoot)), seeds: dishLine })
skin.panel(paint, { ...PAINT, from: tail, outline: loop(chain(onTail([[0, GATE], [.606, GATE], [.606, .33], [0, .33]]))) })

/* ---------- soleira e frisos ---------- */
car.pair("pintura", mesh => {
  const on = path => step.trace("side", path, .03), [a, b] = [f + .352, r - .352], up = .330, low = .208
  step.panel(mesh, { ...PAINT, depth: .03, from: "side", step: .08, outline: chain(on([[a, up], [b, up]]), on([[b, up], [b + .012, low]]), on([[b + .012, low], [a - .012, low]]), on([[a - .012, low], [a, up]])).slice(0, -1) })
})
const RUB = [[-.002, -.037], [.009, -.036], [.014, -.028], [.014, .028], [.009, .036], [-.002, .037]]
for (const [a, b] of [[f + reach(STRIP) + .004, -.780], [-.774, .426], [.432, r - reach(STRIP) - .004]]) car.pair("plastico", mesh => skin.moulding(mesh, strip(a, b), RUB))

/* ---------- para-choques ---------- */
const guard = (part, end, w, line, look) => {
  const over = around({ ...look, end, dive: .35 }), plain = around({ ...look, end })
  const front = path => part.drape(plain, dense(path, .016).map(([x, y]) => [x, y, line(y) - end * .03 * (x / .75) ** 2]))
  const flat = path => part.trace("side", path, .016)
  const wheel = y => w.z + end * reach(y)
  const rimmed = (from, to) => part.trace("side", span(12, from, to).map(y => [wheel(y), y]), 1)
  const corner = y => end * (Math.abs(line(y)) - .13)
  const middle = (y, from = 0) => chain(front([[from, y], [.72, y]]), flat([[corner(y), y], [wheel(y), y]]))
  return { over, plain, front, flat, rimmed, middle, wheel }
}
const fore = guard(chin, -1, WHEELS.front, chinLine, { straight: .62, pivot: -1.70, turn: .12 })
const aft = guard(heel, 1, WHEELS.rear, heelLine, { straight: .62, pivot: 1.86, turn: .12 })
const pad = guard(block, 1, WHEELS.rear, heelLine, { straight: .62, pivot: 1.86, turn: .12 })
const [SEAM, CHIN, HEEL] = [.348, .243, .228]
const chinLedge = chin.trace("top", [[.786, fore.wheel(.500)], [.776, -1.68], [.752, -1.76], [.690, -1.820], [0, -1.866]], .02)
chin.panel(car.mesh("plastico"), { from: fore.over, outline: loop(chain(fore.middle(SEAM), fore.rimmed(SEAM, .498), chinLedge)), gap: .002, bevel: .002, depth: .016, sink: -.002, step: .06, most: 5000 })
const fogHole = fore.front(corners([[.434, .276], [.655, .276], [.655, .338], [.434, .338]], .010))
const slotHole = fore.front(corners([[-.420, .276], [.420, .276], [.420, .338], [-.420, .338]], .008))
chin.panel(paint, { ...PAINT, from: fore.plain, outline: loop(chain(fore.middle(SEAM), rev(fore.rimmed(CHIN, SEAM)), rev(fore.middle(CHIN)))), holes: [fogHole, flipped(fogHole), slotHole], step: .06 })
chin.panel(car.mesh("preto"), { from: fore.plain, outline: slotHole, gap: .001, bevel: 0, sink: .04, depth: -.039 })
for (const y of [.292, .307, .322]) car.put("preto", tube(fore.front([[-.417, y], [.417, y]]).map(p => add(p, [0, 0, .010])), .0045, 6))
// Atrás: a barra pintada, com o degrau em cima, e um canto de plástico de cada lado.
const heelLedge = heel.trace("top", [[.786, aft.wheel(.340)], [.776, 1.84], [.752, 1.95], [.690, 1.995], [0, 2.010]], .02)
heel.panel(paint, { ...PAINT, from: aft.over, outline: loop(chain(aft.middle(HEEL), aft.rimmed(HEEL, .338), heelLedge)), step: .06, most: 5000 })
car.pair("plastico", mesh => {
  const ledge = block.trace("top", [[.786, pad.wheel(.486)], [.776, 1.84], [.752, 1.95], [.690, 2.020], [.616, 2.030]], .02)
  const end = pad.front([[.616, .484], [.616, SEAM]])
  block.panel(mesh, { from: pad.over, outline: chain(pad.middle(SEAM, .616), pad.rimmed(SEAM, .486), ledge, end).slice(0, -1), gap: .002, bevel: .003, depth: .07, step: .05 })
})

/* ---------- vidros ---------- */
const PANE = { gap: 0, bevel: 0, wall: false }
const RUBBER = { gap: .002, bevel: .002, depth: .012 }
const shield = loop(chain(rev(glassTop), rev(glassSide), rev(glassFoot)))
skin.panel(car.mesh("trim"), { ...RUBBER, from: "screen", outline: shield, holes: [shieldPane], sink: 0 })
skin.panel(car.mesh("vidroEscuro"), { ...PANE, from: "screen", outline: shieldPane, sink: .006 })
skin.panel(car.mesh("trim"), { ...RUBBER, from: cab, outline: cabGlass, holes: [cabPane], sink: 0 })
skin.panel(car.mesh("vidroEscuro"), { ...PANE, from: cab, outline: cabPane, sink: .006 })
car.pair("trim", mesh => skin.panel(mesh, { ...RUBBER, from: "roofside", outline: doorFrame, holes: [doorGlass, vent], sink: .002 }))
for (const pane of [doorGlass, vent]) car.pair("vidroEscuro", mesh => skin.panel(mesh, { ...PANE, from: "side", outline: pane, sink: .007 }))
skin.panel(car.mesh("preto"), { from: "top", outline: loop(chain(rev(hoodRear), cowlEnd, rev(glassFoot))), gap: .003, bevel: .001, depth: .01, sink: .004 })
skin.panel(car.mesh("preto"), { from: "top", outline: louvre, gap: .002, bevel: 0, sink: .010, depth: -.009 })
for (const s of [-1, 1]) for (const x of span(19, .045, .352)) car.put("preto", tube(above([[s * x, -.982], [s * x, -.928]], .03), .0035, 5))

/* ---------- faróis ---------- */
const DIVIDE = .672
const head = onNose(corners([[EYE.inner[0] + .004, EYE.low + .004], [DIVIDE - .004, EYE.low + .004], [DIVIDE - .004, EYE.high - .006], [EYE.inner[1] + .004, EYE.high - .006]], .008))
car.pair("cromado", mesh => skin.panel(mesh, { from: nose, outline: head, gap: .004, bevel: 0, sink: .068, depth: -.065 }))
car.pair("lens", mesh => skin.panel(mesh, { from: nose, outline: head, gap: .002, bevel: .003, depth: .012, sink: -.004 }))
const eye = nested(skin, nose, { at: [.545, .634, -1.848], way: [0, 0, -1], size: [.112, .057], deep: .05, square: 5 })
for (const s of [1, -1]) bowl(car, s, eye)
const wrapped = chain(onNose([[DIVIDE + .002, EYE.low + .004], [DIVIDE + .002, EYE.high - .004]]), across(nose, EYE.high - .004, [DIVIDE + .002, -1.9], [.8, EYE.edge - .003]), side([[EYE.edge - .003, EYE.high - .004], [EYE.edge - .003, EYE.low + .004]]), across(nose, EYE.low + .004, [.8, EYE.edge - .003], [DIVIDE + .002, -1.9])).slice(0, -1)
car.pair("pisca", mesh => skin.panel(mesh, { from: nose, outline: wrapped, gap: .002, bevel: .003, depth: .014, sink: -.002, step: .03 }))

const mouth = onNose([[-EYE.inner[0], EYE.low], [EYE.inner[0], EYE.low], [EYE.inner[1], EYE.high], [-EYE.inner[1], EYE.high], [-EYE.inner[0], EYE.low]], .03).slice(0, -1)
skin.panel(car.mesh("preto"), { from: nose, outline: mouth, gap: .001, bevel: 0, sink: .045, depth: -.044 })
for (const y of span(6, EYE.low + .011, EYE.high - .011)) {
  const half = lerp(...EYE.inner, (y - EYE.low) / (EYE.high - EYE.low)) - .003
  car.put("preto", roundedBox([half * 2, .0085, .03], .003, 1).place(([x, v, z]) => [x, y + v, face(y) + bow(x) + .020 + z]))
}
badge(car, [0, .637, face(.637) - .002], -1, .050)
for (const s of [1, -1]) bowl(car, s, { at: [.545, .307, -1.848], way: [.08, -.1, -1], size: [.100, .027], deep: .03, square: 6 })
car.pair("lens", mesh => chin.panel(mesh, { from: fore.plain, outline: fogHole, gap: .003, bevel: .002, depth: .008, sink: .001 }))
car.pair("cromado", mesh => chin.panel(mesh, { from: fore.plain, outline: fogHole, gap: .004, bevel: 0, sink: .035, depth: -.033 }))

/* ---------- lanternas ---------- */
// Três andares: seta em cima, freio no meio e, embaixo, a ré ao lado do refletor.
const AMBER = .766, WHITE = .652, CUT = .712
const cell = (name, path) => car.pair(name, mesh => skin.panel(mesh, { from: tail, outline: path, gap: .004, bevel: .002, depth: .014, sink: -.002, step: .03 }))
const level = (low, high) => chain(onTail([[inner(high) + .003, high], [inner(low) + .003, low]]), across(tail, low, [inner(low) + .003, 2.2], [.8, edge(low) + .003]), side([[edge(low) + .003, low], [edge(high) + .003, high]]), across(tail, high, [.8, edge(high) + .003], [inner(high) + .003, 2.2])).slice(0, -1)
cell("pisca", level(AMBER, LAMP.high - .003))
cell("brake", level(WHITE, AMBER))
cell("lanternaBranca", onTail([[inner(LAMP.low) + .003, LAMP.low + .003], [CUT, LAMP.low + .003], [CUT, WHITE], [inner(WHITE) + .003, WHITE], [inner(LAMP.low) + .003, LAMP.low + .003]]).slice(0, -1))
cell("lanterna", chain(onTail([[CUT, WHITE], [CUT, LAMP.low + .003]]), across(tail, LAMP.low + .003, [CUT, 2.2], [.8, edge(LAMP.low) + .003]), side([[edge(LAMP.low) + .003, LAMP.low + .003], [edge(WHITE) + .003, WHITE]]), across(tail, WHITE, [.8, edge(WHITE) + .003], [CUT, 2.2])).slice(0, -1))

/* ---------- caçamba ---------- */
// Chapa por uma conta de dois números, virada para `towards`.
function surface(mesh, at, us, vs, towards) {
  const e = 1e-4
  const rows = us.map(u => vs.map(v => {
    const p = at(u, v), n = unit(cross(sub(at(u + e, v), at(u - e, v)), sub(at(u, v + e), at(u, v - e)))), way = typeof towards === "function" ? towards(p) : towards
    return mesh.point(p, n[0] * way[0] + n[1] * way[1] + n[2] * way[2] < 0 ? scale(n, -1) : n)
  }))
  for (let i = 0; i + 1 < rows.length; i++) mesh.strip(rows[i], rows[i + 1], false)
}
const tray = car.mesh("cacamba")
const BED = { floor: .500, half: .700, front: .674, hump: .400, deep: .455 }
// Onde a caçamba acaba, na altura `y`: encostada na tampa, que é inclinada.
const gate = y => back(y) - .046
// Até onde a caixa de roda sobe em `z`, ou o assoalho fora dela.
const overWheel = z => Math.abs(z - r) < BED.hump ? Math.max(BED.floor - .01, HUB + Math.sqrt(BED.hump ** 2 - (z - r) ** 2) - .012) : BED.floor - .01
// Nervura de prensa: um dente largo a cada `pitch` metros.
const rib = (u, pitch, high) => high * smooth(.5 + (Math.abs(((u / pitch) % 1 + 1) % 1 - .5) - .25) * 9)
const teeth = (from, to, pitch) => {
  const out = [from]
  for (let k = Math.floor(from / pitch) - 1; k <= Math.ceil(to / pitch) + 1; k++) for (const d of [.18, .215, .25, .285, .32, .68, .715, .75, .785, .82]) {
    const u = (k + d) * pitch
    if (u > from + 1e-4 && u < to - 1e-4) out.push(u)
  }
  return [...out, to]
}
const bedTop = z => beltY(z) + .004
const floor = (x0, x1, z0, z1) => surface(tray, (x, z) => [x, BED.floor + rib(x, .118, .007), z], teeth(x0, x1, .118), span(8, z0, z1), [0, 1, 0])
floor(-BED.deep - .01, BED.deep + .01, BED.front - .03, gate(BED.floor))
for (const s of [-1, 1]) for (const [a, b] of [[BED.front - .03, r - .336], [r + .336, gate(BED.floor)]]) floor(...[s * BED.deep, s * (BED.half + .01)].sort((p, q) => p - q), a, b)
for (const s of [-1, 1]) surface(tray, (z, t) => {
  const y = lerp(overWheel(z), bedTop(z), t)
  return [s * (BED.half - rib(z, .092, .008) * smooth(t * 12) * smooth((1 - t) * 9)), y, Math.min(z, gate(y) + .004)]
}, teeth(BED.front - .03, gate(TOP) + .004, .092), [0, .04, .08, .5, .88, .94, 1], [-s, 0, 0])
surface(tray, (x, t) => {
  const y = lerp(BED.floor - .01, .962, t)
  return [x, y, BED.front + rib(x, .092, .008) * smooth(t * 12) * smooth((1 - t) * 9)]
}, teeth(-BED.half - .01, BED.half + .01, .092), [0, .04, .08, .5, .88, .94, 1], [0, 0, 1])
surface(tray, (x, t) => {
  const y = lerp(BED.floor - .01, TOP - .004, t), box = smooth((.60 - Math.abs(x)) / .02) * smooth((t - .18) / .06) * smooth((.84 - t) / .06)
  return [x, y, gate(y) - .012 * box]
}, [...span(3, -.71, -.62), ...span(5, -.61, -.57), 0, ...span(5, .57, .61), ...span(3, .62, .71)], [0, ...span(5, .16, .26), ...span(5, .76, .86), 1], [0, 0, -1])
// Caixas de roda, com a torre do amortecedor, e o bocal do tanque do lado direito.
for (const s of [-1, 1]) {
  const R = BED.hump, deep = BED.deep, soft = .045
  const hump = (a, t) => {
    // De fora para dentro no alto, vira a quina e desce pela face.
    const long = BED.half - deep - soft, arcLong = soft * Math.PI / 2, all = long + arcLong + R * .75, d = t * all
    const [x, radius] = d < long ? [BED.half - d, R] : d < long + arcLong
      ? [deep + soft - soft * Math.sin((d - long) / soft), R - soft + soft * Math.cos((d - long) / soft)] : [deep, R - soft - (d - long - arcLong)]
    return [s * x, HUB + radius * Math.sin(a), r + radius * Math.cos(a)]
  }
  const long = (BED.half - deep - soft), all = long + soft * Math.PI / 2 + R * .75
  surface(tray, hump, span(28, .38, Math.PI - .38), [0, .5, 1, ...span(5, long / all, (long + soft * Math.PI / 2) / all), 1.0].filter((v, i, list) => list.indexOf(v) === i).sort((a, b) => a - b), p => [-s, p[1] - HUB, (p[2] - r) * .6])
  const stand = profile => lathe(profile, 28).place(([a, b, c]) => [a, c, -b])
  const tower = [s * .575, 0, r - .165]
  car.put("cacamba", stand([[.098, .50], [.086, .62], [.078, .70], [.074, .800], [.064, .822], [0, .826]]).place(p => add(p, tower)))
  car.put("plastico", stand([[.050, .822], [.050, .838], [.040, .850], [0, .854]]).place(p => add(p, tower)))
}
car.put("cacamba", lathe([[.080, .50], [.076, .74], [.066, .80], [0, .815]], 24).place(([a, b, c]) => [.640 + a * .75, c, 1.575 - b]))
// Ripas de madeira no assoalho, param nas caixas de roda.
for (const x of [-.295, -.118, .118, .295]) car.put("madeira", roundedBox([.046, .014, 1.21], .003, 1).place(p => add(p, [x, .513, 1.320])))
for (const x of [0]) for (const [a, b] of [[.72, 1.12], [1.52, 1.925]]) car.put("madeira", roundedBox([.046, .014, b - a], .003, 1).place(p => add(p, [x, .513, (a + b) / 2])))
for (const x of [-.472, .472]) for (const [a, b] of [[1.60, 1.925]]) car.put("madeira", roundedBox([.046, .014, b - a], .003, 1).place(p => add(p, [x, .513, (a + b) / 2])))
// Capa preta na beirada, dos lados e na tampa.
const railOut = z => skin.at("side", [-z, beltY(z)])[0]
for (const s of [-1, 1]) {
  const rows = span(24, .665, RAIL[1] + .010).map(z => {
    const x = railOut(z), y = beltY(z)
    return [[x + .003, y - .006], [x + .004, y + .006], [x - .008, y + .016], [BED.half + .006, y + .017], [BED.half - .010, y + .010], [BED.half - .010, y - .014]].map(([a, b]) => [s * a, b, z])
  })
  sweep(car.mesh("preto"), rows)
}
{
  const rows = span(24, -.752, .752).map(x => {
    const z = back(TOP) - stern(x), y = TOP
    return [[.003, -.006], [.003, .006], [-.008, .016], [-.046, .017], [-.056, .010], [-.056, -.014]].map(([d, h]) => [x, y + h, z + d])
  })
  sweep(car.mesh("preto"), rows)
}

/* ---------- santantônio e grade do vidro ---------- */
// Tubo que corre pela beirada, sobe pela coluna e passa por cima da cabine.
const HOOP = .021
const half = bend([
  [.722, TOP + .020, 2.052], [.722, TOP + .058, 2.030], [.716, beltY(1.3) + .062, 1.30], [.706, beltY(.76) + .062, .800],
  [.560, 1.352, .590], [.470, 1.386, .548], [0, 1.394, .545],
], .085, 7)
car.put("preto_Wing", tube([...half, ...rev(flipped(half)).slice(1)], HOOP, 14))
for (const s of [-1, 1]) for (const z of [.86, 1.40, 1.93]) {
  car.put("preto_Wing", roundedBox([.030, .062, .030], .006, 1).place(p => add(p, [s * lerp(.708, .720, (z - .8) / 1.2), beltY(z) + .030, z])))
}
for (const x of span(7, -.385, .385)) {
  const out = y => wall(y) - .020 * (x / .6) ** 2
  car.put("preto", tube(bend([[x, 1.318, out(1.318) + .002], [x, 1.300, out(1.300) + .034], [x, 1.000, out(1.000) + .034], [x, .982, out(.982) + .002]], .015, 4), .0055, 8))
}
for (const y of [1.312, .984]) car.put("preto", tube(span(12, -.41, .41).map(x => [x, y, wall(y) - .020 * (x / .6) ** 2 + .006]), .0075, 8))

/* ---------- letreiros ---------- */
// Letra de forma prensada na tampa: placas com 4 mm de altura, da cor do carro.
{
  const high = .094, wide = .124, bar = .021, w = wide / 2, h = high / 2
  const box = (x0, y0, x1, y1) => [[x0, y0], [x1, y0], [x1, y1], [x0, y1]]
  const pill = (a, b) => corners([[-a, -b], [a, -b], [a, b], [-a, b]], .034, 8)
  const glyphs = {
    F: [[[-w, -h], [-w + bar, -h], [-w + bar, -bar / 2], [w * .6, -bar / 2], [w * .6, bar / 2], [-w + bar, bar / 2], [-w + bar, h - bar], [w, h - bar], [w, h], [-w, h]]],
    O: [pill(w, h), pill(w - bar, h - bar)],
    L: [[[-w, -h], [w * .9, -h], [w * .9, -h + bar], [-w + bar, -h + bar], [-w + bar, h], [-w, h]]],
    G: [[...flow([[w * .93, h * .52], [w * .55, h * .93], [0, h], [-w * .75, h * .75], [-w, 0], [-w * .75, -h * .75], [0, -h], [w * .75, -h * .85], [w, -h * .55]], .006), [w, .006], [w * .1, .006], [w * .1, -.010], [w - bar, -.010],
      ...flow([[w - bar, -h * .5], [w * .45, -h + bar], [0, -h + bar], [-w * .58, -h * .52], [-w + bar, 0], [-w * .58, h * .52], [0, h - bar], [w * .36, h * .70], [w * .62, h * .32]], .006)]],
    A: [[[-w * 1.05, -h], [-w * .66, -h], [-w * .42, -h * .42], [w * .42, -h * .42], [w * .66, -h], [w * 1.05, -h], [w * .20, h], [-w * .20, h]], [[-w * .27, -h * .06], [w * .27, -h * .06], [0, h * .62]]],
  }
  for (const [i, key] of [..."FOLGA"].entries()) {
    const [outline, ...holes] = glyphs[key], at = lerp(-.352, .352, i / 4)
    const mesh = stamped({ outline: dense(outline, .012, true), holes: holes.map(q => dense(q, .012, true)), rise: () => 0, depth: .010, step: .03, bevel: .0045 })
    const lift = (x, y) => back(.570 + y) - stern(at + x)
    for (let k = 0; k < mesh.positions.length; k += 3) {
      const [x, y, z] = mesh.positions.slice(k, k + 3), lean = -(back(.60) - back(.54)) / .06
      mesh.positions.splice(k, 3, at + x, .570 + y, lift(x, y) + .0062 + z)
      const n = unit([mesh.normals[k], mesh.normals[k + 1] + lean * mesh.normals[k + 2], mesh.normals[k + 2]])
      mesh.normals.splice(k, 3, ...n)
    }
    car.put("pintura", mesh)
  }
}
// "Verão" a pincel, do amarelo ao vermelho. Cada letra é uma lista de traços em
// [x, y], com a altura do x igual a 1.
const SCRIPT = [
  { dx: 0, color: "tintaSol", strokes: [[[-.55, 1.55], [-.30, 1.78], [-.02, 1.60], [.12, .75], [.26, .04], [.55, .55], [.95, 1.45], [1.45, 1.95], [2.05, 1.92]]] },
  { dx: 1.42, color: "tintaSol", strokes: [[[.05, .46], [.48, .62], [.74, .86], [.52, 1.02], [.16, .80], [.06, .38], [.32, .03], [.78, .12], [1.10, .42]]] },
  { dx: 2.52, color: "tintaTarde", strokes: [[[0, .42], [.24, .92], [.34, .98], [.40, .84], [.74, .90], [.92, .80], [.90, .30], [1.06, .05], [1.34, .30]]] },
  { dx: 3.84, color: "tintaTarde", strokes: [[[1.00, .86], [.60, 1.02], [.18, .74], [.08, .26], [.34, .03], [.72, .26], [1.00, .84], [.98, .28], [1.16, .05], [1.46, .30]], [[.10, 1.36], [.38, 1.58], [.72, 1.38], [1.06, 1.60]]] },
  { dx: 5.26, color: "tintaNoite", strokes: [[[.56, 1.00], [.18, .76], [.08, .32], [.38, .02], [.80, .20], [.96, .64], [.70, .98], [.40, .92], [.66, .74], [1.25, .82], [2.00, 1.12]]] },
]
// `lay(x, y)` leva o desenho para a chapa e devolve [ponto, normal].
function script(lay, tag = "_Decal") {
  for (const { dx, color, strokes } of SCRIPT) for (const stroke of strokes) {
    const line = flow(stroke, .10), n = line.length, mesh = car.mesh(color + tag)
    const rows = line.map((p, i) => {
      const a = line[Math.max(i - 1, 0)], b = line[Math.min(i + 1, n - 1)], k = Math.hypot(b[0] - a[0], b[1] - a[1]) || 1
      // Pincel chato, inclinado: grosso na descida e fino na subida.
      const slope = Math.abs((b[0] - a[0]) * .82 + (b[1] - a[1]) * -.57) / k, t = i / (n - 1)
      const w = lerp(.070, .165, slope) * Math.min(1, .35 + 5 * t, .25 + 5 * (1 - t))
      return [-1, 0, 1].map(s => {
        const [at, out] = lay(p[0] + dx - (b[1] - a[1]) / k * w * s + p[1] * .22, p[1] + (b[0] - a[0]) / k * w * s)
        return mesh.point(add(at, scale(out, .0026)), out)
      })
    })
    for (let i = 0; i + 1 < n; i++) mesh.strip(rows[i], rows[i + 1], false)
  }
}
const X = .131, Y = .058
for (const s of [1, -1]) script((x, y) => {
  // Do lado direito a frente do carro fica à direita de quem lê.
  const z = s > 0 ? 1.900 - x * X : .935 + x * X, h = .806 + (z - .95) * .012 + y * Y
  const p = skin.at("side", [-z, h]), n = skin.normal(p)
  return [[p[0] * s, p[1], p[2]], [n[0] * s, n[1], n[2]]]
})
script((x, y) => {
  const px = .455 + x * .026, py = .902 + y * .0185
  return [[px, py, back(py) - stern(px)], unit([0, -.2, 1])]
}, "_Decal")
badge(car, [0, .920, back(.920) - .002], 1, .040)
{
  // 1.8 cromado do lado esquerdo da tampa.
  const digit = (points, at) => {
    const mesh = stamped({ outline: dense(points.map(([x, y]) => [x * .022 + y * .006, y * .022]), .004, true), rise: () => .003, depth: .004, step: .01, bevel: .0008 })
    for (let k = 0; k < mesh.positions.length; k += 3) {
      const [x, y, z] = mesh.positions.slice(k, k + 3)
      mesh.positions.splice(k, 3, at + x, .930 + y, back(.930 + y) - stern(at) + z)
    }
    car.put("friso", mesh)
  }
  digit([[-.35, -1], [.35, -1], [.35, 1], [-.25, 1], [-.75, .62], [-.75, .22], [-.35, .46]], -.600)
  digit([[-.3, -1], [.3, -1], [.3, -.4], [-.3, -.4]], -.578)
  digit(corners([[-.8, -1], [.8, -1], [.8, -.05], [.62, .08], [.74, .2], [.74, 1], [-.74, 1], [-.74, .2], [-.62, .08], [-.8, -.05]], .2, 3), -.550)
}

/* ---------- miudezas ---------- */
const gutter = chain(onScreen([[.655, .985], [.536, 1.312]]).map(p => skin.drape("roofside", [add(p, [.006, 0, .010])])[0]), above([[DRIP + .002, glassTop[0][2] + .02], [DRIP + .002, .440]], .03))
car.pair("preto", mesh => skin.moulding(mesh, gutter, [[-.004, -.009], [.006, -.007], [.008, 0], [.006, .007], [-.004, .009]], { up: [1, .4, 0] }))
skin.panel(car.mesh("preto"), { from: "side", outline: cap, gap: .003, bevel: .004, depth: .02, sink: -.004 })
car.pair("preto", mesh => skin.panel(mesh, { from: "side", outline: handle, gap: .001, bevel: 0, sink: .02, depth: -.019 }))
car.pair("preto", () => {
  const p = skin.trace("side", [[.30, .872], [.301, .872]], 1)[0]
  return roundedBox([.020, .026, .215], .008).place(([x, y, z]) => [p[0] + .012 + x, p[1] + y, p[2] + z])
})
mirror(car, { at: [.834, .962, -.545], size: [.084, .064, .060], root: [.705, .940, -.60], material: "pintura", square: 5 })
const lay = path => path.map(([x, z]) => above([[x, z], [x, z + 1e-4]], 1)[0])
wiper(car, skin, lay, { from: [-.55, -.735], to: [-.10, -.782], pivot: [-.06, -.835] })
wiper(car, skin, lay, { from: [.03, -.782], to: [.50, -.742], pivot: [.44, -.815] })
plate(car, "PlateFront", { at: [0, .352, -1.934], end: -1 })
plate(car, "PlateRear", { at: [0, .742, back(.742) - .010], end: 1, tilt: -.262 })
// Luzes da placa, dobradiças da tampa e o escape.
for (const s of [-1, 1]) {
  car.put("friso", roundedBox([.062, .018, .016], .005).place(p => add(p, [s * .112, .845, back(.845) - .004])))
  car.put("preto", roundedBox([.095, .020, .026], .005).place(p => add(p, [s * .42, .463, back(.463) + .004])))
}
car.put("cromado_Pipe", tube([[-.515, .262, 1.75], [-.515, .252, 1.92], [-.515, .240, 2.115]], .024, 16))
car.points.Pipe = [-.515, .240, 2.115]

/* ---------- rodas ---------- */
wheels(car, (put, r) => {
  const width = .185, bead = .192, w = seat(width)
  tyre(put, { r, rim: bead, width })
  brake(put, { rim: bead })
  put("aroLiga", barrel(bead, w - .002))
  // Oito raios redondos e, entre eles, janelas que abrem para fora.
  const holes = range(8, i => {
    const a = (i + .5) / 8 * Math.PI * 2, u = [Math.cos(a), Math.sin(a)], v = [-u[1], u[0]]
    return corners([[.080, -.013, .010], [.150, -.036, .022], [.158, 0, .05], [.150, .036, .022], [.080, .013, .010]], .01, 6).map(([p, q]) => [u[0] * p + v[0] * q, u[1] * p + v[1] * q])
  })
  const rise = (x, y) => {
    const d = Math.hypot(x, y), a = Math.atan2(y, x) * 8
    // O raio é arredondado: mais alto no meio que na beirada da janela.
    return w - .016 + .010 * smooth((d - .164) / .010) - .010 * smooth((d - .060) / .035) * smooth((.170 - d) / .02) + .004 * Math.cos(a) * smooth((d - .07) / .03) * smooth((.158 - d) / .02) + .005 * smooth((.046 - d) / .004)
  }
  put("aroLiga", stamped({ outline: ring(.186, 72), holes, seeds: [.174, .168, .163, .062, .054, .048, .043].flatMap(d => ring(d, Math.round(d * 420))), rise, depth: .020, step: .022, turn: 14 }))
  for (const p of ring(.050, 4)) put("bolt", lathe([[.0075, w - .012], [.0075, w - .004], [.005, w - .003], [0, w - .003]], 6).place(q => add(q, [p[0], p[1], 0])))
  put("serigrafia", lathe([[.036, w - .012], [.035, w - .006], [.029, w - .005]], 28))
  put("aroLiga", lathe([[.029, w - .010], [.029, w - .003], [.026, w - .001], [0, w]], 28))
})

/* ---------- escuro por trás ---------- */
const wells = AXLES.map(w => ({ z: w.z, y: HUB, r: ARCH, deep: .46, low: .25 }))
// Onde é caçamba não há teto: o forro para na altura do assoalho.
lining(car, skin, { from: -1.72, to: 2.00, floor: .255, inset: .03, wells, open: [{ from: nose, outline: head }], gone: ([x, y, z]) => z > .60 && y > .46 && (y > .93 || x < .66) })
for (const w of wells) well(car, skin, w)

car.tell({
  wide: .81, rim: .192, tyre: .185, hood: [-.29, 1.250, -.76], exit: [-.82, .15, .70], covered: ["_PlateF"], cab: .70,
  surface: { defogger: [9, 10, .45, .039], seats: [.30, .30, .35, 1.09], far_window: [.95, 1.29, -.72, .40], far_post: [.43, .74], sheet: [-1.99, 4.2] },
  optics: { split: CUT, bulb: [.545, .634, .050], blinker_bulb: [9, 9] },
})

// Linhas que o interior e as peças da oficina também seguem.
module.exports = {
  skin, car, belt: beltY, screen, spine, onScreen, onCab, side, loop, chain, behind, back, stern, wall, BED, TOP,
  lines: { glassSide, glassTop, glassFoot, roofLine, roofRear, cabEdge, cabFoot, cabLook: cab, shieldPane, cabPane, doorGlass, vent },
}
if (require.main === module) car.save(process.argv[2] ?? path.resolve(__dirname, "../../../generated/lab"))
