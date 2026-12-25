// Rolê Giro: minivan de cinco portas dos anos 2010, a viatura comum. Medidas e fotos
// de referência no README. Metros, +X à direita, +Y para cima, frente em -Z.

const path = require("node:path")
const { clamp, smooth, lerp, add, scale, range, span, roundedBox, lathe, tube } = require("../hatch-v3/shapes.cjs")
const { Skin, Mesh, curve, folded, rounded, welded, view, around, dense, flow, corners, rails, arc, flipped } = require("./skin.cjs")
const { inside, apart } = require("./weave.cjs")
const { Car, sheet, lining, well, wheels, stamped, emblem, ring, seat, tyre, brake, barrel, nested, bowl, wiper, plate, mirror } = require("./details.cjs")

const WHEELS = sheet("giro")
const AXLES = [WHEELS.front, WHEELS.rear], HUB = WHEELS.front.r
const ARCH = .372

/* ---------- volume ---------- */
const belt = curve([[-1.3, 1.045], [-1.0, 1.062], [.19, 1.098], [1.07, 1.142], [1.4, 1.176], [1.75, 1.215], [2.1, 1.24]])
const crease = curve([[-2.1, .80], [-1.6, .875], [-1.1, .915], [0, .935], [1, .960], [1.7, .975], [2.1, .975]])
const plan = curve([[-2.19, .830], [-1.8, .838], [-1.4, .843], [-1.0, .845], [0, .847], [1.0, .848], [1.5, .843], [1.9, .830], [2.17, .812]])
const tuck = curve([[.15, .095], [.2, .070], [.25, .048], [.3, .030], [.42, .010], [.55, 0], [.9, 0]])
const lean = folded([[-.4, 0], [0, 0], [.4, .165]], .06)
// Para-lama com um inchaço largo e macio em volta das rodas.
const flare = (y, z) => AXLES.reduce((sum, w) => {
  const d = Math.hypot(z - w.z, y - HUB)
  return sum + .017 * smooth((.500 - d) / .062) * smooth((y - .22) / .10)
}, 0)
const doorBand = z => smooth((z + .90) / .14) * smooth((.98 - z) / .16)
const DENT = z => lerp(.590, .655, (z + .72) / 1.56)
const swage = (y, z) => doorBand(z) * .008 * smooth((DENT(z) - y) / .018) * smooth((y - DENT(z) + .17) / .15)
const flank = (y, z) => plan(z) - tuck(y) - lean(y - crease(z)) + flare(y, z) - swage(y, z)

const spine = curve([[-2.19, .62], [-2.165, .70], [-2.13, .80], [-2.09, .880], [-2.04, .935], [-1.98, .970], [-1.90, .998], [-1.72, 1.042], [-1.5, 1.085], [-1.27, 1.140], [-1.1, 1.188], [-.95, 1.23]])
const droop = curve([[-2.15, .035], [-1.9, .060], [-1.5, .072], [-1.1, .085]])
// Dois vincos do capô, do emblema aos cantos do para-brisa.
const ribAt = z => lerp(.33, .60, (z + 2.0) / .85)
const hood = (x, z) => spine(z) - droop(z) * (x / .74) ** 2.4 + .009 * smooth((ribAt(z) - x) / .06) * smooth((-z - 1.12) / .12)
const top = (x, z) => lerp(hood(x, z), belt(z), smooth((z + 1.17) / .14))

const bow = curve([[0, 0], [.2, .006], [.4, .028], [.5, .052], [.6, .098], [.68, .160], [.74, .238], [.78, .325], [.81, .43], [.84, .62], [.86, .90]])
const face = curve([[.15, -1.98], [.2, -2.070], [.24, -2.125], [.28, -2.163], [.33, -2.182], [.42, -2.188], [.5, -2.186], [.57, -2.177], [.65, -2.160], [.72, -2.141], [.78, -2.121], [.83, -2.099], [.88, -2.066], [.92, -2.028], [.96, -1.965], [1.0, -1.86], [1.05, -1.66], [1.2, -1.10]])
const stern = curve([[0, 0], [.2, .004], [.4, .020], [.5, .036], [.6, .066], [.68, .112], [.74, .176], [.79, .268], [.82, .365], [.85, .56]])
const back = curve([[.15, 1.92], [.2, 1.970], [.26, 2.032], [.31, 2.082], [.365, 2.126], [.43, 2.155], [.50, 2.168], [.545, 2.168], [.570, 2.158], [.588, 2.136], [.610, 2.118], [.65, 2.112], [.70, 2.109], [.80, 2.104], [.92, 2.096], [1.0, 2.086], [1.10, 2.071], [1.153, 2.060], [1.25, 2.030], [1.404, 1.975], [1.50, 1.935], [1.55, 1.912], [1.60, 1.884], [1.66, 1.845], [1.75, 1.77]])

