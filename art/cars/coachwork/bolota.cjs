// Folga Gole Bolota 1.6: o hatch de 1997 que todo mundo chama de bola. Ombro redondo,
// farol em amêndoa, capô que cai pelos lados e tampa curta. Medidas e fotos de referência
// no README. Metros, +X à direita, +Y para cima, frente em -Z.

const path = require("node:path")
const { clamp, smooth, lerp, add, scale, range, span, Soup, roundedBox, lathe, tube } = require("../hatch-v3/shapes.cjs")
const { Skin, Mesh, curve, folded, rounded, welded, view, around, dense, flow, glide, corners, rails, arc, flipped } = require("./skin.cjs")
const { Car, sheet, lining, well, wheels, stamped, ring, seat, tyre, brake, barrel, nested, bowl, wiper, plate, mirror } = require("./details.cjs")
const { badge } = require("./folga.cjs")

const WHEELS = sheet("bolota")
const AXLES = [WHEELS.front, WHEELS.rear], HUB = WHEELS.front.r
const ARCH = .352, SILL = .318, FOOT = .216, WAIST = .429

/* ---------- volume ---------- */
const plan = curve([[-2.0, .610], [-1.92, .690], [-1.855, .728], [-1.75, .756], [-1.658, .773], [-1.412, .802], [-1.18, .814], [-.84, .820], [0, .8235], [.8, .8235], [1.3, .820], [1.5, .813], [1.61, .801], [1.68, .782], [1.75, .752]])
// Quanto o lado foge da vertical. O ombro sobe devagar da frente para trás.
const over = curve([[.60, 0], [.74, 0], [.788, -.0018], [.831, -.0060], [.855, -.0118], [.882, -.0235], [.90, -.0380], [.918, -.0560], [.99, -.0775], [1.09, -.1130], [1.18, -.1500], [1.265, -.1890], [1.337, -.2360], [1.40, -.295], [1.5, -.40]])
const below = curve([[.15, -.100], [.216, -.062], [.27, -.043], [.32, -.032], [WAIST - .02, -.018], [WAIST, -.014], [.52, -.0035], [.60, 0]])
// Vinco do ombro e linha do capô, de lado: [z, y].
const crease = curve([[-1.85, .690], [-1.783, .706], [-1.718, .728], [-1.601, .744], [-1.367, .761], [-1.103, .773], [-.838, .784], [-.098, .812], [.43, .837], [1.60, .868]])
const rim2 = curve([[-1.95, .690], [-1.90, .722], [-1.835, .752], [-1.772, .775], [-1.601, .811], [-1.290, .873], [-.923, .916], [-.70, .940]])
const seam = curve([[-1.98, .560], [-1.90, .598], [-1.82, .619], [-1.35, .658], [-.86, .695], [-.6, .72]])
const spine = curve([[-1.995, .600], [-1.988, .660], [-1.972, .720], [-1.952, .759], [-1.920, .786], [-1.85, .814], [-1.679, .861], [-1.492, .901], [-1.29, .931], [-1.103, .951], [-.973, .964], [-.7, .985]])
const step = y => .0045 * smooth((WAIST - y) / .008 + .5)
const flank = (y, z) => {
  const s = crease(z), h = rim2(z), wide = plan(z)
  const low = y < .6 ? below(y) - step(y) : 0
  const cabin = wide + (y < .6 ? low : over(y - (s - .826) * (1 - smooth((y - .93) / .30))))
  if (z > -.80) return cabin
  const front = wide - (wide - seam(z)) * clamp((y - s + .03) / (h - s + .03), 0, 1.7) ** 2.3 + low
  return lerp(front, cabin, smooth((z + .97) / .17))
}
const fold = z => lerp(.366, .458, clamp((z + 1.95) / .90))
const hood = (x, z) => {
  const top = spine(z), fall = top - rim2(z), t = x / seam(z)
  return top - fall * t ** 2.3 - .0055 * smooth((x - fold(z)) / .030)
}
const face = folded([[.2, -1.90], [.45, -1.978], [.60, -1.990], [.66, -1.9845], [.715, -1.973], [.745, -1.955], [.78, -1.90], [.9, -1.60]], .012)
const bow = curve([[0, 0], [.18, .002], [.31, .012], [.42, .021], [.50, .032], [.56, .044], [.614, .062], [.66, .090], [.70, .130], [.74, .19], [.80, .33]])
const back = curve([[.2, 1.660], [.45, 1.700], [.60, 1.722], [.70, 1.7275], [.725, 1.729], [.752, 1.7395], [.80, 1.7425], [.86, 1.7425], [.905, 1.739], [.945, 1.729], [.972, 1.717], [.998, 1.698], [1.06, 1.645], [1.122, 1.581], [1.224, 1.456], [1.289, 1.345], [1.317, 1.285], [1.36, 1.18], [1.5, .8]])
const stern = curve([[0, 0], [.2, .004], [.41, .020], [.55, .036], [.628, .050], [.68, .066], [.72, .090], [.76, .135], [.80, .20], [.84, .30]])

