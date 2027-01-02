// Rolê De Vinte 4.0: picape grande de cabine simples, de 1994, com a frente de faróis em
// trapézio, o degrau que corre a lateral inteira embaixo da janela, caçamba de chapa com
// o estepe em pé e o para-choque de trás em degrau. Medidas e fotos de referência em
// generated/carros/devinte/notas.md. Metros, +X à direita, +Y para cima, frente em -Z.

const path = require("node:path")
const { clamp, smooth, lerp, add, sub, scale, cross, unit, range, span, Soup, roundedBox, lathe, tube, bend } = require("../hatch-v3/shapes.cjs")
const { Skin, Mesh, curve, folded, rounded, welded, view, around, dense, flow, corners, rails, flipped, sweep } = require("./skin.cjs")
const { Car, sheet, lining, wheels, stamped, emblem, ring, seat, tyre, brake, barrel, nested, bowl, wiper, plate, mirror } = require("./details.cjs")
const { ARROW } = require("./seta.cjs")

const WHEELS = sheet("devinte")
const AXLES = [WHEELS.front, WHEELS.rear], HUB = WHEELS.front.r, [f, r] = [WHEELS.front.z, WHEELS.rear.z]
// A boca da caixa de roda é um quadrado bem arredondado, e não um círculo.
const ARCH = .49, SQUARE = 2.35
const SILL = .500, FOOT = .452

/* ---------- volume ---------- */
const far = (dz, dy) => (Math.abs(dz) ** SQUARE + Math.abs(dy) ** SQUARE) ** (1 / SQUARE)
// O degrau do ombro corre reto e cai um dedo até o farol.
const drop = curve([[-2.2, -.034], [-2.0, -.028], [-1.0, 0], [2.6, 0]])
const plan = curve([[-2.2, .930], [-2.0, .941], [-1.7, .953], [-1.46, .960], [-.9, .966], [1.4, .966], [2.2, .961], [2.56, .953]])
const profile = folded([[.30, -.085], [.46, -.046], [.668, -.005], [.690, 0], [1.112, 0], [1.158, -.024], [1.29, -.042], [1.45, -.070]], .006)
const flank = (y, z) => {
  let x = plan(z) + profile(y - drop(z) * smooth((y - .8) / .25))
  for (const w of AXLES) if (Math.abs(z - w.z) < .66) x += .027 * smooth((.606 - far(z - w.z, y - HUB)) / .034) * smooth((y - .56) / .14)
  return x
}
const spine = curve([[-2.100, 1.085], [-2.090, 1.128], [-2.066, 1.164], [-2.02, 1.190], [-1.93, 1.212], [-1.5, 1.270], [-1.0, 1.322], [-.86, 1.335], [-.7, 1.34]])
// O meio do capô é um dedo mais alto que as beiradas.
const hood = (x, z) => spine(z) - .016 * (x / .93) ** 2 - .011 * smooth((x - lerp(.60, .56, clamp((z + 2) / 1))) / .026) * smooth((z + 2.07) / .12)
const RAIL = 1.285
const top = (x, z) => lerp(lerp(hood(x, z), 1.300, smooth((z + .74) / .06)), RAIL, smooth((z - .30) / .05))
const face = folded([[.2, -2.06], [.60, -2.085], [.70, -2.100], [.80, -2.106], [1.06, -2.104], [1.12, -2.098], [1.5, -2.06]], .008)
const back = folded([[.2, 2.49], [.53, 2.522], [.70, 2.540], [1.14, 2.541], [1.285, 2.528], [1.4, 2.515]], .01)
const bow = x => .046 * (x / .93) ** 2, stern = x => .014 * (x / .9) ** 2
// Rebaixo de fora a fora na tampa, onde vai o nome.
const BAND = { low: .790, high: .900, half: .745 }
const dish = (x, y) => .009 * smooth((y - BAND.low + .005) / .010) * smooth((BAND.high + .005 - y) / .010) * smooth((BAND.half + .005 - x) / .010)

const ridge = curve([[-.62, 1.70], [-.50, 1.786], [-.43, 1.822], [-.33, 1.844], [-.1, 1.858], [.15, 1.860], [.33, 1.851], [.42, 1.830], [.5, 1.80]])
const cabinSide = y => .921 - .335 * (y - 1.30) - .16 * Math.max(0, y - 1.45) ** 2
const screen = (x, y) => {
  const t = clamp((y - 1.335) / .46)
  return -.862 + (y - 1.335) * .84 + lerp(.072, .052, t) * (x / .85) ** 2 - .012 * Math.sin(Math.PI * t)
}
const wall = y => lerp(.434, .394, (y - 1.28) / .52)

const body = (x, y, z) => {
  const stand = rounded(x - flank(y, z), y - top(x, z), z < .4 ? .030 : .018)
  const ends = z < 0 ? face(y) + bow(x) - z : z - back(y) + stern(x) + dish(x, y)
  return rounded(rounded(stand, ends, z < 0 ? .036 : .030), .42 - y, .012)
}
const cabin = (x, y, z) => {
  const over = rounded(x - cabinSide(y), y - ridge(z) + .030 * (x / .7) ** 2, .070)
  const ends = Math.max(screen(x, y) - z, z - wall(y) + .018 * (x / .8) ** 2)
  return rounded(rounded(over, ends, .034), 1.15 - y, .01)
}
const skin = new Skin((x, y, z) => welded(body(x, y, z), cabin(x, y, z), .010))

// Para-choques, peças à parte. O de trás é um degrau: no meio ele recua, e ali vai a placa.
const slab = ({ half, tuck, reach, low, high, r }) => new Skin((x, y, z) =>
  rounded(rounded(x - half + tuck(y), reach(x, y, z), r), Math.max(y - high, low - y), .010))
const CHIN = { low: .425, high: .655 }, HEEL = { low: .475, high: .685, notch: .275, deep: .052 }
const chinLine = folded([[.3, -2.150], [.425, -2.176], [.452, -2.190], [.545, -2.198], [.635, -2.192], [.66, -2.180], [.8, -2.15]], .008)
const heelLine = folded([[.3, 2.600], [.475, 2.624], [.500, 2.634], [.660, 2.634], [.690, 2.626], [.8, 2.60]], .008)
const chin = slab({ half: .988, tuck: folded([[.3, .055], [.425, .030], [.47, .006], [.56, 0], [.63, .004], [.66, .018], [.8, .04]], .008), reach: (x, y, z) => chinLine(y) + .060 * (x / .95) ** 2 - z, ...CHIN, r: .045 })
const heelAt = (x, y) => heelLine(y) - .026 * (x / .95) ** 2 - HEEL.deep * smooth((HEEL.notch + .012 - x) / .024)
const heel = slab({ half: .988, tuck: folded([[.3, .05], [.475, .016], [.505, 0], [.8, 0]], .008), reach: (x, y, z) => z - heelAt(x, y), ...HEEL, r: .030 })

const car = new Car("devinte", WHEELS)

