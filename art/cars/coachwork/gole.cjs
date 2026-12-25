// Folga Gole GTI: hatch quadrado de duas portas de 1989, com faróis de milha no
// para-choque, saia cinza e aerofólio. Medidas e fotos de referência no README.
// Metros, +X à direita, +Y para cima, frente em -Z.

const path = require("node:path")
const { clamp, smooth, lerp, add, sub, scale, unit, range, span, Soup, roundedBox, lathe, tube } = require("../hatch-v3/shapes.cjs")
const { Skin, Mesh, curve, folded, rounded, welded, view, around, dense, flow, corners, rails, arc, flipped, sweep } = require("./skin.cjs")
const { inside, apart } = require("./weave.cjs")
const { Car, sheet, lining, well, wheels, stamped, emblem, ring, seat, tyre, brake, barrel, nested, bowl, wiper, plate, mirror } = require("./details.cjs")

const WHEELS = sheet("gole")
const AXLES = [WHEELS.front, WHEELS.rear], HUB = WHEELS.front.r
const ARCH = .34, STRIP = .518, SILL = .303

/* ---------- volume ---------- */
// Os dois vincos da lateral, retos como a régua: o do meio da porta e o ombro.
const mark = folded([[-1.9, .717], [-.77, .747], [.43, .757], [1.85, .815]], .05)
const shoulder = folded([[-1.9, .786], [-.77, .882], [.43, .928], [1.85, .980]], .05)
const plan = curve([[-1.9, .757], [-1.7, .772], [-1.45, .788], [-1.2, .797], [-.9, .803], [1.1, .803], [1.4, .792], [1.62, .774], [1.85, .752]])
const profile = folded([[.15, -.075], [.235, -.056], [.30, -.030], [.408, -.004], [.424, 0], [1.4, 0]], .008)
const lean = folded([[-.6, 0], [0, 0], [.6, .174]], .009)
const chamfer = folded([[-.6, 0], [0, 0], [.6, .54]], .009)
const lip = folded([[-.4, 0], [0, 0], [.072, .019], [.4, .019]], .006)
const flank = (y, z) => {
  let x = plan(z) + profile(y) - lean(y - mark(z)) - chamfer(y - shoulder(z))
  for (const w of AXLES) if (Math.abs(z - w.z) < .45) x += lip(.417 - Math.hypot(z - w.z, y - HUB)) * smooth((y - .2) / .1)
  return x
}
// Capô plano no meio, com um vinco de cada lado e a aba que desce até o ombro.
const spine = curve([[-1.89, .775], [-1.872, .800], [-1.84, .825], [-1.76, .851], [-1.67, .873], [-1.4, .912], [-1.195, .935], [-.825, .957], [-.7, .962]])
const fold = folded([[-.6, 0], [0, 0], [.6, .6]], .010)
const hood = (x, z) => {
  const flat = spine(z) - .010 * (x / .53) ** 2
  return flat - fold(x - .533) * Math.max(0, spine(z) - .012 - shoulder(z)) / .215
}
const top = (x, z) => lerp(hood(x, z), shoulder(z) + .03, smooth((z + .80) / .05))
const face = folded([[.2, -1.80], [.5, -1.855], [.6, -1.884], [.8, -1.872], [.9, -1.85], [1.2, -1.8]], .01)
const back = folded([[.2, 1.68], [.5, 1.785], [.56, 1.798], [.80, 1.812], [.985, 1.768], [1.004, 1.752], [1.336, 1.076], [1.5, .74]], .007)
const bow = x => .030 * (x / .7) ** 2, stern = x => .016 * (x / .7) ** 2
// Rebaixo da tampa, onde vão o nome e a fechadura.
const DISH = corners([[-.655, .958], [.655, .958], [.655, .826], [-.655, .826]], .018)
const dish = (x, y) => {
  if (y < .81 || y > .98 || x > .67) return 0
  const far = apart([x, y], DISH)
  return .007 * smooth(.5 + (inside([DISH], [x, y]) ? far : -far) / .012)
}

const ridge = curve([[-.6, 1.2], [-.33, 1.325], [-.244, 1.348], [-.1, 1.362], [.046, 1.369], [.39, 1.374], [.838, 1.359], [1.076, 1.340], [1.3, 1.31]])
const cabinSide = (y, z) => .703 - .43 * (y - .968) - .014 * smooth((z - 1.1) / .7) + .006 * Math.sin(Math.PI * clamp((y - .95) / .4))
const screen = (x, y) => -.815 + (y - .96) * 1.479 + lerp(.078, .026, clamp((y - .96) / .37)) * (x / .65) ** 2 - .010 * Math.sin(Math.PI * clamp((y - .96) / .37))