const ridge = curve([[-.7, 1.19], [-.45, 1.300], [-.389, 1.327], [-.324, 1.347], [-.2, 1.367], [-.1, 1.379], [.1, 1.396], [.335, 1.403], [.54, 1.403], [.825, 1.396], [1.0, 1.385], [1.235, 1.363], [1.40, 1.345]])
const roof = (x, z) => ridge(z) - .024 * (x / .5) ** 2.6
const screen = (x, y) => -.978 + (y - .960) * 1.589 + lerp(.155, .115, clamp((y - .93) / .4)) * (x / .695) ** 2.2 - .008 * Math.sin(Math.PI * clamp((y - .96) / .36))

const skin = new Skin((x, y, z) => {
  const front = rounded(y - hood(x, z), Math.max(face(y) + bow(x) - z, z + .3), .034)
  const cabin = rounded(y - roof(x, z), Math.max(screen(x, y) - z, z - back(y) + stern(x)), .040)
  const r = lerp(lerp(.030, .045, smooth((Math.abs(z) - 1.55) / .20)), .052, smooth((y - 1.0) / .12))
  return rounded(rounded(x - flank(y, z), welded(front, cabin, .012), r), lerp(.206, .24, smooth((Math.abs(z) - 1.50) / .12)) - y, .014)
})

// Para-choques pintados: a faixa de cima é um rolo, e a de baixo entra um dedo.
const LEDGE = .404
const chinLine = folded([[.2, -1.890], [.262, -1.948], [.300, -1.970], [.340, -1.979], [LEDGE - .010, -1.986], [LEDGE + .006, -2.014], [.432, -2.025], [.487, -2.031], [.528, -2.027], [.560, -2.012], [.62, -1.975]], .008)
const heelLine = folded([[.2, 1.665], [.302, 1.724], [.364, 1.735], [.440, 1.752], [.456, 1.772], [.499, 1.782], [.550, 1.780], [.591, 1.768], [.624, 1.752], [.70, 1.700]], .008)
const tuck = folded([[.2, .070], [.27, .040], [.34, .026], [LEDGE - .010, .020], [LEDGE + .006, .002], [.46, 0], [.56, .003], [.62, .010], [.7, .03]], .008)
const chinBow = curve([[0, 0], [.2, .002], [.444, .016], [.594, .042], [.678, .096], [.725, .158], [.773, .34], [.82, .62]])
const heelBow = curve([[0, 0], [.176, .003], [.41, .015], [.60, .034], [.70, .058], [.745, .080], [.792, .135], [.825, .24]])
const bumper = (ends, wide) => new Skin((x, y, z) => rounded(rounded(x - wide(z) + tuck(y), ends(x, y, z), .05), Math.max(y - .612, .246 - y), .014))
const chin = bumper((x, y, z) => chinLine(y) + chinBow(x) - z, curve([[-2, .72], [-1.855, .752], [-1.658, .789], [-1.5, .806], [-1.2, .816]]))
const heel = bumper((x, y, z) => z - heelLine(y) + heelBow(x), curve([[1.3, .8235], [1.55, .8225], [1.64, .816], [1.72, .800], [1.8, .77]]))

const car = new Car("bolota", WHEELS)

/* ---------- linhas de corte ---------- */
const nose = around({ end: -1, straight: .440, pivot: -1.700, turn: .28 })
const tail = around({ end: 1, straight: .600, pivot: 1.560, turn: .17 })
const foreside = view([-1, -.6, .5]), hindside = view([-1, -.62, -.38]), bonnet = view([-.25, -1, .55]), gate = view([-.45, -.40, -1])
const side = (path, step) => skin.trace("side", path, step)
const above = (path, step) => skin.trace("top", path, step)
const behind = path => path.map(([x, y]) => [x, y, back(y) - stern(Math.abs(x))])
const onHatch = (path, step = .014) => skin.drape("hatch", behind(dense(path, step)))
// Caminho [x, y] visto de frente ou de trás; o `z` só ajuda a achar a folha.
const guess = { [-1]: (x, y) => face(y) + bow(Math.abs(x)), 1: (x, y) => back(y) - stern(Math.abs(x)) }
const lookAt = (end, path, step = .012) => dense(path, step).map(([x, y]) => skin.at(end < 0 ? nose : tail, (end < 0 ? nose : tail).flat([x, y, guess[end](x, y)])))
// Caminho [s, y] na própria folha, que continua pela esquina até o lado.
const wrapped = (look, path, step = .012) => dense(path, step).map(q => skin.at(look, q))
const spot = (look, z, y) => look.flat(side([[z, y], [z + 1e-4, y]], 1)[0])[0]
const rev = path => [...path].reverse(), last = path => path[path.length - 1]
const loop = path => [...path, ...rev(flipped(path))].filter((p, i, all) => {
  const q = all[(i + 1) % all.length]
  return Math.hypot(p[0] - q[0], p[1] - q[1], p[2] - q[2]) > 1e-5
})
const chain = (...parts) => parts.flatMap((p, i) => i ? p.slice(1) : p)
const turn = y => Math.asin((y - HUB) / ARCH) * 180 / Math.PI
const rim = (w, from, to, n = 40) => side(arc(w.z, HUB, ARCH, from, to, n), 1)
const reach = y => Math.sqrt(ARCH ** 2 - (y - HUB) ** 2)
const [f, r] = [WHEELS.front.z, WHEELS.rear.z]

