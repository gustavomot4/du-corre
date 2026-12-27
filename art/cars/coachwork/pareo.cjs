// Xodó Páreo Fogo: o hatch de quatro portas de 2002. Cabine alta e arredondada, farol
// comprido, vigia larga de vidro até a beirada e lanterna em pé na coluna. Medidas e
// fotos de referência no README. Metros, +X à direita, +Y para cima, frente em -Z.

const path = require("node:path")
const { clamp, smooth, lerp, add, scale, range, span, Soup, roundedBox, lathe, tube } = require("../hatch-v3/shapes.cjs")
const { Skin, Mesh, curve, folded, rounded, welded, view, around, dense, flow, glide, corners, rails, arc, flipped } = require("./skin.cjs")
const { Car, sheet, lining, well, wheels, stamped, ring, seat, tyre, brake, barrel, nested, bowl, wiper, plate, mirror } = require("./details.cjs")
const { badge } = require("./xodo.cjs")

const WHEELS = sheet("pareo")
const AXLES = [WHEELS.front, WHEELS.rear], HUB = WHEELS.front.r
const ARCH = .345, SILL = .314, BRIM = .298, FOOT = .236

/* ---------- volume ---------- */
const plan = curve([[-1.95, .570], [-1.86, .630], [-1.75, .690], [-1.65, .724], [-1.53, .752], [-1.40, .775], [-1.20, .793], [-.90, .803], [0, .807], [.80, .807], [1.20, .804], [1.40, .797], [1.55, .784], [1.65, .764], [1.75, .730]])
// Quanto o lado foge da vertical: o mais largo é no meio da porta, e dali sobe deitando.
const over = curve([[.55, 0], [.68, 0], [.74, -.0100], [.80, -.0265], [.86, -.0470], [.92, -.0690], [.98, -.0920], [1.04, -.1170], [1.135, -.1560], [1.25, -.2050], [1.345, -.2540], [1.40, -.300], [1.5, -.41]])
const below = curve([[.20, -.066], [.236, -.054], [.30, -.040], [.35, -.030], [.45, -.0155], [.55, -.0055], [.66, 0]])
// Altura do bojo e linha do capô, de lado: [z, y].
const crease = curve([[-1.90, .640], [-1.75, .660], [-1.55, .678], [-1.25, .690], [-.80, .690], [1.60, .690]])
const rim2 = curve([[-1.95, .660], [-1.86, .692], [-1.75, .722], [-1.66, .752], [-1.50, .806], [-1.25, .884], [-1.0, .940], [-.80, .978], [-.6, 1.01]])
const seam = curve([[-2.0, .500], [-1.86, .556], [-1.75, .586], [-1.66, .601], [-1.40, .625], [-1.10, .645], [-.80, .662], [-.6, .676]])
const spine = curve([[-1.92, .590], [-1.868, .640], [-1.848, .703], [-1.80, .775], [-1.703, .833], [-1.597, .873], [-1.469, .911], [-1.331, .948], [-1.171, .984], [-.963, 1.024], [-.7, 1.062]])
const flank = (y, z) => {
  const s = crease(z), h = rim2(z), wide = plan(z), low = y < .66 ? below(y) : 0
  const cabin = wide + low + over(y) - .034 * smooth((z - .55) / 1.0) * smooth((y - .90) / .40)
  if (z > -.62) return cabin
  const front = wide + low - (wide - seam(z)) * clamp((y - s + .01) / (h - s + .01), 0, 1.7) ** 1.9
  return lerp(front, cabin, smooth((z + .82) / .20))
}
// O meio do capô é mais alto, com a dobra que vem da coluna até a grade.
const fold = z => lerp(.325, .590, clamp((z + 1.82) / .92))
const hood = (x, z) => {
  const top = spine(z), fall = top - rim2(z), t = x / seam(z)
  return top - (fall - .009) * t ** 2.4 - .009 * smooth((x - fold(z) + .02) / .055)
}
const face = curve([[.2, -1.760], [.45, -1.836], [.58, -1.860], [.62, -1.8630], [.66, -1.8600], [.70, -1.8500], [.76, -1.822], [.80, -1.77], [.9, -1.50]])
const bow = curve([[0, 0], [.20, .005], [.34, .024], [.46, .058], [.55, .100], [.62, .150], [.68, .218], [.73, .310], [.78, .46]])
const back = curve([[.2, 1.640], [.45, 1.705], [.60, 1.735], [.70, 1.7445], [.82, 1.7475], [.92, 1.7470], [.97, 1.7420], [1.0, 1.7310], [1.038, 1.703], [1.097, 1.650], [1.230, 1.487], [1.300, 1.387], [1.39, 1.246], [1.46, 1.12]])
const stern = curve([[0, 0], [.2, .004], [.40, .018], [.52, .038], [.60, .060], [.66, .088], [.70, .118], [.735, .163], [.765, .225], [.785, .295], [.800, .390]])
const ridge = curve([[-.9, 1.10], [-.5, 1.285], [-.30, 1.365], [-.234, 1.386], [-.17, 1.400], [0, 1.4215], [.213, 1.4375], [.479, 1.4450], [.80, 1.4400], [1.065, 1.4250], [1.224, 1.4110], [1.45, 1.385]])
const roof = (x, z) => ridge(z) - .022 * (x / .5) ** 2.6
const screen = (x, y) => -.930 + (y - 1.020) * 1.891 + lerp(.185, .105, clamp((y - .98) / .4)) * (x / .66) ** 2.2 - .008 * Math.sin(Math.PI * clamp((y - 1.0) / .39))

