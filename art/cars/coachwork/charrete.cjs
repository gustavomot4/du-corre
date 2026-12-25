// Rolê Charrete 1.6/S: sedã pequeno de duas portas, com a frente de faróis
// grandes de 1987 em diante, persiana na coluna de trás e para-choques pretos com
// friso. Medidas e fotos de referência no README. Metros, +X à direita, +Y para
// cima, frente em -Z.

const path = require("node:path")
const { clamp, smooth, lerp, add, sub, scale, unit, range, span, roundedBox, lathe, tube } = require("../hatch-v3/shapes.cjs")
const { Skin, Mesh, curve, folded, rounded, welded, view, around, dense, flow, corners, rails, arc, flipped } = require("./skin.cjs")
const { Car, sheet, lining, well, wheels, stamped, emblem, ring, seat, tyre, brake, barrel, nested, bowl, wiper, plate, mirror } = require("./details.cjs")
const { ARROW } = require("./seta.cjs")

const WHEELS = sheet("charrete")
const AXLES = [WHEELS.front, WHEELS.rear], HUB = WHEELS.front.r
const ARCH = .337, SILL = .278, LOW = .500

/* ---------- volume ---------- */
// O ombro nasce no canto do farol, passa pelo pé das janelas e morre na lanterna.
const shoulder = curve([[-1.88, .708], [-1.6, .752], [-1.2, .806], [-.72, .858], [0, .872], [.44, .874], [1.0, .892], [1.5, .908], [1.9, .886], [2.14, .858]])
const beltY = z => shoulder(z) + .013
const plan = curve([[-1.92, .712], [-1.75, .742], [-1.45, .766], [-1.1, .778], [-.6, .783], [.6, .785], [1.2, .783], [1.6, .770], [1.9, .748], [2.14, .716]])
// Lateral barriguda: afina para baixo e deita macia no ombro.
const under = curve([[.15, -.085], [.24, -.052], [.32, -.026], [.42, -.009], [.55, 0], [1.4, 0]])
const over = t => -.091 * Math.log(1 + Math.exp((t - .02) / .07))
const lip = curve([[-.4, 0], [-.02, 0], [.015, .004], [.05, .011], [.09, .012], [.4, .012]])
const flank = (y, z) => {
  let x = plan(z) + under(y) + over(y - shoulder(z))
  for (const w of AXLES) if (Math.abs(z - w.z) < .46) x += lip(.415 - Math.hypot(z - w.z, y - HUB)) * smooth((y - .2) / .1)
  return x
}
// Capô com o miolo mais alto: dois vincos que se fecham em direção à grade.
const spine = curve([[-1.90, .722], [-1.87, .736], [-1.82, .753], [-1.7, .776], [-1.45, .816], [-1.2, .852], [-.95, .884], [-.72, .908], [-.6, .915]])
const pleat = z => lerp(.345, .500, clamp((z + 1.80) / 1.08))
const hood = (x, z) => spine(z) - lerp(.010, .034, smooth((z + 1.9) / .5)) * (x / .62) ** 2 - .009 * smooth((x - pleat(z)) / .040)
const trunk = curve([[1.35, .962], [1.5, .950], [1.8, .926], [2.0, .900], [2.08, .884], [2.14, .866]])
const deck = (x, z) => trunk(z) - .030 * (x / .62) ** 2
const top = (x, z) => z < .5 ? lerp(hood(x, z), shoulder(z) + .03, smooth((z + .58) / .10)) : lerp(shoulder(z) + .03, deck(x, z), smooth((z - 1.30) / .10))
const face = folded([[.2, -1.775], [.26, -1.800], [.40, -1.838], [.56, -1.843], [.735, -1.808], [.80, -1.79], [1.2, -1.70]], .012)
const back = folded([[.2, 1.95], [.26, 1.985], [.42, 2.062], [.58, 2.092], [.82, 2.104], [.90, 2.098], [1.2, 2.05]], .012)
const bow = x => .046 * (x / .7) ** 2, stern = x => .026 * (x / .7) ** 2