// Farol em amêndoa: bico perto da grade, pisca que dobra a esquina.
const EDGE = -1.782, SPLIT = .638
const sEdge = spot(nose, EDGE, .66), sSplit = nose.flat([SPLIT, .68, guess[-1](SPLIT, .68)])[0]
const lampTop = glide([[.332, .676], [.342, .703], [.372, .723], [.448, .7365], [.56, .7415], [sSplit, .7385], [lerp(sSplit, sEdge, .40), .7300], [lerp(sSplit, sEdge, .78), .7120], [sEdge - .012, .690]], .010)
const lampFoot2 = glide([[sEdge - .012, .690], [sEdge, .664], [sEdge - .004, .632], [sEdge - .030, .6165], [lerp(sSplit, sEdge, .4), .6145], [sSplit, .6145], [.50, .6165], [.42, .620], [.375, .629], [.345, .647], [.332, .676]], .010)
const lampOut = [...lampTop, ...lampFoot2.slice(1, -1)]
const MOUTH = { low: .632, high: .722, half: .375 }
const DOOR = -.8316

// Capô: do beiço da grade, por cima dos faróis, e pela linha do lado até o para-brisa.
const lipPath = [[0, MOUTH.high], [.355, MOUTH.high]], browPath = lampTop.filter(([s, y]) => s > .374 && s <= sSplit + .002)
const lip = wrapped(nose, [...lipPath, ...browPath], .012)
const hoodCorner = last(lip)
const hoodSide = above(flow([[hoodCorner[0], hoodCorner[2]], [.629, -1.78], [.640, -1.60], [.658, -1.35], [.677, -1.10], [.691, -.925]]))
const onScreen = path => skin.drape("screen", dense(path, .012).map(([x, y]) => [x, y, screen(Math.abs(x), y)]))
const glassSide = onScreen(flow([[.712, .938], [.688, 1.02], [.652, 1.12], [.610, 1.215], [.566, 1.295]]))
const glassTop = onScreen(flow([[.566, 1.295], [.44, 1.311], [.25, 1.322], [0, 1.326]]))
const glassFoot = onScreen(flow([[0, .975], [.30, .969], [.55, .953], [.712, .938]]))
const hinge = glassSide[0]
const hoodRear = above(flow([[.691, -.925], [.640, -.965], [.52, -1.022], [.30, -1.070], [0, -1.088]]))
const middle = view([0, -1, .7])
const centre = (a, b, look, n) => { const eye = view(look), [u, v] = [a, b].map(eye.flat); return span(n, 0, 1).map(t => skin.at(eye, [0, lerp(u[1], v[1], t)])).map(p => [0, p[1], p[2]]) }
const hoodMiddle = centre(last(hoodRear), lip[0], [0, -1, .7], 90)

// Porta: a moldura do vidro vai junto, até a calha.
const shut = side(flow([[-.8145, .943], [-.8155, .905], [-.8165, .872], [-.830, .835], [-.8350, .800], [DOOR, .755], [DOOR, .60], [DOOR, SILL]]))
const doorFoot = side([[DOOR, SILL], [.392, SILL]])
const doorRear = side(flow([[.392, SILL], [.4234, .437], [.4300, .562], [.4300, .75], [.4275, .870], [.421, .895], [.405, .915], [.400, .935], [.4085, 1.10], [.4215, 1.330]]))
const doorTop = side(flow([[.4215, 1.330], [.18, 1.332], [-.05, 1.320], [-.215, 1.298], [-.32, 1.264], [-.45, 1.200], [-.585, 1.110], [-.70, 1.026], [-.8145, .943]]))
const opening = (path, step = .014) => side(dense(path, step))
const doorHole = opening(glide([[-.745, .893], [-.758, .915], [-.735, .950], [-.700, .980], [-.54, 1.097], [-.417, 1.186], [-.308, 1.246], [-.215, 1.277], [-.09, 1.297], [.12, 1.309], [.325, 1.313], [.348, 1.297], [.351, 1.262], [.339, 1.12], [.331, .945], [.318, .930], [.20, .925], [-.20, .910], [-.55, .897]], .012, true), .1)
const doorGlass = opening(corners([[-.520, .917, .006], [.312, .942, .010], [.330, 1.294, .020], [.12, 1.290, .30], [-.09, 1.278, .20], [-.205, 1.260, .10], [-.30, 1.229, .10], [-.405, 1.170, .20], [-.497, 1.102, .006]], .02), .014)
const sail = opening(corners([[-.718, .915, .010], [-.548, .913, .006], [-.524, 1.078, .008], [-.690, .960, .03]], .006))
const rearHole = opening(glide([[.452, .945], [.452, 1.12], [.458, 1.290], [.482, 1.312], [.64, 1.316], [.818, 1.314], [.958, 1.300], [1.054, 1.274], [1.113, 1.241], [1.238, 1.135], [1.345, 1.036], [1.360, 1.004], [1.350, .972], [1.318, .955], [.95, .943], [.60, .933], [.470, .930]], .012, true), .1)
const rearPane = opening(glide([[.474, .960], [.474, 1.12], [.480, 1.275], [.500, 1.293], [.64, 1.296], [.808, 1.293], [.942, 1.279], [1.040, 1.254], [1.095, 1.224], [1.215, 1.120], [1.318, 1.023], [1.336, 1.002], [1.329, .986], [1.300, .974], [.95, .962], [.60, .953], [.488, .950]], .012, true), .1)