const sill = curve([[-1.3, .640], [-1.1, .698], [-.9, .742], [-.6, .772], [-.2, .784], [.4, .788], [1.0, .786], [1.4, .776], [1.8, .750], [2.1, .728]])
const rail = curve([[-1.0, .555], [-.5, .594], [-.2, .612], [.3, .622], [1.0, .621], [1.5, .610], [1.95, .590]])
const cabinSide = (y, z) => {
  const f = (y - 1.10) / .45
  return lerp(sill(z), rail(z), f) + .016 * Math.sin(Math.PI * clamp(f))
}
const ridge = curve([[-1.1, 1.19], [-.8, 1.375], [-.6, 1.477], [-.45, 1.540], [-.30, 1.584], [-.09, 1.622], [.135, 1.646], [.36, 1.658], [.6, 1.662], [1.0, 1.660], [1.3, 1.654], [1.6, 1.645], [1.80, 1.635], [1.95, 1.622]])
const roof = (x, z) => ridge(z) - .036 * (x / .60) ** 2.6
const screen = (x, y) => -1.160 + (y - 1.17) * 1.80 + lerp(.125, .070, clamp((y - 1.14) / .38)) * (x / .67) ** 2.2 - .022 * Math.sin(Math.PI * clamp((y - 1.16) / .39))

// O para-choque recua em volta da entrada de ar, na frente, e da placa, atrás.
const into = (outline, x, y, soft) => {
  const far = apart([x, y], outline)
  return smooth(.5 + (inside([outline], [x, y]) ? far : -far) / soft)
}
const jaw = corners([[-.560, .490], [-.40, .505], [.40, .505], [.560, .490], [.400, .100], [-.400, .100]], .04)
const dish = corners([[-.372, .522], [.372, .522], [.360, .405], [.300, .352], [-.300, .352], [-.360, .405]], .03)
const noseDent = (x, y) => y > .55 ? 0 : .014 * into(jaw, x, y, .024)
const tailDent = (x, y) => y < .31 || y > .56 ? 0 : .015 * into(dish, x, y, .018)

const body = (x, y, z) => {
  const stand = rounded(x - flank(y, z), y - top(x, z), .075)
  const ends = Math.max(z < -1.2 ? face(y) + bow(x) + noseDent(x, y) - z : -1, z > 1.2 ? z - back(y) + stern(x) + tailDent(x, y) : -1)
  return rounded(rounded(stand, ends, .045), .2 - y, .02)
}
const cabin = (x, y, z) => {
  const across = rounded(x - cabinSide(y, z), y - roof(x, z), .075)
  const ends = Math.max(screen(x, y) - z, z - back(y) + stern(x))
  return rounded(rounded(across, ends, .040), .90 - y, .02)
}
const skin = new Skin((x, y, z) => welded(body(x, y, z), cabin(x, y, z), .045))

const car = new Car("giro", WHEELS)

/* ---------- linhas de corte ---------- */
const nose = around({ end: -1, straight: .42, pivot: -1.62, turn: .40 })
const tail = around({ end: 1, straight: .45, pivot: 1.62, turn: .38 })
const BONNET = view([0, -.8, .62]), CORNER = view([-.72, -.12, -.68])
const side = (points, step) => skin.trace("side", points, step)
const above = (points, step) => skin.trace("top", points, step)
const ahead = points => points.map(([x, y]) => [x, y, face(y) + bow(Math.abs(x))])
const behind = points => points.map(([x, y]) => [x, y, back(y) - stern(Math.abs(x))])
const onNose = (points, step = .012) => skin.drape(nose, ahead(dense(points, step)))
const onTail = (points, step = .012) => skin.drape(tail, behind(dense(points, step)))
const rev = points => [...points].reverse()
const last = list => list[list.length - 1], flat = p => [p[2], p[1]]
// Emenda linhas que se tocam sem repetir o ponto comum.
const chain = (...all) => all.flat().filter((p, i, list) => !i || Math.hypot(...p.map((v, k) => v - list[i - 1][k])) > 2e-4)
// Do meio para o lado e o espelho, numa volta só.
const loop = points => [...points, ...rev(flipped(points))].filter((p, i, all) => {
  const q = all[(i + 1) % all.length]
  return Math.hypot(p[0] - q[0], p[1] - q[1], p[2] - q[2]) > 1e-5
})

// Farol: começa ao lado da grade e sobe pelo para-lama até uma ponta.
const lampTop = skin.drape(nose, flow([[.556, .872, -2.02], [.625, .925, -1.94], [.700, .962, -1.82], [.765, .988, -1.66], [.806, 1.004, -1.47]]))
const lampBack = skin.drape(nose, flow([[.806, 1.004, -1.47], [.832, .940, -1.55], [.838, .870, -1.65], [.830, .806, -1.77]]))
const lampFoot = skin.drape(nose, flow([[.830, .806, -1.77], [.796, .770, -1.87], [.720, .752, -1.97], [.630, .750, -2.04], [.562, .768, -2.06]]))
const lampInner = skin.drape(nose, dense([[.562, .768, -2.06], [.552, .82, -2.05], [.556, .872, -2.02]], .012))
const lipFront = onNose(flow([[0, .958], [.22, .952], [.40, .928], [.50, .898], [.556, .872]]))
const tip = last(lampTop), heel = [.700, -1.150]
const hoodSeam = above(flow([[tip[0], tip[2]], [.788, -1.36], [.752, -1.24], heel]))
const hoodRear = above(flow([heel, [.55, -1.185], [.30, -1.228], [0, -1.245]]))

