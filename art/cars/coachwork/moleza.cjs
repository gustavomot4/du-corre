// Rolê Moleza 2.0: sedã médio de duas portas de 1988, comprido e reto, com muita
// janela atrás, frente baixa em cunha e para-choques envolventes de plástico.
// Medidas e fotos de referência no README. Metros, +X à direita, +Y para cima,
// frente em -Z.

const path = require("node:path")
const { clamp, smooth, lerp, add, sub, scale, unit, range, span, Soup, roundedBox, lathe, tube } = require("../hatch-v3/shapes.cjs")
const { Skin, Mesh, curve, folded, rounded, welded, view, around, dense, flow, corners, rails, arc, flipped, sweep } = require("./skin.cjs")
const { Car, sheet, lining, well, wheels, stamped, emblem, ring, seat, tyre, brake, barrel, bowl, wiper, plate, mirror } = require("./details.cjs")
const { ARROW } = require("./seta.cjs")

const WHEELS = sheet("moleza")
const AXLES = [WHEELS.front, WHEELS.rear], HUB = WHEELS.front.r
const ARCH = .355, SILL = .285, LOW = .500
const [f, r] = [WHEELS.front.z, WHEELS.rear.z]

/* ---------- volume ---------- */
// Dobra de meia quina que liga o farol à lanterna. Dali para cima não há degrau: a
// lateral segue deitando até virar vidro, como no carro de verdade.
const shoulder = curve([[-1.95, .724], [-1.83, .738], [-1.6, .765], [-1.2, .793], [-.72, .810], [-.2, .817], [.7, .823], [1.6, .826], [2.15, .826]])
const beltY = z => .829 + (z + .755) * .008
const plan = curve([[-2.02, .732], [-1.86, .756], [-1.7, .776], [-1.5, .793], [-1.2, .805], [-.8, .811], [.8, .811], [1.3, .807], [1.6, .794], [1.9, .775], [2.15, .752]])
const under = curve([[.15, -.066], [.22, -.040], [.28, -.022], [.35, -.009], [.44, -.001], [.50, 0], [1.4, 0]])
const tilt = folded([[-.6, 0], [-.26, 0], [-.12, .012], [0, .034], [.04, .050], [.5, .245]], .020)
// Aba larga em volta das rodas, que some antes de chegar ao borrachão.
const lip = curve([[-.4, 0], [-.004, 0], [.010, .0045], [.030, .0095], [.058, .0135], [.4, .0135]])
const flank = (y, z) => {
  let x = plan(z) + under(y) - tilt(y - shoulder(z))
  for (const w of AXLES) if (Math.abs(z - w.z) < .46) x += lip(.432 - Math.hypot(z - w.z, y - HUB)) * smooth((y - .47) / .10)
  return x
}
// Capô plano entre dois vincos, que nascem no canto de dentro dos faróis e abrem até
// o para-brisa. Dos vincos para fora ele cai em direção ao para-lama.
const ramp = (u, soft) => (u + Math.sqrt(u * u + soft * soft)) / 2
const spine = curve([[-1.96, .730], [-1.935, .756], [-1.905, .780], [-1.86, .802], [-1.81, .819], [-1.76, .832], [-1.71, .845], [-1.61, .864], [-1.51, .879], [-1.31, .905], [-1.11, .927], [-.91, .946], [-.82, .952], [-.6, .962]])
const pleat = z => lerp(.420, .566, clamp((z + 1.86) / .98))
const seam = curve([[-1.95, .722], [-1.83, .758], [-1.6, .812], [-1.2, .859], [-.82, .884], [-.6, .892]])
const hood = (x, z) => {
  const inner = pleat(z), fall = Math.max(.08, (spine(z) - .010 - seam(z)) / (.680 - inner))
  const more = Math.max(0, .46 - fall)
  return spine(z) - .010 * Math.min(x / inner, 1.3) ** 2 - fall * ramp(x - inner, .012) - more * ramp(x - .700, .030)
}
const trunk = curve([[1.35, .976], [1.54, .964], [1.59, .959], [1.69, .950], [1.79, .940], [1.89, .927], [1.99, .909], [2.09, .888], [2.13, .876], [2.2, .85]])
const deck = (x, z) => {
  const edge = trunk(z) - lerp(.036, .012, smooth((z - 1.55) / .55))
  return trunk(z) - (trunk(z) - edge) * Math.min(x / .68, 1.1) ** 2 - .46 * ramp(x - .692, .024)
}
const top = (x, z) => z < .5 ? lerp(hood(x, z), shoulder(z) + .055, smooth((z + .66) / .10)) : lerp(shoulder(z) + .055, deck(x, z), smooth((z - 1.28) / .14))
// A frente é uma cunha: deita para trás de baixo para cima e faz um bico de leve no meio.
const face = folded([[.15, -1.93], [.24, -1.972], [.29, -1.990], [.40, -2.008], [.545, -2.002], [.562, -1.996], [.700, -1.946], [.737, -1.930], [.78, -1.906], [.84, -1.86], [1.2, -1.56]], .012)
const bow = x => .088 * (Math.sqrt(x * x + .0009) - .03) + .026 * x * x
const back = folded([[.15, 2.03], [.30, 2.108], [.345, 2.127], [.40, 2.142], [.543, 2.150], [.761, 2.152], [.80, 2.146], [.868, 2.130], [.90, 2.115], [1.2, 1.98]], .012)
const stern = x => .030 * (x / .7) ** 2

// Cabine alta e envidraçada: teto quase plano, vidros inclinados na frente e atrás.
const ridge = curve([[-.6, 1.27], [-.31, 1.331], [-.21, 1.341], [-.11, 1.347], [.09, 1.355], [.19, 1.358], [.49, 1.358], [.69, 1.350], [.89, 1.335], [1.04, 1.318], [1.2, 1.292]])
const cabinSide = (y, z) => .757 - .360 * (y - .85) - .13 * Math.max(0, y - .85) ** 2 - .012 * smooth((z - .95) / .6)
const glassLine = curve([[.80, -1.048], [.90, -.908], [.952, -.835], [1.006, -.760], [1.077, -.660], [1.181, -.510], [1.241, -.410], [1.299, -.312], [1.327, -.262], [1.42, -.09]])
const screen = (x, y) => glassLine(y) + lerp(.135, .040, clamp((y - .93) / .37)) * (x / .67) ** 2
const aft = (x, y) => 1.540 - (y - .974) * 1.42 - lerp(.094, .046, clamp((y - .94) / .34)) * (x / .67) ** 2