/* ---------- linhas de corte ---------- */
const nose = around({ end: -1, straight: .862, pivot: -1.995, turn: .08 })
const tail = around({ end: 1, straight: .880, pivot: 2.47, turn: .07 })
const foreside = view([-1, -.7, .55]), hindside = view([-1, -.6, -.45]), edgeways = view([-1, -1, 0])
const bonnet = view([-.55, -1, .55]), cab = view([0, -.25, -1]), cabCorner = view([-1, -.45, -.8])
const side = (path, step) => skin.trace("side", path, step)
const above = (path, step) => skin.trace("top", path, step)
const onNose = (path, step = .014) => skin.drape(nose, dense(path, step).map(([x, y]) => [x, y, face(y) + bow(x)]))
const onTail = (path, step = .014) => skin.drape(tail, dense(path, step).map(([x, y]) => [x, y, back(y) - stern(x)]))
const onScreen = path => skin.drape("screen", dense(path, .014).map(([x, y]) => [x, y, screen(x, y)]))
const onCab = path => skin.drape(cab, dense(path, .014).map(([x, y]) => [x, y, wall(y)]))
const across = (look, y, a, b) => dense([a, b].map(([x, z]) => [look.flat([x, y, z])[0], y]), .012).map(q => skin.at(look, q))
const rev = path => [...path].reverse()
const tidy = path => path.filter((p, i, all) => Math.hypot(...sub(p, all[(i + 1) % all.length])) > 1e-5)
const loop = path => tidy([...path, ...rev(flipped(path))])
const chain = (...parts) => parts.flatMap((p, i) => i ? p.slice(1) : p)
const ends = path => path[path.length - 1]
// A caixa de roda: meia abertura a cada altura, e a volta entre duas alturas.
const reach = (y, R = ARCH) => R * (1 - ((y - HUB) / R) ** SQUARE) ** (1 / SQUARE)
const turn = (y, R = ARCH) => Math.asin(((y - HUB) / R) ** (SQUARE / 2))
const bent = (w, a, R = ARCH) => [w.z + Math.sign(Math.cos(a)) * R * Math.abs(Math.cos(a)) ** (2 / SQUARE), HUB + R * Math.abs(Math.sin(a)) ** (2 / SQUARE)]
const hoop = (w, from, to, R = ARCH, n = 48) => dense(span(n, from, to).map(a => bent(w, a, R)), .02)
const rim = (w, low, high) => side(hoop(w, turn(low), Math.PI - turn(high)), 1)

// Porta, com a moldura da janela na mesma peça, como nas picapes antigas.
const SHUT = { front: -.775, rear: .330 }
const shut = side(flow([[-.706, SILL], [-.726, .555], [-.757, .68], [-.773, .85], [SHUT.front, 1.00], [SHUT.front, 1.22]], .012))
const pillar = side(chain(flow([[SHUT.front, 1.22], [-.767, 1.285], [-.735, 1.345]], .01), [[-.735, 1.345], [-.452, 1.682]], flow([[-.452, 1.682], [-.405, 1.734], [-.345, 1.766], [-.270, 1.776]], .01), [[-.270, 1.776], [.235, 1.776]],
  flow([[.235, 1.776], [.292, 1.762], [.318, 1.715], [.326, 1.62]], .01), [[.326, 1.62], [SHUT.rear, 1.22]]))
const post = side(chain([[SHUT.rear, 1.22], [SHUT.rear, .66]], flow([[SHUT.rear, .66], [.326, .58], [.305, .522], [.262, SILL]], .01)))

// Para-brisa, e a orelha do para-lama que sobe até o pé dele.
const glassSide = onScreen([[.846, 1.345], [.700, 1.764]])
const glassTop = onScreen(flow([[.700, 1.764], [.55, 1.782], [.28, 1.794], [0, 1.798]], .014))
const glassFoot = onScreen([[0, 1.345], [.846, 1.345]])
const shieldPane = onScreen(corners([[-.668, 1.744], [.668, 1.744], [.806, 1.372], [-.806, 1.372]], .05))
const hinge = glassSide[0]
const EAR = -.995, LAP = .800
const seamY = z => 1.126 + drop(z)
const SEAM = seamY(-1.985)
const cowlEnd = above([[LAP, EAR], [hinge[0] + .002, hinge[2] - .002]])
const earEdge = skin.drape(edgeways, dense([[LAP, 1.32, EAR], [.925, 1.30, EAR], [.948, seamY(EAR), EAR]], .012))
earEdge[0] = cowlEnd[0]
const hoodSide = side(span(70, EAR, -1.985).map(z => [z, seamY(z)]), 1)
hoodSide[0] = ends(earEdge)
const hoodNose = across(nose, SEAM, [0, -2.2], [1.0, -1.985])
const hoodRear = above([[LAP, EAR], [0, EAR]])

// Frente: o capô, uma tira pintada, o painel preto dos faróis e a tira das quatro bocas.
const CHEEK = .886, FASCIA = { low: .800, high: 1.050, edge: -1.985 }, LOW = .640
const corner = (y, from = CHEEK) => across(nose, y, [from, -2.2], [1.0, FASCIA.edge])

const GAP = [.441, .466]
const strip = (a, b, y) => side([[a, y], [b, y]])
const DRIP = .712
const roofLine = above([[DRIP, glassTop[0][2] + .010], [DRIP, .352]])
const roofRear = above([[DRIP, .352], [.4, .378], [0, .386]])
const cabEdge = skin.drape(cabCorner, dense([[cabinSide(1.772) - .020, 1.772, wall(1.772) - .030], [cabinSide(1.31) - .014, 1.315, wall(1.31) - .028]], .014))
const cabFoot = onCab([[ends(cabEdge)[0], ends(cabEdge)[1]], [.75, 1.308], [0, 1.308]])
const cabHeel = skin.drape(hindside, dense([ends(cabEdge), [.915, 1.275, GAP[0]]], .01))

// Lanterna em pé, no canto, com três andares.
const LAMP = { low: .775, high: 1.116, inner: .846, edge: 2.486 }
const GATE = { half: .798, low: .706, top: 1.268 }, HEM = .530

/* ---------- vincos ---------- */
const PAINT = { gap: .005, bevel: .0025, depth: .014, step: .075, fine: .016, turn: 12 }
const lineOf = (of, offsets, from, to) => side(rails(span(40, from, to).map(z => [z, of(z)]), offsets, .030), 1)
const step = (from, to) => [...lineOf(z => 1.112 + drop(z), [-.006, 0, .006], from, to), ...lineOf(z => 1.158 + drop(z), [-.006, 0, .006], from, to), ...lineOf(() => .679, [-.012, .002, .014], from, to)]
const flares = AXLES.map(w => side([.566, .580, .594, .610].flatMap(R => hoop(w, turn(.60, R), Math.PI - turn(.60, R), R)), 1))
const lips = AXLES.map(w => side(hoop(w, turn(.47, ARCH + .010), Math.PI - turn(.47, ARCH + .010), ARCH + .010), 1))