// Canaleta do teto. As portas param nela.
const DRIP = .540
const brim = curve(span(30, -.6, 1.75).map(z => [z, above([[.590, z], [.590, z + 1e-4]], 1)[0][1]]))
const under = (points, less = 0) => points.map(([z, y]) => [z, z > -.6 ? Math.min(y, brim(z) - less) : y])
const climb = points => {
  const line = flow(points, .012), i = line.findIndex(([z, y]) => y > brim(z))
  const [a, b] = [line[i - 1], line[i]], over = ([z, y]) => y - brim(z), t = -over(a) / (over(b) - over(a))
  return [...line.slice(0, i), [lerp(a[0], b[0], t), lerp(a[1], b[1], t)]]
}

const FOOT = .312, POST = .188
const shut = side(flow([[-.905, 1.205], [-.925, 1.10], [-.936, .95], [-.937, .80], [-.922, .62], [-.895, .46], [-.861, FOOT]]))
const seamFlat = climb([[POST, FOOT], [.170, .47], [.158, .706], [.166, .90], [.188, 1.10], [.214, 1.33], [.238, 1.54], [.250, 1.68]])
const rearFlat = climb([[.900, FOOT], [.916, .40], [.978, .58], [1.076, .702], [1.176, .764], [1.236, .830], [1.264, .910], [1.268, 1.00], [1.250, 1.12], [1.208, 1.24], [1.155, 1.35], [1.100, 1.45], [1.040, 1.54], [.97, 1.68]])
const meet = last(seamFlat), far = last(rearFlat)
const pillar = side(seamFlat), shutRear = side(rearFlat)
const footFront = side([[-.861, FOOT], [POST, FOOT]]), footRear = side([[POST, FOOT], [.900, FOOT]])
const roofFront = side(under(flow([meet, [.10, 1.66], [-.10, 1.62], [-.25, 1.568], [-.42, 1.496], [-.58, 1.424], [-.707, 1.358], [-.82, 1.286], [-.905, 1.205]])))
const roofRearDoor = side(under(dense([far, meet], .02).map(([z]) => [z, 2])))

const archFront = side(arc(WHEELS.front.z, HUB, ARCH, -9.6, 126, 60))
const archRear = side(arc(WHEELS.rear.z, HUB, ARCH, 47, 189.6, 60))
const chinSeam = side(flow([flat(last(archFront)), [-1.572, .648], [-1.625, .708], [-1.70, .768], flat(last(lampBack))]))
const sillFront = side([[-.861, FOOT], [-.861, .230], flat(archFront[0])])
const sillRear = side([[-.861, FOOT], [-.861, .230], flat(last(archRear))])

/* ---------- vidros da frente e de trás ---------- */
const onScreen = points => skin.drape("screen", dense(points, .012).map(([x, y]) => [x, y, screen(Math.abs(x), y)]))
const glassSide = onScreen(flow([[.668, 1.164], [.655, 1.23], [.628, 1.33], [.594, 1.43], [.560, 1.506]]))
const glassTop = onScreen(flow([[.560, 1.506], [.48, 1.520], [.22, 1.534], [0, 1.537]]))
const glassFoot = onScreen(flow([[0, 1.186], [.35, 1.182], [.668, 1.164]]))
const hinge = glassSide[0]
const cowlEnd = above([heel, [hinge[0] + .002, hinge[2]]])
const root = skin.drape("shoulder", dense([shut[0], hinge], .012))

const LID = 1.762
const drip = above([[DRIP, glassTop[0][2] + .014], [.546, .2], [.546, 1.1], [.534, LID]], .02)
const onLid = points => skin.drape("hatch", behind(points))
const lidEdge = onLid(flow([[.548, 1.600], [.592, 1.545], [.622, 1.45], [.642, 1.34], [.655, 1.22], [.668, 1.13], [.688, 1.076]]))
const lidShoulder = skin.drape("top", dense([last(drip), lidEdge[0]], .012))
const roofRear = above([[.534, LID], [.3, LID + .008], [0, LID + .012]])

// Lanterna: a ponta de cima avança pela lateral e o pé termina na tampa.
const lampOver = skin.drape(CORNER, flow([[.688, 1.076, 1.955], [.750, 1.090, 1.875], [.800, 1.090, 1.790], [.826, 1.074, 1.730]]))
const lampWing = skin.drape(CORNER, flow([[.826, 1.074, 1.730], [.836, 1.000, 1.762], [.838, .900, 1.838], [.834, .866, 1.868]]))
const lampHeel = skin.drape(CORNER, flow([[.834, .866, 1.868], [.812, .815, 1.935], [.770, .796, 1.975], [.700, .789, 2.010], [.612, .786, 2.035]]))
const lampLid = skin.drape(CORNER, flow([[.688, 1.076, 1.955], [.668, 1.02, 1.978], [.645, .94, 2.000], [.612, .786, 2.035]]))
const lidLow = onTail(flow([[.612, .786], [.590, .70], [.552, .636]])), lidFoot = onTail(flow([[0, .604], [.30, .608], [.47, .616], [.552, .636]]))
const skirt = side(flow([flat(lampHeel[0]), [1.76, .800], [1.655, .710], [1.590, .634], flat(archRear[0])]))