const body = (x, y, z) => {
  const stand = rounded(x - flank(y, z), y - top(x, z), .014)
  const ends = z < 0 ? face(y) + bow(x) - z : z - back(y) + stern(x) + dish(x, y)
  return rounded(rounded(stand, ends, z < 0 ? .042 : .032), .235 - y, .012)
}
const cabin = (x, y, z) => {
  const across = rounded(x - cabinSide(y, z), y - ridge(z) + .020 * (x / .5) ** 2, .035)
  const ends = Math.max(screen(x, y) - z, z - back(y) + stern(x))
  return rounded(rounded(across, ends, .022), .8 - y, .01)
}
const skin = new Skin((x, y, z) => welded(body(x, y, z), cabin(x, y, z), .008))

// Os para-choques são peças à parte, maiores que a carroceria.
const bumperTuck = folded([[.2, .09], [.325, .040], [.43, .003], [.45, 0], [.7, 0]], .008)
const chinLine = folded([[.2, -1.72], [.325, -1.832], [.425, -1.908], [.445, -1.918], [.60, -1.922]], .008)
const heelLine = folded([[.2, 1.55], [.325, 1.705], [.425, 1.850], [.445, 1.868], [.60, 1.874]], .008)
const bumper = (reach, r) => new Skin((x, y, z) => {
  const round = rounded(x - .809 + bumperTuck(y), reach(x, y, z), r)
  return rounded(round, Math.max(y - .556, .322 - y), .010)
})
const chin = bumper((x, y, z) => chinLine(y) + .045 * (x / .75) ** 2 - z, .075)
const heel = bumper((x, y, z) => z - heelLine(y) + .022 * (x / .75) ** 2, .060)

const car = new Car("gole", WHEELS)

/* ---------- linhas de corte ---------- */
const nose = around({ end: -1, straight: .655, pivot: -1.765, turn: .10 })
// Vistas de três quartos: enxergam o lado, o topo e a ponta da mesma chapa.
const foreside = view([-1, -.7, .55]), hindside = view([-1, -.6, -.45])
const tail = around({ end: 1, straight: .645, pivot: 1.69, turn: .10 })
const side = (path, step) => skin.trace("side", path, step)
const above = (path, step) => skin.trace("top", path, step)
const ahead = path => path.map(([x, y]) => [x, y, face(y) + bow(x)])
const behind = path => path.map(([x, y]) => [x, y, back(y) - stern(x)])
const onNose = (path, step = .014) => skin.drape(nose, ahead(dense(path, step)))
const onTail = (path, step = .014) => skin.drape(tail, behind(dense(path, step)))
// Linha na altura `y` que dobra a esquina: de `a` a `b`, cada um um [x, z] perto da chapa.
const across = (look, y, a, b) => dense([a, b].map(([x, z]) => [look.flat([x, y, z])[0], y]), .012).map(q => skin.at(look, q))
const onScreen = path => skin.drape("screen", dense(path, .014).map(([x, y]) => [x, y, screen(x, y)]))
const onHatch = path => skin.drape("hatch", behind(dense(path, .014)))
const rev = path => [...path].reverse()
const loop = path => [...path, ...rev(flipped(path))].filter((p, i, all) => {
  const q = all[(i + 1) % all.length]
  return Math.hypot(p[0] - q[0], p[1] - q[1], p[2] - q[2]) > 1e-5
})
const chain = (...parts) => parts.flatMap((p, i) => i ? p.slice(1) : p)
const turn = y => Math.asin((y - HUB) / ARCH) * 180 / Math.PI
const rim = (w, from, to, n = 40) => side(arc(w.z, HUB, ARCH, from, to, n), 1)
const reach = y => Math.sqrt(ARCH ** 2 - (y - HUB) ** 2)

// Frente: faróis, piscas e grade ocupam uma abertura só, que dobra a esquina.
const EYE = { low: .607, high: .787, edge: -1.788, inner: .392 }
const eyeTop = onNose([[0, EYE.high], [EYE.inner, EYE.high], [.665, EYE.high]])
const eyeBrow = across(nose, EYE.high, [.665, -1.9], [.8, EYE.edge])
const eyeSide = side([[EYE.edge, EYE.high], [EYE.edge, EYE.low]])
const eyeFoot = across(nose, EYE.low, [.8, EYE.edge], [0, -1.9])
const cheek = eyeFoot.findIndex(p => p[0] <= .702 && p[2] < -1.8)
const hoodSeam = above([[eyeTop[eyeTop.length - 1][0], eyeTop[eyeTop.length - 1][2]], [.668, -1.80], [.690, -.850]])
const hoodRear = above(flow([[.690, -.850], [.5, -.873], [.25, -.892], [0, -.898]]))
const glassSide = onScreen([[.648, .972], [.527, 1.318]])
const glassTop = onScreen(flow([[.527, 1.318], [.4, 1.330], [.2, 1.338], [0, 1.340]]))
const glassFoot = onScreen([[0, .972], [.648, .972]])
const hinge = glassSide[0]
const cowlEnd = above([[.690, -.850], [hinge[0] + .003, hinge[2]]])