const skin = new Skin((x, y, z) => {
  const front = rounded(y - hood(x, z), Math.max(face(y) + bow(x) - z, z + .3), .034)
  const cabin = rounded(y - roof(x, z), Math.max(screen(x, y) - z, z - back(y) + stern(x)), .034)
  const r = lerp(lerp(.026, .040, smooth((Math.abs(z) - 1.40) / .20)), .050, smooth((y - 1.0) / .12))
  return rounded(rounded(x - flank(y, z), welded(front, cabin, .012), r), .222 - y, .014)
})

// Para-choques pintados. A emenda das duas metades passa escondida debaixo do friso.
const chinLine = curve([[.2, -1.850], [.25, -1.896], [.298, -1.918], [.394, -1.930], [.50, -1.9410], [.548, -1.9440], [.580, -1.932], [.602, -1.905], [.66, -1.86]])
const heelLine = curve([[.2, 1.610], [.26, 1.690], [.33, 1.755], [.426, 1.789], [.533, 1.810], [.600, 1.8165], [.628, 1.808], [.648, 1.780], [.70, 1.72]])
const tuck = curve([[.2, .062], [.27, .034], [.34, .020], [.45, .0075], [.54, .001], [.60, .002], [.65, .012]])
const chinBow = curve([[0, 0], [.3, .013], [.5, .049], [.62, .103], [.70, .175], [.755, .270], [.79, .42], [.82, .68]])
const heelBow = curve([[0, 0], [.3, .010], [.5, .030], [.62, .060], [.70, .102], [.75, .160], [.79, .280], [.82, .46]])
const TOP = { [-1]: .612, 1: .644 }, STRIP = { [-1]: .530, 1: .586 }
const bumper = (end, ends, wide) => new Skin((x, y, z) => rounded(rounded(x - wide(z) + tuck(y), ends(x, y, z), .05), Math.max(y - TOP[end], .240 - y), .014))
const chin = bumper(-1, (x, y, z) => chinLine(y) + chinBow(x) - z, curve([[-1.95, .706], [-1.80, .742], [-1.62, .768], [-1.42, .784], [-1.2, .796]]))
const heel = bumper(1, (x, y, z) => z - heelLine(y) + heelBow(x), curve([[1.2, .8105], [1.5, .8070], [1.65, .796], [1.75, .778]]))

const car = new Car("pareo", WHEELS)

/* ---------- linhas de corte ---------- */
const nose = around({ end: -1, straight: .420, pivot: -1.600, turn: .27 })
const tail = around({ end: 1, straight: .560, pivot: 1.560, turn: .17 })
const foreside = view([-1, -.6, .5]), hindside = view([-1, -.55, -.45]), bonnet = view([-.25, -1, .55]), gate = view([-.45, -.40, -1])
const side = (path, step) => skin.trace("side", path, step)
const above = (path, step) => skin.trace("top", path, step)
const behind = path => path.map(([x, y]) => [x, y, back(y) - stern(Math.abs(x))])
const onHatch = (path, step = .014) => skin.drape("hatch", behind(dense(path, step)))
const guess = { [-1]: (x, y) => face(y) + bow(Math.abs(x)), 1: (x, y) => back(y) - stern(Math.abs(x)) }
// Caminho [s, y] na folha que dá a volta na ponta, e continua pela esquina até o lado.
const wrapped = (look, path, step = .012) => dense(path, step).map(q => skin.at(look, q))
const spot = (look, z, y) => look.flat(side([[z, y], [z + 1e-4, y]], 1)[0])[0]
const rev = path => [...path].reverse(), last = path => path[path.length - 1]
const tidied = path => path.filter((p, i, all) => { const q = all[(i + 1) % all.length]; return Math.hypot(...p.map((v, k) => v - q[k])) > 1e-4 })
const loop = path => tidied([...path, ...rev(flipped(path))])
const chain = (...parts) => parts.flatMap((p, i) => i ? p.slice(1) : p)
const turn = y => Math.asin((y - HUB) / ARCH) * 180 / Math.PI
const rim = (w, from, to, n = 40) => side(arc(w.z, HUB, ARCH, from, to, n), 1)
const reach = y => Math.sqrt(ARCH ** 2 - (y - HUB) ** 2)
const [f, r] = [WHEELS.front.z, WHEELS.rear.z]
const centre = (a, b, look, n) => { const eye = view(look), [u, v] = [a, b].map(eye.flat); return span(n, 0, 1).map(t => skin.at(eye, [0, lerp(u[1], v[1], t)])).map(p => [0, p[1], p[2]]) }

// Farol: bico embaixo, do lado da grade, e a ponta de fora reta, já na esquina.
const EDGE = -1.530, EYE = .6125
const sEdge = spot(nose, EDGE, .66), sAt = x => nose.flat([x, .72, guess[-1](x, .72)])[0], sJoin = sAt(.600)
const eyeTop = glide([[.318, EYE], [.332, .645], [.352, .684], [.376, .711], [.412, .7250], [.48, .7325], [sJoin, .7385], [lerp(sJoin, sEdge, .55), .7370], [sEdge - .030, .7250], [sEdge - .004, .700], [sEdge, .670], [sEdge, EYE + .008]], .010)
const eyeFoot = dense([[sEdge - .006, EYE], [.318, EYE]], .012)
const GRILLE = { low: .634, high: .704, half: .272 }, CHEEK = .560, DOOR = -.716