// Cabine: para-brisa deitado, teto quase plano e vidro de trás bem inclinado.
const ridge = curve([[-.6, 1.17], [-.30, 1.264], [-.20, 1.287], [0, 1.312], [.25, 1.323], [.5, 1.324], [.8, 1.313], [1.0, 1.293], [1.2, 1.25]])
const cabinSide = (y, z) => .702 - .425 * (y - .905) - .030 * smooth((z - .75) / .75) + .006 * Math.sin(Math.PI * clamp((y - .9) / .38))
const screen = (x, y) => -.700 + (y - .915) * 1.365 + lerp(.095, .036, clamp((y - .915) / .37)) * (x / .62) ** 2 - .012 * Math.sin(Math.PI * clamp((y - .915) / .37))
const aft = (x, y) => 1.505 - (y - .945) * 1.41 - lerp(.058, .030, clamp((y - .945) / .34)) * (x / .6) ** 2 + .012 * Math.sin(Math.PI * clamp((y - .945) / .34))

const body = (x, y, z) => {
  const stand = rounded(x - flank(y, z), y - top(x, z), .020)
  const ends = z < 0 ? face(y) + bow(x) - z : z - back(y) + stern(x)
  return rounded(rounded(stand, ends, z < 0 ? .038 : .036), .238 - y, .012)
}
const cabin = (x, y, z) => {
  const across = rounded(x - cabinSide(y, z), y - ridge(z) + .024 * (x / .5) ** 2, .048)
  return rounded(rounded(across, Math.max(screen(x, y) - z, z - aft(x, y)), .026), .845 - y, .01)
}
const skin = new Skin((x, y, z) => welded(body(x, y, z), cabin(x, y, z), .012))

// Para-choques de plástico, peças à parte que abraçam os cantos.
const slab = (reach, r) => new Skin((x, y, z) => rounded(rounded(x - .800 + .012 * smooth((.47 - y) / .05), reach(x, y, z), r), Math.max(y - .562, .430 - y), .012))
const chinLine = folded([[.40, -1.902], [.436, -1.916], [.470, -1.934], [.548, -1.930], [.58, -1.920]], .006)
const heelLine = folded([[.40, 2.140], [.436, 2.158], [.470, 2.180], [.548, 2.176], [.58, 2.166]], .006)
const chin = slab((x, y, z) => chinLine(y) + .052 * (x / .75) ** 2 - z, .070)
const heel = slab((x, y, z) => z - heelLine(y) + .032 * (x / .75) ** 2, .070)

const car = new Car("charrete", WHEELS)

/* ---------- linhas de corte ---------- */
const nose = around({ end: -1, straight: .600, pivot: -1.70, turn: .10 })
const tail = around({ end: 1, straight: .620, pivot: 1.96, turn: .10 })
const foreside = view([-1, -.7, .55]), hindside = view([-1, -.6, -.45])
const side = (path, step) => skin.trace("side", path, step)
const above = (path, step) => skin.trace("top", path, step)
const ahead = path => path.map(([x, y]) => [x, y, face(y) + bow(x)])
const behind = path => path.map(([x, y]) => [x, y, back(y) - stern(x)])
const onNose = (path, step = .014) => skin.drape(nose, ahead(dense(path, step)))
const onTail = (path, step = .014) => skin.drape(tail, behind(dense(path, step)))
const onScreen = path => skin.drape("screen", dense(path, .014).map(([x, y]) => [x, y, screen(x, y)]))
const onAft = path => skin.drape("hatch", dense(path, .014).map(([x, y]) => [x, y, aft(x, y)]))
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
const [f, r] = [WHEELS.front.z, WHEELS.rear.z]
const strip = (a, b, y) => side([[a, y], [b, y]])

// Frente: a abertura dos faróis, dos piscas e da grade é uma só.
const EYE = { low: .568, high: .722, edge: -1.700, inner: .352 }
const eyeTop = onNose([[0, EYE.high], [EYE.inner, EYE.high], [.602, EYE.high]])
const eyeBrow = across(nose, EYE.high, [.602, -1.9], [.8, EYE.edge])
const eyeSide = side([[EYE.edge, EYE.high], [EYE.edge, EYE.low]])
const eyeFoot = across(nose, EYE.low, [.8, EYE.edge], [0, -1.9])
const cheek = eyeFoot.findIndex(p => p[0] <= .650 && p[2] < -1.7)
const eyeEnd = eyeTop[eyeTop.length - 1]
const hoodSeam = above([[eyeEnd[0], eyeEnd[2]], [.622, -1.70], [.650, -.800]])
const hoodRear = above(flow([[.650, -.800], [.45, -.822], [.25, -.834], [0, -.838]]))