const beltY = z => shoulder(z) + .017
const shutTop = [-.768, beltY(-.768)], postTop = [.430, beltY(.430)]
const shutHigh = side(flow([shutTop, [-.780, .75], [-.781, .62], [-.777, STRIP]]))
const shutLow = side(flow([[-.777, STRIP], [-.770, .42], [-.757, SILL]]))
const postHigh = side(flow([postTop, [.434, .75], [.433, .62], [.429, STRIP]]))
const postLow = side(flow([[.429, STRIP], [.422, .42], [.406, SILL]]))
const belt = side(span(60, shutTop[0], postTop[0]).map(z => [z, beltY(z)]))
const strip = (a, b, y = STRIP) => side([[a, y], [b, y]])
const [f, r] = [WHEELS.front.z, WHEELS.rear.z]

const DRIP = .533
const roofLine = above([[DRIP, glassTop[0][2] + .006], [DRIP, 1.060]])
const roofRear = above([[DRIP, 1.060], [.3, 1.068], [0, 1.070]])
const LAMP = { low: .640, high: .793, inner: .476, edge: 1.676 }
const hatchSide = chain(onHatch([[.538, 1.318], [.688, 1.012]]), onTail([[.694, .985], [.700, .9], [.700, LAMP.high]]))
const lampTop = onTail([[.700, LAMP.high], [LAMP.inner, LAMP.high]])
const lampBrow = across(tail, LAMP.high, [.700, 1.8], [.8, LAMP.edge])
const lampSide = side([[LAMP.edge, LAMP.high], [LAMP.edge, LAMP.low]])
const lampFoot = across(tail, LAMP.low, [.8, LAMP.edge], [.700, 1.8])
const lampUnder = onTail([[.700, LAMP.low], [LAMP.inner, LAMP.low]])
const lampInner = onTail([[LAMP.inner, LAMP.low], [LAMP.inner, LAMP.high]])
const LOW = .545

/* ---------- vincos ---------- */
const lineOf = (of, offsets, from, to) => skin.trace("side", rails(span(50, from, to).map(z => [z, of(z)]), offsets, .03), 1)
const creases = [...lineOf(mark, [-.010, -.003, .003, .010], -1.78, 1.76), ...lineOf(shoulder, [-.010, -.003, .003, .008], -1.80, 1.72)]
const flares = AXLES.map(w => skin.trace("side", rails(arc(w.z, HUB, .417, -4, 184, 60), [-.006, 0, .006], .02), 1))
const lips = AXLES.map(w => skin.trace("side", rails(arc(w.z, HUB, .349, -4, 184, 60), [-.004, .004], .02), 1))
const clad = z => skin.trace("side", rails([[z[0], .416], [z[1], .416]], [-.014, 0, .014], .04), 1)
const hoodFold = side => skin.trace("top", rails([[side * .533, -1.84], [side * .533, -.90]], [-.010, -.003, .003, .010], .035), 1)

/* ---------- chapa ---------- */
const PAINT = { gap: .0045, bevel: .0022, depth: .014 }
const paint = car.mesh("pintura")
const louvre = above([[-.36, -.985], [.36, -.985], [.36, -.925], [-.36, -.925], [-.36, -.985]], .03).slice(0, -1)
skin.panel(paint, { ...PAINT, from: "hoodFront", outline: loop(chain(eyeTop, hoodSeam, hoodRear)), holes: [louvre], seeds: [...hoodFold(1), ...hoodFold(-1)], step: .07 })

const fender = chain(rev(hoodSeam), eyeBrow, eyeSide, eyeFoot.slice(0, cheek + 1), onNose([[eyeFoot[cheek][0], EYE.low], [eyeFoot[cheek][0], LOW]]),
  side([[-1.80, LOW], [f - reach(LOW), LOW]]), rev(rim(WHEELS.front, turn(STRIP), 180 - turn(LOW))), strip(f + reach(STRIP), -.777), rev(shutHigh), [hinge], rev(cowlEnd))