const DRIP = z => lerp(.548, .512, clamp((z + .35) / 1.5)), GATE = 1.130
const roofLine = above(span(30, glassTop[0][2] + .004, GATE).map(z => [DRIP(z), z]), .05)
const pillarTop = [glassTop[0], roofLine[0]]
const roofRear = above(flow([[DRIP(GATE), GATE], [.40, GATE + .010], [.2, GATE + .016], [0, GATE + .018]]))
// Lanterna: canto de dentro redondo, na tampa; o de fora dobra até a lateral.
const LAMP = { low: .733, high: .955, edge: 1.603, inner: .530 }
const sOut = spot(tail, LAMP.edge, .84), sIn = x => tail.flat([x, .85, guess[1](x, .85)])[0]
const lampBrow = glide([[sIn(.530), LAMP.low], [sIn(.531), .830], [sIn(.5405), .898], [sIn(.570), .933], [sIn(.625), .9485], [sIn(.690), .9535], [sOut, LAMP.high]], .010)
const brow = wrapped(tail, lampBrow, .1), lampEdge = side([[LAMP.edge, LAMP.high], [LAMP.edge, LAMP.low]]), lampBase = wrapped(tail, [[sOut, LAMP.low], [sIn(.530), LAMP.low]])
const gateSide = chain([last(roofLine), ...side(flow([[1.184, 1.306], [1.270, 1.256], [1.363, 1.194], [1.46, 1.118], [1.550, 1.043], [1.587, 1.000], [LAMP.edge, LAMP.high]]))])
const LOW = .585, CHEEK = .560

/* ---------- vincos ---------- */
const lineOf = (y, offsets, from, to) => skin.trace("side", rails([[from, y], [to, y]], offsets, .016), 1)
const creases = lineOf(WAIST, [-.012, -.005, 0, .005, .012], -.86, .86)
// Ombro redondo: fileiras deitadas, senão o reflexo do horizonte sai picado.
const bands = [-.075, -.05, -.028, -.008, .010, .026, .042, .058, .074, .090].map(d => span(130, -.90, 1.59).map(z => [z, crease(z) + d]))
const shoulder = (from, to) => bands.flatMap(row => side(row.filter(([z]) => z > from && z < to), 1))
// No para-lama o ombro aperta para a frente, e as fileiras apertam junto.
const nearLamp = [-.62, -.42, -.26, -.12, 0, .07, .14, .22, .31, .41, .52, .64, .76, .88].flatMap(t => side(span(44, -1.70, -.85).map(z => [z, lerp(crease(z) - .03, rim2(z), t)]), 1))
const fluteSeeds = skin.trace("top", rails(span(40, -1.93, -1.07).map(z => [fold(z) + .015, z]), [-.024, -.012, 0, .012, .024], .016), 1)

/* ---------- chapa ---------- */
const PAINT = { gap: .0045, bevel: .0022, depth: .014 }
const paint = car.mesh("pintura")
const twin = (name, draw) => car.pair(name, draw)
twin("pintura", mesh => skin.panel(mesh, { ...PAINT, from: bonnet, halved: true, outline: chain(lip, hoodSide, hoodRear, hoodMiddle).slice(0, -1), seeds: fluteSeeds, step: .05, most: 9000 }))

// Para-lama: contorna o pisca por fora, segue a linha do capô e fecha na porta.
const lampOuter = wrapped(nose, chain(lampTop.filter(([s]) => s >= sSplit - .001), lampFoot2.filter(([s]) => s >= sSplit - .001)), .1)
const footCut = wrapped(nose, [[sSplit, .6145], [sSplit, CHEEK]]), cheek = wrapped(nose, [[sSplit, CHEEK], [spot(nose, -1.70, CHEEK), CHEEK]])
const cowl = [last(hoodSide), ...skin.drape(foreside, [scale(add(last(hoodSide), hinge), .5)]), hinge]
const fender = chain(rev(hoodSide), [hoodSide[0], ...lampOuter], footCut, cheek, side([[-1.70, CHEEK], [f - reach(CHEEK), CHEEK]]), rev(rim(WHEELS.front, turn(SILL), 180 - turn(CHEEK))), side([[f + reach(SILL), SILL], [DOOR, SILL]]), rev(shut), [shut[0], hinge], rev(cowl)).filter((p, i, all) => Math.hypot(...p.map((v, k) => v - all[(i + 1) % all.length][k])) > 1e-4)
twin("pintura", mesh => skin.panel(mesh, { ...PAINT, from: foreside, outline: fender, seeds: [...creases.filter(p => p[2] < -.84), ...nearLamp], most: 9000 }))
// Tira pintada embaixo da grade e do farol, até sumir atrás do para-choque.
const underLamp = wrapped(nose, rev(lampFoot2).filter(([s]) => s <= sSplit + .001 && s > .374), .1)
const strip = chain(wrapped(nose, [[0, MOUTH.low], [.366, MOUTH.low]]), [wrapped(nose, [[.366, MOUTH.low]], 1)[0], ...underLamp], footCut, wrapped(nose, [[sSplit, CHEEK], [0, CHEEK]]))
twin("pintura", mesh => skin.panel(mesh, { ...PAINT, from: nose, halved: true, outline: strip.filter((p, i, all) => Math.hypot(...p.map((v, k) => v - all[(i + 1) % all.length][k])) > 1e-4) }))