// Capô: desce até o para-choque pelo meio dos faróis, com a grade recortada nele.
const innerEye = eyeTop.filter(([s]) => s <= sJoin + .002)
const lip = wrapped(nose, chain([[0, EYE], [.318, EYE]], innerEye), .012)
const hoodCorner = last(lip)
const hoodSide = above(flow([[hoodCorner[0], hoodCorner[2]], [.609, -1.60], [.622, -1.42], [.637, -1.20], [.651, -.98], [.660, -.835]]))
const onScreen = path => skin.drape("screen", dense(path, .012).map(([x, y]) => [x, y, screen(Math.abs(x), y)]))
const glassSide = onScreen(flow([[.682, .980], [.655, 1.05], [.615, 1.15], [.572, 1.25], [.528, 1.342]]))
const glassTop = onScreen(flow([[.528, 1.342], [.42, 1.360], [.25, 1.372], [0, 1.377]]))
const glassFoot = onScreen(flow([[0, 1.022], [.30, 1.015], [.54, .998], [.682, .980]]))
const hinge = glassSide[0]
const hoodRear = above(flow([[.660, -.835], [.600, -.880], [.48, -.935], [.28, -.978], [0, -.995]]))
const grilleTop = wrapped(nose, corners([[0, GRILLE.high, 0], [GRILLE.half, GRILLE.high, .012], [GRILLE.half - .012, GRILLE.low, .012], [0, GRILLE.low, 0]], .012).slice(0), .012)
const hoodMiddle = centre(last(hoodRear), grilleTop[0], [0, -1, .7], 90)

// Portas: as molduras dos vidros vão junto, até a calha.
const shut = side(flow([[-.7000, .996], [-.7070, .930], [-.7125, .84], [DOOR, .74], [DOOR, .60], [DOOR, SILL]]))
const jamb = [[.2050, SILL], [.1990, .44], [.1995, .58], [.2080, .74], [.2230, .865], [.2320, .915], [.2550, 1.02], [.2900, 1.195], [.3230, 1.366]]
const post = side(flow(jamb)), postAt = curve(jamb.map(([z, y]) => [y, z]))
const doorFoot = side([[DOOR, SILL], [.2050, SILL]]), rearFoot = side([[.2050, SILL], [.8030, SILL]])
const doorTop = side(flow([[.3230, 1.366], [.15, 1.3590], [0, 1.3445], [-.12, 1.3230], [-.24, 1.2820], [-.36, 1.2190], [-.48, 1.1420], [-.60, 1.0590], [-.7000, .996]]))
const rearShut = side(flow([[.8030, SILL], [.8130, .390], [.8430, .465], [.8930, .540], [.9660, .612], [1.050, .692], [1.118, .780], [1.1535, .860], [1.1650, .930], [1.1580, 1.00], [1.1250, 1.092], [1.0620, 1.200], [.9880, 1.285], [.8950, 1.341], [.78, 1.3640]]))
const rearTop = side(flow([[.78, 1.3640], [.55, 1.3695], [.3230, 1.366]]))
const opening = (path, step = .014) => side(dense(path, step))
const doorHole = opening(glide([[-.602, .876], [-.628, .905], [-.612, .945], [-.540, 1.018], [-.448, 1.088], [-.343, 1.172], [-.238, 1.240], [-.138, 1.290], [-.040, 1.316], [.080, 1.3290], [.235, 1.3350], [.284, 1.3340], [.293, 1.314], [.252, 1.105], [.217, .940], [.200, .921], [0, .908], [-.300, .890]], .012, true), .1)
const doorGlass = opening(corners([[-.452, .908, .006], [.152, .942, .010], [.246, 1.320, .014], [.08, 1.3130, .30], [-.04, 1.2995, .20], [-.135, 1.272, .15], [-.232, 1.224, .10], [-.335, 1.155, .10], [-.443, 1.070, .006]], .02), .014)
const sail = opening(corners([[-.592, .897, .012], [-.480, .903, .006], [-.470, 1.044, .008], [-.590, .950, .025]], .006))
const rearHole = opening(glide([[.264, .938], [.296, 1.105], [.340, 1.316], [.358, 1.3365], [.55, 1.3410], [.770, 1.3370], [.866, 1.3100], [.944, 1.2470], [1.010, 1.1660], [1.058, 1.0860], [1.077, 1.0200], [1.066, .976], [1.030, .9580], [.70, .9435], [.40, .9290], [.280, .9245]], .012, true), .1)
const rearGlass = opening(corners([[.340, .950, .010], [.9430, .9720, .006], [.9620, 1.178, .008], [.930, 1.225, .10], [.856, 1.2930, .06], [.770, 1.3200, .10], [.55, 1.3240, .5], [.4000, 1.3200, .014]], .02), .014)
const rearSail = opening(corners([[.9620, .9745, .006], [1.0420, .9790, .020], [1.0570, 1.0200, .02], [1.0400, 1.0830, .04], [.9815, 1.1620, .006]], .006))
// Coluna do meio preta, uma metade em cada porta.
const blind = [
  opening(corners([[.158, .9385], [postAt(.9385) - .0040, .9385], [postAt(1.13) - .0040, 1.13], [postAt(1.336) - .0040, 1.336], [.2520, 1.3300]], .003)),
  opening(corners([[postAt(.9450) + .0040, .9450], [.3340, .9470], [.3940, 1.3330], [postAt(1.340) + .0040, 1.3400], [postAt(1.13) + .0040, 1.13]], .003)),
]

const DRIP = z => lerp(.508, .488, clamp((z + .25) / 1.5)), GATE = 1.196
const roofLine = above(span(30, glassTop[0][2] + .004, GATE).map(z => [DRIP(z), z]), .05)
const pillarTop = [glassTop[0], roofLine[0]]
const roofRear = above(flow([[DRIP(GATE), GATE], [.40, GATE + .013], [.2, GATE + .021], [0, GATE + .024]]))
// Lanterna em pé: começa no canto do vidro, avança para a tampa e fecha antes do para-choque.
const LAMP = { low: .768, edge: 1.610 }, LOW = .600, FOOTG = .615
const gateSide = chain([last(roofLine)], side(flow([[1.214, 1.332], [1.269, 1.283], [1.330, 1.222], [1.400, 1.146], [1.4645, 1.070], [1.508, 1.008]])))
const lampSide = side(flow([[1.508, 1.008], [1.519, .965], [1.538, .915], [1.557, .860], [1.580, .810], [LAMP.edge, LAMP.low]]))
const sIn = (x, y = .85) => tail.flat([x, y, guess[1](x, y)])[0], sOut = tail.flat(last(lampSide))[0], sTop = tail.flat(lampSide[0])[0]
const lampBrow = glide([[sTop, 1.008], [lerp(sTop, sIn(.62), .55), 1.0015], [sIn(.605), .9900], [sIn(.562), .966], [sIn(.5400), .9300], [sIn(.5370), .885], [sIn(.5450), .835], [sIn(.5580), .790], [sIn(.5680), LAMP.low + .006]], .010)
const lampBase = wrapped(tail, [[sOut, LAMP.low], [sIn(.575), LAMP.low]])
const brow = wrapped(tail, lampBrow, .1)
const inner = [sIn(.5740, .7), LAMP.low]
const gateEdge = wrapped(tail, [inner, [sIn(.5740, .7), FOOTG]])