const glassSide = onScreen([[.630, .926], [.508, 1.268]])
const glassTop = onScreen(flow([[.508, 1.268], [.4, 1.279], [.2, 1.287], [0, 1.289]]))
const glassFoot = onScreen([[0, .926], [.630, .926]])
const shieldPane = onScreen(corners([[-.482, 1.256], [.482, 1.256], [.598, .948], [-.598, .948]], .045))
const hinge = glassSide[0]
const cowlEnd = above([[.650, -.800], [hinge[0] + .003, hinge[2]]])

const aftSide = onAft([[.500, 1.268], [.612, .962]])
const aftTop = onAft(flow([[0, 1.284], [.2, 1.282], [.38, 1.276], [.500, 1.268]]))
const aftFoot = onAft([[.612, .962], [0, .962]])
const aftPane = onAft(corners([[-.478, 1.254], [.478, 1.254], [.584, .982], [-.584, .982]], .05))

// Portas compridas, com o quebra-vento na ponta.
const shutTop = [-.640, beltY(-.640)], postTop = [.440, beltY(.440)]
const shut = side(flow([shutTop, [-.650, .72], [-.647, .54], [-.630, .40], [-.602, SILL]]))
const post = side(flow([postTop, [.448, .72], [.447, .54], [.440, .40], [.430, SILL]]))
const waist = side(span(60, shutTop[0], postTop[0]).map(z => [z, beltY(z)]))
const FRAME = side(chain([postTop, [.438, 1.1], [.430, 1.258]], [[.430, 1.258], [-.085, 1.258]], flow([[-.085, 1.258], [-.140, 1.248], [-.192, 1.214]]), [[-.192, 1.214], [-.560, .893]], [[-.560, .893], shutTop]))
const doorFrame = rev(chain(rev(waist), side([shutTop], 1), rev(FRAME))).slice(0, -1)
const doorGlass = side(dense(corners([[-.208, .903, .008], [.392, .908, .008], [.388, 1.232, .012], [-.092, 1.232, .045], [-.208, 1.150, .008]], .01), .016))
const vent = side(dense(corners([[-.494, .901, .008], [-.238, .903, .008], [-.238, 1.124, .008]], .01), .016))
const rearOpening = side(dense(corners([[.468, .896, .012], [1.090, .914, .07], [1.186, .962, .035], [1.010, 1.205, .07], [.900, 1.258, .06], [.460, 1.258, .012]], .02), .016))
const rearPane = side(dense(corners([[.492, .916, .010], [1.082, .934, .06], [1.154, .970, .03], [.990, 1.192, .06], [.888, 1.236, .05], [.484, 1.236, .010]], .02), .016))
const louvre = side(dense(corners([[1.268, .986], [1.346, .986], [1.110, 1.176], [1.052, 1.176]], .010), .012))
const handle = side(corners([[.392, .776], [.268, .776], [.268, .820], [.392, .820]], .016))

const DRIP = .520
const roofLine = above([[DRIP, glassTop[0][2] + .008], [DRIP, aftSide[0][2] - .008]])
const LAMP = { low: .600, high: .784, inner: .455, edge: 1.985 }
const LID = .535
const lidFront = above(flow([[0, 1.512], [.3, 1.506], [.594, 1.470]]))
const lidEnd = lidFront[lidFront.length - 1]
const lidSide = above([[lidEnd[0], lidEnd[2]], [.578, 1.75], [.546, 2.035]])
const lidDown = onTail([[LID, .846], [LID, LAMP.high]])
const lampTop = onTail([[LID, LAMP.high], [LAMP.inner, LAMP.high]])
const lampOver = onTail([[LID, LAMP.high], [.665, LAMP.high]])
const lampBrow = across(tail, LAMP.high, [.665, 2.1], [.8, LAMP.edge])
const lampSide = side([[LAMP.edge, LAMP.high], [LAMP.edge, LAMP.low]])
const lampFoot = across(tail, LAMP.low, [.8, LAMP.edge], [.665, 2.1])
const lampUnder = onTail([[.665, LAMP.low], [LAMP.inner, LAMP.low]])
const lampInner = onTail([[LAMP.inner, LAMP.low], [LAMP.inner, LAMP.high]])