/* ---------- chapa ---------- */
const paint = car.mesh("pintura")
// O capô dá a volta nos dois lados: desenha-se a metade direita.
{
  const spineLine = chain(above([[0, EAR], [0, -2.03]], .03), skin.drape(view([0, -1, 1]), dense([[0, 1.20, -2.03], [0, 1.15, -2.085], [0, SEAM, -2.10]], .01)))
  spineLine[0] = ends(hoodRear); spineLine[spineLine.length - 1] = hoodNose[0]
  const raised = above(rails([[.60, -2.02], [.56, -1.0]], [-.006, .004, .014, .024, .034], .04), 1)
  const lead = onNose(rails([[.02, 1.135], [.86, 1.135]], [-.02, 0, .02], .04), 1).concat(above(rails([[.02, -2.04], [.84, -2.02]], [-.016, 0, .016], .04), 1))
  // A quina de cima e o degrau do lado, no comprido.
  const along = span(92, EAR + .012, -2.00), brink = z => hood(.93, z)
  const edges = side([.044, .032, .022, .012].flatMap(d => along.map(z => [z, brink(z) - d])).concat([-.006, 0, .007].flatMap(d => along.map(z => [z, 1.158 + drop(z) + d]))).filter(([z, y]) => y > seamY(z) + .012), 1)
    .concat(above([.040, .026, .014].flatMap(d => along.map(z => [plan(z) + profile(brink(z)) - d, z])), 1))
  const outline = tidy(chain(hoodNose, rev(hoodSide), rev(earEdge), hoodRear, spineLine))
  const half = skin.panel(new Mesh(), { ...PAINT, from: bonnet, outline, halved: true, seeds: [...raised, ...lead, ...edges], step: .07, fine: .009, turn: 9 })
  car.put("pintura", half).put("pintura", half.mirrored())
}
const fender = chain(onNose([[CHEEK, SEAM], [CHEEK, FASCIA.high]]), corner(FASCIA.high), side([[FASCIA.edge, FASCIA.high], [FASCIA.edge, FASCIA.low]]), rev(corner(FASCIA.low)), onNose([[CHEEK, FASCIA.low], [CHEEK, LOW]]), corner(LOW),
  strip(FASCIA.edge, f - reach(LOW), LOW), rev(rim(WHEELS.front, SILL, LOW)), strip(f + reach(SILL), -.706, SILL), shut, skin.drape(foreside, dense([ends(shut), [.895, 1.33, -.775], hinge], .012)), rev(cowlEnd), earEdge, hoodSide, rev(across(nose, SEAM, [CHEEK, -2.2], [1.0, -1.985])))
car.pair("pintura", mesh => skin.panel(mesh, { ...PAINT, from: foreside, outline: tidy(fender), most: 9000, fine: .011, turn: 9, seeds: [...step(-1.96, -.80), ...flares[0], ...lips[0]] }))

// Vidro da porta: a moldura preta é uma só, com o quebra-vento na frente.
const windowHole = side(dense(corners([[.245, 1.340, .035], [.232, 1.762, .055], [-.352, 1.762, .060], [-.668, 1.340, .030]]), .016))
const handle = side(corners([[.072, 1.196], [.290, 1.196], [.290, 1.246], [.072, 1.246]], .012))
car.pair("pintura", mesh => skin.panel(mesh, { ...PAINT, from: "roofside", outline: tidy(chain(shut, pillar, post, strip(.262, -.706, SILL))), holes: [windowHole, handle], most: 9000, seeds: step(-.75, .31) }))
// Soleira, e o lado da cabine com as duas colunas.
car.pair("pintura", mesh => skin.panel(mesh, { ...PAINT, from: "side", outline: tidy(chain(strip(f + reach(SILL), GAP[0], SILL), side([[GAP[0], SILL], [GAP[0], FOOT]]), strip(GAP[0], f + reach(FOOT), FOOT), side([[f + reach(FOOT), FOOT], [f + reach(SILL), SILL]]))) }))
const cabSide = chain(glassSide, roofLine, cabEdge, cabHeel, side([[GAP[0], ends(cabHeel)[1]], [GAP[0], SILL]]), strip(GAP[0], .262, SILL), rev(post), rev(pillar), skin.drape(foreside, dense([pillar[0], [.895, 1.33, -.775], hinge], .012)))
car.pair("pintura", mesh => skin.panel(mesh, { ...PAINT, from: hindside, outline: tidy(cabSide), most: 9000, seeds: step(.34, .435) }))
const roofFront = above([[0, glassTop[glassTop.length - 1][2] + .008], [.35, glassTop[glassTop.length - 1][2] + .012], [DRIP, glassTop[0][2] + .010]])
skin.panel(paint, { ...PAINT, from: "top", outline: loop(chain(roofFront, roofLine, roofRear)), step: .08 })
const cabGlass = onCab(corners([[-.630, 1.712], [.630, 1.712], [.765, 1.372], [-.765, 1.372]], .075))
const cabPane = onCab(corners([[-.604, 1.690], [.604, 1.690], [.733, 1.394], [-.733, 1.394]], .060))
skin.panel(paint, { ...PAINT, from: cab, outline: loop(chain(rev(roofRear), cabEdge, cabFoot)), holes: [cabGlass] })
// Entre o capô e o vidro, com as frestas de ar.
const cowl = loop(chain(rev(hoodRear), cowlEnd, rev(onScreen([[0, 1.345], [hinge[0], 1.345]]))))
const louvre = above(corners([[-.62, -.962], [.62, -.962], [.62, -.915], [-.62, -.915]], .012), .03)
skin.panel(paint, { ...PAINT, from: "top", outline: cowl, holes: [louvre], gap: .004 })
skin.panel(car.mesh("preto"), { from: "top", outline: louvre, gap: .001, bevel: 0, sink: .012, depth: -.011 })
for (const x of span(30, -.60, .60)) car.put("preto", tube(above([[x, -.960], [x, -.917]], .03), .004, 5))

// Lado da caçamba, numa peça só, com o canto e o buraco da lanterna.
const lampHole = tidy(chain(onTail([[LAMP.inner, LAMP.high], [LAMP.inner, LAMP.low]]), across(tail, LAMP.low, [LAMP.inner, 2.7], [1.0, LAMP.edge]), side([[LAMP.edge, LAMP.low], [LAMP.edge, LAMP.high]]), rev(across(tail, LAMP.high, [LAMP.inner, 2.7], [1.0, LAMP.edge]))))
const quarter = tidy(chain(strip(GAP[1], 2.46, GATE.top), rev(across(tail, GATE.top, [GATE.half, 2.7], [1.0, 2.46])), onTail([[GATE.half, GATE.top], [GATE.half, HEM]]), across(tail, HEM, [GATE.half, 2.7], [1.0, 2.46]),
  strip(2.46, r + reach(HEM), HEM), rim(WHEELS.rear, HEM, FOOT), strip(r - reach(FOOT), GAP[1], FOOT), side([[GAP[1], FOOT], [GAP[1], GATE.top]])))
const filler = side(corners([[2.030, .846], [2.190, .846], [2.190, .966], [2.030, .966]], .016))
const shell = holes => skin.panel(new Mesh(), { ...PAINT, from: hindside, outline: quarter, holes, most: 9000, seeds: [...step(.49, 2.44), ...flares[1], ...lips[1]] })
car.put("pintura", shell([lampHole, filler])).put("pintura", shell([lampHole]).mirrored())
skin.panel(paint, { ...PAINT, from: "side", outline: filler, gap: .005 })

// Tampa da caçamba e a travessa embaixo dela.
const opener = onTail(corners([[-.088, 1.008], [.088, 1.008], [.088, 1.102], [-.088, 1.102]], .016))
const bandLine = onTail(rails(corners([[-BAND.half, BAND.low], [BAND.half, BAND.low], [BAND.half, BAND.high], [-BAND.half, BAND.high]], .004, 2), [-.006, -.001, .004, .009], .03, true), 1)
skin.panel(paint, { ...PAINT, from: tail, outline: loop(onTail([[0, GATE.top], [GATE.half, GATE.top], [GATE.half, GATE.low], [0, GATE.low]])), holes: [opener], seeds: bandLine })
skin.panel(car.mesh("preto"), { from: tail, outline: opener, gap: .002, bevel: .002, sink: .020, depth: -.018 })
car.put("preto", roundedBox([.150, .030, .016], .005).place(p => add(p, [0, 1.080, back(1.08) - .004])))
skin.panel(paint, { ...PAINT, from: tail, outline: loop(onTail([[0, GATE.low], [GATE.half, GATE.low], [GATE.half, HEM], [0, HEM]])) })