const body = (x, y, z) => {
  const stand = rounded(x - flank(y, z), y - top(x, z), .022)
  const ends = z < 0 ? face(y) + bow(x) - z : z - back(y) + stern(x)
  return rounded(rounded(stand, ends, z < 0 ? .042 : .034), .222 - y, .012)
}
const cabin = (x, y, z) => {
  const across = rounded(x - cabinSide(y, z), y - ridge(z) + .030 * (x / .5) ** 2, .036)
  return rounded(rounded(across, Math.max(screen(x, y) - z, z - aft(x, y)) * .62, .020), .80 - y, .01)
}
// Os pés das colunas escorrem para os para-lamas, na frente e atrás. Perto da lateral
// a emenda volta a ser curta, senão a chapa estufa embaixo do ombro.
const melt = (x, z) => lerp(.010, .050, smooth((x - .60) / .08) * smooth((.732 - x) / .04) * Math.max(smooth((z - 1.30) / .25), smooth((-.60 - z) / .12)))
const skin = new Skin((x, y, z) => welded(body(x, y, z), cabin(x, y, z), melt(x, z)))

// Para-choques envolventes: uma faixa em pé, com a beirada de cima chanfrada.
const BAND = { low: .398, line: .503, front: .560, rear: .548 }
const sleeve = folded([[.36, .024], [.400, .010], [.425, .001], [.44, 0], [.500, 0], [.512, .002], [.548, .012], [.60, .02]], .004)
const slab = (reach, r, high) => new Skin((x, y, z) => rounded(rounded(x - .820 + sleeve(y), reach(x, y, z), r), Math.max(y - high, BAND.low - .008 - y), .007))
const chinLine = folded([[.36, -2.062], [.400, -2.080], [.425, -2.094], [.500, -2.100], [.512, -2.095], [.560, -2.042], [.60, -2.00]], .004)
const heelLine = folded([[.36, 2.230], [.400, 2.246], [.425, 2.259], [.500, 2.264], [.512, 2.259], [.548, 2.210], [.60, 2.15]], .004)
const chin = slab((x, y, z) => chinLine(y) + 1.12 * bow(x) - z, .085, BAND.front)
const heel = slab((x, y, z) => z - heelLine(y) + .034 * (x / .7) ** 2, .085, BAND.rear)

const car = new Car("moleza", WHEELS)

/* ---------- linhas de corte ---------- */
const nose = around({ end: -1, straight: .600, pivot: -1.76, turn: .10 })
const tail = around({ end: 1, straight: .630, pivot: 2.00, turn: .10 })
const foreside = view([-1, -.7, .55]), hindside = view([-1, -.6, -.45])
const side = (path, step) => skin.trace("side", path, step)
const above = (path, step) => skin.trace("top", path, step)
const ahead = path => path.map(([x, y]) => [x, y, face(y) + bow(Math.abs(x))])
const behind = path => path.map(([x, y]) => [x, y, back(y) - stern(x)])
const onNose = (path, step = .014) => skin.drape(nose, ahead(dense(path, step)))
const onTail = (path, step = .014) => skin.drape(tail, behind(dense(path, step)))
const onScreen = path => skin.drape("screen", dense(path, .014).map(([x, y]) => [x, y, screen(x, y)]))
const onAft = path => skin.drape("hatch", dense(path, .014).map(([x, y]) => [x, y, aft(x, y)]))
// Dá a volta no canto. SIDE marca a ponta que cai na lateral, onde a chapa disser.
const SIDE = .9
const across = (look, y, a, b) => {
  const at = (x, v, z) => [look.flat(x === SIDE ? side([[z, v], [z, v + 1e-5]], 1)[0] : [x, v, z])[0], v]
  return dense([at(a[0], a[2] ?? y, a[1]), at(b[0], b[2] ?? y, b[1])], .012).map(q => skin.at(look, q))
}
const rev = path => [...path].reverse()
const loop = path => [...path, ...rev(flipped(path))].filter((p, i, all) => {
  const q = all[(i + 1) % all.length]
  return Math.hypot(p[0] - q[0], p[1] - q[1], p[2] - q[2]) > 1e-5
})
const chain = (...parts) => parts.flatMap((p, i) => i ? p.slice(1) : p)
const turn = y => Math.asin((y - HUB) / ARCH) * 180 / Math.PI
const rim = (w, from, to, n = 40) => side(arc(w.z, HUB, ARCH, from, to, n), 1)
const reach = y => Math.sqrt(ARCH ** 2 - (y - HUB) ** 2)
const strip = (a, b, y) => side([[a, y], [b, y]])

// Frente: faróis, piscas e grade moram numa abertura só. No meio o capô desce mais,
// e a grade fica mais baixa que os faróis.
const EYE = { low: .562, high: .735, brow: .700, edge: [-1.846, -1.904] }
const eyeTop = onNose(chain(corners([[0, EYE.brow, 0], [.388, EYE.brow, .020], [.424, EYE.high, .020], [.650, EYE.high, 0]])))
const eyeBrow = across(nose, EYE.high, [.650, -2.0], [SIDE, EYE.edge[0]])
const eyeSide = side([[EYE.edge[0], EYE.high], [EYE.edge[1], EYE.low]])
const eyeFoot = across(nose, EYE.low, [SIDE, EYE.edge[1]], [0, -2.0])
const cheek = eyeFoot.findIndex(p => p[0] <= .660 && p[2] < -1.85)
const eyeEnd = eyeTop[eyeTop.length - 1]
const hoodSeam = above([[eyeEnd[0], eyeEnd[2]], [.664, -1.83], [.702, -.768]])
const hoodRear = above(flow([[.702, -.768], [.6, -.818], [.45, -.868], [.25, -.905], [0, -.918]]))

const glassSide = onScreen([[.680, .928], [.524, 1.300]])
const glassTop = onScreen(flow([[.524, 1.300], [.4, 1.309], [.2, 1.316], [0, 1.318]]))
const glassFoot = onScreen(flow([[0, .952], [.2, .950], [.45, .942], [.680, .928]]))
const shieldPane = onScreen(corners([[-.500, 1.288], [.500, 1.288], [.648, .950], [0, .970, 0], [-.648, .950]], .045))
const hinge = glassSide[0]
const cowlEnd = above([[.702, -.768], [hinge[0] + .003, hinge[2]]])