/* ---------- chapa ---------- */
const PAINT = { gap: .0045, bevel: .0022, depth: .014 }
const paint = car.mesh("pintura")
const lips = AXLES.map(w => skin.trace("side", rails(arc(w.z, HUB, .347, -4, 184, 60), [-.004, .004], .02), 1))
// O ombro dobra macio, mas depressa: sem estas linhas o reflexo serrilha.
const roll = (from, to) => skin.trace("side", rails(span(60, from, to).map(z => [z, shoulder(z)]), [-.150, -.110, -.080, -.055, -.032, -.012, .004], .03), 1)
const creases = skin.trace("top", rails(span(24, -1.80, -.86).map(z => [-pleat(z), z]), [-.008, .000, .008, .020, .032, .040, .048], .03), 1)
skin.panel(paint, { ...PAINT, from: "hoodFront", outline: loop(chain(eyeTop, hoodSeam, hoodRear)), seeds: [...creases, ...flipped(creases)], step: .06 })

const fender = chain(rev(hoodSeam), eyeBrow, eyeSide, eyeFoot.slice(0, cheek + 1), onNose([[eyeFoot[cheek][0], EYE.low], [eyeFoot[cheek][0], LOW]]),
  side([[-1.72, LOW], [f - reach(LOW), LOW]]), rev(rim(WHEELS.front, turn(SILL), 180 - turn(LOW))), strip(f + reach(SILL), -.602, SILL), rev(shut), [hinge], rev(cowlEnd))
car.pair("pintura", mesh => skin.panel(mesh, { ...PAINT, from: foreside, outline: fender, seeds: [...lips[0], ...roll(-1.66, -.66)], step: .04 }))
skin.panel(paint, { ...PAINT, from: nose, outline: loop(chain(rev(eyeFoot.slice(cheek)), onNose([[eyeFoot[cheek][0], EYE.low], [eyeFoot[cheek][0], LOW], [0, LOW]]))) })
car.pair("pintura", mesh => skin.panel(mesh, { ...PAINT, from: "shoulder", outline: chain(waist, post, strip(.430, -.602, SILL), rev(shut)), holes: [handle], seeds: roll(-.62, .43), step: .04 }))

const quarter = chain(glassSide, roofLine, aftSide, lidSide, lidDown, lampOver, lampBrow, lampSide, lampFoot, onTail([[.665, LAMP.low], [.665, LOW]]), side([[1.99, LOW], [r + reach(LOW), LOW]]),
  rim(WHEELS.rear, turn(LOW), 180 - turn(SILL)), strip(r - reach(SILL), .430, SILL), rev(post), FRAME, [hinge])
const cap = side(ring(.048, 28, [1.60, .720]))
const shell = holes => skin.panel(new Mesh(), { ...PAINT, from: hindside, outline: quarter, holes, most: 9000, seeds: [...lips[1], ...roll(.46, 1.95)], step: .04 })
car.put("pintura", shell([rearOpening, louvre, cap])).put("pintura", shell([rearOpening, louvre]).mirrored())

skin.panel(paint, { ...PAINT, from: "top", outline: loop(chain(rev(glassTop), roofLine, rev(aftTop))), step: .07 })
// Chapa curta entre o vidro e a tampa do porta-malas.
skin.panel(paint, { ...PAINT, from: "hatch", outline: loop(chain(rev(aftFoot), rev(lidFront))) })
skin.panel(paint, { ...PAINT, from: "hatch", outline: loop(chain(lidFront, lidSide, lidDown, lampTop, rev(lampInner), onTail([[LAMP.inner, LAMP.low], [0, LAMP.low]]))), step: .05 })
skin.panel(paint, { ...PAINT, from: tail, outline: loop(chain(onTail([[0, LAMP.low], [LAMP.inner, LAMP.low]]), rev(lampUnder), onTail([[.665, LAMP.low], [.665, LOW], [0, LOW]]))) })