// Tira pintada em cima dos faróis, painel preto e a tira das quatro bocas.
skin.panel(paint, { ...PAINT, from: nose, outline: loop(onNose([[0, SEAM], [CHEEK, SEAM], [CHEEK, FASCIA.high], [0, FASCIA.high]])) })
const mouths = [.088, .278].flatMap(x => [x, -x]).map(x => onNose(corners([[x - .077, .716], [x + .077, .716], [x + .077, .752], [x - .077, .752]], .010)))
skin.panel(paint, { ...PAINT, from: nose, outline: loop(onNose([[0, FASCIA.low], [CHEEK, FASCIA.low], [CHEEK, LOW], [0, LOW]])), holes: mouths })
for (const hole of mouths) skin.panel(car.mesh("preto"), { from: nose, outline: hole, gap: .001, bevel: 0, sink: .030, depth: -.029 })

/* ---------- faróis e grade ---------- */
const EYE = { low: .818, high: 1.004, outer: .866, top: .538, foot: .468 }
const head = onNose(corners([[EYE.outer, EYE.low, .006], [EYE.outer, EYE.high, .006], [EYE.top, EYE.high, .045], [EYE.foot, EYE.low, .008]], .01))
const GRILLE = { low: .822, high: 1.002, half: y => lerp(.386, .466, (y - .822) / .18) }
const rows = [[.822, .897], [.927, 1.002]].map(([low, high]) => {
  const [a, b] = [GRILLE.half(low), GRILLE.half(high)], soft = low < .9 ? [.028, .012] : [.012, .028]
  return { low, high, outline: onNose(corners([[-a, low, soft[0]], [a, low, soft[0]], [b, high, soft[1]], [-b, high, soft[1]]])) }
})
skin.panel(car.mesh("plasticoEscuro"), { from: nose, outline: loop(onNose([[0, FASCIA.high], [CHEEK, FASCIA.high], [CHEEK, FASCIA.low], [0, FASCIA.low]])), holes: [head, flipped(head), ...rows.map(q => q.outline)], gap: .004, bevel: .004, depth: .030, sink: .004 })
for (const { low, high, outline } of rows) {
  skin.panel(car.mesh("preto"), { from: nose, outline, gap: .001, bevel: 0, sink: .060, depth: -.055 })
  const middle = (low + high) / 2, bar = (from, to, w, h) => car.put("plasticoEscuro", tube([from, to].map(([x, y]) => [x, y, face(y) + bow(x) + .022]), w, 4))
  const half = GRILLE.half(middle) - .002
  car.put("plasticoEscuro", tube(span(8, -half, half).map(x => [x, middle, face(middle) + bow(x) + .022]), .0065, 6))
  for (const k of [-2, -1, 0, 1, 2]) bar([k * .156, low], [k * .176, high], .0085, 0)
}
car.pair("cromado", mesh => skin.panel(mesh, { from: nose, outline: head, gap: .006, bevel: 0, sink: .078, depth: -.072 }))
car.pair("lens", mesh => skin.panel(mesh, { from: nose, outline: head, gap: .004, bevel: .003, depth: .012, sink: .001 }))
const eye = nested(skin, nose, { at: [.744, .911, -2.06], way: [0, 0, -1], size: [.122, .079], deep: .055, square: 7 })
const park = nested(skin, nose, { at: [.556, .905, -2.06], way: [0, 0, -1], size: [.040, .062], deep: .034, square: 4 })
for (const s of [1, -1]) { bowl(car, s, eye); bowl(car, s, { ...park, bulb: .34 }) }
// Entre o farol e a lanterninha, o filete que divide a lente.
car.pair("plastico", () => tube(onNose([[.608, EYE.low + .006], [.608, EYE.high - .006]]).map(p => add(p, [0, 0, .010])), .005, 6))
const amber = tidy(chain(onNose([[CHEEK, FASCIA.low], [CHEEK, FASCIA.high]]), corner(FASCIA.high), side([[FASCIA.edge, FASCIA.high], [FASCIA.edge, FASCIA.low]]), rev(corner(FASCIA.low))))
car.pair("pisca", mesh => skin.panel(mesh, { from: nose, outline: amber, gap: .005, bevel: .004, depth: .016, sink: -.002, step: .03 }))
const badge = (at, tilt, end, size) => {
  const c = Math.cos(tilt), s = Math.sin(tilt), { metal, dark } = emblem(ARROW, size)
  const place = ([x, y, z]) => [at[0] + x * end, at[1] + y * c + z * s, at[2] + end * (z * c - y * s)]
  car.put("friso", metal.place(place)); car.put("serigrafia", dark.place(place))
}
badge([0, .912, face(.912) - .002], 0, -1, .050)

/* ---------- para-choques ---------- */
const guard = (part, end, w, at, look) => {
  const over = around({ ...look, end, dive: .35 }), plain = around({ ...look, end })
  const front = path => part.drape(plain, dense(path, .016).map(([x, y]) => [x, y, at(Math.abs(x), y)]))
  const round = (y, from, z) => dense([plain.flat([from, y, end * 3])[0], plain.flat([1.2, y, z])[0]].map(s => [s, y]), .016).map(q => part.at(plain, q))
  return { over, plain, front, round }
}
const fore = guard(chin, -1, WHEELS.front, (x, y) => chinLine(y) + .060 * (x / .95) ** 2, { straight: .88, pivot: -2.04, turn: .10 })
const aft = guard(heel, 1, WHEELS.rear, heelAt, { straight: .90, pivot: 2.53, turn: .08 })
{
  // Barra pintada com uma ponteira preta em cada canto.
  const CAP = .872, [a, b] = [CHIN.low + .012, CHIN.high - .006], tip = -1.945
  const ledge = path => chin.trace("top", path, .02)
  const bar = chain(fore.front([[0, b], [0, a]]), fore.front([[0, a], [CAP, a]]), fore.front([[CAP, a], [CAP, b]]), ledge([[CAP, -2.125], [CAP, -2.056]]), ledge([[CAP, -2.056], [.5, -2.090], [0, -2.108]]))
  const half = chin.panel(new Mesh(), { ...PAINT, from: fore.over, outline: loop(chain(fore.front([[0, a], [CAP, a]]), fore.front([[CAP, a], [CAP, b]]), ledge([[CAP, -2.125], [CAP, -2.056]]), ledge([[CAP, -2.056], [.5, -2.090], [0, -2.108]]))), step: .06, seeds: chin.trace("top", rails([[-.86, -2.118], [-.45, -2.158], [0, -2.172], [.45, -2.158], [.86, -2.118]], [-.012, 0, .012], .04), 1) })
  car.put("pintura", half)
  car.pair("plasticoEscuro_Cap", mesh => chin.panel(mesh, { from: fore.over, outline: tidy(chain(fore.front([[CAP, b], [CAP, a]]), fore.round(a, CAP, tip), chin.trace("side", [[tip, a], [tip, b]], .016), ledge([[.962, tip], [.930, tip], [.910, -2.000], [CAP, -2.056]]), ledge([[CAP, -2.056], [CAP, -2.125]]))), gap: .003, bevel: .003, depth: .05, step: .05 }))
  // Fundo preto da emenda entre a barra e a ponteira.
  for (const s of [-1, 1]) car.put("preto", roundedBox([.030, .206, .010], .003, 1).place(([x, y, z]) => { const u = s * CAP + x, v = .545 + y; return [u, v, chinLine(v) + .060 * (u / .95) ** 2 + .012 + z] }))
  for (const x of [-.66, -.34, .34, .66]) car.put("friso", lathe([[.014, 0], [.013, .005], [.006, .008], [0, .008]], 14).place(([u, v, w]) => [x + u, .492 + v, chinLine(.492) + .060 * (x / .95) ** 2 - w]))
}
{
  // Atrás: degrau com piso de borracha em cima e dois estribos frisados na face.
  const [a, b] = [HEEL.low + .012, HEEL.high - .008], tip = 2.440
  const seeds = [HEEL.notch - .014, HEEL.notch - .006, HEEL.notch + .002, HEEL.notch + .010, HEEL.notch + .018].flatMap(x => [x, -x]).flatMap(x => aft.front([[x, a], [x, b]]))
  heel.panel(paint, { ...PAINT, from: aft.plain, outline: loop(chain(aft.front([[0, a], [.86, a]]), aft.round(a, .86, tip), heel.trace("side", [[tip, a], [tip, b]], .016), rev(aft.round(b, .86, tip)), aft.front([[.86, b], [0, b]]))), step: .05, seeds, depth: .03 })
  const deck = path => heel.trace("top", path, .02)
  const front = [...span(9, 0, HEEL.notch - .020), ...span(10, HEEL.notch - .016, HEEL.notch + .016), ...span(10, HEEL.notch + .030, .900)].map(x => [x, heelAt(x, .670) - .020])
  const lid = chain(deck(front), deck([ends(front), [.944, 2.560], [.960, 2.520], [.960, tip]]), deck([[.960, tip], [.930, tip], [.925, 2.505], [.88, 2.522], [0, 2.532]]))
  heel.panel(car.mesh("plasticoEscuro"), { from: "top", outline: loop(lid), gap: .003, bevel: .002, depth: .012, step: .05 })
  car.pair("plasticoEscuro_PlateRP", mesh => {
    const at = aft.front(corners([[HEEL.notch + .052, .518], [.872, .518], [.872, .642], [HEEL.notch + .052, .642]], .012))
    heel.panel(mesh, { from: aft.plain, outline: at, gap: 0, bevel: .003, depth: .006, sink: -.004, step: .05 })
    for (const y of [.546, .580, .614]) heel.moulding(mesh, aft.front([[HEEL.notch + .075, y], [.850, y]]), [[.003, -.007], [.010, -.005], [.010, .005], [.003, .007]])
  })
  // Travessa do chassi, que aparece embaixo dele.
  car.put("preto", roundedBox([1.62, .085, .07], .008).place(p => add(p, [0, .444, 2.560])))
  for (const s of [-1, 1]) car.put("preto", roundedBox([.07, .10, .30], .008).place(p => add(p, [s * .46, .470, 2.44])))
}