const aftSide = onAft([[.512, 1.284], [.676, .944]])
const aftTop = onAft(flow([[0, 1.298], [.2, 1.296], [.38, 1.291], [.512, 1.284]]))
const aftFoot = onAft(flow([[.676, .944], [.45, .956], [.2, .963], [0, .965]]))
const aftPane = onAft(corners([[-.488, 1.268], [0, 1.281, 0], [.488, 1.268], [.642, .962], [0, .982, 0], [-.642, .962]], .05))

// Porta comprida com quebra-vento. A coluna do meio é preta e deitada para trás.
const shutTop = [-.755, beltY(-.755)], postTop = [.456, beltY(.456)]
const shut = side(flow([shutTop, [-.782, .755], [-.802, .66], [-.806, .58], [-.799, .46], [-.776, .36], [-.752, SILL]]))
const post = side(flow([postTop, [.472, .79], [.488, .735], [.493, .67], [.494, .55], [.493, .40], [.490, SILL]]))
const waist = side(span(60, shutTop[0], postTop[0]).map(z => [z, beltY(z)]))
const LINTEL = 1.277, HEEL = [1.226, beltY(1.226)]
const slope = [[-.318, 1.178], [-.553, 1.000], shutTop]
// Uma janela só na chapa, da porta até a coluna de trás: as molduras pretas enchem o vão.
const doorFrame = side(dense(corners([[...shutTop, 0], [...postTop, 0], [.537, LINTEL, 0], [-.188, LINTEL, .050], [...slope[0], 0], [...slope[1], .02]], .01), .016, true), 1)
const rearOpening = side(dense(corners([[postTop[0] + .0005, postTop[1], 0], [...HEEL, .012], [1.224, .984, .030], [.930, 1.262, .035], [.868, LINTEL, .040], [.5375, LINTEL, 0]], .01), .016, true), 1)
const GLAZE = side(chain(dense([postTop, HEEL], .016), dense(chain(corners([[...HEEL, .012], [1.224, .984, .030], [.930, 1.262, .035], [.868, LINTEL, .040], [-.188, LINTEL, .050], [...slope[0], 0], [...slope[1], .02], [...shutTop, 0]])), .016)), 1)
const doorGlass = side(dense(corners([[-.262, beltY(0) + .024, .008], [.416, beltY(.4) + .024, .008], [.497, 1.256, .012], [-.140, 1.256, .050], [-.194, 1.226, .008]], .01), .016))
const vent = side(dense(corners([[-.678, .856, .008], [-.291, .858, .008], [-.226, 1.202, .008], [-.300, 1.152, .02], [-.540, .970, .02]], .01), .016))
const rearPane = side(dense(corners([[.535, .862, .010], [1.197, .866, .014], [1.195, .970, .030], [.914, 1.236, .035], [.858, 1.256, .040], [.606, 1.256, .010]], .02), .016))
const louvre = side(dense(corners([[1.258, .950], [1.452, .950], [1.350, 1.024], [1.212, 1.024]], .008), .012))
const handle = side(corners([[.400, .728], [.268, .728], [.268, .782], [.400, .782]], .018))

const DRIP = .545
const roofLine = above([[DRIP, glassTop[0][2] + .008], [DRIP, aftSide[0][2] - .008]])
const LAMP = { low: .580, high: .752, inner: .430, edge: 2.104 }
const LID = .672
const lidFront = above(flow([[0, 1.615], [.3, 1.606], [.682, 1.562]]))
const lidEnd = lidFront[lidFront.length - 1]
const lidSide = above([[lidEnd[0], lidEnd[2]], [.680, 1.85], [LID, 2.085]])
const lidDown = onTail([[LID, .868], [LID, LAMP.high]])
const lidFoot = onTail([[LID, LAMP.high], [0, LAMP.high]])
const lampBrow = across(tail, LAMP.high, [LID, 2.2], [SIDE, LAMP.edge])
const lampSide = side([[LAMP.edge, LAMP.high], [LAMP.edge, LAMP.low]])
const lampFoot = across(tail, LAMP.low, [SIDE, LAMP.edge], [LID, 2.2])
const lampUnder = onTail([[LID, LAMP.low], [LAMP.inner, LAMP.low]])
const lampInner = onTail([[LAMP.inner, LAMP.low], [LAMP.inner, LAMP.high]])

/* ---------- chapa ---------- */
const PAINT = { gap: .0045, bevel: .0022, depth: .014 }
const paint = car.mesh("pintura")
const lips = AXLES.map(w => skin.trace("side", [...rails(arc(w.z, HUB, .366, -4, 184, 60), [-.004, .004], .02), ...rails(arc(w.z, HUB, .432, 30, 150, 60), [-.030, -.021, -.013, -.006, 0, .006], .016)], 1))
// O ombro é quase uma quina: sem estas linhas o reflexo serrilha.
const roll = (from, to) => skin.trace("side", rails(span(60, from, to).map(z => [z, shoulder(z)]), [-.040, -.026, -.014, -.004, .006, .016, .028], .025), 1)
const creases = skin.trace("top", rails(span(24, -1.84, -.90).map(z => [-pleat(z), z]), [-.018, -.007, .000, .007, .018], .03), 1)
skin.panel(paint, { ...PAINT, from: "hoodFront", outline: loop(chain(eyeTop, hoodSeam, hoodRear)), seeds: [...creases, ...flipped(creases)], step: .06 })

const fender = chain(rev(hoodSeam), eyeBrow, eyeSide, eyeFoot.slice(0, cheek + 1), onNose([[eyeFoot[cheek][0], EYE.low], [eyeFoot[cheek][0], LOW]]),
  side([[-1.84, LOW], [f - reach(LOW), LOW]]), rev(rim(WHEELS.front, turn(SILL), 180 - turn(LOW))), strip(f + reach(SILL), -.752, SILL), rev(shut), [hinge], rev(cowlEnd))