/* ---------- vincos ---------- */
const flares = AXLES.map(w => skin.trace("side", rails(arc(w.z, HUB, .468, 24, 156, 56), [-.030, -.015, 0, .015, .030], .02), 1))
const swages = skin.trace("side", rails([[-.80, DENT(-.80)], [.88, DENT(.88)]], [-.022, -.012, -.004, .004]), 1)
const beltLine = skin.trace("side", rails(range(46, i => [lerp(-.85, 1.65, i / 45), crease(lerp(-.85, 1.65, i / 45))]), [-.05, 0, .05], .03), 1)
const jawLine = onNose(rails(jaw, [-.012, -.004, .004, .012], .016, true).filter(p => p[1] > .24), 1)
const dishLine = onTail(rails(dish, [-.009, -.003, .003, .009], .014, true), 1)
const ledge = onTail(rails([[-.79, .585], [.79, .585]], [-.018, -.006, .006, .020], .02), 1)
const ribs = [1, -1].flatMap(s => rails(range(24, i => { const z = lerp(-1.94, -1.27, i / 23); return [ribAt(z) * s, z] }), [-.030, -.012, .006, .024], .03)).map(([x, z]) => skin.drape(BONNET, [[x, spine(z), z]])[0])

/* ---------- chapa ---------- */
const PAINT = { gap: .0045, bevel: .0028, depth: .014 }
const paint = car.mesh("pintura")

skin.panel(paint, { ...PAINT, from: BONNET, outline: loop(chain(lipFront, lampTop, hoodSeam, hoodRear)), step: .06, seeds: ribs, most: 9000 })
const fender = chain(lampBack, rev(chinSeam), rev(archFront), rev(sillFront), rev(shut), root, rev(cowlEnd), rev(hoodSeam)).slice(0, -1)
car.pair("pintura", mesh => skin.panel(mesh, { ...PAINT, from: "shoulder", outline: fender, seeds: flares[0] }))

// Portas: moldura do vidro e copo da maçaneta são recortes.
const opened = (points, less = .026) => side(under(dense(corners(points, .02), .014), less))
const windowFront = opened([[-.872, 1.110, .012], [.142, 1.140, .012], [.196, 1.640, .012], [.02, 1.640, .1], [-.20, 1.552, .1], [-.42, 1.462, .1], [-.70, 1.328, .1], [-.856, 1.200, .03]])
const paneFront = opened([[-.660, 1.146, .01], [.112, 1.168, .02], [.160, 1.600, .035], [.01, 1.600, .08], [-.19, 1.520, .08], [-.40, 1.434, .08], [-.625, 1.326, .03]], .054)
const windowRear = opened([[.238, 1.142, .012], [1.148, 1.176, .03], [1.120, 1.280, .1], [1.062, 1.396, .1], [.990, 1.505, .08], [.930, 1.640, .04], [.292, 1.640, .012]])
const paneRear = opened([[.272, 1.170, .015], [1.108, 1.200, .02], [1.082, 1.280, .08], [1.028, 1.386, .08], [.958, 1.490, .06], [.905, 1.600, .03], [.320, 1.600, .035]], .054)
const sail = side(dense(corners([[-.846, 1.124, .01], [-.676, 1.132, .008], [-.640, 1.312, .012], [-.700, 1.292, .02], [-.832, 1.196, .02]], .01), .014))
const grip = (z, y) => side(ring(1, 44).map(([a, b]) => [z + a * .080, y + b * .046]), 1)
const CUPS = [[-.005, .930], [1.062, .966]], cups = CUPS.map(([z, y]) => grip(z, y))
const doors = [
  { outline: chain(shut, footFront, pillar, roofFront).slice(0, -1), holes: [windowFront, cups[0]] },
  { outline: chain(rev(pillar), footRear, shutRear, roofRearDoor).slice(0, -1), holes: [windowRear, cups[1]] },
]
for (const own of doors) car.pair("pintura", mesh => skin.panel(mesh, { ...PAINT, from: "roofside", ...own, most: 9000, seeds: [...swages, ...beltLine, ...flares[1]] }))

// Lateral inteira: coluna da frente, beirada do teto, traseira e soleira.
const quarter = side(dense(corners([[1.262, 1.194, .02], [1.680, 1.244, .06], [1.745, 1.300, .06], [1.690, 1.402, .06], [1.540, 1.494, .08], [1.092, 1.528, .025], [1.190, 1.352, .1]]), .014))
const paneQuarter = side(dense(corners([[1.292, 1.222, .015], [1.668, 1.267, .05], [1.716, 1.306, .05], [1.668, 1.386, .05], [1.528, 1.468, .06], [1.142, 1.500, .02], [1.222, 1.352, .08]]), .014))
const flap = side(ring(.076, 40, [1.520, .930]))
const frame = chain(glassSide, drip, lidShoulder, lidEdge, lampOver, lampWing, skirt, archRear, rev(sillRear), footFront, footRear, shutRear, roofRearDoor, roofFront, root).slice(0, -1)
const shell = holes => skin.panel(new Mesh(), { ...PAINT, from: "roofside", outline: frame, holes, most: 9000, seeds: [...flares[1], ...beltLine] })
car.put("pintura", shell([quarter, flap])).put("pintura", shell([quarter]).mirrored())
skin.panel(paint, { ...PAINT, from: "side", outline: flap, gap: .004 })