// Saias pintadas por baixo dos para-choques, e a soleira entre as rodas.
const FOOT = .262
const slots = [onNose(corners([[.215, .336], [.470, .336], [.470, .392], [.215, .392]], .010))]
const apron = (look, on, w, end) => loop(chain(on([[0, LOW], [.60, LOW]]), across(look, LOW, [.60, end * 2.1], [.8, w.z + end * reach(LOW)]), rim(w, ...(end < 0 ? [180 - turn(LOW), 180 - turn(FOOT)] : [turn(LOW), turn(FOOT)]), 14),
  across(look, FOOT, [.8, w.z + end * reach(FOOT)], [0, end * 2.1])))
skin.panel(paint, { ...PAINT, from: nose, outline: apron(nose, onNose, WHEELS.front, -1), holes: [slots[0], flipped(slots[0])], step: .05 })
skin.panel(paint, { ...PAINT, from: tail, outline: apron(tail, onTail, WHEELS.rear, 1), step: .05 })
car.pair("preto", mesh => skin.panel(mesh, { from: nose, outline: slots[0], gap: .001, bevel: 0, sink: .035, depth: -.034 }))
for (const y of [.350, .364, .378]) car.pair("preto", () => tube(onNose([[.217, y], [.468, y]]).map(p => add(p, [0, 0, .010])), .0042, 6))
car.pair("pintura", mesh => skin.panel(mesh, { ...PAINT, from: "side", sink: -.004, depth: .018, step: .06, outline: chain(strip(f + reach(SILL), r - reach(SILL), SILL), rim(WHEELS.rear, 180 - turn(SILL), 180 - turn(.246), 5), strip(r - reach(.246), f + reach(.246), .246), rim(WHEELS.front, turn(.246), turn(SILL), 5)) }))

// Borrachão com um filete cromado, na linha dos para-choques.
const STRIP = .506
const RUB = [[-.002, -.032], [.009, -.030], [.013, -.022], [.013, .022], [.009, .030], [-.002, .032]]
const LINE = [[.010, .011], [.0155, .012], [.0165, .016], [.0155, .020], [.010, .021]]
for (const [a, b] of [[f + reach(STRIP) + .004, -.651], [-.645, .444], [.450, r - reach(STRIP) - .004]]) {
  car.pair("preto", mesh => skin.moulding(mesh, strip(a, b, STRIP), RUB))
  car.pair("friso", mesh => skin.moulding(mesh, strip(a + .003, b - .003, STRIP), LINE))
}

/* ---------- para-choques ---------- */
const guard = (part, end, w, line, curveBy, tag) => {
  const look = { end, straight: .60, pivot: end < 0 ? -1.74 : 1.98, turn: .12 }
  const over = around({ ...look, dive: .35 }), plain = around(look)
  const front = path => part.drape(plain, dense(path, .016).map(([x, y]) => [x, y, line(y) - end * curveBy * (x / .75) ** 2]))
  const flat = path => part.trace("side", path, .016)
  const wheel = y => w.z + end * reach(y)
  const rimmed = (from, to) => part.trace("side", span(12, from, to).map(y => [wheel(y), y]), 1)
  const middle = y => chain(front([[0, y], [.70, y]]), flat([[end * (Math.abs(line(y)) - .15), y], [wheel(y), y]]))
  const inner = end < 0 ? [[.782, wheel(.556)], [.765, -1.66], [.735, -1.745], [.640, -1.800], [0, -1.842]] : [[.782, wheel(.556)], [.765, 1.90], [.735, 1.985], [.640, 2.055], [0, 2.082]]
  part.panel(car.mesh("preto" + tag), { from: over, outline: loop(chain(middle(.440), rimmed(.440, .554), part.trace("top", inner, .02))), gap: .002, bevel: .002, depth: .03, step: .05, most: 6000 })
  car.put("friso" + tag, part.moulding(new Mesh(), chain(rev(flipped(middle(.541))), middle(.541)), [[-.002, -.007], [.0035, -.006], [.0045, 0], [.0035, .006], [-.002, .007]]))
}
guard(chin, -1, WHEELS.front, chinLine, .052, "")
guard(heel, 1, WHEELS.rear, heelLine, .032, "")