car.pair("pintura", mesh => skin.panel(mesh, { ...PAINT, from: foreside, outline: fender, seeds: [...lips[0], ...roll(-1.80, -.80)], step: .04 }))
skin.panel(paint, { ...PAINT, from: nose, outline: loop(chain(rev(eyeFoot.slice(cheek)), onNose([[eyeFoot[cheek][0], EYE.low], [eyeFoot[cheek][0], LOW], [0, LOW]]))) })
car.pair("pintura", mesh => skin.panel(mesh, { ...PAINT, from: "shoulder", outline: chain(waist, post, strip(.490, -.752, SILL), rev(shut)), holes: [handle], seeds: roll(-.74, .44), step: .04 }))

const quarter = chain(glassSide, roofLine, aftSide, lidSide, lidDown, lampBrow, lampSide, lampFoot, onTail([[LID, LAMP.low], [LID, LOW]]), side([[2.02, LOW], [r + reach(LOW), LOW]]),
  rim(WHEELS.rear, turn(LOW), 180 - turn(SILL)), strip(r - reach(SILL), .490, SILL), rev(post), GLAZE, [hinge])
const cap = side(ring(.050, 28, [1.700, .722]))
const shell = holes => skin.panel(new Mesh(), { ...PAINT, from: hindside, outline: quarter, holes, most: 9000, seeds: [...lips[1], ...roll(.52, 2.08)], step: .04 })
car.put("pintura", shell([louvre, cap])).put("pintura", shell([louvre]).mirrored())

skin.panel(paint, { ...PAINT, from: "top", outline: loop(chain(rev(glassTop), roofLine, rev(aftTop))), step: .07 })
// Chapa curta entre o vidro e a tampa do porta-malas.
skin.panel(paint, { ...PAINT, from: "hatch", outline: loop(chain(rev(aftFoot), rev(lidFront))) })
// A beirada de trás da tampa vira em poucos centímetros: linhas ao longo dela.
const brimX = span(32, .012, .655)
const brim = [
  ...[.806, .822, .834, .842, .850, .858].flatMap(y => onTail([[brimX[0], y], [brimX[32], y]], .02)),
  ...[-.060, -.046, -.040, -.034, -.027, -.020, -.012].flatMap(d => brimX.map(x => skin.at("top", [x, -(skin.at("rear", [x, .86])[2] + d)]))),
]
skin.panel(paint, { ...PAINT, from: "hatch", outline: loop(chain(lidFront, lidSide, lidDown, lidFoot)), seeds: [...brim, ...flipped(brim)], step: .05 })
skin.panel(paint, { ...PAINT, from: tail, outline: loop(chain(onTail([[0, LAMP.high], [LAMP.inner, LAMP.high]]), rev(lampInner), rev(lampUnder), onTail([[LID, LAMP.low], [LID, LOW], [0, LOW]]))) })

// Saias por baixo dos para-choques: pintadas, e na frente com a boca e o lábio pretos.
const FOOT = { front: .290, lip: .240, rear: .335 }, JAW = { low: .366, high: .338, top: .366 }
const apron = [[JAW.low, FOOT.front], [JAW.high, JAW.top], [0, JAW.top]]
skin.panel(paint, { ...PAINT, from: nose, step: .05, outline: loop(chain(onNose([[0, LOW], [.60, LOW]]), across(nose, LOW, [.60, -2.1], [SIDE, f - reach(LOW)]), rim(WHEELS.front, 180 - turn(LOW), 180 - turn(FOOT.front), 14), across(nose, FOOT.front, [SIDE, f - reach(FOOT.front)], [JAW.low, -2.1]), onNose(apron))) })
skin.panel(car.mesh("plasticoEscuro"), { ...PAINT, from: nose, step: .05, sink: ([x, y]) => .030 * smooth((y - .300) / .05) - .006 * smooth((.300 - y) / .012),
  outline: loop(chain(rev(onNose(apron)), across(nose, FOOT.front, [JAW.low, -2.1], [SIDE, f - reach(FOOT.front)]), rim(WHEELS.front, 180 - turn(FOOT.front), 180 - turn(FOOT.lip), 8), across(nose, FOOT.lip, [SIDE, f - reach(FOOT.lip)], [0, -2.1]))) })
skin.panel(paint, { ...PAINT, from: tail, step: .05, outline: loop(chain(onTail([[0, LOW], [.62, LOW]]), across(tail, LOW, [.62, 2.2], [SIDE, r + reach(LOW)]), rim(WHEELS.rear, turn(LOW), turn(FOOT.rear), 14), across(tail, FOOT.rear, [SIDE, r + reach(FOOT.rear)], [0, 2.2]))) })
car.pair("pintura", mesh => skin.panel(mesh, { ...PAINT, from: "side", sink: -.004, depth: .018, step: .06, outline: chain(strip(f + reach(SILL), r - reach(SILL), SILL), rim(WHEELS.rear, 180 - turn(SILL), 180 - turn(.248), 5), strip(r - reach(.248), f + reach(.248), .248), rim(WHEELS.front, turn(.248), turn(SILL), 5)) }))

/* ---------- borrachão e para-choques ---------- */
// O borrachão da porta e os para-choques são uma faixa só, com o filete claro e as
// canaletas na mesma altura em volta do carro.
const PLASTIC = .016
const GROOVES = span(2, .484, .450)
const FILLET = [[-.002, -.0052], [.003, -.0048], [.0045, 0], [.003, .0048], [-.002, .0052]]
const RIB = [[-.002, -.0058], [.0046, -.0036], [.0046, .0036], [-.002, .0058]]
const raised = (section, by) => section.map(([o, h]) => [o + by, h])
const ends = { front: y => f + reach(y) + .006, rear: y => r - reach(y) - .006 }
const trimmed = (a, b) => {
  const at = (q, y) => typeof q === "function" ? q(y) : q
  const edge = (q, from, to) => span(10, from, to).map(y => [at(q, y), y])
  const outline = side(chain(dense([[at(a, BAND.low), BAND.low], [at(b, BAND.low), BAND.low]], .03), edge(b, BAND.low, .532), dense([[at(b, .532), .532], [at(a, .532), .532]], .03), edge(a, .532, BAND.low)).slice(0, -1), 1)
  car.pair("plasticoEscuro", mesh => skin.panel(mesh, { from: "side", outline, gap: .002, bevel: .0035, sink: -PLASTIC, depth: .018, step: .08 }))
  const line = y => side([[at(a, y) + .006, y], [at(b, y) - .006, y]], .05)
  car.pair("friso", mesh => skin.moulding(mesh, line(BAND.line), raised(FILLET, PLASTIC)))
  for (const y of GROOVES) car.pair("plasticoEscuro", mesh => skin.moulding(mesh, line(y), raised(RIB, PLASTIC)))
}
trimmed(ends.front, -.806)
trimmed(-.799, .491)
trimmed(.498, ends.rear)