const catchLine = side(ring(.052, 32, [.262, .782]))
const door = chain(rev(shut), doorTop.slice(0).reverse(), rev(doorRear), rev(doorFoot)).slice(0, -1)
twin("pintura", mesh => skin.panel(mesh, { ...PAINT, from: "roofside", outline: door, holes: [doorHole, catchLine], seeds: [...creases.filter(p => p[2] > -.82 && p[2] < .41), ...shoulder(-.80, .41)], most: 9000 }))

const cap = side(corners([[1.345, .752], [1.470, .752], [1.470, .868], [1.345, .868]], .030, 6))
const quarter = chain(glassSide, pillarTop, roofLine, gateSide, lampEdge, side([[LAMP.edge, LAMP.low], [LAMP.edge, LOW], [r + reach(LOW), LOW]]), rim(WHEELS.rear, turn(LOW), 180 - turn(FOOT)),
  side([[r - reach(FOOT), FOOT], [f + reach(FOOT), FOOT]]), rim(WHEELS.front, turn(FOOT), turn(SILL), 10), side([[f + reach(SILL), SILL], [DOOR, SILL]]), doorFoot, doorRear, doorTop, [last(doorTop), hinge]).slice(0, -1)
const shell = holes => skin.panel(new Mesh(), { ...PAINT, from: hindside, outline: quarter, holes, most: 12000, seeds: [...creases.filter(p => p[2] > .45 || p[2] < -2), ...shoulder(.44, 1.59)] })
car.put("pintura", shell([rearHole, cap])).put("pintura", shell([rearHole]).mirrored())
car.put("pintura", skin.panel(new Mesh(), { ...PAINT, from: "side", outline: cap, gap: .003 }))

const roofFront = above(flow([[0, last(glassTop)[2] + .008], [.3, glassTop[Math.floor(glassTop.length * .5)][2] + .014], [DRIP(-.3) - .010, glassTop[0][2] + .008]]))
skin.panel(paint, { ...PAINT, from: "top", outline: loop(chain(roofFront, above(span(30, glassTop[0][2] + .008, GATE - .002).map(z => [DRIP(z) - .010, z]), .05), roofRear)), step: .08 })

// Tampa: do teto ao para-choque, por cima do canto de dentro das lanternas.
const GLASS = [[0, 1.314], [.25, 1.312], [.392, 1.303], [.455, 1.276], [.510, 1.200], [.556, 1.090], [.572, 1.030], [.566, .997], [.532, .987], [.30, .984], [0, .984]]
const lidHalf = onHatch(flow(GLASS)), lidGlass = loop(lidHalf)
const PANE = [[0, 1.294], [.24, 1.292], [.375, 1.284], [.434, 1.260], [.488, 1.190], [.532, 1.088], [.546, 1.036], [.540, 1.013], [.512, 1.006], [.30, 1.004], [0, 1.004]]
const lidPane = loop(onHatch(flow(PANE)))
const FOOTG = .600
const gateFoot = chain(wrapped(tail, [[sIn(.530), LAMP.low], [sIn(.530), FOOTG]]), wrapped(tail, [[sIn(.530), FOOTG], [0, FOOTG]]))
const gateHalf = chain(rev(roofRear), gateSide, rev(brow), gateFoot, centre(last(gateFoot), last(lidHalf), [0, 0, -1], 26), rev(lidHalf), centre(lidHalf[0], last(roofRear), [0, -1, -.6], 6)).filter((p, i, all) => Math.hypot(...p.map((v, k) => v - all[(i + 1) % all.length][k])) > 1e-4)
const sheen = [.700, .718, .730, .740, .750, .762, .790, .82, .85, .875, .90, .92, .938, .954, .968].flatMap(y => skin.drape("rear", behind(dense([[.02, y], [.515, y]], .035))))
twin("pintura", mesh => skin.panel(mesh, { ...PAINT, from: gate, halved: true, outline: gateHalf, seeds: sheen, most: 12000 }))
twin("pintura", mesh => skin.panel(mesh, { ...PAINT, from: tail, outline: chain(rev(lampBase), side([[LAMP.edge, LAMP.low], [LAMP.edge, FOOTG]]), wrapped(tail, [[spot(tail, LAMP.edge, FOOTG), FOOTG], [sIn(.530), FOOTG]]), wrapped(tail, [[sIn(.530), FOOTG], [sIn(.530), LAMP.low]])).slice(0, -1) }))