/* ---------- vidros ---------- */
const PANE = { gap: 0, bevel: 0, wall: false }
const RUBBER = { gap: .002, bevel: .002, depth: .012 }
const shield = loop(chain(rev(glassTop), rev(glassSide), rev(glassFoot)))
skin.panel(car.mesh("trim"), { ...RUBBER, from: "screen", outline: shield, holes: [shieldPane], sink: 0 })
skin.panel(car.mesh("vidroEscuro"), { ...PANE, from: "screen", outline: shieldPane, sink: .006 })
skin.panel(car.mesh("trim"), { ...RUBBER, from: cab, outline: cabGlass, holes: [cabPane], sink: 0 })
skin.panel(car.mesh("vidroEscuro"), { ...PANE, from: cab, outline: cabPane, sink: .006 })
const doorGlass = side(dense(corners([[.224, 1.360, .026], [.212, 1.742, .044], [-.318, 1.742, .010], [-.430, 1.360, .008]]), .016))
const vent = side(dense(corners([[-.462, 1.360, .008], [-.354, 1.728, .008], [-.628, 1.360, .016]]), .016))
car.pair("trim", mesh => skin.panel(mesh, { ...RUBBER, from: "roofside", outline: windowHole, holes: [doorGlass, vent], sink: .003 }))
for (const pane of [doorGlass, vent]) car.pair("vidroEscuro", mesh => skin.panel(mesh, { ...PANE, from: "side", outline: pane, sink: .008 }))

/* ---------- lanternas ---------- */
const cell = (name, low, high) => car.pair(name, mesh => skin.panel(mesh, {
  from: tail, gap: .004, bevel: .003, depth: .016, sink: -.003, step: .03,
  outline: tidy(chain(onTail([[LAMP.inner, high], [LAMP.inner, low]]), across(tail, low, [LAMP.inner, 2.7], [1.0, LAMP.edge]), side([[LAMP.edge, low], [LAMP.edge, high]]), rev(across(tail, high, [LAMP.inner, 2.7], [1.0, LAMP.edge])))),
}))
const FLOORS = [LAMP.low + .003, .858, .950, 1.034, LAMP.high - .003]
cell("lanternaBranca", FLOORS[0], FLOORS[1]); cell("lanterna", FLOORS[1], FLOORS[2]); cell("brake", FLOORS[2], FLOORS[3]); cell("pisca", FLOORS[3], FLOORS[4])