const guard = (part, end, w, top, inner) => {
  const look = { end, straight: .60, pivot: end < 0 ? -1.80 : 1.96, turn: .12 }
  const over = around({ ...look, dive: .35 }), plain = around(look)
  const wheel = y => w.z + end * (reach(y) + .008)
  const run = y => {
    const [tip] = part.trace("side", [[wheel(y), y], [wheel(y), y + 1e-5]], 1)
    return dense([[0, y], [plain.flat(tip)[0], y]], .016).map(q => part.at(plain, q))
  }
  const rimmed = (from, to) => part.trace("side", span(12, from, to).map(y => [wheel(y), y]), 1)
  const low = BAND.low + .004, high = top - .006
  const crest = y => { const line = run(y); return [...rev(flipped(line)), ...line.slice(1)] }
  part.panel(car.mesh("plasticoEscuro"), { from: over, outline: loop(chain(run(low), rimmed(low, high), part.trace("top", inner(wheel(high)), .02))), seeds: [.425, .505, .512, top - .032, top - .024, top - .016].flatMap(crest), gap: .002, bevel: .002, depth: .03, step: .05, most: 9000 })
  part.moulding(car.mesh("friso"), crest(BAND.line), FILLET)
  for (const y of GROOVES) part.moulding(car.mesh("plasticoEscuro"), crest(y).filter((p, i, all) => i % 2 === 0 || i === all.length - 1), RIB)
  return { run, plain }
}
const tuck = y => [.40, .20, 0].map(x => [x, y(x)])
guard(chin, -1, WHEELS.front, BAND.front, z => [[.800, z], [.790, -1.74], [.762, -1.84], [.700, -1.905], ...tuck(x => face(.56) + bow(x) + .012)])
guard(heel, 1, WHEELS.rear, BAND.rear, z => [[.800, z], [.782, 1.90], [.764, 2.03], [.700, 2.108], ...tuck(x => back(.548) - stern(x) - .012)])
// Puxador do porta-malas, no meio do para-choque de trás.
car.put("plasticoEscuro", roundedBox([.074, .016, .040], .007).place(([x, y, z]) => [x, .545 + y, 2.196 + z]))

/* ---------- vidros ---------- */
const PANE = { gap: 0, bevel: 0, wall: false }
const RUBBER = { gap: .002, bevel: .002, depth: .012 }
const shield = loop(chain(rev(glassTop), rev(glassSide), rev(glassFoot)))
const aftGlass = loop(chain(aftTop, aftSide, aftFoot))
const CHROME = [[-.002, -.005], [.004, -.004], [.005, 0], [.004, .004], [-.002, .005]]
for (const [from, outline, pane] of [["screen", shield, shieldPane], ["hatch", aftGlass, aftPane]]) {
  skin.panel(car.mesh("trim"), { ...RUBBER, from, outline, holes: [pane], sink: 0 })
  skin.panel(car.mesh("vidroEscuro"), { ...PANE, from, outline: pane, sink: .006 })
}
skin.moulding(car.mesh("friso"), onScreen(corners([[-.512, 1.296], [0, 1.311, 0], [.512, 1.296], [.665, .940], [0, .962, 0], [-.665, .940]], .05)), CHROME, { closed: true, up: [0, 1, .1] })
skin.moulding(car.mesh("friso"), onAft(corners([[-.500, 1.277], [0, 1.291, 0], [.500, 1.277], [.660, .953], [0, .973, 0], [-.660, .953]], .05)), CHROME, { closed: true, up: [0, 1, .1] })
car.pair("trim", mesh => skin.panel(mesh, { ...RUBBER, from: "roofside", outline: doorFrame, holes: [doorGlass, vent], sink: .002 }))
car.pair("trim", mesh => skin.panel(mesh, { ...RUBBER, from: "roofside", outline: rearOpening, holes: [rearPane], sink: .001 }))
for (const pane of [doorGlass, vent, rearPane]) car.pair("vidroEscuro", mesh => skin.panel(mesh, { ...PANE, from: "side", outline: pane, sink: .007 }))
// Moldura clara em volta das janelas do lado.
const WINDOW = side(dense(corners([[...shutTop, .004], [...HEEL, .012], [1.226, .984, .030], [.931, 1.264, .035], [.868, LINTEL + .001, .040], [-.188, LINTEL + .001, .050], [...slope[0], 0], [...slope[1], .02]], .01), .03, true), 1)
car.pair("friso", mesh => skin.moulding(mesh, WINDOW, [[-.002, -.0055], [.004, -.0045], [.0055, 0], [.004, .0045], [-.002, .0055]], { closed: true, up: [0, 1, .2] }))
// Persiana da coluna de trás: fundo escuro e aletas da cor do carro.
car.pair("preto", mesh => skin.panel(mesh, { from: "roofside", outline: louvre, gap: .002, bevel: .002, sink: .012, depth: -.008 }))
for (const t of span(4, .08, .88)) {
  const y = lerp(.950, 1.024, t), a = lerp(1.258, 1.212, t), b = lerp(1.452, 1.350, t)
  car.pair("pintura", mesh => skin.moulding(mesh, side([[a + .002, y], [b - .004, y]], .03), [[-.010, -.0036], [.002, -.0032], [.003, 0], [-.004, .0026], [-.010, .0030]]))
}

// Grelha entre o capô e o para-brisa.
skin.panel(car.mesh("preto"), { from: "top", outline: loop(chain(rev(hoodRear), cowlEnd, rev(glassFoot))), gap: .003, bevel: .001, depth: .01, sink: .004 })