/* ---------- vincos ---------- */
// Fileiras deitadas onde o lado vira: sem elas o reflexo do horizonte sai picado.
const bands = [.56, .60, .635, .665, .690, .715, .74, .765, .79, .82, .85, .88]
const shoulder = (from, to) => bands.flatMap(y => side(span(Math.ceil((to - from) / .024), from, to).map(z => [z, y]), 1))
const nearLamp = [-.30, -.16, -.05, .05, .15, .25, .35, .46, .57, .68, .79, .90].flatMap(t => side(span(44, -1.52, -.74).map(z => [z, lerp(crease(z), rim2(z), t)]), 1))
const foldSeeds = skin.trace("top", rails(span(40, -1.78, -.95).map(z => [fold(z) + .008, z]), [-.030, -.018, -.006, .006, .018, .030], .016), 1)

/* ---------- chapa ---------- */
const PAINT = { gap: .0045, bevel: .0022, depth: .014 }
const paint = car.mesh("pintura")
const twin = (name, draw) => car.pair(name, draw)
twin("pintura", mesh => skin.panel(mesh, { ...PAINT, from: bonnet, halved: true, outline: tidied(chain(lip, hoodSide, hoodRear, hoodMiddle, grilleTop, centre(last(grilleTop), lip[0], [0, -.3, 1], 4))), seeds: foldSeeds, step: .05, most: 9000 }))

// Para-lama: contorna a ponta do farol, segue a linha do capô e fecha na porta.
const outerEye = wrapped(nose, eyeTop.filter(([s]) => s >= sJoin - .001), .1)
const eyeCut = wrapped(nose, [[sEdge, EYE + .008], [sEdge, CHEEK]])
const cowl = [last(hoodSide), ...skin.drape(foreside, [scale(add(last(hoodSide), hinge), .5)]), hinge]
const fender = tidied(chain(rev(hoodSide), [hoodSide[0], ...outerEye], eyeCut, side([[EDGE, CHEEK], [f - reach(CHEEK), CHEEK]]), rev(rim(WHEELS.front, turn(SILL), 180 - turn(CHEEK))), side([[f + reach(SILL), SILL], [DOOR, SILL]]), rev(shut), [shut[0], hinge], rev(cowl)))
twin("pintura", mesh => skin.panel(mesh, { ...PAINT, from: foreside, outline: fender, seeds: nearLamp, most: 9000 }))
// Tira pintada embaixo do capô e dos faróis, até sumir atrás do para-choque.
twin("pintura", mesh => skin.panel(mesh, { ...PAINT, from: nose, halved: true, outline: tidied(chain(wrapped(nose, [[0, EYE - .004], [sEdge, EYE - .004]]), wrapped(nose, [[sEdge, EYE - .004], [sEdge, CHEEK]]), wrapped(nose, [[sEdge, CHEEK], [0, CHEEK]]))) }))

const CUPS = [[.063, .822], [.960, .864]]
const cup = CUPS.map(([z, y]) => side(ring(1, 36).map(([a, b]) => [z + Math.sign(a) * Math.abs(a) ** .8 * .078, y + Math.sign(b) * Math.abs(b) ** .8 * .0275 + a * .003]), 1))
const frontDoor = chain(rev(shut), rev(doorTop), rev(post), rev(doorFoot)).slice(0, -1)
const rearDoor = chain(rearFoot, rearShut, rearTop, rev(post)).slice(0, -1)
twin("pintura", mesh => skin.panel(mesh, { ...PAINT, from: "roofside", outline: frontDoor, holes: [doorHole, cup[0]], seeds: shoulder(-.70, .18), most: 9000 }))
twin("pintura", mesh => skin.panel(mesh, { ...PAINT, from: "roofside", outline: rearDoor, holes: [rearHole, cup[1]], seeds: shoulder(.23, .92), most: 9000 }))

// Lateral: colunas, beirada do teto, para-lama de trás e soleira.
const cap = side(corners([[1.290, .832], [1.412, .832], [1.412, .950], [1.290, .950]], .026, 6))
const quarter = tidied(chain(glassSide, pillarTop, roofLine, gateSide, lampSide, lampBase, wrapped(tail, [[sIn(.575), LAMP.low], [sIn(.575, .7), LOW]]), wrapped(tail, [[sIn(.575, .7), LOW], [spot(tail, 1.62, LOW), LOW]]), side([[1.62, LOW], [r + reach(LOW), LOW]]), rim(WHEELS.rear, turn(LOW), 180 - turn(BRIM)),
  side([[r - reach(BRIM), BRIM], [f + reach(BRIM), BRIM]]), rim(WHEELS.front, turn(BRIM), turn(SILL), 4), side([[f + reach(SILL), SILL], [DOOR, SILL]]), doorFoot, rearFoot, rearShut, rearTop, doorTop, [last(doorTop), hinge]))