const seamTop = last(glassTop)[2], IN = .012
skin.panel(paint, { ...PAINT, from: "top", outline: loop(chain(above([[0, seamTop + .006], [.3, seamTop + .012], [DRIP - IN, glassTop[0][2] + .014]]), above([[DRIP - IN, glassTop[0][2] + .014], [.546 - IN, .2], [.546 - IN, 1.1], [.534 - IN, LID - .002]], .02), above([[.534 - IN, LID - .002], [.3, LID + .006], [0, LID + .010]]))), step: .07 })

// Tampa em três: a aba do teto, o vidro de ponta a ponta e a chapa.
const cutAt = (points, y) => {
  const i = points.findIndex((p, k) => k + 1 < points.length && p[1] >= y && points[k + 1][1] < y)
  const [p, q] = [points[i], points[i + 1]], t = (p[1] - y) / (p[1] - q[1])
  return { at: p.map((v, k) => lerp(v, q[k], t)), before: points.slice(0, i + 1), after: points.slice(i + 1) }
}
const upper = cutAt(lidEdge, 1.540), lower = cutAt(upper.after, 1.300)
const glassHead = onLid(flow([[0, 1.560], [.3, 1.556], [.50, 1.547], [upper.at[0], 1.540]]).slice(0, -1))
const glassHem = onLid(flow([[0, 1.160], [.25, 1.164], [.46, 1.182], [.575, 1.215], [.628, 1.258], [lower.at[0], 1.300]]).slice(0, -1))
skin.panel(paint, { ...PAINT, from: "hatch", outline: loop(chain(rev(roofRear), lidShoulder, upper.before, [upper.at], rev(glassHead))), step: .05 })
const scoop = onTail(corners([[-.088, .958, .012], [.088, .958, .012], [.104, 1.006, .012], [-.104, 1.006, .012]]), .008)
skin.panel(paint, { ...PAINT, from: "hatch", outline: loop(chain(glassHem, [lower.at], lower.after, lampLid, lidLow, rev(lidFoot))), holes: [scoop], step: .05, most: 9000 })
const rearRing = loop(chain(glassHead, [upper.at], lower.before, [lower.at], rev(glassHem)))
const lidPane = onLid(dense(corners([[-.545, 1.522, .04], [.545, 1.522, .04], [.592, 1.335, .08], [.545, 1.245, .06], [.40, 1.206, .08], [-.40, 1.206, .08], [-.545, 1.245, .06], [-.592, 1.335, .08]], .03), .014))

/* ---------- para-choques ---------- */
const chin = onNose([[0, .222], [.45, .222], [.72, .226]])
const cos = a => Math.cos(a * Math.PI / 180)
const chinSide = side([[last(chin)[2], .226], [WHEELS.front.z - ARCH * cos(10), .226]])
const archTip = side(arc(WHEELS.front.z, HUB, ARCH, 190, 126, 28))
const upperGrille = onNose(corners([[-.440, .896, .03], [-.2, .914, .05], [.2, .914, .05], [.440, .896, .03], [.472, .862, .015], [.420, .824, .03], [.16, .810, .05], [-.16, .810, .05], [-.420, .824, .03], [-.472, .862, .015]]))
const lowerGrille = onNose(corners([[-.458, .760, .012], [.458, .760, .012], [.412, .660, .05], [.310, .588, .06], [.13, .556, .06], [-.13, .556, .06], [-.310, .588, .06], [-.412, .660, .05]]))
const intake = onNose(corners([[-.420, .418, .012], [.420, .418, .012], [.335, .306, .03], [.23, .288, .03], [-.23, .288, .03], [-.335, .306, .03]]))
const pocket = onNose(corners([[.505, .528, .02], [.600, .590, .03], [.740, .606, .03], [.762, .520, .03], [.735, .452, .03], [.590, .446, .03]]))
const topFront = chain(lipFront, rev(lampInner), rev(lampFoot), rev(chinSeam))
skin.panel(paint, { ...PAINT, from: nose, outline: loop(chain(topFront, rev(archTip), rev(chinSide), rev(chin))), holes: [upperGrille, lowerGrille, intake, pocket, flipped(pocket)], most: 12000, seeds: jawLine })
// Nicho do farol de milha, na cor do carro.
const FOG = [.655, .522], TOE = .52
car.pair("pintura", mesh => skin.panel(mesh, { from: nose, outline: pocket, holes: [onNose(ring(.052, 30).map(([x, y]) => [FOG[0] + x * Math.cos(TOE), FOG[1] + y]))], gap: .001, bevel: 0, sink: .022, depth: -.021, step: .04 }))