/* ---------- faróis e grade ---------- */
const CUT = .672
const head = onNose(corners([[.366, EYE.low + .004, .008], [CUT, EYE.low + .004, .008], [CUT, EYE.high - .005, .008], [.432, EYE.high - .005, .020], [.411, EYE.brow + .004, .020]], .008))
car.pair("cromado", mesh => skin.panel(mesh, { from: nose, outline: head, gap: .004, bevel: 0, sink: .068, depth: -.065 }))
// Vidro riscado de pé, como os de antes do policarbonato: a borda é lisa e o miolo
// tem gomos, que só a normal conhece.
const innerEdge = y => Math.min(...head.flatMap((a, i) => {
  const b = head[(i + 1) % head.length]
  return (a[1] - y) * (b[1] - y) <= 0 && a[1] !== b[1] ? [lerp(a[0], b[0], (y - a[1]) / (b[1] - a[1]))] : []
}))
const FLUTED = { low: EYE.low + .012, high: EYE.high - .019, out: CUT - .010, flute: .0125 }
const pane = span(12, FLUTED.low, FLUTED.high).map(y => { const a = innerEdge(y) + .014; return skin.drape(nose, ahead(span(80, a, FLUTED.out).map(x => [x, y]))) })
const border = [...pane[0], ...pane.slice(1, -1).map(r => r[80]), ...rev(pane[12]), ...rev(pane.slice(1, -1).map(r => r[0]))]
car.pair("lens", mesh => {
  skin.panel(mesh, { from: nose, outline: head, holes: [border], gap: .002, bevel: .003, depth: .012, sink: -.003, step: .03 })
  const at = pane.map(row => row.map(p => {
    const n = skin.normal(p)
    return mesh.point(add(p, scale(n, .0032)), unit(add(n, [.34 * Math.sin(p[0] / FLUTED.flute * Math.PI * 2), 0, 0])))
  }))
  for (let j = 0; j < 12; j++) for (let i = 0; i < 80; i++) {
    const [a, b, c, d] = [at[j][i], at[j][i + 1], at[j + 1][i + 1], at[j + 1][i]]
    mesh.tri(a, c, b); mesh.tri(a, d, c)
  }
})
// Fundo preto da fresta entre o vidro e a grade.
car.pair("trim", mesh => skin.panel(mesh, { from: nose, outline: onNose(corners([[.354, EYE.low + .008], [.372, EYE.low + .008], [.416, EYE.brow + .002], [.436, EYE.high - .010], [.426, EYE.high - .010], [.402, EYE.brow - .001]], .002)), gap: 0, bevel: 0, sink: .010, depth: .010 }))
// Refletor do tamanho do vidro, em concha, com a lâmpada no fundo.
const EYE_MID = onNose([[.552, .650], [.553, .650]])[0]
car.pair("farol", () => {
  // Redondo no fundo e com o contorno do vidro na borda.
  const rows = span(9, .10, .985).map(k => head.map(p => {
    const out = sub(p, EYE_MID), turn = Math.atan2(out[1] / .084, out[0] / .145), t = smooth((k - .1) / .9)
    const [x, y, z] = add(EYE_MID, [lerp(.145 * Math.cos(turn), out[0], t) * k, lerp(.084 * Math.sin(turn), out[1], t) * k, out[2] * k])
    return [x, y, z + .009 + .056 * (1 - k * k)]
  })).reverse()
  const dish = new Soup()
  dish.grid(rows, true); dish.fan(rows[9])
  return dish
})
for (const s of [1, -1]) bowl(car, s, { at: add(EYE_MID, [0, 0, .050]), way: [0, 0, -1], size: [.024, .020], deep: .014, bulb: .80 })
const blink = { a: CUT + .008, low: EYE.low + .004, high: EYE.high - .005 }
const wrapped = chain(onNose([[blink.a, blink.low], [blink.a, blink.high]]), across(nose, blink.high, [blink.a, -2.0], [SIDE, EYE.edge[0] - .004]), side([[EYE.edge[0] - .004, blink.high], [EYE.edge[1] - .002, blink.low]]), across(nose, blink.low, [SIDE, EYE.edge[1] - .002], [blink.a, -2.0])).slice(0, -1)
car.pair("pisca", mesh => skin.panel(mesh, { from: nose, outline: wrapped, gap: .002, bevel: .003, depth: .014, sink: -.002, step: .03 }))

// Grade: moldura escura em trapézio, rente aos faróis, e três aletas largas.
const MOUTH = { low: .318, high: .346, foot: .580, top: .667 }
const mouth = onNose(corners([[-MOUTH.low, MOUTH.foot], [0, MOUTH.foot, 0], [MOUTH.low, MOUTH.foot], [MOUTH.high, MOUTH.top], [0, MOUTH.top, 0], [-MOUTH.high, MOUTH.top]], .008))
const surround = onNose(corners([[-.352, EYE.low + .003], [0, EYE.low + .003, 0], [.352, EYE.low + .003], [.400, EYE.brow - .004], [0, EYE.brow - .004, 0], [-.400, EYE.brow - .004]], .006))
skin.panel(car.mesh("plasticoEscuro"), { from: nose, outline: surround, holes: [mouth], gap: .003, bevel: .003, depth: .040, sink: .002, step: .03 })
skin.panel(car.mesh("preto"), { from: nose, outline: mouth, gap: .001, bevel: 0, sink: .052, depth: -.050 })
const SLAT = [[.001, -.0060], [-.002, -.0005], [.004, .0055], [.030, .0110], [.044, .0110], [.044, .0030], [.016, -.0045]]
for (const y of span(4, MOUTH.foot, MOUTH.top).slice(1, -1)) {
  const half = lerp(MOUTH.low, MOUTH.high, (y - MOUTH.foot) / (MOUTH.top - MOUTH.foot)) - .002
  sweep(car.mesh("plasticoEscuro"), span(16, -half, half).map(x => SLAT.map(([o, h]) => [x, y + h, face(y) + bow(Math.abs(x)) + .006 + o])))
}
const badge = (at, tilt, end, size) => {
  const c = Math.cos(tilt), s = Math.sin(tilt), { metal, dark } = emblem(ARROW, size)
  const place = ([x, y, z]) => [at[0] + x * end, at[1] + y * c + z * s, at[2] + end * (z * c - y * s)]
  car.put("friso", metal.place(place)); car.put("serigrafia", dark.place(place))
}
badge([0, .674, face(.674) - .001], .33, -1, .030)