// A esquina de trás vira depressa: fileiras em pé, da lanterna ao para-choque.
const turnBack = span(26, sIn(.59, .7), spot(tail, 1.40, .7)).flatMap(s => span(7, .640, .757).map(y => skin.at(tail, [s, y])))
const shell = holes => skin.panel(new Mesh(), { ...PAINT, from: hindside, outline: quarter, holes, most: 14000, seeds: [...shoulder(1.20, 1.39), ...bands.filter(y => y > .76).flatMap(y => side(span(9, 1.40, 1.55).map(z => [z, y]), 1)), ...turnBack] })
car.put("pintura", shell([cap])).put("pintura", shell([]).mirrored())
car.put("pintura", skin.panel(new Mesh(), { ...PAINT, from: "side", outline: cap, gap: .003 }))
// Saia preta embaixo das portas.
twin("plasticoEscuro", mesh => skin.panel(mesh, { ...PAINT, gap: .001, from: "side", outline: tidied(chain(side([[f + reach(FOOT), FOOT], [r - reach(FOOT), FOOT]]), rev(rim(WHEELS.rear, 180 - turn(BRIM), 180 - turn(FOOT), 6)), side([[r - reach(BRIM), BRIM], [f + reach(BRIM), BRIM]]), rev(rim(WHEELS.front, turn(FOOT), turn(BRIM), 6)))), step: .08 }))

const roofFront = above(flow([[0, last(glassTop)[2] + .008], [.3, glassTop[Math.floor(glassTop.length * .5)][2] + .014], [DRIP(-.2) - .010, glassTop[0][2] + .008]]))
skin.panel(paint, { ...PAINT, from: "top", outline: loop(chain(roofFront, above(span(30, glassTop[0][2] + .008, GATE - .002).map(z => [DRIP(z) - .010, z]), .05), roofRear)), step: .08 })

// Tampa: vidro até a beirada em cima e chapa embaixo, contornando as lanternas.
const browCut = lampBrow.findIndex(([s]) => s <= sIn(.605) + .001)
const shelfLine = onHatch(flow([[.605, .9900], [.50, .9960], [.30, 1.0090], [0, 1.0140]]))
const gateHalf = tidied(chain(rev(shelfLine), wrapped(tail, lampBrow.slice(browCut), .1), [last(brow), ...gateEdge.slice(1)], wrapped(tail, [[sIn(.5740, .7), FOOTG], [0, FOOTG]]), centre(skin.at(tail, [0, FOOTG]), last(shelfLine), [0, 0, -1], 26)))
const sheen = [.66, .70, .735, .77, .80, .83, .86, .89, .915, .935, .950, .963, .975, .987].flatMap(y => skin.drape("rear", behind(dense([[.02, y], [.525, y]], .035))))
twin("pintura", mesh => skin.panel(mesh, { ...PAINT, from: gate, halved: true, outline: gateHalf, seeds: sheen, most: 12000 }))
const lidSide = [...gateSide, ...wrapped(tail, lampBrow.slice(1, browCut), .1)]
const lidGlass = loop(chain(rev(roofRear), lidSide, [last(lidSide), ...shelfLine]))
const lidPane = loop(onHatch(flow([[0, 1.332], [.24, 1.329], [.405, 1.320], [.446, 1.300], [.490, 1.215], [.538, 1.115], [.566, 1.050], [.558, 1.036], [.50, 1.033], [.30, 1.044], [0, 1.049]])))