/* ---------- para-choques ---------- */
// O corpo na altura do para-choque, um dedo para dentro: é ali que a prateleira de cima acaba.
const shelf = (end, w) => {
  const look = end < 0 ? nose : tail, far = spot(look, w.z + end * (reach(.60) + .004), .60)
  return span(60, far, 0).map(s => { const p = skin.at(look, [s, .60]), n = skin.normal(p), d = Math.hypot(n[0], n[2]); return [p[0] - n[0] / d * .007, p[2] - n[2] / d * .007] })
}
const guard = (part, end, w, line, bowed) => {
  const look = end < 0 ? { end, straight: .44, pivot: -1.70, turn: .28 } : { end, straight: .60, pivot: 1.57, turn: .17 }
  const high = around({ ...look, dive: .45 }), plain = around(look)
  const front = path => part.drape(plain, dense(path, .016).map(([x, y]) => [x, y, line(y) - end * bowed(Math.abs(x))]))
  const wheel = y => w.z + end * (reach(y) + .004)
  const rimmed = (from, to) => part.trace("side", span(12, from, to).map(y => [wheel(y), y]), 1)
  // Volta numa altura, do meio até a roda.
  const lap = y => { const to = plain.flat(rimmed(y, y + 1e-3)[0])[0]; return dense([[0, y], [to, y]], .016).map(q => part.at(plain, q)) }
  const ledge = part.trace("top", shelf(end, w), .02)
  const crest = [.584, .592, .599, .605, .6095].flatMap(y => lap(y).filter((_, i) => i % 2 === 0))
  part.panel(car.mesh("pintura"), { ...PAINT, from: high, outline: loop(chain(lap(LEDGE + .007), rimmed(LEDGE + .007, .598), ledge)), seeds: [...crest, ...flipped(crest)], gap: .001, step: .05, most: 8000 })
  return { front, plain, lap, rimmed }
}
const fore = guard(chin, -1, WHEELS.front, chinLine, chinBow), aft = guard(heel, 1, WHEELS.rear, heelLine, heelBow)
const under = (g, foot, top) => loop(chain(g.lap(top), rev(g.rimmed(foot, top)), rev(g.lap(foot))))
const LIP = .300, inlet = fore.front(corners([[-.585, .318], [.585, .318], [.620, .388], [-.620, .388]], .014))
chin.panel(car.mesh("pintura"), { ...PAINT, gap: .001, from: fore.plain, outline: under(fore, LIP, LEDGE + .005), holes: [inlet], step: .05, most: 8000 })
chin.panel(car.mesh("plasticoEscuro"), { ...PAINT, gap: .001, from: fore.plain, outline: under(fore, .262, LIP), step: .05 })
chin.panel(car.mesh("preto"), { from: fore.plain, outline: inlet, gap: .001, bevel: .001, sink: .030, depth: -.029, step: .05 })
for (const y of [.340, .364]) car.put("plasticoEscuro", (() => {
  const soup = new Soup(), rows = span(40, -.585, .585).map(x => { const z = chinLine(y) + chinBow(Math.abs(x)); return [[y - .0045, .004], [y + .0045, .004], [y + .0045, .028], [y - .0045, .028]].map(([h, d]) => [x, h, z + d]) })
  soup.grid(rows.map(q => [...q, q[0]])); return soup
})())
heel.panel(car.mesh("pintura"), { ...PAINT, gap: .001, from: aft.plain, outline: under(aft, LIP + .022, LEDGE + .005), step: .05, most: 8000 })
heel.panel(car.mesh("plasticoEscuro"), { ...PAINT, gap: .001, from: aft.plain, outline: under(aft, .268, LIP + .022), step: .05 })

/* ---------- vidros ---------- */
const PANEL = { gap: 0, bevel: 0, wall: false }, RUBBER = { gap: .002, bevel: .002, depth: .012 }
const shield = loop(chain(rev(glassTop), rev(glassSide), rev(glassFoot)))
const shieldPane = loop(onScreen(flow([[0, 1.306], [.25, 1.302], [.43, 1.291], [.545, 1.276], [.588, 1.205], [.630, 1.110], [.666, 1.015], [.688, .960], [.55, .974], [.30, .989], [0, .995]])))
skin.panel(car.mesh("trim"), { ...RUBBER, from: "screen", outline: shield, holes: [shieldPane] })
skin.panel(car.mesh("vidroEscuro"), { ...PANEL, from: "screen", outline: shieldPane, sink: .005 })
skin.panel(car.mesh("trim"), { ...RUBBER, from: "hatch", outline: lidGlass, holes: [lidPane] })
skin.panel(car.mesh("vidroEscuro"), { ...PANEL, from: "hatch", outline: lidPane, sink: .005 })
twin("trim", mesh => skin.panel(mesh, { ...RUBBER, from: "roofside", outline: doorHole, holes: [doorGlass, sail], sink: .002 }))
twin("preto", mesh => skin.panel(mesh, { from: "side", outline: sail, gap: .001, bevel: .001, depth: .006 }))
twin("trim", mesh => skin.panel(mesh, { ...RUBBER, from: "roofside", outline: rearHole, holes: [rearPane], sink: .001 }))
for (const pane of [doorGlass, rearPane]) twin("vidroEscuro", mesh => skin.panel(mesh, { ...PANEL, from: "side", outline: pane, sink: .006 }))
// Grade preta de água entre o capô e o para-brisa.
skin.panel(car.mesh("preto"), { from: "top", outline: loop(chain(rev(hoodRear), cowl.slice(1), rev(glassFoot))).filter((p, i, all) => Math.hypot(...p.map((v, k) => v - all[(i + 1) % all.length][k])) > 1e-4), gap: .003, bevel: .001, depth: .01, sink: .004 })