/* ---------- lanternas ---------- */
// Três colunas por quatro andares, com riscos pretos entre eles: âmbar na ponta de
// cima, ré no meio de baixo e vermelho no resto.
const COLS = [LAMP.inner + .003, .532, .632], FLOORS = span(4, LAMP.low + .002, LAMP.high - .002)
const lampAll = chain(onTail([[COLS[0] - .001, LAMP.high - .002], [COLS[0] - .001, LAMP.low + .002]]), across(tail, LAMP.low + .002, [COLS[0] - .001, 2.2], [SIDE, LAMP.edge + .002]), side([[LAMP.edge + .002, LAMP.low + .002], [LAMP.edge + .002, LAMP.high - .002]]), across(tail, LAMP.high - .002, [SIDE, LAMP.edge + .002], [COLS[0] - .001, 2.2])).slice(0, -1)
car.pair("trim", mesh => skin.panel(mesh, { from: tail, outline: lampAll, gap: .001, bevel: 0, sink: .004, depth: .012, step: .05 }))
const cell = (name, path) => car.pair(name, mesh => skin.panel(mesh, { from: tail, outline: path, gap: 0, bevel: .0016, depth: .007, sink: -.001, step: .05 }))
const GROOVE = .0032
for (const [floor, [one, two, three]] of [["brake", "lanterna", "lanterna"], ["brake", "lanternaBranca", "lanterna"], ["brake", "lanterna", "pisca"], ["brake", "lanterna", "pisca"]].entries()) {
  const low = FLOORS[floor] + GROOVE, high = FLOORS[floor + 1] - GROOVE, white = floor === 0 ? "lanternaBranca" : two
  cell(one, onTail([[COLS[0], low], [COLS[1] - .0008, low], [COLS[1] - .0008, high], [COLS[0], high], [COLS[0], low]]).slice(0, -1))
  cell(white, onTail([[COLS[1] + .0008, low], [COLS[2] - .0008, low], [COLS[2] - .0008, high], [COLS[1] + .0008, high], [COLS[1] + .0008, low]]).slice(0, -1))
  cell(three, chain(onTail([[COLS[2] + .0008, high], [COLS[2] + .0008, low]]), across(tail, low, [COLS[2] + .0008, 2.2], [SIDE, LAMP.edge + .005]), side([[LAMP.edge + .005, low], [LAMP.edge + .005, high]]), across(tail, high, [SIDE, LAMP.edge + .005], [COLS[2] + .0008, 2.2])).slice(0, -1))
}

/* ---------- letreiros ---------- */
// Letra larga e cheia na tampa: o motor à esquerda e o nome à direita.
const GLYPHS = {
  M: [1.25, [[0, 0], [.24, 0], [.24, .58], [.50, .10], [.75, .10], [1.01, .58], [1.01, 0], [1.25, 0], [1.25, 1], [.94, 1], [.625, .42], [.31, 1], [0, 1]]],
  O: [1.15, corners([[0, 0], [1.15, 0], [1.15, 1], [0, 1]], .30, 4), corners([[.25, .25], [.90, .25], [.90, .75], [.25, .75]], .12, 3)],
  L: [.95, [[0, 0], [.95, 0], [.95, .26], [.25, .26], [.25, 1], [0, 1]]],
  E: [1.0, [[0, 0], [1.0, 0], [1.0, .23], [.25, .23], [.25, .39], [.92, .39], [.92, .61], [.25, .61], [.25, .77], [1.0, .77], [1.0, 1], [0, 1]]],
  Z: [1.05, [[0, 0], [1.05, 0], [1.05, .24], [.42, .24], [1.05, .77], [1.05, 1], [.02, 1], [.02, .76], [.63, .76], [0, .24]]],
  A: [1.2, [[0, 0], [.27, 0], [.36, .20], [.84, .20], [.93, 0], [1.2, 0], [.76, 1], [.44, 1]], [[.45, .41], [.60, .76], [.75, .41]]],
  2: [1.05, [[0, 0], [1.05, 0], [1.05, .24], [.38, .24], [1.0, .50], [1.05, .62], [1.05, .86], [.92, 1], [.12, 1], [0, .88], [0, .66], [.25, .66], [.25, .77], [.80, .77], [.80, .66], [0, .30]]],
  ".": [.26, [[0, 0], [.26, 0], [.26, .26], [0, .26]]],
}
GLYPHS[0] = GLYPHS.O
// Base preta atrás da palavra: sem ela, o cromado some na pintura clara.
const PLINTH = .0042
const write = (text, from, y, size) => {
  // Quem lê a traseira vê o X ao contrário: a letra anda da esquerda dele para a direita.
  const lay = (material, sheet, start) => {
    const moved = { positions: [], normals: sheet.normals, indices: sheet.indices }
    for (let i = 0; i < sheet.positions.length; i += 3) {
      const [u, v, w] = sheet.positions.slice(i, i + 3), px = from + start + u
      moved.positions.push(px, y + v, back(y + v) - stern(px) + w)
    }
    car.put(material, moved)
  }
  let x = 0
  for (const key of text) {
    const [wide, outline, ...holes] = GLYPHS[key], start = x
    const big = ring => ring.map(([a, b]) => [a * size, b * size])
    const sheet = stamped({ outline: big(outline), holes: holes.map(big), rise: () => .0045, depth: .006, step: .02, bevel: .0008 })
    lay("friso", sheet, start)
    x += (wide + .16) * size
  }
  const end = x - .16 * size + PLINTH, base = corners([[-PLINTH, -PLINTH], [end, -PLINTH], [end, size + PLINTH], [-PLINTH, size + PLINTH]], .004, 4)
  lay("trim", stamped({ outline: base, rise: () => .0016, depth: .004, step: .01, bevel: .0006 }), 0)
}
write("2.0", -.640, .778, .034)
write("MOLEZA", .405, .778, .030)