/* ---------- para-choques ---------- */
// O corpo na altura do para-choque, um dedo para dentro: é ali que a prateleira de cima acaba.
const shelf = (end, w) => {
  const look = end < 0 ? nose : tail, y = TOP[end] - .012, far = spot(look, w.z + end * (reach(Math.min(y, .612)) + .004), y)
  return span(60, far, 0).map(s => { const p = skin.at(look, [s, y]), n = skin.normal(p), d = Math.hypot(n[0], n[2]); return [p[0] - n[0] / d * .007, p[2] - n[2] / d * .007] })
}
const guard = (part, end, w, line, bowed) => {
  const look = end < 0 ? { end, straight: .42, pivot: -1.60, turn: .30 } : { end, straight: .58, pivot: 1.57, turn: .19 }
  const high = around({ ...look, dive: .45 }), plain = around(look)
  const front = path => part.drape(plain, dense(path, .016).map(([x, y]) => [x, y, line(y) - end * bowed(Math.abs(x))]))
  const wheel = y => w.z + end * (reach(Math.min(y, .612)) + .004)
  const rimmed = (from, to) => part.trace("side", span(12, from, to).map(y => [wheel(y), y]), 1)
  const seamY = STRIP[end], brim = Math.min(TOP[end] - .014, .612)
  // Volta numa altura, do meio até a roda.
  const lap = y => { const to = plain.flat(rimmed(y, y + 1e-3)[0])[0]; return dense([[0, y], [to, y]], .016).map(q => part.at(plain, q)) }
  const ledge = part.trace("top", shelf(end, w), .02)
  const crest = [.028, .020, .013, .007, .0025].map(d => TOP[end] - d).flatMap(y => lap(y).filter((_, i) => i % 2 === 0))
  part.panel(car.mesh("pintura"), { ...PAINT, from: high, outline: loop(chain(lap(seamY + .001), rimmed(seamY + .001, brim), ledge)), seeds: [...crest, ...flipped(crest)], gap: .001, step: .05, most: 8000 })
  return { front, plain, lap, rimmed }
}
const fore = guard(chin, -1, WHEELS.front, chinLine, chinBow), aft = guard(heel, 1, WHEELS.rear, heelLine, heelBow)
const under = (g, foot, top) => loop(chain(g.lap(top), rev(g.rimmed(foot, top)), rev(g.lap(foot))))
const inlet = fore.front(corners([[-.520, .392], [-.470, .322], [-.400, .289], [.400, .289], [.470, .322], [.520, .392]], .016))
const PIT = ring(1, 36).map(([a, b]) => [.628 + Math.sign(a) * Math.abs(a) ** .8 * .068, .353 + Math.sign(b) * Math.abs(b) ** .8 * .046])
const pit = fore.front([...PIT, PIT[0]]).slice(0, -1)
chin.panel(car.mesh("pintura"), { ...PAINT, gap: .001, from: fore.plain, outline: under(fore, .250, STRIP[-1] - .001), holes: [inlet, pit, flipped(pit)], step: .05, most: 9000 })
chin.panel(car.mesh("preto"), { from: fore.plain, outline: inlet, gap: .001, bevel: .001, sink: .034, depth: -.033, step: .05 })
twin("pintura", mesh => chin.panel(mesh, { from: fore.plain, outline: pit, gap: .0005, bevel: .001, sink: .030, depth: -.029, step: .03 }))
for (const y of [.324, .357]) {
  const soup = new Soup(), rows = span(40, -.50, .50).map(x => { const z = chinLine(y) + chinBow(Math.abs(x)); return [[y - .0055, .006], [y + .0055, .006], [y + .0055, .032], [y - .0055, .032]].map(([h, d]) => [x, h, z + d]) })
  soup.grid(rows.map(q => [...q, q[0]])); car.put("plasticoEscuro", soup)
}
// Farol de neblina, redondo, no fundo do buraco.
for (const s of [1, -1]) {
  const at = ([x, y, z]) => [s * (.622 + x), .353 + y, chinLine(.353) + chinBow(.622) + .012 - z]
  car.put("cromado", lathe([[.031, -.018], [.038, .002], [.036, .005], [.033, .003], [.020, -.012], [0, -.016]], 30).place(at))
  car.put("friso", lathe([[.034, .003], [.028, .007], [0, .009]], 30).place(at))
}
heel.panel(car.mesh("pintura"), { ...PAINT, gap: .001, from: aft.plain, outline: under(aft, .262, STRIP[1] - .001), step: .05, most: 9000 })
// Friso preto de roda a roda, por cima da emenda.
const RIB = [[-.004, -.017], [.005, -.0155], [.010, -.009], [.0115, 0], [.010, .009], [.005, .0155], [-.004, .017]]
for (const [part, g, end] of [[chin, fore, -1], [heel, aft, 1]]) {
  const half = g.lap(STRIP[end]), stop = half.findIndex(([, , z]) => end * (z - (end < 0 ? -1.455 : 1.435)) < 0), line = half.slice(0, stop)
  part.moulding(car.mesh("plasticoEscuro"), [...rev(flipped(line)), ...line.slice(1)], RIB)
}

/* ---------- vidros ---------- */
const PANEL = { gap: 0, bevel: 0, wall: false }, RUBBER = { gap: .002, bevel: .002, depth: .012 }
const shield = loop(chain(rev(glassTop), rev(glassSide), rev(glassFoot)))
const shieldPane = loop(onScreen(flow([[0, 1.354], [.25, 1.349], [.42, 1.336], [.497, 1.318], [.540, 1.235], [.584, 1.135], [.622, 1.045], [.640, 1.000], [.52, 1.016], [.30, 1.031], [0, 1.038]])))
skin.panel(car.mesh("trim"), { ...RUBBER, from: "screen", outline: shield, holes: [shieldPane] })
skin.panel(car.mesh("vidroEscuro"), { ...PANEL, from: "screen", outline: shieldPane, sink: .005 })
skin.panel(car.mesh("trim"), { ...RUBBER, gap: .003, from: "hatch", outline: lidGlass, holes: [lidPane] })
skin.panel(car.mesh("vidroEscuro"), { ...PANEL, from: "hatch", outline: lidPane, sink: .004 })
twin("trim", mesh => skin.panel(mesh, { ...RUBBER, from: "roofside", outline: doorHole, holes: [doorGlass, sail], sink: .002 }))
twin("trim", mesh => skin.panel(mesh, { ...RUBBER, from: "roofside", outline: rearHole, holes: [rearGlass, rearSail], sink: .002 }))
for (const part of [sail, rearSail]) twin("preto", mesh => skin.panel(mesh, { from: "side", outline: part, gap: .001, bevel: .001, depth: .006 }))
for (const part of blind) twin("trim", mesh => skin.panel(mesh, { from: "side", outline: part, gap: 0, bevel: .001, sink: -.003, depth: .008 }))
for (const pane of [doorGlass, rearGlass]) twin("vidroEscuro", mesh => skin.panel(mesh, { ...PANEL, from: "side", outline: pane, sink: .006 }))
// Grade preta de água entre o capô e o para-brisa.
skin.panel(car.mesh("preto"), { from: "top", outline: loop(chain(rev(hoodRear), cowl.slice(1), rev(glassFoot))), gap: .003, bevel: .001, depth: .01, sink: .004 })