car.pair("pintura", mesh => skin.panel(mesh, { ...PAINT, from: foreside, outline: fender, seeds: [...creases, ...flares[0], ...lips[0]] }))
skin.panel(paint, { ...PAINT, from: nose, outline: loop(chain(rev(eyeFoot.slice(cheek)), onNose([[eyeFoot[cheek][0], EYE.low], [eyeFoot[cheek][0], LOW], [0, LOW]]))) })

car.pair("pintura", mesh => skin.panel(mesh, { ...PAINT, from: "shoulder", outline: chain(belt, postHigh, strip(.429, -.777), rev(shutHigh)), seeds: creases, holes: [side(corners([[.360, .846], [.235, .846], [.235, .892], [.360, .892]], .018))] }))

// Lateral: coluna da frente, beirada do teto, coluna de trás e o para-lama.
const FRAME = side(chain([[postTop[0], postTop[1]], [.434, 1.1], [.428, 1.322]], [[.428, 1.322], [-.165, 1.322]], flow([[-.165, 1.322], [-.215, 1.312], [-.27, 1.280]]), [[-.27, 1.280], [-.735, .934]], [[-.735, .934], shutTop]))
const rearOpening = side(dense(corners([[.452, .945, .012], [1.375, .985, .05], [1.452, 1.040, .03], [1.0, 1.318, .06], [.446, 1.318, .012]], .02), .016))
const cap = side(ring(.050, 28, [1.517, .710]))
const quarter = chain(glassSide, roofLine, hatchSide, lampBrow, lampSide, lampFoot, onTail([[.700, LAMP.low], [.700, LOW]]), side([[1.72, LOW], [r + reach(LOW), LOW]]),
  rim(WHEELS.rear, turn(LOW), 180 - turn(STRIP)), strip(r - reach(STRIP), .429), rev(postHigh), FRAME, [hinge])
const shell = holes => skin.panel(new Mesh(), { ...PAINT, from: hindside, outline: quarter, holes, most: 9000, seeds: [...creases, ...flares[1], ...lips[1]] })
car.put("pintura", shell([rearOpening, cap])).put("pintura", shell([rearOpening]).mirrored())

const roofFront = above([[0, glassTop[glassTop.length - 1][2] + .008], [.3, glassTop[glassTop.length - 1][2] + .010], [DRIP - .010, glassTop[0][2] + .008]])
skin.panel(paint, { ...PAINT, from: "top", outline: loop(chain(roofFront, above([[DRIP - .010, glassTop[0][2] + .008], [DRIP - .010, 1.055]]), roofRear)), step: .08 })

const lidGlass = onHatch(corners([[-.500, 1.302], [.500, 1.302], [.612, 1.024], [-.612, 1.024]], .035))
const lidPane = onHatch(corners([[-.470, 1.282], [.470, 1.282], [.578, 1.046], [-.578, 1.046]], .03))
const dishLine = onTail(rails(DISH, [-.007, -.0025, .0025, .007], .016, true), 1)
const edgeLine = skin.drape("hatch", behind(rails([[-.68, .994], [.68, .994]], [-.012, -.004, .004, .012], .04)))
skin.panel(paint, { ...PAINT, from: "hatch", outline: loop(chain(rev(roofRear), hatchSide, lampTop, rev(lampInner), onTail([[LAMP.inner, LAMP.low], [0, LAMP.low]]))), holes: [lidGlass], seeds: [...dishLine, ...edgeLine] })
skin.panel(paint, { ...PAINT, from: tail, outline: loop(chain(onTail([[0, LAMP.low], [LAMP.inner, LAMP.low]]), rev(lampUnder), onTail([[.700, LAMP.low], [.700, LOW], [0, LOW]]))) })

/* ---------- saia cinza ---------- */
car.pair("saia", mesh => {
  const low = { ...PAINT, from: "side", step: .06 }
  skin.panel(mesh, { ...low, outline: chain(strip(-.777, .429), postLow, strip(.406, -.757, SILL), rev(shutLow)), seeds: clad([-.75, .40]) })
  skin.panel(mesh, { ...low, outline: chain(strip(f + reach(STRIP), -.777), shutLow, strip(-.757, f + reach(SILL), SILL), rim(WHEELS.front, turn(SILL), turn(STRIP), 14)), seeds: [...clad([-.90, -.79]), ...flares[0], ...lips[0]] })
  skin.panel(mesh, { ...low, outline: chain(strip(.429, r - reach(STRIP)), rim(WHEELS.rear, 180 - turn(STRIP), 180 - turn(SILL), 14), strip(r - reach(SILL), .406, SILL), rev(postLow)), seeds: [...clad([.44, .9]), ...flares[1], ...lips[1]] })
  skin.panel(mesh, { ...low, sink: -.005, depth: .02, outline: chain(strip(f + reach(SILL), r - reach(SILL), SILL), rim(WHEELS.rear, 180 - turn(SILL), 180 - turn(.245), 5), strip(r - reach(.245), f + reach(.245), .245), rim(WHEELS.front, turn(.245), turn(SILL), 5)) })
})
// Friso preto que corre de uma roda à outra.
const RUB = [[-.002, -.025], [.009, -.024], [.013, -.017], [.013, .017], [.009, .024], [-.002, .025]]
for (const [a, b] of [[f + reach(STRIP) + .004, -.780], [-.774, .426], [.432, r - reach(STRIP) - .004]]) car.pair("preto", mesh => skin.moulding(mesh, strip(a, b), RUB))