/* ---------- caçamba ---------- */
// Chapa por uma conta de dois números, virada para `towards`.
function surface(mesh, at, us, vs, towards) {
  const e = 1e-4
  const grid = us.map(u => vs.map(v => {
    const p = at(u, v), n = unit(cross(sub(at(u + e, v), at(u - e, v)), sub(at(u, v + e), at(u, v - e)))), way = typeof towards === "function" ? towards(p) : towards
    return mesh.point(p, n[0] * way[0] + n[1] * way[1] + n[2] * way[2] < 0 ? scale(n, -1) : n)
  }))
  for (let i = 0; i + 1 < grid.length; i++) mesh.strip(grid[i], grid[i + 1], false)
}
const tray = car.mesh("cacamba")
const BED = { floor: .765, half: .842, front: .500, hump: .615, deep: .530 }
const gate = y => back(y) - .060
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
const RIM = RAIL + .004, SPAN = Math.sqrt(BED.hump ** 2 - (BED.floor - HUB) ** 2)
// Assoalho de aço canelado, no comprido.
const floor = (x0, x1, z0, z1) => surface(tray, (x, z) => [x, BED.floor + rib(x, .150, .012), z], teeth(x0, x1, .150), span(8, z0, z1), [0, 1, 0])
floor(-BED.deep - .01, BED.deep + .01, BED.front - .01, gate(BED.floor))
for (const s of [-1, 1]) for (const [a, b] of [[BED.front - .01, r - SPAN + .05], [r + SPAN - .05, gate(BED.floor)]]) floor(...[s * BED.deep, s * (BED.half + .01)].sort((p, q) => p - q), a, b)
// Lados, com três reforços em pé e a beirada que dobra para dentro.
const STAKES = [.86, 1.46, 2.06]
const stake = z => STAKES.reduce((h, at) => Math.max(h, .022 * smooth((.075 - Math.abs(z - at)) / .018)), 0)
for (const s of [-1, 1]) surface(tray, (z, t) => {
  const y = lerp(overWheel(z), RIM, t)
  return [s * (BED.half - stake(z) * smooth((1 - t) * 12)), y, Math.min(z, gate(y) + .004)]
}, [...span(3, BED.front - .01, .76), ...STAKES.flatMap(q => [-.078, -.070, -.064, -.057, .057, .064, .070, .078].map(d => q + d)), ...span(8, r - SPAN, r + SPAN), 2.3, gate(1.2) + .004].sort((a, b) => a - b).filter((v, i, all) => !i || v - all[i - 1] > 1e-3), [0, .25, .5, .75, .92, .96, 1], [-s, 0, 0])
surface(tray, (x, t) => {
  const y = lerp(BED.floor - .01, RIM, t)
  return [x, y, BED.front + rib(x, .28, .014) * smooth(t * 12) * smooth((1 - t) * 9)]
}, teeth(-BED.half - .01, BED.half + .01, .28), [0, .04, .08, .5, .88, .94, 1], [0, 0, 1])
surface(tray, (x, t) => {
  const y = lerp(BED.floor - .01, RIM, t), box = smooth((.66 - Math.abs(x)) / .02) * smooth((t - .18) / .06) * smooth((.84 - t) / .06)
  return [x, y, gate(y) - .012 * box]
}, [...span(3, -.85, -.70), ...span(5, -.67, -.63), 0, ...span(5, .63, .67), ...span(3, .70, .85)], [0, ...span(5, .16, .26), ...span(5, .76, .86), 1], [0, 0, -1])
// Caixas de roda com nervuras atravessadas.
for (const s of [-1, 1]) {
  const R = BED.hump, deep = BED.deep, soft = .060, long = BED.half - deep - soft, arcLong = soft * Math.PI / 2, all = long + arcLong + R * .62
  const ridged = a => .009 * smooth(.5 + (Math.abs(((a / .21) % 1 + 1) % 1 - .5) - .3) * 10)
  surface(tray, (a, t) => {
    // De fora para dentro no alto, vira a quina e desce pela face.
    const d = t * all, up = ridged(a) * smooth((long - d + .04) / .03)
    const [x, radius] = d < long ? [BED.half - d, R] : d < long + arcLong
      ? [deep + soft - soft * Math.sin((d - long) / soft), R - soft + soft * Math.cos((d - long) / soft)] : [deep, R - soft - (d - long - arcLong)]
    return [s * x, HUB + (radius + up) * Math.sin(a), r + (radius + up) * Math.cos(a)]
  }, span(84, .60, Math.PI - .60), [0, .5 * long / all, (long - .03) / all, ...span(6, long / all, (long + arcLong) / all), 1].sort((a, b) => a - b), p => [-s, p[1] - HUB, (p[2] - r) * .6])
}
// Beirada dos lados, da frente e da tampa, da cor do carro.
const railOut = z => skin.at("side", [-z, GATE.top])[0]
const cap = (rows, mesh = paint) => sweep(mesh, rows)
for (const s of [-1, 1]) cap(span(30, GAP[1] + .004, 2.494).map(z => {
  const x = railOut(Math.min(z, 2.44)) - .016 * smooth((z - 2.45) / .05), y = GATE.top
  return [[x + .0005, y + .002], [x - .002, y + .013], [x - .012, y + .021], [BED.half + .006, y + .021], [BED.half - .006, y + .014], [BED.half - .006, y - .020]].map(([a, b]) => [s * a, b, z])
}))
cap(span(24, -.790, .790).map(x => {
  const z = back(GATE.top) - stern(x), y = GATE.top
  return [[0, .002], [-.002, .013], [-.012, .021], [-.056, .021], [-.064, .014], [-.064, -.020]].map(([d, h]) => [x, y + h, z + d])
}))
cap(span(20, -.895, .895).map(x => [[-.030, -.010], [-.028, .016], [-.020, .021], [.006, .021], [.012, .014], [.012, -.020]].map(([d, h]) => [x, GATE.top + h, BED.front + d])))
// Correntes não: duas hastes que seguram a tampa aberta, recolhidas no canto.
for (const s of [-1, 1]) car.put("aluminio", tube([[s * (BED.half - .012), 1.13, gate(1.13) - .30], [s * (BED.half - .012), 1.18, gate(1.18) - .012]], .006, 6))

/* ---------- grade do vidro ---------- */
// Arco de tubo atrás da cabine, com as varas em pé na frente do vidro.
{
  const z = .535, half = bend([[.772, RAIL + .004, z], [.772, 1.40, z], [.655, 1.775, z], [.50, 1.822, z], [0, 1.832, z]], .09, 7)
  car.put("preto", tube([...half, ...rev(flipped(half)).slice(1)], .019, 12))
  car.put("preto", tube([[-.775, 1.395, z], [.775, 1.395, z]], .013, 10))
  for (const x of span(6, -.57, .57)) car.put("preto", tube([[x, 1.395, z], [x, 1.815 - .02 * (x / .57) ** 2, z]], .0095, 8))
  for (const s of [-1, 1]) {
    car.put("preto", roundedBox([.085, .012, .090], .004, 1).place(p => add(p, [s * .790, RAIL + .010, z])))
    car.put("preto", tube([[s * .772, 1.40, z], [s * .815, RAIL + .010, z + .20]], .013, 10))
  }
}