/* ---------- vidros ---------- */
const PANE = { gap: 0, bevel: 0, wall: false }
const RUBBER = { gap: .002, bevel: .002, depth: .012 }
const shield = loop(chain(rev(glassTop), rev(glassSide), rev(glassFoot)))
const aftGlass = loop(chain(aftTop, aftSide, aftFoot))
for (const [from, outline, pane] of [["screen", shield, shieldPane], ["hatch", aftGlass, aftPane]]) {
  skin.panel(car.mesh("trim"), { ...RUBBER, from, outline, holes: [pane], sink: 0 })
  skin.panel(car.mesh("vidroEscuro"), { ...PANE, from, outline: pane, sink: .006 })
  // Filete cromado na borracha.
  skin.moulding(car.mesh("friso"), from === "screen" ? onScreen(corners([[-.500, 1.268], [.500, 1.268], [.618, .938], [-.618, .938]], .05)) : onAft(corners([[-.492, 1.264], [.492, 1.264], [.600, .972], [-.600, .972]], .05)), [[-.002, -.005], [.004, -.004], [.005, 0], [.004, .004], [-.002, .005]], { closed: true, up: [0, 1, .1] })
}
car.pair("trim", mesh => skin.panel(mesh, { ...RUBBER, from: "roofside", outline: doorFrame, holes: [doorGlass, vent], sink: .002 }))
car.pair("trim", mesh => skin.panel(mesh, { ...RUBBER, from: "roofside", outline: rearOpening, holes: [rearPane], sink: .001 }))
for (const pane of [doorGlass, vent, rearPane]) car.pair("vidroEscuro", mesh => skin.panel(mesh, { ...PANE, from: "side", outline: pane, sink: .007 }))
const FILLET = [[-.002, -.0055], [.0045, -.0045], [.006, 0], [.0045, .0045], [-.002, .0055]]
car.pair("friso", mesh => skin.moulding(mesh, side(span(50, -.630, .436).map(z => [z, beltY(z) + .001])), FILLET))
car.pair("friso", mesh => skin.moulding(mesh, rearOpening, FILLET, { closed: true, up: [0, 1, .2] }))
// Persiana da coluna de trás: o fundo e as aletas.
car.pair("preto", mesh => skin.panel(mesh, { from: "roofside", outline: louvre, gap: .002, bevel: .002, sink: .010, depth: -.006 }))
for (const t of span(9, .06, .94)) {
  const y = lerp(.990, 1.172, t), z = lerp(1.268, 1.052, t), w = lerp(.074, .054, t)
  car.pair("preto", () => tube(side([[z + .004, y], [z + w - .004, y]], .02), .0042, 6))
}

// Grelhas entre o capô e o para-brisa.
skin.panel(car.mesh("preto"), { from: "top", outline: loop(chain(rev(hoodRear), cowlEnd, rev(glassFoot))), gap: .003, bevel: .001, depth: .01, sink: .004 })