const tub = onTail([[0, .285], [.5, .285], [.72, .290]])
const archHeel = side(arc(WHEELS.rear.z, HUB, ARCH, 47, -3.2, 28))
const tubSide = side([[last(tub)[2], .290], [last(archHeel)[2], .290]])
const reflector = onTail(corners([[.560, .492, .006], [.700, .496, .006], [.700, .462, .008], [.560, .458, .006]]))
skin.panel(paint, { ...PAINT, from: tail, outline: loop(chain(lidFoot, rev(lidLow), rev(lampHeel), skirt, archHeel, rev(tubSide), rev(tub))), holes: [reflector, flipped(reflector)], most: 11000, seeds: [...dishLine, ...ledge] })
car.pair("refletor", mesh => skin.panel(mesh, { from: tail, outline: reflector, gap: .002, bevel: .0015, depth: .012, sink: .001, step: .03 }))

/* ---------- vidros ---------- */
const PANE = { gap: 0, bevel: 0, wall: false }
const RIM = { gap: .002, bevel: .001, depth: .010 }
const shield = loop(chain(rev(glassTop), rev(glassSide), rev(glassFoot)))
const shieldPane = onScreen(corners([[-.518, 1.486], [.518, 1.486], [.598, 1.33], [.630, 1.204], [-.630, 1.204], [-.598, 1.33]], .03))
skin.panel(car.mesh("serigrafia"), { ...RIM, from: "screen", outline: shield, holes: [shieldPane], sink: .004 })
skin.panel(car.mesh("vidroEscuro"), { ...PANE, from: "screen", outline: shieldPane, sink: .0045 })
skin.panel(car.mesh("serigrafia"), { ...RIM, from: "hatch", outline: rearRing, holes: [lidPane], gap: .003, sink: .001 })
skin.panel(car.mesh("vidroEscuro"), { ...PANE, from: "hatch", outline: lidPane, sink: .0015 })
car.pair("serigrafia", mesh => skin.panel(mesh, { ...RIM, from: "side", outline: quarter, holes: [paneQuarter], sink: .003 }))
car.pair("trim", mesh => skin.panel(mesh, { ...RIM, from: "side", outline: windowFront, holes: [paneFront, sail], depth: .012, sink: .003 }))
car.pair("trim", mesh => skin.panel(mesh, { ...RIM, from: "side", outline: windowRear, holes: [paneRear], depth: .012, sink: .003 }))
for (const [pane, sink] of [[paneFront, .006], [paneRear, .006], [paneQuarter, .0035]]) car.pair("vidroEscuro", mesh => skin.panel(mesh, { ...PANE, from: "side", outline: pane, sink }))
car.pair("preto", mesh => skin.panel(mesh, { from: "side", outline: sail, gap: .001, bevel: .001, depth: .006, sink: 0 }))
// Coluna entre as portas em preto, do vidro até a fresta.
const seamAt = curve(seamFlat.map(([z, y]) => [y, z]))
const HIGH = brim(.25) - .024, LOW = 1.152
const post = (glass, end) => side(dense([
  ...range(15, i => { const y = lerp(LOW, HIGH, i / 14); return [seamAt(y) + end * .0042, y] }),
  ...range(15, i => { const y = lerp(HIGH, LOW, i / 14); return [glass(y), y] }),
].concat([[seamAt(LOW) + end * .0042, LOW]]), .014).slice(0, -1))
const sash = [post(y => lerp(.1385, .1925, (y - 1.140) / .5), -1), post(y => lerp(.2415, .2955, (y - 1.142) / .498), 1)]
for (const outline of sash) car.pair("trim", mesh => skin.panel(mesh, { from: "side", outline, gap: 0, bevel: .0004, depth: .0016, sink: -.0009, step: .04 }))
// Triângulo preto no pé da coluna da frente, antes da porta.
const wedge = side(dense(corners([[-1.045, 1.102, .006], [-.934, 1.106, .004], [-.918, 1.188, .006]], .006), .010))
car.pair("trim", mesh => skin.panel(mesh, { from: "side", outline: wedge, gap: 0, bevel: .0004, depth: .0016, sink: -.0009, step: .03 }))

const grate = loop(chain(rev(hoodRear), cowlEnd, rev(glassFoot)))
skin.panel(car.mesh("preto"), { from: "top", outline: grate, gap: .003, bevel: .001, depth: .01, sink: .006 })

/* ---------- faróis e lanternas ---------- */
const lamp = chain(lampTop, lampBack, lampFoot, lampInner).slice(0, -1)
car.pair("cromado", mesh => skin.panel(mesh, { from: nose, outline: lamp, gap: .008, bevel: 0, sink: .094, depth: -.091, step: .05 }))
car.pair("lens", mesh => skin.panel(mesh, { from: nose, outline: lamp, gap: .005, bevel: .002, depth: .006, sink: .001 }))
const lampMiddle = scale(lamp.reduce(add), 1 / lamp.length)
car.pair("preto", mesh => skin.moulding(mesh, lamp, [[-.006, .003], [.0008, .003], [.0008, .0080], [-.006, .0080]], { closed: true, up: p => add(lampMiddle, scale(p, -1)) }))
const eyes = [
  nested(skin, nose, { at: [.630, .830, -1.960], way: [.18, .06, -1], size: [.056, .058], deep: .060 }),
  nested(skin, nose, { at: [.742, .868, -1.800], way: [.55, .06, -1], size: [.040, .046], deep: .044, square: 2.6, bulb: .5, lit: "pisca" }),
]
for (const s of [1, -1]) for (const eye of eyes) bowl(car, s, eye)
// O de milha olha um pouco para fora, como a chapa em volta dele.
for (const s of [1, -1]) {
  const [on] = onNose([FOG, FOG]), at = add(on, [-.010 * Math.sin(TOE), 0, .010 * Math.cos(TOE)])
  const place = ([x, y, z]) => [s * (at[0] + x * Math.cos(TOE) + z * Math.sin(TOE)), at[1] + y, at[2] + x * Math.sin(TOE) - z * Math.cos(TOE)]
  car.put("preto", lathe([[.044, -.03], [.054, -.030], [.054, .002], [.050, .004], [.044, .001]], 36).place(place))
  bowl(car, s, { at, way: [Math.sin(TOE), 0, -Math.cos(TOE)], size: [.044, .044], deep: .026, bulb: .2 })
  car.put("lens", lathe([[.045, .001], [.036, .005], [0, .007]], 32).place(place))
}