/* ---------- faixa e letreiros ---------- */
const FILM = { gap: 0, bevel: 0, depth: 0, wall: false, sink: -.0013 }
const film = (key, outline, step = .04) => car.pair(key + "_Decal", mesh => skin.panel(mesh, { ...FILM, from: "side", outline, step, seeds: [] }))
{
  const RED = z => 1.052 + drop(z) * .9, TOPMOST = z => 1.106 + drop(z), line = (of, a, b) => span(Math.max(2, Math.ceil(Math.abs(b - a) / .05)), a, b).map(z => [z, of(z)])
  const close = (...parts) => tidy(chain(...parts.map(p => side(p, .02))))
  const over = R => z => R
  const BASE = .925, MID = z => RED(z) - .009
  // Faixa de baixo, clara, que passa por cima do arco da roda.
  const arcOver = (w, a, b) => { const k = turn(BASE, .622); return hoop(w, a > b ? k : Math.PI - k, a > b ? Math.PI - k : k, .622, 40) }
  const foot = (w, R = .622) => reach(BASE, R)
  film("saia", close(line(MID, GAP[1] + .006, 2.478), [[2.478, MID(2.478)], [2.478, BASE]], [[2.478, BASE], [r + foot(), BASE]], arcOver(WHEELS.rear, 1, 0), [[r - foot(), BASE], [GAP[1] + .006, BASE]], [[GAP[1] + .006, BASE], [GAP[1] + .006, MID(0)]]))
  film("saia", close(line(MID, SHUT.rear + .006, GAP[0] - .006), [[GAP[0] - .006, MID(0)], [GAP[0] - .006, BASE]], [[GAP[0] - .006, BASE], [SHUT.rear + .006, BASE]], [[SHUT.rear + .006, BASE], [SHUT.rear + .006, MID(0)]]))
  // Na porta a faixa clara desce em onda e a escura entra por cima dela.
  const wave = [[SHUT.rear - .006, MID(0)], [.10, MID(0) - .001], [-.10, 1.028], [-.34, .992], [-.55, .958], [-.700, .936], [-.772 + .004, BASE + .003]]
  const wash = flow(wave.slice(1), .03)
  film("saia", close([[SHUT.rear - .006, BASE], [SHUT.rear - .006, MID(0)]], [wave[0], wave[1]], wash, [ends(wash), [-.769, BASE - .004]], [[-.769, BASE - .004], [SHUT.rear - .006, BASE]]))
  film("faixa", close(line(MID, .06, -.769), [[-.769, MID(-.769)], [-.769, .945]], [[-.769, .945], [-.700, .9445]], flow([[-.700, .9445], [-.55, .966], [-.34, 1.000], [-.10, 1.034], [.06, MID(.06)]], .03)))
  film("faixa", close(line(MID, -.781, -1.975), [[-1.975, MID(-1.975)], [-1.975, BASE + .02]], [[-1.975, BASE + .02], [f - foot() + .02, BASE + .02]], hoop(WHEELS.front, Math.PI - turn(BASE + .02, .622), turn(BASE + .02, .622), .622, 40), [[f + reach(BASE + .02, .622), BASE + .02], [-.781, BASE + .02]], [[-.781, BASE + .02], [-.781, MID(-.781)]]))
  // E o filete vermelho, de ponta a ponta.
  for (const [a, b] of [[2.478, GAP[1] + .006], [GAP[0] - .006, SHUT.rear + .006], [SHUT.rear - .006, -.769], [-.781, -1.975]])
    film("tintaNoite", close(line(z => RED(z) + .005, a, b), [[b, RED(b) + .005], [b, RED(b) - .008]], line(z => RED(z) - .008, b, a), [[a, RED(a) - .008], [a, RED(a) + .005]]), .05)
}
// Letra de traço reto, com os cantos cortados, num quadrado de lado 1.
const ROUND = [[.5, 0], [.8, 0], [1, .2], [1, .8], [.8, 1], [.2, 1], [0, .8], [0, .2], [.2, 0], [.5, 0]]
const GLYPHS = {
  R: [[[0, 0], [0, 1], [.8, 1], [1, .84], [1, .60], [.8, .44], [0, .44]], [[.5, .44], [1, 0]]], O: [ROUND], 0: [ROUND],
  L: [[[0, 1], [0, 0], [1, 0]]], E: [[[1, 1], [0, 1], [0, 0], [1, 0]], [[0, .5], [.86, .5]]], "^": [[[.18, 1.20], [.5, 1.42], [.82, 1.20]]],
  D: [[[0, 0], [0, 1], [.76, 1], [1, .78], [1, .22], [.76, 0], [0, 0]]], V: [[[0, 1], [.5, 0], [1, 1]]], I: [[[.5, 0], [.5, 1]]], N: [[[0, 0], [0, 1], [1, 0], [1, 1]]], T: [[[0, 1], [1, 1]], [[.5, 1], [.5, 0]]],
  2: [[[0, .78], [.2, 1], [.8, 1], [1, .8], [1, .62], [0, .14], [0, 0], [1, 0]]], 4: [[[.74, 0], [.74, 1], [0, .34], [1, .34]]], ".": [[[.30, 0], [.52, 0]]],
}
// `lay(u, v)` leva o desenho para a chapa e devolve [ponto, normal]. `thick` é a meia
// largura do traço e `lift`, quanto a letra sai da chapa.
function write(text, key, lay, { wide, high, pitch, slant = 0, thick, lift = .0022 }) {
  const mesh = car.mesh(key)
  let pen = 0
  for (const char of text) {
    if (char === " ") { pen += pitch * .6; continue }
    const from = char === "^" ? pen - pitch : pen
    for (const stroke of GLYPHS[char]) for (let i = 0; i + 1 < stroke.length; i++) {
      const [a, b] = [stroke[i], stroke[i + 1]].map(([x, y]) => [from + x * wide + y * high * slant, y * high])
      const d = Math.hypot(b[0] - a[0], b[1] - a[1]), u = [(b[0] - a[0]) / d, (b[1] - a[1]) / d], n = Math.max(1, Math.ceil(d / .03))
      const ids = span(n, -thick * .8, d + thick * .8).map(t => [-1, 1].map(s => {
        const [p, out] = lay(a[0] + u[0] * t - u[1] * thick * s, a[1] + u[1] * t + u[0] * thick * s)
        return mesh.point(add(p, scale(out, lift)), out)
      }))
      for (let k = 0; k < n; k++) mesh.strip(ids[k], ids[k + 1], false)
    }
    if (char !== "^") pen += char === "." ? pitch * .55 : char === "I" ? pitch * .8 : pitch
  }
}
const onSkin = (look, q, s = 1) => { const p = skin.at(look, q), n = skin.normal(p); return [[p[0] * s, p[1], p[2]], [n[0] * s, n[1], n[2]]] }
write("ROLE^", "aluminio_Decal", (x, y) => onSkin(tail, [x - .390, .806 + y]), { wide: .165, high: .050, pitch: .208, slant: .30, thick: .0076 })
for (const s of [1, -1]) {
  // Do lado direito a frente do carro fica à direita de quem lê.
  const lay = (z, y) => (u, v) => onSkin("side", [-(s > 0 ? z[0] - u : z[1] + u), y + v], s)
  write("DE VINTE", "tintaNoite_Decal", lay([2.400, 1.890], 1.066), { wide: .046, high: .032, pitch: .064, slant: .25, thick: .0046 })
  write("4.0", "aluminio", lay([-.845, -1.020], 1.058), { wide: .040, high: .044, pitch: .057, slant: .12, thick: .0058, lift: .004 })
}

/* ---------- miudezas ---------- */
// Pingadeira da cor do carro, do pé da coluna até atrás da porta.
const gutter = chain(skin.drape("roofside", dense([[.870, 1.40, -.765], [.752, 1.738, -.468]], .02)), skin.drape("roofside", dense(flow([[.752, 1.738, -.468], [.735, 1.784, -.400], [.725, 1.806, -.310]], .02), .02)), skin.drape("roofside", dense([[.725, 1.806, -.310], [.725, 1.806, .300]], .03)))
car.pair("pintura", mesh => skin.moulding(mesh, gutter, [[-.004, -.007], [.007, -.006], [.010, 0], [.006, .007], [-.004, .008]], { up: [1, .4, 0] }))
car.pair("preto", mesh => skin.panel(mesh, { from: "side", outline: handle, gap: .001, bevel: .002, sink: .018, depth: -.016 }))
car.pair("preto", () => {
  const p = side([[.18, 1.224], [.181, 1.224]], 1)[0]
  return roundedBox([.018, .026, .205], .007).place(([x, y, z]) => [p[0] + .004 + x, p[1] + y, p[2] + z])
})
car.pair("friso", () => { const p = side([[.215, 1.082], [.216, 1.082]], 1)[0]; return lathe([[.013, 0], [.012, .004], [0, .005]], 16).place(([a, b, c]) => [p[0] + c, p[1] + b, p[2] - a]) })
mirror(car, { at: [1.036, 1.412, -.430], size: [.088, .098, .046], root: [.905, 1.268, -.585], material: "preto", square: 7, thick: [.017, .015] })
const lay = path => path.map(([x, z]) => skin.trace("screen", [[x, 0], [x, 1e-4]], 1) && skin.drape("screen", [[x, 1.345 + z, screen(x, 1.345 + z)]])[0])
wiper(car, skin, lay, { from: [-.66, .045], to: [-.15, .040], pivot: [-.10, .006] })
wiper(car, skin, lay, { from: [.02, .040], to: [.56, .045], pivot: [.50, .006] })
plate(car, "PlateFront", { at: [0, .548, chinLine(.548) - .003], end: -1 })
plate(car, "PlateRear", { at: [0, .575, heelAt(0, .575) + .002], end: 1 })
for (const s of [-1, 1]) {
  // Luzes da placa, dobradiças da tampa e batentes do para-choque.
  car.put("friso", roundedBox([.050, .022, .030], .005).place(p => add(p, [s * .232, .640, heelAt(0, .64) + .010])))
  car.put("preto", roundedBox([.110, .024, .024], .005).place(p => add(p, [s * .56, GATE.low + .002, back(GATE.low) - stern(.56) + .003])))
}