/* ---------- para-choques ---------- */
const guard = (part, end, w, line) => {
  const look = { end, straight: .62, pivot: end < 0 ? -1.70 : 1.56, turn: .12 }
  const over = around({ ...look, dive: .35 }), plain = around(look)
  const front = path => part.drape(plain, dense(path, .016).map(([x, y]) => [x, y, line(y) - end * .03 * (x / .75) ** 2]))
  const flat = path => part.trace("side", path, .016)
  const wheel = y => w.z + end * reach(y)
  const band = .494, foot = .327
  const rimmed = (from, to) => part.trace("side", span(12, from, to).map(y => [wheel(y), y]), 1)
  const middle = y => chain(front([[0, y], [.72, y]]), flat([[end * Math.min(1.74, Math.abs(line(y)) - .13), y], [wheel(y), y]]))
  const ledge = part.trace("top", [[.786, wheel(.553)], [.776, end * 1.68], [.752, end * 1.76], [.690, end * (end < 0 ? 1.812 : 1.775)], [0, end * (end < 0 ? 1.862 : 1.794)]], .02)
  const upper = loop(chain(middle(band), rimmed(band, .548), ledge))
  part.panel(car.mesh("preto"), { from: over, outline: upper, gap: .002, bevel: .002, depth: .016, sink: -.003, step: .06, most: 5000 })
  return { front, plain, lower: loop(chain(middle(band), rev(rimmed(foot, band)), rev(middle(foot)))) }
}
const frontGuard = guard(chin, -1, WHEELS.front, chinLine), rearGuard = guard(heel, 1, WHEELS.rear, heelLine)
const lowNose = frontGuard.plain, lowTail = rearGuard.plain
const fogHole = frontGuard.front(corners([[.490, .348], [.650, .348], [.650, .424], [.490, .424]], .012))
const slotHole = frontGuard.front(corners([[-.455, .352], [.455, .352], [.455, .424], [-.455, .424]], .01))
chin.panel(car.mesh("saia"), { ...PAINT, from: lowNose, outline: frontGuard.lower, holes: [fogHole, flipped(fogHole), slotHole], step: .06 })
heel.panel(car.mesh("saia"), { ...PAINT, from: lowTail, outline: rearGuard.lower, step: .06 })
chin.panel(car.mesh("preto"), { from: lowNose, outline: slotHole, gap: .001, bevel: 0, sink: .04, depth: -.039 })
for (const y of [.372, .388, .404]) car.put("preto", tube(frontGuard.front([[-.452, y], [.452, y]]).map(p => add(p, [0, 0, .010])), .0045, 6))

/* ---------- vidros ---------- */
const PANE = { gap: 0, bevel: 0, wall: false }
const RUBBER = { gap: .002, bevel: .002, depth: .012 }
const shield = loop(chain(rev(glassTop), rev(glassSide), rev(glassFoot)))
const shieldPane = onScreen(corners([[-.496, 1.304], [.496, 1.304], [.612, .996], [-.612, .996]], .03))
skin.panel(car.mesh("trim"), { ...RUBBER, from: "screen", outline: shield, holes: [shieldPane], sink: 0 })
skin.panel(car.mesh("vidroEscuro"), { ...PANE, from: "screen", outline: shieldPane, sink: .006 })
skin.panel(car.mesh("trim"), { ...RUBBER, from: "hatch", outline: lidGlass, holes: [lidPane], sink: 0 })
skin.panel(car.mesh("vidroEscuro"), { ...PANE, from: "hatch", outline: lidPane, sink: .006 })
// Moldura preta da porta, com o quebra-vento.
const doorGlass = side(dense(corners([[-.312, .944, .008], [.352, .962, .008], [.350, 1.292, .012], [-.165, 1.292, .05], [-.312, 1.196, .008]], .01), .016))
const vent = side(dense(corners([[-.652, .942, .008], [-.345, .944, .008], [-.345, 1.168, .008]], .01), .016))
const doorFrame = chain(rev(belt), side([shutTop], 1), rev(FRAME))
car.pair("trim", mesh => skin.panel(mesh, { ...RUBBER, from: "roofside", outline: rev(doorFrame).slice(0, -1), holes: [doorGlass, vent], sink: .002 }))
const rearPane = side(dense(corners([[.572, .974, .012], [1.355, 1.008, .04], [1.408, 1.042, .02], [.985, 1.292, .05], [.566, 1.292, .012]], .02), .016))
car.pair("trim", mesh => skin.panel(mesh, { ...RUBBER, from: "roofside", outline: rearOpening, holes: [rearPane], sink: .001 }))
for (const pane of [doorGlass, vent, rearPane]) car.pair("vidroEscuro", mesh => skin.panel(mesh, { ...PANE, from: "side", outline: pane, sink: .007 }))
skin.panel(car.mesh("preto"), { from: "top", outline: loop(chain(rev(hoodRear), cowlEnd, rev(glassFoot))), gap: .003, bevel: .001, depth: .01, sink: .004 })
skin.panel(car.mesh("preto"), { from: "top", outline: louvre, gap: .002, bevel: 0, sink: .010, depth: -.009 })
for (const s of [-1, 1]) for (const x of span(19, .045, .352)) car.put("preto", tube(above([[s * x, -.982], [s * x, -.928]], .03), .0035, 5))