// Lanterna: vermelha em cima e embaixo, com a ré e a seta no meio.
const lens = chain(lampOver, lampWing, lampHeel, rev(lampLid)).slice(0, -1)
const outerLine = chain(lampOver, lampWing, lampHeel.filter(p => p[0] > .77))
const crossing = (points, y) => cutAt(points[0][1] > last(points)[1] ? points : rev(points), y).at
const band = (high, low) => {
  const between = points => points.filter(p => p[1] < high - .001 && p[1] > low + .001)
  const ends = points => [high < 1.07 ? [crossing(points, high)] : [], low > .81 ? [crossing(points, low)] : []]
  const falling = outerLine.slice(outerLine.reduce((best, p, i) => p[1] > outerLine[best][1] ? i : best, 0))
  const rising = high < 1.07 ? [] : outerLine.slice(0, outerLine.length - falling.length)
  const [a0, a1] = ends(lampLid), [b0, b1] = ends(falling)
  const foot = low > .81 ? [] : lampHeel.filter(p => p[0] <= .77 && p[0] > .612)
  const one = [...a0, ...between(lampLid), ...a1, ...low > .81 ? [] : [last(lampLid)]], two = [...b0, ...between(falling), ...b1]
  const line = (a, b) => skin.drape(CORNER, dense([a, b], .012)).slice(1, -1)
  return high < 1.07
    ? chain(one, low > .81 ? line(last(one), last(two)) : rev(foot), rev(two), line(two[0], one[0]))
    : chain(one, line(last(one), last(two)), rev(two), rev(rising).filter(p => p[1] > low))
}
car.pair("serigrafia", mesh => skin.panel(mesh, { from: CORNER, outline: lens, gap: .003, bevel: .0014, depth: .012, sink: .0028, step: .03 }))
for (const [name, high, low] of [["lanterna", 1.2, .968], ["lanternaBranca", .968, .918], ["pisca", .918, .874], ["brake", .874, .70]]) {
  car.pair(name, mesh => skin.panel(mesh, { from: CORNER, outline: band(high, low), gap: .012, bevel: .0014, depth: .004, sink: .0008, step: .03 }))
}

/* ---------- grades, entrada de ar e emblema ---------- */
for (const [mouth, sink] of [[upperGrille, .045], [lowerGrille, .050], [intake, .050]]) skin.panel(car.mesh("preto"), { from: nose, outline: mouth, gap: .001, bevel: 0, sink, depth: -sink * .96 })
// Aro cromado das duas bocas.
for (const mouth of [upperGrille, lowerGrille]) {
  const middle = scale(mouth.reduce(add), 1 / mouth.length)
  skin.moulding(car.mesh("friso"), mouth, [[-.004, -.017], [.005, -.015], [.009, -.006], [.008, .004], [.002, .012], [-.014, .015], [-.014, .004]], { closed: true, up: p => add(middle, scale(p, -1)) })
}
const rib = (points, r, sink) => car.put("preto", tube(onNose(points, .03).map(p => add(p, scale(skin.normal(p), -sink))), r, 8))
const spread = (outline, y) => Math.max(...outline.filter(p => Math.abs(p[1] - y) < .012).map(p => Math.abs(p[0]))) - .006
for (const y of [.888, .866, .844]) { const w = spread(upperGrille, y); rib([[-w, y], [w, y]], .0062, .014) }
for (const y of [.728, .698, .668, .638, .608, .580]) { const w = spread(lowerGrille, y); rib([[-w, y], [w, y]], .0070, .014) }
for (const y of [.382, .346]) { const w = spread(intake, y); rib([[-w, y], [w, y]], .0055, .016) }
// Emblema da Rolê: um aro com a seta dentro.
const ARROW = [[0, .62], [.52, -.5], [0, -.2], [-.52, -.5]]
const badge = (at, tilt, end, r) => {
  const c = Math.cos(tilt), s = Math.sin(tilt), { metal, dark } = emblem(ARROW, r)
  const place = ([x, y, z]) => [at[0] + x * end, at[1] + y * c + z * s, at[2] + end * (z * c - y * s)]
  car.put("friso", metal.place(place)); car.put("serigrafia", dark.place(place))
}
badge([0, .786, face(.786) - .006], .32, -1, .052)
badge([0, 1.078, skin.trace("rear", [[0, 1.078], [0, 1.079]], 1)[0][2] + .002], .17, 1, .042)