/* ---------- por baixo ---------- */
// Longarinas, eixo rígido com o diferencial no meio, feixes de molas, cardã e tanque.
for (const s of [-1, 1]) {
  car.put("preto", roundedBox([.075, .130, 4.30], .010).place(p => add(p, [s * .440, .480, .22])))
  for (const k of range(4, i => i)) car.put("preto", roundedBox([.062, .009, 1.16 - .24 * k], .002, 1).place(([x, y, z]) => [s * .490 + x, .345 - .011 * k + y + .10 * (z / .62) ** 2, r + z]))
}
car.put("preto", tube([[-.540, HUB, r], [.540, HUB, r]], .042, 16))
car.put("preto", lathe([[0, -.150], [.075, -.135], [.130, -.060], [.138, 0], [.130, .060], [.100, .110], [.060, .135], [0, .140]], 26).place(p => add(p, [0, HUB, r])))
car.put("preto", tube([[0, HUB + .02, r - .13], [0, .470, -.60]], .038, 12))
car.put("cromado_Pipe", tube(bend([[.56, .500, 2.02], [.56, .455, 2.22], [.54, .350, 2.44], [.54, .340, 2.60]], .08, 4), .030, 16))
// A 64 cm do meio acaba a faixa que o kit mede para as ponteiras largas.
car.points.Pipe = [.54, .340, 2.60]

/* ---------- rodas ---------- */
const RIM_R = .206, WIDTH = .255
function lug(s) {
  const out = new Soup(), [a, b, c] = [.013, .015, .017], top = [[a, -b, -c], [a, b, -c], [a, b, c], [a, -b, c]], outer = [[-a, -b, s * c], [-a, b, s * c], [a, b, s * c], [a, -b, s * c]]
  const quad = (face, flip) => out.quad(...(flip ? face.reverse() : face))
  quad(top, false); quad(outer, s > 0)
  for (const e of [-1, 1]) quad([[-a, e * b, -c], [a, e * b, -c], [a, e * b, c], [-a, e * b, c]], e > 0)
  return out
}
function wheel(put, r) {
  const bead = RIM_R, w = seat(WIDTH)
  tyre(put, { r, rim: bead, width: WIDTH })
  // Gomos do ombro do pneu: é borracha de picape, e não de carro de passeio. Só as faces
  // que se vêem, que são muitos.
  for (const i of range(44, k => k)) for (const s of [-1, 1]) {
    const a = (i + (s > 0 ? .5 : 0)) / 44 * Math.PI * 2, c = Math.cos(a), q = Math.sin(a)
    put("pneu", lug(s).place(([x, y, z]) => [x + r - .0135, y, z + s * (w - .010)]).place(([x, y, z]) => [x * c - y * q, x * q + y * c, z]))
  }
  put("aroLiga", barrel(bead, w - .002))
  // Disco de aço prateado com seis janelas de canto redondo, e a calota preta no meio.
  const holes = range(6, i => {
    const a = (i + .5) / 6 * Math.PI * 2, u = [Math.cos(a), Math.sin(a)], v = [-u[1], u[0]]
    return corners([[.118, -.026, .012], [.160, -.044, .018], [.166, 0, .06], [.160, .044, .018], [.118, .026, .012]], .01, 6).map(([p, q]) => [u[0] * p + v[0] * q, u[1] * p + v[1] * q])
  })
  const rise = (x, y) => {
    const d = Math.hypot(x, y)
    return w - .050 + .034 * smooth((d - .168) / .026) + .020 * smooth((.108 - d) / .030)
  }
  put("aroLiga", stamped({ outline: ring(.199, 72), holes, seeds: [.194, .186, .178, .170, .108, .098, .088, .078].flatMap(d => ring(d, Math.round(d * 420))), rise, depth: .016, step: .034, turn: 18 }))
  for (const p of ring(.083, 6)) put("bolt", lathe([[.0115, w - .034], [.0115, w - .016], [.008, w - .012], [0, w - .012]], 6).place(q => add(q, [p[0], p[1], 0])))
  put("plasticoEscuro", lathe([[.064, w - .034], [.063, w - .006], [.055, w + .004], [.030, w + .007], [0, w + .008]], 32))
}
wheels(car, (put, r) => { wheel(put, r); brake(put, { rim: RIM_R }) })
// Estepe em pé na caçamba, do lado do motorista, atrás da cabine.
{
  const at = [-.690, BED.floor + HUB + .012, .985], lean = -.06, c = Math.cos(lean), s = Math.sin(lean)
  const stand = ([x, y, z]) => { const [a, b, d] = [-z, y, x]; return [at[0] + a * c - b * s, at[1] + a * s + b * c, at[2] + d] }
  wheel((key, shape) => {
    const mesh = shape instanceof Soup ? new Mesh().join(shape.bake()) : shape, own = new Mesh(), tilt = ([x, y, z]) => [-z * c - y * s, -z * s + y * c, x]
    for (let i = 0; i < mesh.positions.length; i += 3) own.point(stand(mesh.positions.slice(i, i + 3)), tilt(mesh.normals.slice(i, i + 3)))
    own.indices = Array.from(mesh.indices)
    car.put(key, own)
  }, HUB)
  // Suporte que prende o estepe na lateral.
  car.put("preto", tube([[-.835, 1.155, .985], [-.56, 1.170, .985]], .016, 10))
  car.put("preto", roundedBox([.014, .20, .05], .004, 1).place(p => add(p, [-.552, 1.170, .985])))
}

/* ---------- escuro por trás ---------- */
// A caixa de roda segue a boca quadrada da lataria.
for (const w of AXLES) car.pair("caixaRoda", mesh => {
  const deep = .55, low = .45, path = [[w.z + ARCH, low], ...hoop(w, .02, Math.PI - .02, ARCH + .004, 40), [w.z - ARCH, low]], n = path.length
  const outer = path.map(([z, y]) => (skin.hit([1.4, Math.max(y, .46), z], [-1, 0, 0], 1.3)?.[0] ?? .9) - .012)
  const ways = path.map((_, i) => { const a = path[Math.max(i - 1, 0)], b = path[Math.min(i + 1, n - 1)]; return unit([0, b[0] - a[0], a[1] - b[1]]) })
  const lines = [0, .5, 1].map(t => path.map(([z, y], i) => mesh.point([lerp(outer[i], deep, t), y, z], ways[i])))
  mesh.strip(lines[0], lines[1], false); mesh.strip(lines[1], lines[2], false)
  const inner = path.map(([z, y]) => mesh.point([deep, y, z], [1, 0, 0])), hub = mesh.point([deep, low, w.z], [1, 0, 0])
  inner.forEach((v, i) => { if (i) mesh.tri(hub, inner[i - 1], v) })
})
const wells = AXLES.map(w => ({ z: w.z, y: HUB, r: ARCH + .030, deep: .55, low: .45 }))
lining(car, skin, { from: -2.03, to: 2.47, floor: .46, inset: .03, wells, open: [{ from: nose, outline: head }], gone: ([x, y, z]) => z > .47 && y > .70 && (y > 1.20 || x < .87) })

car.tell({
  wide: .99, rim: RIM_R, tyre: WIDTH, hood: [-.34, 1.62, -.92], exit: [-1.00, .32, .78], covered: ["_Cap", "_PlateRP"], cab: .46,
  surface: { defogger: [9, 10, .45, .039], seats: [.38, .30, .02, 1.50], far_window: [1.37, 1.71, -.62, .22], far_post: [-.38, .84], sheet: [-2.24, 4.92] },
  optics: { split: 9, bulb: [.744, .911, .060], blinker_bulb: [9, 9] },
})

// Linhas que o interior e as peças da oficina também seguem.
module.exports = {
  skin, car, screen, spine, hood, wall, onScreen, onCab, side, loop, chain, back, stern, top, BED, RAIL, GATE, chinLine, heelAt,
  mouth: (i, from, to) => hoop(AXLES[i], turn(from), Math.PI - turn(to)),
  lines: { glassSide, glassTop, glassFoot, roofLine, roofRear, cabEdge, cabFoot, cabLook: cab, shieldPane, cabPane, doorGlass, vent, windowHole },
}
if (require.main === module) car.save(process.argv[2] ?? path.resolve(__dirname, "../../../generated/lab"))