/* ---------- faróis e grade ---------- */
const CUT = .575
const head = onNose(corners([[EYE.inner + .010, EYE.low + .004], [CUT, EYE.low + .004], [CUT, EYE.high - .005], [EYE.inner + .010, EYE.high - .005]], .008))
car.pair("cromado", mesh => skin.panel(mesh, { from: nose, outline: head, gap: .004, bevel: 0, sink: .068, depth: -.065 }))
car.pair("lens", mesh => skin.panel(mesh, { from: nose, outline: head, gap: .002, bevel: .003, depth: .012, sink: -.003 }))
const eye = nested(skin, nose, { at: [.468, .646, -1.80], way: [0, 0, -1], size: [.096, .066], deep: .05, square: 5 })
for (const s of [1, -1]) bowl(car, s, eye)
const wrapped = chain(onNose([[CUT + .008, EYE.low + .004], [CUT + .008, EYE.high - .005]]), across(nose, EYE.high - .005, [CUT + .008, -1.9], [.8, EYE.edge - .003]), side([[EYE.edge - .003, EYE.high - .005], [EYE.edge - .003, EYE.low + .004]]), across(nose, EYE.low + .004, [.8, EYE.edge - .003], [CUT + .008, -1.9])).slice(0, -1)
car.pair("pisca", mesh => skin.panel(mesh, { from: nose, outline: wrapped, gap: .002, bevel: .003, depth: .014, sink: -.002, step: .03 }))
// Grade funda, com moldura e aletas largas inclinadas.
const MOUTH = { x: .345, low: EYE.low + .004, high: EYE.high - .004 }
const mouth = onNose(corners([[-MOUTH.x, MOUTH.low], [MOUTH.x, MOUTH.low], [MOUTH.x, MOUTH.high], [-MOUTH.x, MOUTH.high]], .006))
skin.panel(car.mesh("preto"), { from: nose, outline: mouth, gap: .001, bevel: 0, sink: .050, depth: -.049 })
const SLAT = { x: .305, low: MOUTH.low + .020, high: MOUTH.high - .016 }
for (const y of span(5, SLAT.low, SLAT.high)) {
  car.put("preto", roundedBox([SLAT.x * 2, .0135, .034], .004, 1).place(([x, v, z]) => [x, y + v - z * .25, face(y) + bow(x) + .022 + z]))
}
for (const s of [-1, 1]) car.put("preto", roundedBox([.040, MOUTH.high - MOUTH.low, .030], .005).place(([x, v, z]) => [s * (.323 + x + z * .5), (MOUTH.low + MOUTH.high) / 2 + v, face(.645) + bow(.33) + .020 + z]))
const badge = (at, tilt, end, size) => {
  const c = Math.cos(tilt), s = Math.sin(tilt), { metal, dark } = emblem(ARROW, size)
  const place = ([x, y, z]) => [at[0] + x * end, at[1] + y * c + z * s, at[2] + end * (z * c - y * s)]
  car.put("friso", metal.place(place)); car.put("serigrafia", dark.place(place))
}
badge([0, .648, face(.648) - .002], .20, -1, .043)

/* ---------- lanternas ---------- */
// Três andares: pisca em cima, freio no meio e ré embaixo.
const TIERS = [LAMP.low + .003, .655, .722, LAMP.high - .003]
const INNER = LAMP.inner + .003, CORNER = .600
const cell = (name, path) => car.pair(name, mesh => skin.panel(mesh, { from: tail, outline: path, gap: .004, bevel: .002, depth: .014, sink: -.001, step: .03 }))
const wrap = (a, low, high) => chain(onTail([[a, high], [a, low]]), across(tail, low, [a, 2.1], [.8, LAMP.edge + .003]), side([[LAMP.edge + .003, low], [LAMP.edge + .003, high]]), across(tail, high, [.8, LAMP.edge + .003], [a, 2.1])).slice(0, -1)
cell("lanternaBranca", wrap(INNER, TIERS[0], TIERS[1]))
cell("brake", onTail([[INNER, TIERS[1]], [CORNER, TIERS[1]], [CORNER, TIERS[2]], [INNER, TIERS[2]], [INNER, TIERS[1]]]).slice(0, -1))
cell("lanterna", wrap(CORNER, TIERS[1], TIERS[2]))
cell("pisca", wrap(INNER, TIERS[2], TIERS[3]))