/* ---------- faróis e grade ---------- */
const head = wrapped(nose, chain(eyeTop, eyeFoot).slice(0, -1), .1)
twin("cromado", mesh => skin.panel(mesh, { from: nose, outline: head, gap: .004, bevel: 0, sink: .088, depth: -.085 }))
twin("lens", mesh => skin.panel(mesh, { from: nose, outline: head, gap: .0025, bevel: .003, depth: .012, sink: -.001, step: .03 }))
for (const eye of [
  { at: [.415, .668, -1.84], way: [.03, 0, -1], size: [.044, .041], deep: .036 },
  { at: [.545, .674, -1.80], way: [.10, 0, -1], size: [.066, .047], deep: .046, square: 2.6 },
]) { const set = nested(skin, nose, eye); bowl(car, 1, set); bowl(car, -1, set) }
{ const set = nested(skin, nose, { at: [.665, .672, -1.68], way: [.55, 0, -1], size: [.040, .042], deep: .034, square: 2.6 }); for (const s of [1, -1]) bowl(car, s, { ...set, lit: "pisca", bulb: .42 }) }
// Grade: moldura rebaixada na cor do carro, duas bocas pretas e o emblema no meio.
const flare = grow => corners([[-GRILLE.half - grow, GRILLE.high + grow], [GRILLE.half + grow, GRILLE.high + grow], [GRILLE.half - .012 + grow, GRILLE.low - grow], [-GRILLE.half + .012 - grow, GRILLE.low - grow]], .012)
const NARE = corners([[.052, .693], [.236, .693], [.226, .649], [.052, .649]], .006)
const nare = wrapped(nose, [...NARE, NARE[0]]).slice(0, -1), frame = wrapped(nose, [...flare(0), flare(0)[0]]).slice(0, -1)
skin.panel(car.mesh("pintura"), { from: nose, outline: frame, holes: [nare, flipped(nare)], gap: .0005, bevel: .002, sink: .014, depth: .016, step: .03 })
skin.panel(car.mesh("pintura"), { from: nose, outline: frame, gap: 0, bevel: 0, sink: .0145, depth: -.0145, step: .05, holes: [wrapped(nose, [...flare(-.003), flare(-.003)[0]]).slice(0, -1)] })
twin("preto", mesh => skin.panel(mesh, { from: nose, outline: nare, gap: 0, bevel: 0, sink: .034, depth: -.018 }))
for (const y of [.660, .671, .682]) twin("plasticoEscuro", mesh => skin.moulding(mesh, wrapped(nose, [[.054, y], [.232, y]], .02), [[-.030, -.0022], [-.020, -.0022], [-.020, .0022], [-.030, .0022]]))
badge(car, [0, .671, face(.671) + .006], -1, .034)

/* ---------- lanternas ---------- */
const sheetOf = path => path.map(tail.flat)
const lampPath = [...lampBrow, ...dense([[sIn(.575), LAMP.low], [sOut, LAMP.low]], .012).slice(1), ...rev(sheetOf(lampSide)).slice(1, -1)]
// Pedaço do contorno de um lado de uma reta: `keep(q)` é positivo do lado que fica.
const clip = (path, keep) => path.flatMap((a, i) => {
  const b = path[(i + 1) % path.length], [da, db] = [keep(a), keep(b)], out = da >= 0 ? [a] : []
  if (da * db < 0) { const t = da / (da - db); out.push([lerp(a[0], b[0], t), lerp(a[1], b[1], t)]) }
  return out
})
const tidy = path => dense([...path, path[0]], .012).slice(0, -1).filter((p, i, all) => { const q = all[(i + 1) % all.length]; return Math.hypot(p[0] - q[0], p[1] - q[1]) > .003 })
const AMBER = [.915, .962], CORNER = s => s - (sIn(.655))
twin("preto", mesh => skin.panel(mesh, { from: tail, outline: wrapped(tail, tidy(lampPath), .1), gap: 0, bevel: 0, sink: .020, depth: -.017, step: .04 }))
const cell = (name, ...cuts) => twin(name, mesh => skin.panel(mesh, { from: tail, outline: wrapped(tail, tidy(cuts.reduce(clip, lampPath)), .1), gap: .0015, bevel: .002, depth: .014, sink: -.001, step: .03 }))
cell("lanterna", q => q[1] - AMBER[1])
cell("lanterna", q => AMBER[1] - q[1], q => CORNER(q[0]))
cell("pisca", q => AMBER[1] - q[1], q => q[1] - AMBER[0], q => -CORNER(q[0]))
cell("lanternaBranca", q => AMBER[0] - q[1], q => q[1] - .872, q => -CORNER(q[0]))
cell("brake", q => .872 - q[1], q => -CORNER(q[0]))