/* ---------- faróis e grade ---------- */
const headPath = [...lampTop.filter(([s]) => s <= sSplit), ...lampFoot2.filter(([s]) => s <= sSplit).slice(0, -1)]
const cornerPath = [...lampTop.filter(([s]) => s >= sSplit + .001), ...lampFoot2.filter(([s]) => s >= sSplit + .001)]
const head = wrapped(nose, headPath, .1), amber = wrapped(nose, cornerPath, .1)
twin("cromado", mesh => skin.panel(mesh, { from: nose, outline: head, gap: .004, bevel: 0, sink: .070, depth: -.067 }))
twin("lens", mesh => skin.panel(mesh, { from: nose, outline: head, gap: .0025, bevel: .003, depth: .012, sink: -.001, step: .03 }))
const big = nested(skin, nose, { at: [.535, .678, -1.93], way: [.06, 0, -1], size: [.088, .052], deep: .05, square: 3.2 })
const small = nested(skin, nose, { at: [.395, .677, -1.96], way: [.02, 0, -1], size: [.040, .040], deep: .034, square: 2 })
for (const s of [1, -1]) { bowl(car, s, big); bowl(car, s, small) }
twin("pisca", mesh => skin.panel(mesh, { from: nose, outline: amber, gap: .0025, bevel: .003, depth: .014, sink: 0, step: .03 }))
twin("preto", mesh => skin.panel(mesh, { from: nose, outline: amber, gap: 0, bevel: 0, sink: .022, depth: -.018, step: .04 }))
const mouth = wrapped(nose, corners([[-MOUTH.half, MOUTH.low], [MOUTH.half, MOUTH.low], [MOUTH.half, MOUTH.high], [-MOUTH.half, MOUTH.high]], .004))
skin.panel(car.mesh("preto"), { from: nose, outline: mouth, gap: 0, bevel: 0, sink: .040, depth: -.036 })
// Três réguas na cor do carro, por trás do emblema.
for (const y of [.650, .677, .704]) {
  const far = .332 - (y - .677 > .01 ? .004 : 0) + Math.abs(y - .677) * .55
  sweepBar(y, far)
}
function sweepBar(y, far) {
  const soup = new Soup(), rows = span(36, -far, far).map(x => { const z = face(y) + bow(Math.abs(x)); return [[-.0062, .022], [-.0062, .004], [0, .0005], [.0052, .003], [.0052, .022]].map(([h, d]) => [x, y + h, z + d]) })
  soup.grid(rows.map(q => [...q, q[0]].reverse())); car.put("pintura", soup)
}
badge(car, [0, .677, face(.677) - .002], -1, .046)

/* ---------- lanternas ---------- */
const lampPath = [...lampBrow, ...dense([[sOut, LAMP.high], [sOut, LAMP.low], [sIn(.530), LAMP.low]], .012).slice(1, -1)]
// Pedaço do contorno de um lado de uma reta: `keep(q)` é positivo do lado que fica.
const clip = (ring, keep) => ring.flatMap((a, i) => {
  const b = ring[(i + 1) % ring.length], [da, db] = [keep(a), keep(b)], out = da >= 0 ? [a] : []
  if (da * db < 0) { const t = da / (da - db); out.push([lerp(a[0], b[0], t), lerp(a[1], b[1], t)]) }
  return out
})
// Ponto colado no vizinho faz a malha explodir.
const tidy = ring => dense([...ring, ring[0]], .012).slice(0, -1).filter((p, i, all) => { const q = all[(i + 1) % all.length]; return Math.hypot(p[0] - q[0], p[1] - q[1]) > .003 })
const REDS = .818, MID = .888, CUT = lerp(sIn(.530), sOut, .46)
twin("preto", mesh => skin.panel(mesh, { from: tail, outline: wrapped(tail, lampPath, .1), gap: 0, bevel: 0, sink: .020, depth: -.017, step: .04 }))
const cell = (name, ...cuts) => twin(name, mesh => skin.panel(mesh, { from: tail, outline: wrapped(tail, tidy(cuts.reduce(clip, lampPath)), .1), gap: .003, bevel: .002, depth: .014, sink: -.001, step: .03 }))
cell("lanterna", q => q[1] - MID)
cell("brake", q => q[1] - REDS, q => MID - q[1])
cell("pisca", q => REDS - q[1], q => q[0] - CUT)
cell("lanternaBranca", q => REDS - q[1], q => CUT - q[0])