/* ---------- faróis ---------- */
const head = onNose(corners([[EYE.inner + .004, EYE.low + .004], [.610, EYE.low + .004], [.610, EYE.high - .006], [EYE.inner + .004, EYE.high - .006]], .008))
car.pair("cromado", mesh => skin.panel(mesh, { from: nose, outline: head, gap: .004, bevel: 0, sink: .068, depth: -.065 }))
car.pair("lens", mesh => skin.panel(mesh, { from: nose, outline: head, gap: .002, bevel: .003, depth: .012, sink: -.004 }))
const eye = nested(skin, nose, { at: [.500, .697, -1.853], way: [0, 0, -1], size: [.096, .076], deep: .05, square: 5 })
for (const s of [1, -1]) bowl(car, s, eye)
const wrapped = chain(onNose([[.618, EYE.low + .004], [.618, EYE.high - .004]]), across(nose, EYE.high - .004, [.618, -1.9], [.8, EYE.edge - .003]), side([[EYE.edge - .003, EYE.high - .004], [EYE.edge - .003, EYE.low + .004]]), across(nose, EYE.low + .004, [.8, EYE.edge - .003], [.618, -1.9])).slice(0, -1)
car.pair("pisca", mesh => skin.panel(mesh, { from: nose, outline: wrapped, gap: .002, bevel: .003, depth: .014, sink: -.002, step: .03 }))

// Grade de frisos finos, com o emblema no meio.
const mouth = onNose([[-EYE.inner, EYE.low], [EYE.inner, EYE.low], [EYE.inner, EYE.high], [-EYE.inner, EYE.high], [-EYE.inner, EYE.low]], .03).slice(0, -1)
skin.panel(car.mesh("preto"), { from: nose, outline: mouth, gap: .001, bevel: 0, sink: .045, depth: -.044 })
for (const y of span(6, EYE.low + .014, EYE.high - .014)) {
  car.put("preto", roundedBox([EYE.inner * 2 - .004, .0095, .03], .003, 1).place(([x, v, z]) => [x, y + v, face(y) + bow(x) + .022 + z]))
}
// Emblema da Folga: um F deitado para trás dentro do aro.
const LETTER = [[-.38, -.58], [-.10, -.58], [-.10, -.12], [.28, -.12], [.28, .12], [-.10, .12], [-.10, .32], [.42, .32], [.42, .58], [-.38, .58]].map(([x, y]) => [x + y * .28, y])
const badge = (at, end, r) => {
  const { metal, dark } = emblem(LETTER, r), place = ([x, y, z]) => [at[0] + x * end, at[1] + y, at[2] + end * z]
  car.put("friso", metal.place(place)); car.put("serigrafia", dark.place(place))
}
badge([0, .700, face(.70) - .004], -1, .046)