/* ---------- miudezas ---------- */
const gutter = chain(onScreen([[.700, .948], [.545, 1.290]]).map(p => skin.drape("roofside", [add(p, [.004, 0, .012])])[0]), above([[DRIP + .002, glassTop[0][2] + .02], [DRIP + .002, aftSide[0][2] - .010]], .03))
car.pair("trim", mesh => skin.moulding(mesh, gutter, [[-.004, -.006], [.005, -.005], [.008, 0], [.005, .005], [-.004, .006]], { up: [1, .4, 0] }))
skin.panel(car.mesh("pintura"), { from: "side", outline: cap, gap: .003, bevel: .003, depth: .012, sink: -.001 })
car.pair("preto", mesh => skin.panel(mesh, { from: "side", outline: handle, gap: .001, bevel: 0, sink: .018, depth: -.017 }))
car.pair("plasticoEscuro", () => {
  const p = side([[.334, .768], [.335, .768]], 1)[0]
  return roundedBox([.016, .022, .118], .006).place(([x, y, z]) => [p[0] + .002 + x, p[1] + y, p[2] + z])
})
// Fechadura da porta, um botão redondo debaixo do puxador.
for (const s of [1, -1]) {
  const [p] = side([[.326, .686], [.327, .686]], 1)
  car.put("plasticoEscuro", lathe([[.016, -.006], [.016, .002], [.013, .004], [0, .004]], 20).place(([x, y, z]) => [s * (p[0] + z), p[1] + y, p[2] + x]))
  car.put("friso", lathe([[.008, .002], [.008, .006], [0, .006]], 14).place(([x, y, z]) => [s * (p[0] + z), p[1] + y, p[2] + x]))
}
mirror(car, { at: [.846, .916, -.560], size: [.078, .056, .056], root: [.738, .872, -.610], material: "pintura", arm: "trim", square: 5, thick: [.034, .026] })
const lay = path => path.map(([x, z]) => above([[x, z], [x, z + 1e-4]], 1)[0])
wiper(car, skin, lay, { from: [.44, -.708], to: [.02, -.768], pivot: [-.03, -.862] })
wiper(car, skin, lay, { from: [-.02, -.752], to: [-.46, -.700], pivot: [-.50, -.800] })
car.put("plasticoEscuro", lathe([[.019, -.004], [.019, .004], [.015, .006], [0, .005]], 22).place(([x, y, z]) => [x, .806 + y, back(.806) + z]))
car.put("friso", lathe([[.010, .004], [.010, .008], [0, .008]], 16).place(([x, y, z]) => [x, .806 + y, back(.806) + z]))
plate(car, "PlateFront", { at: [0, .430, chinLine(.44) - .008], end: -1 })
plate(car, "PlateRear", { at: [0, .668, back(.668)], end: 1 })
// O abafador de trás aparece embaixo da saia, e é dele que a ponteira sai.
car.put("preto", lathe([[0, -.170], [.060, -.168], [.070, -.155], [.070, .155], [.060, .168], [0, .170]], 28).place(([x, y, z]) => [-.455 + x * 1.45, .306 + y * .92, 1.770 + z]))
car.put("cromado_Pipe", tube([[-.470, .292, 1.90], [-.470, .286, 2.04], [-.470, .276, 2.185]], .021, 16))
car.points.Pipe = [-.470, .276, 2.185]

/* ---------- rodas ---------- */
wheels(car, (put, size) => {
  const width = .185, bead = .177, w = seat(width)
  tyre(put, { r: size, rim: bead, width })
  brake(put, { rim: bead })
  put("aroLiga", barrel(bead, w - .002))
  // Liga leve da época: sete janelas de seis lados e, entre elas, sete triângulos
  // rente ao aro. O miolo é um disco grande e liso.
  const spun = (a, points, soft) => corners(points, soft, 4).map(([p, q]) => [Math.cos(a) * p - Math.sin(a) * q, Math.sin(a) * p + Math.cos(a) * q])
  const holes = range(14, i => {
    const a = i / 14 * Math.PI * 2 + Math.PI / 2
    return i % 2
      ? spun(a, [[.124, 0], [.155, .027], [.160, 0], [.155, -.027]], .005)
      : spun(a, [[.086, -.021], [.086, .021], [.116, .035], [.149, .023], [.149, -.023], [.116, -.035]], .010)
  })
  const rise = (x, y) => {
    const d = Math.hypot(x, y)
    return w - .016 + .008 * smooth((d - .158) / .008) - .010 * smooth((.155 - d) / .05) + .012 * smooth((.078 - d) / .006) + .003 * smooth((.060 - d) / .05)
  }
  put("aroLiga", stamped({ outline: ring(.171, 84), holes, seeds: [.1665, .162, .158, .0785, .075, .072, .060, .040].flatMap(d => ring(d, Math.round(d * 420))), rise, depth: .020, step: .020, turn: 14 }))
  put("bolt", lathe([[.0715, w - .0135], [.0715, w - .0125], [.0695, w - .0125], [.0695, w - .0135]], 48))
  const mark = emblem(ARROW, .024), sit = ([x, y, z]) => [x, y, w - .012 + z]
  put("aroLiga", mark.metal.place(sit)); put("bolt", mark.dark.place(sit))
})

/* ---------- escuro por trás ---------- */
const wells = AXLES.map(w => ({ z: w.z, y: HUB, r: ARCH, deep: .46, low: .25 }))
const dark = lining(car, skin, { from: -1.82, to: 2.02, floor: .262, inset: .03, wells, open: [{ from: nose, outline: head }] })
// Atrás do eixo a casca sobe com a saia, que ali é mais curta.
for (let i = 0; i < dark.positions.length; i += 3) {
  const [x, y, z] = dark.positions.slice(i, i + 3)
  if (z > 1.55 && y < .345 && Math.abs(x) < .78) dark.positions[i + 1] = Math.max(y, lerp(.262, .345, smooth((z - 1.55) / .12)))
}
for (const w of wells) well(car, skin, w)

car.tell({
  wide: .83, rim: .177, tyre: .185, hood: [-.29, 1.235, -.70], exit: [-.83, .15, .70], covered: ["_PlateF"],
  surface: { defogger: [.985, 1.255, .45, .036], seats: [.34, 1.03, .34, 1.07], far_window: [.89, 1.24, -.66, 1.16], far_post: [.42, .60], sheet: [-2.10, 4.37] },
  optics: { split: 9, bulb: [.552, .648, .050], blinker_bulb: [9, 9] },
})

// Linhas que o interior e as peças da oficina também seguem.
module.exports = {
  skin, chin, heel, car, belt: beltY, screen, spine, onScreen, onAft, side, loop, chain, behind, back, stern, aft,
  lines: { glassSide, glassTop, glassFoot, roofLine, aftTop, aftSide, aftFoot, shieldPane, aftPane, doorGlass, vent, rearPane },
}
if (require.main === module) car.save(process.argv[2] ?? path.resolve(__dirname, "../../../generated/lab"))