/* ---------- miudezas ---------- */
const gutter = chain(onScreen([[.638, .935], [.516, 1.262]]).map(p => skin.drape("roofside", [add(p, [.006, 0, .010])])[0]), above([[DRIP + .002, glassTop[0][2] + .02], [DRIP + .002, aftSide[0][2] - .010]], .03))
car.pair("trim", mesh => skin.moulding(mesh, gutter, [[-.004, -.007], [.006, -.006], [.009, 0], [.006, .006], [-.004, .007]], { up: [1, .4, 0] }))
skin.panel(car.mesh("pintura"), { from: "side", outline: cap, gap: .003, bevel: .003, depth: .012, sink: -.001 })
car.pair("preto", mesh => skin.panel(mesh, { from: "side", outline: handle, gap: .001, bevel: 0, sink: .018, depth: -.017 }))
car.pair("friso", () => {
  const p = side([[.33, .806], [.331, .806]], 1)[0]
  return roundedBox([.014, .017, .100], .005).place(([x, y, z]) => [p[0] + .003 + x, p[1] + y, p[2] + z])
})
mirror(car, { at: [.812, .930, -.500], size: [.080, .054, .052], root: [.712, .905, -.545], material: "preto", square: 5 })
const lay = path => path.map(([x, z]) => above([[x, z], [x, z + 1e-4]], 1)[0])
wiper(car, skin, lay, { from: [-.52, -.612], to: [-.08, -.688], pivot: [-.05, -.752] })
wiper(car, skin, lay, { from: [.06, -.688], to: [.50, -.622], pivot: [.42, -.735] })
car.put("friso", lathe([[.014, -.004], [.014, .004], [.010, .006], [0, .005]], 20).place(([x, y, z]) => [x, .805 + y, back(.805) - .001 + z]))
plate(car, "PlateFront", { at: [0, .452, chinLine(.47) - .004], end: -1 })
plate(car, "PlateRear", { at: [0, .690, back(.690)], end: 1 })
car.put("cromado_Pipe", tube([[.360, .262, 1.72], [.360, .256, 1.92], [.360, .246, 2.075]], .021, 16))
car.points.Pipe = [.360, .246, 2.075]

/* ---------- rodas ---------- */
wheels(car, (put, size) => {
  const width = .175, bead = .179, w = seat(width)
  tyre(put, { r: size, rim: bead, width })
  brake(put, { rim: bead })
  put("aroLiga", barrel(bead, w - .002))
  // Aço estampado: dez janelas compridas em volta de um miolo fundo.
  const holes = range(10, i => {
    const a = (i + .5) / 10 * Math.PI * 2
    const oval = corners([[.112, -.021, .012], [.148, -.031, .012], [.148, .031, .012], [.112, .021, .012]], .012, 6)
    return oval.map(([p, q]) => [Math.cos(a) * p - Math.sin(a) * q, Math.sin(a) * p + Math.cos(a) * q])
  })
  const rise = (x, y) => {
    const d = Math.hypot(x, y)
    return w - .030 + .014 * smooth((d - .150) / .012) + .012 * smooth((.112 - d) / .020) - .012 * smooth((.080 - d) / .014)
  }
  put("aroLiga", stamped({ outline: ring(.173, 72), holes, seeds: [.163, .156, .150, .110, .100, .092, .080, .072, .066].flatMap(d => ring(d, Math.round(d * 420))), rise, depth: .016, step: .022, turn: 14 }))
  for (const p of ring(.052, 4)) put("bolt", lathe([[.0085, w - .034], [.0085, w - .022], [.006, w - .020], [0, w - .020]], 6).place(q => add(q, [p[0], p[1], 0])))
  put("trim", lathe([[.036, w - .034], [.035, w - .014], [.030, w - .009], [0, w - .008]], 28))
})

/* ---------- escuro por trás ---------- */
const wells = AXLES.map(w => ({ z: w.z, y: HUB, r: ARCH, deep: .44, low: .25 }))
lining(car, skin, { from: -1.68, to: 1.98, floor: .262, inset: .03, wells, open: [{ from: nose, outline: head }] })
for (const w of wells) well(car, skin, w)

car.tell({
  wide: .79, rim: .179, tyre: .175, hood: [-.27, 1.205, -.66], exit: [.80, .15, .70], covered: ["_PlateF"],
  surface: { defogger: [.985, 1.255, .43, .036], seats: [.32, 1.0, .33, 1.05], far_window: [.90, 1.24, -.60, 1.20], far_post: [.44, .63], sheet: [-1.95, 4.15] },
  optics: { split: 9, bulb: [.468, .646, .050], blinker_bulb: [9, 9] },
})

// Linhas que o interior e as peças da oficina também seguem.
module.exports = {
  skin, chin, heel, car, belt: beltY, screen, spine, onScreen, onAft, side, loop, chain, behind, back, stern, aft,
  lines: { glassSide, glassTop, glassFoot, roofLine, aftTop, aftSide, aftFoot, shieldPane, aftPane, doorGlass, vent, rearPane },
}
if (require.main === module) car.save(process.argv[2] ?? path.resolve(__dirname, "../../../generated/lab"))