// Garras do para-choque com os faróis de milha em cima.
car.pair("preto_Guard", () => roundedBox([.084, .165, .075], .016).place(([x, y, z]) => [.320 + x, .522 + y, -1.936 + z]))
for (const s of [1, -1]) {
  const at = [.320, .674, -1.948], place = ([x, y, z]) => [s * (at[0] + x), at[1] + y, at[2] - z]
  car.put("preto_Guard", lathe([[0, -.070], [.030, -.068], [.052, -.045], [.063, -.012], [.064, .004], [.060, .008], [.056, .002]], 32).place(place))
  bowl(car, s, { at: [at[0], at[1], at[2] - .001], way: [0, 0, -1], size: [.055, .055], deep: .035, bulb: .2, tag: "_Fog" })
  car.put(s > 0 ? "lens_Fog" : "lens_FogL", lathe([[.057, .001], [.052, .006], [.030, .010], [0, .011]], 32).place(place))
}
for (const s of [1, -1]) bowl(car, s, { at: [.570, .386, -1.845], way: [.10, -.1, -1], size: [.074, .034], deep: .03, square: 6 })
car.pair("lens", mesh => chin.panel(mesh, { from: lowNose, outline: fogHole, gap: .003, bevel: .002, depth: .008, sink: .001 }))
car.pair("cromado", mesh => chin.panel(mesh, { from: lowNose, outline: fogHole, gap: .004, bevel: 0, sink: .035, depth: -.033 }))

/* ---------- lanternas ---------- */
const MID = .722, CUT = .600
const cell = (name, path) => car.pair(name, mesh => skin.panel(mesh, { from: tail, outline: path, gap: .004, bevel: .002, depth: .014, sink: -.001, step: .03 }))
const boxed = (a, b, low, high) => onTail([[a, low], [b, low], [b, high], [a, high], [a, low]]).slice(0, -1)
const wrap = (low, high) => chain(onTail([[CUT, high], [CUT, low]]), across(tail, low, [CUT, 1.8], [.8, LAMP.edge + .003]), side([[LAMP.edge + .003, low], [LAMP.edge + .003, high]]), across(tail, high, [.8, LAMP.edge + .003], [CUT, 1.8])).slice(0, -1)
cell("brake", boxed(LAMP.inner + .003, CUT, LAMP.low + .003, MID))
cell("lanternaBranca", boxed(LAMP.inner + .003, CUT, MID, LAMP.high - .003))
cell("lanterna", wrap(LAMP.low + .003, MID))
cell("pisca", wrap(MID, LAMP.high - .003))

/* ---------- aerofólio ---------- */
// Uma lâmina só, que nasce nos cantos da tampa e passa por cima dela.
const wing = flow([[.676, .990, 1.712], [.690, 1.030, 1.705], [.672, 1.070, 1.700], [.60, 1.088, 1.697], [.3, 1.094, 1.690], [0, 1.096, 1.688]], .04)
const blade = [...wing, ...rev(flipped(wing)).slice(1)]
const foil = [[-.066, -.004], [-.052, .006], [-.01, .011], [.04, .010], [.070, .012], [.072, .005], [.03, -.004], [-.02, -.009], [-.056, -.010]]
sweep(car.mesh("pintura_Wing"), blade.map((p, i) => {
  const a = blade[Math.max(i - 1, 0)], b = blade[Math.min(i + 1, blade.length - 1)], along = unit(sub(b, a))
  const up = unit([along[1], -along[0], 0])
  return foil.map(([z, h]) => add(p, [up[0] * h, up[1] * h, z]))
}), { round: true })
car.pair("pintura_Wing", () => roundedBox([.016, .085, .075], .006).place(([x, y, z]) => [.290 + x, 1.048 + y, 1.688 + z - y * .3]))