/* ---------- miudezas ---------- */
twin("trim", mesh => skin.moulding(mesh, above(span(30, glassTop[0][2] + .010, GATE - .004).map(z => [DRIP(z) - .005, z]), .05), [[-.004, -.008], [.002, -.007], [.0035, 0], [.002, .007], [-.004, .008]], { up: [1, .2, 0] }))
const RUB = z => lerp(.560, .596, clamp((z + .90) / 1.82))
for (const [a, b] of [[f + reach(.56) + .020, DOOR - .006], [DOOR + .006, .1935], [.2055, .905]]) {
  twin("plasticoEscuro", mesh => skin.moulding(mesh, side(span(Math.ceil((b - a) / .04), a, b).map(z => [z, RUB(z)]), 1), [[-.003, -.017], [.006, -.0150], [.0095, -.008], [.0105, 0], [.0095, .008], [.006, .0150], [-.003, .017]]))
}
// Maçanetas de concha: a tampa de cima levanta, e a mão entra por baixo.
cup.forEach((oval, i) => {
  twin("preto", mesh => skin.panel(mesh, { from: "side", outline: oval, gap: .001, bevel: 0, sink: .022, depth: -.021 }))
  const lid = side(CUPS.slice(i, i + 1).flatMap(([z, y]) => { const top = ring(1, 48).map(([a, b]) => [z + Math.sign(a) * Math.abs(a) ** .8 * .0755, y + Math.sign(b) * Math.abs(b) ** .8 * .025 + a * .003]); return top.map(([u, v]) => [u, Math.max(v, y - .008)]).filter((p, k, all) => Math.hypot(p[0] - all[(k + 1) % 48][0], p[1] - all[(k + 1) % 48][1]) > .0015) }), 1)
  twin("plasticoEscuro", mesh => skin.panel(mesh, { from: "side", outline: lid, gap: .001, bevel: .003, sink: -.005, depth: .012 }))
})
for (const s of [1, -1]) { const p = side([[.128, .728], [.1281, .728]], 1)[0]; car.put("friso", lathe([[.009, -.004], [.0085, .002], [0, .003]], 16).place(([x, y, z]) => [s * (p[0] + z), p[1] + y, p[2] + x])) }
mirror(car, { at: [.868, .985, -.560], size: [.094, .058, .052], root: [.722, .955, -.555], material: "plasticoEscuro", square: 3.2 })
const lay = path => path.map(([x, z]) => above([[x, z], [x, z + 1e-4]], 1)[0])
wiper(car, skin, lay, { from: [-.62, -.730], to: [-.06, -.850], pivot: [-.10, -.925] })
wiper(car, skin, lay, { from: [.02, -.852], to: [.52, -.762], pivot: [.44, -.868] })
// Limpador de trás, deitado na beirada do vidro.
{
  const lie = path => onHatch(path, .02), arm = lie([[-.06, 1.040], [.10, 1.062], [.30, 1.066]]), out = (p, k) => { const n = skin.normal(p); return add(p, scale(n, k)) }
  car.put("preto", tube(arm.map((p, i) => out(p, lerp(.022, .016, i / arm.length))), t => lerp(.008, .0045, t), 8))
  car.put("preto", tube(lie([[.02, 1.066], [.38, 1.062]]).map(p => out(p, .009)), .0045, 6))
  car.put("preto", lathe([[.020, -.004], [.019, .018], [.010, .026], [0, .026]], 20).place(([x, y, z]) => { const p = arm[0]; return [p[0] + x, p[1] + y, p[2] + z] }))
}
car.put("friso", lathe([[.014, 0], [.012, .005], [0, .006]], 20).place(([x, y, z]) => [x, .728 + y, back(.728) + .001 + z]))
badge(car, [0, .880, back(.880) + .001], 1, .036)
// Antena na frente do teto, deitada para trás.
{ const p = above([[0, -.115], [0, -.1149]], 1)[0]; car.put("preto_Aerial", tube([p, [0, p[1] + .17, p[2] + .16], [0, p[1] + .30, p[2] + .31]], t => lerp(.0035, .0016, t), 6)); car.put("preto_Aerial", lathe([[.016, -.004], [.014, .006], [.006, .012], [0, .012]], 16).place(([x, y, z]) => [p[0] + x, p[1] + z, p[2] - y])) }
plate(car, "PlateFront", { at: [0, .462, chinLine(.462) - .006], end: -1, tilt: .04 })
plate(car, "PlateRear", { at: [0, .514, heelLine(.514) + .006], end: 1 })
car.put("cromado_Pipe", tube([[-.44, .232, 1.45], [-.44, .230, 1.66], [-.44, .226, 1.790]], .019, 16))
car.points.Pipe = [-.44, .226, 1.790]

/* ---------- rodas ---------- */
wheels(car, (put, size) => {
  const width = .165, bead = .174, w = seat(width)
  tyre(put, { r: size, rim: bead, width })
  brake(put, { rim: bead })
  put("aroAco", barrel(bead, w - .002))
  // Calota de plástico prata: seis pares de rasgos e o miolo com parafusos à mostra.
  const holes = range(12, i => {
    const a = (i + (i % 2 ? -.17 : .17)) / 12 * Math.PI * 2
    return corners([[.098, -.009, .007], [.150, -.016, .009], [.150, .016, .009], [.098, .009, .007]], .008, 4).map(([p, q]) => [Math.cos(a) * p - Math.sin(a) * q, Math.sin(a) * p + Math.cos(a) * q])
  })
  const rise = (x, y) => { const d = Math.hypot(x, y); return w - .010 + .010 * smooth((.158 - d) / .050) - .014 * smooth((.070 - d) / .016) + .004 * smooth((.170 - d) / .008) }
  put("aroLiga", stamped({ outline: ring(.172, 80), holes, seeds: [.166, .160, .154, .090, .076, .070, .064, .058, .052, .040].flatMap(d => ring(d, Math.round(d * 420))), rise, depth: .012, step: .022, turn: 14 }))
  put("friso", lathe([[.026, w - .015], [.025, w - .010], [.021, w - .008], [0, w - .0075]], 28))
  for (const i of range(4, k => k)) { const a = (i + .5) / 4 * Math.PI * 2; put("aroAco", lathe([[.0085, w - .016], [.0080, w - .008], [0, w - .0075]], 10).place(([x, y, z]) => [x + .045 * Math.cos(a), y + .045 * Math.sin(a), z])) }
})

/* ---------- escuro por trás ---------- */
const wells = AXLES.map(w => ({ z: w.z, y: HUB, r: ARCH, deep: .47, low: .21 }))
lining(car, skin, { from: -1.78, to: 1.68, floor: .245, inset: .03, wells, open: [{ from: nose, outline: head }] })
for (const w of wells) well(car, skin, w)

car.tell({
  wide: .807, rim: .174, tyre: .165, hood: [-.29, 1.28, -.80], exit: [-.825, .15, .70], covered: ["_PlateF"],
  surface: { defogger: [1.06, 1.31, .44, .034], seats: [.33, 1.08, .32, 1.08], far_window: [.92, 1.33, -.62, 1.06], far_post: [.155, .40], sheet: [-1.97, 3.80] },
  optics: { split: 9, bulb: [.545, .674, .048], blinker_bulb: [9, 9] },
})

// Linhas que o interior e as peças da oficina também seguem.
module.exports = {
  skin, chin, heel, car, screen, spine, onScreen, onHatch, side, above, loop, chain, behind, back, stern,
  lines: { glassSide, glassTop, glassFoot, roofLine, roofRear, gateSide, shieldPane, lidPane, doorGlass, rearGlass, doorTop },
}
if (require.main === module) car.save(process.argv[2] ?? path.resolve(__dirname, "../../../generated/lab"))