/* ---------- miudezas ---------- */
twin("trim", mesh => skin.moulding(mesh, above(span(30, glassTop[0][2] + .010, GATE - .004).map(z => [DRIP(z) - .005, z]), .05), [[-.004, -.008], [.002, -.007], [.0035, 0], [.002, .007], [-.004, .008]], { up: [1, .2, 0] }))
// Borrachão da lateral, de uma roda à outra, cortado nas portas.
const RUB = z => lerp(.606, .637, clamp((z + 1.04) / 2.14)), [rubFrom, rubTo] = [f + reach(.60) + .022, r - .150]
for (const [a, b] of [[rubFrom, DOOR - .006], [DOOR + .006, .4300 - .005], [.4300 + .005, rubTo]]) {
  twin("plasticoEscuro", mesh => skin.moulding(mesh, side(span(Math.ceil((b - a) / .04), a, b).map(z => [z, RUB(z)]), 1), [[-.003, -.020], [.006, -.0175], [.010, -.010], [.0115, 0], [.010, .010], [.006, .0175], [-.003, .020]]))
}
twin("preto", mesh => skin.panel(mesh, { from: "side", outline: catchLine, gap: .001, bevel: 0, sink: .022, depth: -.021 }))
twin("preto", mesh => {
  const row = z => { const p = side([[z, .782], [z + 1e-4, .782]], 1)[0]; return [p[0] - .002, .780 + (z - .26) * .03, z] }
  mesh.join(new Mesh()); return new Soup().join(tube(span(10, .180, .352).map(row), t => .0135 - .003 * Math.abs(2 * t - 1) ** 6, 12))
})
mirror(car, { at: [.880, .965, -.640], size: [.098, .062, .050], root: [.745, .945, -.655], material: "pintura", square: 2.7 })
const lay = path => path.map(([x, z]) => above([[x, z], [x, z + 1e-4]], 1)[0])
wiper(car, skin, lay, { from: [-.62, -.815], to: [-.10, -.925], pivot: [-.10, -1.005] })
wiper(car, skin, lay, { from: [.02, -.930], to: [.53, -.845], pivot: [.45, -.950] })
car.put("preto", roundedBox([.052, .024, .010], .006).place(([x, y, z]) => [x, .680 + y, back(.680) + .002 + z]))
car.put("friso", lathe([[.008, 0], [.007, .003], [0, .003]], 16).place(([x, y, z]) => [x, .680 + y, back(.680) + .007 + z]))
badge(car, [0, .835, back(.835) + .001], 1, .046)
// Antena no meio do teto, atrás.
{ const p = above([[0, 1.02], [0, 1.0201]], 1)[0]; car.put("preto_Aerial", tube([p, [0, p[1] + .20, p[2] + .13], [0, p[1] + .36, p[2] + .25]], t => lerp(.0035, .0016, t), 6)); car.put("preto_Aerial", lathe([[.016, -.004], [.014, .006], [.006, .012], [0, .012]], 16).place(([x, y, z]) => [p[0] + x, p[1] + z, p[2] - y])) }
plate(car, "PlateFront", { at: [0, .488, chinLine(.488) - .006], end: -1, tilt: .04 })
plate(car, "PlateRear", { at: [0, .508, heelLine(.508) + .006], end: 1 })
car.put("cromado_Pipe", tube([[-.43, .226, 1.45], [-.43, .223, 1.64], [-.43, .218, 1.775]], .019, 16))
car.points.Pipe = [-.43, .218, 1.775]

/* ---------- rodas ---------- */
wheels(car, (put, size) => {
  const width = .170, bead = .174, w = seat(width)
  tyre(put, { r: size, rim: bead, width })
  brake(put, { rim: bead })
  put("aroAco", barrel(bead, w - .002))
  // Calota de plástico prata: nove janelas e o miolo liso.
  const holes = range(9, i => {
    const a = (i + .5) / 9 * Math.PI * 2
    return corners([[.092, -.011, .008], [.140, -.021, .010], [.140, .021, .010], [.092, .011, .008]], .009, 4).map(([p, q]) => [Math.cos(a) * p - Math.sin(a) * q, Math.sin(a) * p + Math.cos(a) * q])
  })
  const rise = (x, y) => { const d = Math.hypot(x, y); return w - .012 + .012 * smooth((.150 - d) / .050) - .007 * smooth((.052 - d) / .010) + .004 * smooth((.170 - d) / .008) }
  put("aroLiga", stamped({ outline: ring(.172, 80), holes, seeds: [.166, .160, .154, .148, .084, .072, .058, .052, .046, .040].flatMap(d => ring(d, Math.round(d * 420))), rise, depth: .012, step: .022, turn: 14 }))
  put("friso", lathe([[.032, w - .010], [.031, w - .004], [.026, w - .002], [0, w - .0015]], 28))
})

/* ---------- escuro por trás ---------- */
const wells = AXLES.map(w => ({ z: w.z, y: HUB, r: ARCH, deep: .47, low: .21 }))
lining(car, skin, { from: -1.92, to: 1.68, floor: .235, inset: .03, wells, open: [{ from: nose, outline: head }] })
for (const w of wells) well(car, skin, w)

car.tell({
  wide: .823, rim: bead2(), tyre: .170, hood: [-.30, 1.25, -.90], exit: [-.84, .15, .72], covered: ["_PlateF"],
  surface: { defogger: [1.02, 1.28, .44, .034], seats: [.33, 1.06, .32, 1.10], far_window: [.92, 1.31, -.70, 1.34], far_post: [.34, .46], sheet: [-2.05, 3.90] },
  optics: { split: 9, bulb: [.535, .678, .050], blinker_bulb: [9, 9] },
})
function bead2() { return .174 }

// Linhas que o interior e as peças da oficina também seguem.
module.exports = {
  skin, chin, heel, car, screen, spine, onScreen, onHatch, side, above, loop, chain, behind, back, stern,
  lines: { glassSide, glassTop, glassFoot, roofLine, roofRear, gateSide, shieldPane, lidPane, doorGlass, rearPane, doorTop },
}
if (require.main === module) car.save(process.argv[2] ?? path.resolve(__dirname, "../../../generated/lab"))