/* ---------- miudezas ---------- */
skin.panel(car.mesh("preto"), { from: "rear", outline: scoop, gap: .001, bevel: 0, sink: .020, depth: -.019, step: .02 })
cups.forEach((cup, i) => {
  const [z, y] = CUPS[i]
  car.pair("pintura", own => skin.panel(own, { from: "side", outline: cup, gap: .001, bevel: 0, sink: .018, depth: -.017, step: .03 }))
  car.pair("pintura", () => {
    const p = skin.trace("side", [[z, y + .010], [z + .001, y + .010]], 1)[0]
    return roundedBox([.015, .038, .128], .007).place(([a, b, c]) => [p[0] - .002 + a - 8 * c * c * .1, p[1] + b, p[2] + c])
  })
})
car.pair("preto", own => skin.moulding(own, drip, [[-.004, -.007], [.004, -.006], [.005, 0], [.004, .006], [-.004, .007]], { up: [1, 0, 0] }))
mirror(car, { at: [.892, 1.196, -.758], size: [.096, .078, .062], root: [.752, 1.150, -.792] })
const lay = points => points.map(([x, z]) => skin.trace("top", [[x, z], [x, z + 1e-4]], 1)[0])
wiper(car, skin, lay, { from: [-.60, -.985], to: [-.05, -1.090], pivot: [-.02, -1.180] })
wiper(car, skin, lay, { from: [.02, -1.088], to: [.52, -1.015], pivot: [.46, -1.120] })
wiper(car, skin, points => skin.drape("hatch", behind(points)), { from: [-.36, 1.232], to: [-.02, 1.214], pivot: [.0, 1.176] })
const mast = lay([[0, -.30]])[0]
car.put("preto", tube([add(mast, [0, -.005, 0]), add(mast, [0, .022, .018])], t => lerp(.017, .007, t), 12))
car.put("preto", tube([add(mast, [0, .016, .013]), add(mast, [0, .22, .24])], t => lerp(.004, .003, t), 6))
plate(car, "PlateFront", { at: [0, .470, face(.470) + .012], end: -1 })
plate(car, "PlateRear", { at: [0, .440, back(.440) - .014], end: 1 })
car.put("cromado_Pipe", tube([[-.36, .262, 1.72], [-.36, .256, 1.92], [-.36, .246, 2.085]], .022, 16))
car.points.Pipe = [-.36, .246, 2.085]

/* ---------- rodas ---------- */
wheels(car, (put, r) => {
  const width = .195, rim = .197, w = seat(width)
  tyre(put, { r, rim, width })
  brake(put, { rim })
  put("aroAco", barrel(rim, w - .006))
  // Calota de sete raios largos.
  const windows = range(7, i => {
    const a = (i + .5) / 7 * Math.PI * 2, at = (d, t) => [d * Math.cos(a + t), d * Math.sin(a + t)]
    return dense(corners([at(.092, -.05), at(.150, -.20), at(.176, -.20), at(.180, 0), at(.176, .20), at(.150, .20), at(.092, .05)], .010, 4), .007, true)
  })
  const nuts = range(4, i => ring(.0125, 14, [.050 * Math.cos((i + .5) * Math.PI / 2), .050 * Math.sin((i + .5) * Math.PI / 2)]))
  const rise = (x, y) => {
    const d = Math.hypot(x, y)
    return w - .010 + .010 * smooth((.170 - d) / .09) - .005 * smooth((.074 - d) / .008) + .007 * smooth((.032 - d) / .004) - .004 * smooth((d - .188) / .008)
  }
  put("aroLiga", stamped({ outline: ring(.202, 76), holes: [...windows, ...nuts], seeds: [.192, .184, .078, .070, .034, .028].flatMap(d => ring(d, Math.round(d * 400))), rise, depth: .012, step: .022, turn: 14 }))
  put("bolt", range(4, i => lathe([[.009, -.006], [.009, .004], [.006, .006], [0, .006]], 6).place(([x, y, z]) => [.050 * Math.cos((i + .5) * Math.PI / 2) + x, .050 * Math.sin((i + .5) * Math.PI / 2) + y, w - .008 + z])).reduce((a, b) => a.join(b)))
})

/* ---------- escuro por trás ---------- */
const wells = AXLES.map(w => ({ z: w.z, y: HUB, r: ARCH, deep: .52, low: .235 }))
lining(car, skin, { from: -2.10, to: 2.06, floor: .240, inset: .03, wells, open: [{ from: nose, outline: lamp }] })
for (const w of wells) well(car, skin, w)

car.tell({
  wide: .862, rim: .197, tyre: .195, hood: [-.29, 1.44, -.98], exit: [-.870, .15, .70],
  surface: { defogger: [1.935, 2.052, .50, .0125], seats: [.33, 1.10, .37, 1.30], far_window: [1.13, 1.56, -.80, 1.70], far_post: [.19, .72], sheet: [-2.22, 4.40] },
  optics: { split: 9, bulb: [.630, .830, .056], blinker_bulb: [9, 9] },
})

module.exports = { skin, car }
if (require.main === module) car.save(process.argv[2] ?? path.resolve(__dirname, "../../../generated/lab"))