/* ---------- miudezas ---------- */
// Calha preta que contorna o teto, da base do para-brisa até a tampa.
const gutter = chain(onScreen([[.655, .985], [.536, 1.312]]).map((p, i, all) => skin.drape("roofside", [add(p, [.006, 0, .010])])[0]), above([[DRIP + .002, glassTop[0][2] + .02], [DRIP + .002, 1.062]], .03))
car.pair("preto", mesh => skin.moulding(mesh, gutter, [[-.004, -.009], [.006, -.007], [.008, 0], [.006, .007], [-.004, .009]], { up: [1, .4, 0] }))
skin.moulding(car.mesh("preto"), above([[-DRIP, 1.066], [0, 1.076], [DRIP, 1.066]], .04), [[-.004, -.012], [.006, -.010], [.009, .008], [.004, .014], [-.004, .012]], { up: [0, 0, 1] })
skin.panel(car.mesh("preto"), { from: "side", outline: cap, gap: .003, bevel: .004, depth: .02, sink: -.004 })
car.pair("preto", mesh => skin.panel(mesh, { from: "side", outline: side(corners([[.360, .846], [.235, .846], [.235, .892], [.360, .892]], .018)), gap: .001, bevel: 0, sink: .02, depth: -.019 }))
car.pair("preto", () => {
  const p = skin.trace("side", [[.30, .872], [.301, .872]], 1)[0]
  return roundedBox([.020, .026, .215], .008).place(([x, y, z]) => [p[0] + .012 + x, p[1] + y, p[2] + z])
})
mirror(car, { at: [.822, .957, -.545], size: [.072, .060, .058], root: [.705, .940, -.60], material: "pintura", square: 5 })
const lay = path => path.map(([x, z]) => above([[x, z], [x, z + 1e-4]], 1)[0])
wiper(car, skin, lay, { from: [-.55, -.735], to: [-.10, -.782], pivot: [-.06, -.835] })
wiper(car, skin, lay, { from: [.03, -.782], to: [.50, -.742], pivot: [.44, -.815] })
wiper(car, skin, path => skin.drape("hatch", behind(path)), { from: [-.10, 1.068], to: [.40, 1.068], pivot: [-.14, 1.036] })
const mast = lay([[0, .96]])[0]
car.put("preto", tube([add(mast, [0, -.005, 0]), add(mast, [0, .02, .012])], t => lerp(.015, .007, t), 12))
car.put("preto", tube([add(mast, [0, .015, .01]), add(mast, [0, .30, .20])], t => lerp(.004, .003, t), 6))
car.put("friso", lathe([[.015, -.004], [.015, .004], [.011, .006], [0, .005]], 20).place(([x, y, z]) => [x, .895 + y, back(.895) - .002 + z]))
plate(car, "PlateFront", { at: [0, .405, -1.922], end: -1 })
plate(car, "PlateRear", { at: [0, .716, back(.716)], end: 1 })
car.put("cromado_Pipe", tube([[-.515, .292, 1.45], [-.515, .287, 1.62], [-.515, .280, 1.835]], .021, 16))
car.put("cromado_Pipe", tube([[-.568, .292, 1.45], [-.568, .287, 1.62], [-.568, .280, 1.835]], .021, 16))
car.points.Pipe = [-.542, .280, 1.835]

/* ---------- rodas ---------- */
wheels(car, (put, r) => {
  const width = .185, bead = .192, w = seat(width)
  tyre(put, { r, rim: bead, width })
  brake(put, { rim: bead })
  put("aroLiga", barrel(bead, w - .002))
  // Nove furos em gota, com a ponta virada para o cubo.
  const drops = range(9, i => {
    const a = i / 9 * Math.PI * 2, u = [Math.cos(a), Math.sin(a)], v = [-u[1], u[0]]
    const drop = flow([[.152, .002], [.146, .018], [.130, .024], [.115, .016], [.100, -.006], [.090, -.030], [.112, -.024], [.136, -.016]], .006, true)
    return drop.map(([p, q]) => [u[0] * p + v[0] * q, u[1] * p + v[1] * q])
  })
  const rise = (x, y) => {
    const d = Math.hypot(x, y)
    return w - .020 + .010 * smooth((d - .158) / .012) + .009 * smooth((.156 - d) / .06) + .006 * smooth((.074 - d) / .004)
  }
  put("aroLiga", stamped({ outline: ring(.186, 72), holes: drops, seeds: [.171, .164, .158, .076, .072, .069].flatMap(d => ring(d, Math.round(d * 420))), rise, depth: .018, step: .024, turn: 16 }))
  put("bolt", lathe([[.012, w - .008], [.010, w - .003], [0, w - .002]], 16))
})

/* ---------- escuro por trás ---------- */
const wells = AXLES.map(w => ({ z: w.z, y: HUB, r: ARCH, deep: .46, low: .25 }))
lining(car, skin, { from: -1.74, to: 1.72, floor: .255, inset: .03, wells, open: [{ from: nose, outline: head }] })
for (const w of wells) well(car, skin, w)

car.tell({
  wide: .81, rim: .192, tyre: .185, hood: [-.29, 1.256, -.76], exit: [-.82, .15, .70], covered: ["_Guard", "_Fog", "_PlateF"],
  surface: { defogger: [1.225, 1.615, .45, .039], seats: [.34, 1.12, .35, 1.09], far_window: [.95, 1.29, -.72, 1.45], far_post: [.46, .74], sheet: [-1.98, 3.86] },
  optics: { split: 9, bulb: [.5315, .690, .050], blinker_bulb: [9, 9] },
})

// Linhas que o interior e as peças da oficina também seguem.
module.exports = {
  skin, chin, heel, car, LETTER, belt: beltY, screen, spine, onScreen, side, loop, chain, behind,
  lines: { glassSide, glassTop, glassFoot, roofLine, roofRear, hatchSide, shieldPane, lidPane, doorGlass, vent, rearPane },
}
if (require.main === module) car.save(process.argv[2] ?? path.resolve(__dirname, "../../../generated/lab"))
