// Folga Galope GTI Turbo: o hatch de quatro portas de 2002. Coluna de trás larga e deitada,
// teto num arco só, farol de ovo com dois refletores redondos, grade estreita de três réguas
// na cor do carro, para-choque liso e lanterna alta na esquina. Medidas e fotos de
// referência no README. Metros, +X à direita, +Y para cima, frente em -Z.

const path = require("node:path")
const { clamp, smooth, lerp, add, scale, range, span, Soup, lathe, tube } = require("../hatch-v3/shapes.cjs")
const { Skin, Mesh, curve, rounded, welded, view, around, dense, flow, glide, corners, rails, flipped } = require("./skin.cjs")
const { Car, sheet, lining, well, wheels, stamped, ring, seat, tyre, brake, barrel, nested, bowl, wiper, plate, mirror } = require("./details.cjs")
const { badge } = require("./folga.cjs")

const WHEELS = sheet("galope")
const AXLES = [WHEELS.front, WHEELS.rear], HUB = WHEELS.front.r
const ARCH = .368, SILL = .297, FOOT = .205, DOOR = -.826

/* ---------- volume ---------- */
const plan = curve([[-2.12, .590], [-2.0, .668], [-1.9, .724], [-1.8, .764], [-1.7, .794], [-1.6, .817], [-1.5, .834], [-1.4, .845], [-1.2555, .854], [-.85, .856], [0, .858], [.90, .857], [1.2555, .852], [1.40, .842], [1.50, .830], [1.60, .812], [1.70, .788], [1.80, .752], [1.90, .695], [2.0, .62]])
// Quanto o lado foge da vertical: cheio até o meio da porta, ombro redondo e vidro deitado.
const over = curve([[.60, 0], [.70, -.0015], [.745, -.0055], [.79, -.0125], [.83, -.0225], [.874, -.0370], [.905, -.0500], [.95, -.0670], [1.0, -.0850], [1.05, -.1030], [1.10, -.1230], [1.143, -.1425], [1.186, -.1630], [1.229, -.1850], [1.273, -.2090], [1.316, -.2330], [1.359, -.2600], [1.402, -.2910], [1.46, -.345]])
const below = curve([[.17, -.060], [.205, -.046], [.24, -.032], [.27, -.022], [.297, -.0165], [.36, -.0095], [.45, -.0035], [.58, 0]])
// Aba das rodas: um alargamento curto, com a dobra em volta da caixa.
const flare = (y, z) => .0125 * Math.max(...AXLES.map(w => smooth((.462 - Math.hypot(z - w.z, Math.max(y - HUB, 0))) / .052)))
const crease = curve([[-2.1, .610], [-1.90, .640], [-1.70, .662], [-1.4, .675], [-.80, .675], [1.6, .675]])
const rim2 = curve([[-2.12, .600], [-2.0, .665], [-1.90, .712], [-1.83, .7405], [-1.70, .785], [-1.593, .8165], [-1.397, .864], [-1.2, .8985], [-1.04, .922], [-.90, .945], [-.80, .964], [-.6, 1.0]])
const seam = curve([[-2.12, .55], [-1.95, .630], [-1.83, .672], [-1.70, .697], [-1.60, .708], [-1.40, .720], [-1.20, .727], [-1.0, .733], [-.80, .739], [-.6, .745]])
const spine = curve([[-2.10, .640], [-2.050, .680], [-2.010, .713], [-1.965, .740], [-1.91, .766], [-1.85, .788], [-1.75, .818], [-1.64, .850], [-1.52, .8795], [-1.397, .9055], [-1.30, .9255], [-1.20, .9440], [-1.10, .9570], [-1.0, .9665], [-.8, .985]])
const flank = (y, z) => {
  const s = crease(z), h = rim2(z), wide = plan(z) + flare(y, z), low = y < .60 ? below(y) : 0
  const cabin = wide + low + over(y) - .020 * smooth((z - .60) / 1.0) * smooth((y - .92) / .40)
  if (z > -.72) return cabin
  const front = wide + low - (wide - seam(z)) * clamp((y - s + .01) / (h - s + .01), 0, 1.7) ** 2.1
  return lerp(front, cabin, smooth((z + .95) / .23))
}
// Dois vincos no capô, da ponta da grade até o limpador: o meio é mais alto.
const fold = z => lerp(.392, .490, clamp((z + 1.95) / .90))
const hood = (x, z) => {
  const top = spine(z), fall = top - rim2(z), t = x / seam(z)
  return top - (fall - .009) * t ** 2.5 - .009 * smooth((x - fold(z) + .016) / .042)
}
// Acima da grade ela continua quase em pé, sempre na frente do capô: se recuar, corta um degrau nele.
const face = curve([[.2, -1.95], [.45, -2.050], [.56, -2.0665], [.602, -2.0655], [.63, -2.0590], [.66, -2.0470], [.69, -2.0260], [.713, -2.0060], [.74, -1.992], [.78, -1.972], [.85, -1.935], [1.1, -1.80]])
const bow = curve([[0, 0], [.20, .008], [.34, .025], [.40, .038], [.50, .063], [.60, .098], [.67, .134], [.71, .164], [.75, .210], [.79, .285], [.83, .42]])
const back = curve([[.2, 1.800], [.45, 1.880], [.60, 1.913], [.70, 1.9205], [.80, 1.9205], [.87, 1.9160], [.915, 1.9040], [.95, 1.8890], [1.0, 1.8600], [1.05, 1.8210], [1.10, 1.7810], [1.20, 1.6980], [1.30, 1.6130], [1.34, 1.5790], [1.375, 1.5560], [1.40, 1.5460], [1.47, 1.525]])
const stern = curve([[0, 0], [.20, .004], [.40, .018], [.52, .036], [.60, .058], [.66, .086], [.70, .112], [.74, .152], [.78, .218], [.82, .330], [.86, .52]])
const ridge = curve([[-.9, 1.03], [-.5, 1.278], [-.40, 1.328], [-.33, 1.3585], [-.25, 1.3800], [-.15, 1.3985], [0, 1.4155], [.20, 1.4300], [.40, 1.4375], [.55, 1.4395], [.80, 1.4360], [1.0, 1.4285], [1.20, 1.4175], [1.40, 1.4030], [1.50, 1.3945], [1.6, 1.385]])
const roof = (x, z) => ridge(z) - .030 * (x / .5) ** 2.6
const screen = (x, y) => -.995 + (y - .955) * 1.662 + lerp(.160, .108, clamp((y - .955) / .385)) * (Math.min(x, .74) / .72) ** 2.2 - .020 * Math.sin(Math.PI * clamp((y - .955) / .385))

const skin = new Skin((x, y, z) => {
  const front = rounded(y - hood(x, z), Math.max(face(y) + bow(x) - z, z + .4), .030)
  const cabin = rounded(y - roof(x, z), Math.max(screen(x, Math.max(y, .78)) - z, z - back(y) + stern(x)), .016)
  const r = lerp(lerp(.022, .036, smooth((Math.abs(z) - 1.55) / .20)), .040, smooth((y - 1.0) / .12))
  return rounded(rounded(x - flank(y, z), welded(front, cabin, .012), r), .190 - y, .014)
})

// Para-choques: nascem rentes à lata embaixo do farol e da lanterna, e engordam para baixo.
const LID = .612, LAMPFOOT = .660, CHIN = .602
const chinLine = curve([[.15, -1.985], [.185, -2.020], [.24, -2.058], [.285, -2.078], [.35, -2.092], [.40, -2.1000], [.46, -2.1085], [.50, -2.1140], [.525, -2.1165], [.545, -2.1130], [.565, -2.1010], [.585, -2.0830], [.602, -2.0685], [.64, -2.055]])
const heelLine = curve([[.17, 1.920], [.215, 1.958], [.26, 1.978], [.30, 1.990], [.355, 2.003], [.42, 2.017], [.50, 2.028], [.56, 2.0325], [.590, 2.0285], [.606, 2.014], [.620, 1.990], [.640, 1.953], [.655, 1.930], [.668, 1.920], [.72, 1.915]])
const chinBow = curve([[0, 0], [.20, .006], [.40, .030], [.50, .052], [.60, .087], [.68, .134], [.74, .188], [.79, .262], [.83, .370], [.865, .58]])
const heelBow = curve([[0, 0], [.20, .003], [.40, .016], [.52, .031], [.60, .050], [.68, .084], [.74, .134], [.79, .212], [.83, .330], [.865, .56]])
const chinSide = curve([[-2.12, .640], [-2.0, .716], [-1.9, .768], [-1.8, .804], [-1.7, .829], [-1.6, .844], [-1.5, .851], [-1.3, .855], [-1.1, .855]])
const heelSide = curve([[1.1, .855], [1.35, .854], [1.5, .848], [1.6, .838], [1.7, .822], [1.8, .796], [1.9, .756], [2.0, .695], [2.1, .61]])
const tuck = curve([[.15, .080], [.185, .060], [.24, .034], [.285, .020], [.35, .010], [.42, .004], [.52, 0], [.62, 0]])
const chin = new Skin((x, y, z) => {
  const k = smooth((CHIN - y) / .045)
  return rounded(rounded(x - lerp(plan(z), chinSide(z), k) - flare(y, z) + tuck(y), chinLine(y) + lerp(bow(x), chinBow(x), k) - z, .045), Math.max(y - CHIN - .006, .150 - y), .008)
})
const heel = new Skin((x, y, z) => {
  const k = smooth((LAMPFOOT - y) / .045)
  return rounded(rounded(x - lerp(plan(z), heelSide(z), k) - flare(y, z) + tuck(y), z - heelLine(y) + lerp(stern(x), heelBow(x), k), .045), Math.max(y - LAMPFOOT - .008, .175 - y), .008)
})

const car = new Car("galope", WHEELS)

/* ---------- linhas de corte ---------- */
const nose = around({ end: -1, straight: .420, pivot: -1.730, turn: .30 })
const tail = around({ end: 1, straight: .540, pivot: 1.640, turn: .24 })
const foreside = view([-1, -.6, .5]), hindside = view([-1, -.50, -.45]), bonnet = view([-.25, -1, .55]), gate = view([-.42, -.50, -1])
const side = (path, step) => skin.trace("side", path, step)
const above = (path, step) => skin.trace("top", path, step)
const behind = path => path.map(([x, y]) => [x, y, back(y) - stern(Math.abs(x))])
const onHatch = (path, step = .014) => skin.drape("hatch", behind(dense(path, step)))
// O farol entra na curva do capô, e ali quem diz o fundo é a pele, e não a curva da cara.
const facing = (x, y) => skin.hit([Math.abs(x), y, -3], [0, 0, 1], 2)?.[2] ?? face(y) + bow(Math.abs(x))
const guess = { [-1]: facing, 1: (x, y) => back(y) - stern(Math.abs(x)) }
// Caminho [s, y] na folha que dá a volta na ponta, e continua pela esquina até o lado.
const wrapped = (look, path, step = .012) => dense(path, step).map(q => skin.at(look, q))
const spot = (look, z, y) => look.flat(side([[z, y], [z + 1e-4, y]], 1)[0])[0]
const rev = path => [...path].reverse(), last = path => path[path.length - 1]
const tidied = path => path.filter((p, i, all) => { const q = all[(i + 1) % all.length]; return Math.hypot(...p.map((v, k) => v - q[k])) > 1e-4 })
const loop = path => tidied([...path, ...rev(flipped(path))])
const chain = (...parts) => parts.flatMap((p, i) => i ? p.slice(1) : p)
// A boca da caixa é um arco em cima do cubo e desce reta dali para baixo.
const reach = y => y <= HUB ? ARCH : Math.sqrt(ARCH ** 2 - (y - HUB) ** 2)
// Da altura `from`, atrás da roda, por cima dela, até `to`, na frente.
const mouth = (w, from, to) => {
  const tilt = y => Math.asin(clamp((y - HUB) / ARCH, 0, 1)), [a, b] = [tilt(from), Math.PI - tilt(to)], n = Math.max(3, Math.round((b - a) * ARCH / .024))
  const bend = span(n, a, b).map(t => [w.z + ARCH * Math.cos(t), HUB + ARCH * Math.sin(t)])
  return side([...from < HUB ? [[w.z + ARCH, from]] : [], ...bend, ...to < HUB ? [[w.z - ARCH, to]] : []], .05)
}
const [f, r] = [WHEELS.front.z, WHEELS.rear.z]
const centre = (a, b, look, n) => { const eye = view(look), [u, v] = [a, b].map(eye.flat); return span(n, 0, 1).map(t => skin.at(eye, [0, lerp(u[1], v[1], t)])).map(p => [0, p[1], p[2]]) }
const at = (look, end) => (x, y) => look.flat([x, y, guess[end](x, y)])[0]
const sNose = at(nose, -1), sTail = at(tail, 1)

// Farol: um ovo deitado, de pé reto, que encosta no para-choque. A ponta de fora dobra a esquina.
const LIP = .7055, eyeAt = (x, y) => [sNose(x, y), y]
const eyeTop = glide([eyeAt(.442, CHIN), eyeAt(.416, .610), eyeAt(.403, .632), eyeAt(.400, .662), eyeAt(.409, .692), eyeAt(.436, .7125), eyeAt(.500, .7285), eyeAt(.570, .7400), eyeAt(.625, .7450), eyeAt(.672, .7395)], .010)
const eyeEnd = glide([eyeAt(.672, .7395), eyeAt(.694, .7270), eyeAt(.710, .7030), eyeAt(.7175, .6680), eyeAt(.7150, .6350), eyeAt(.7040, .6120), eyeAt(.690, CHIN)], .010)
const eyeFoot = [last(eyeEnd), eyeTop[0]]
const lipAt = eyeTop.findIndex(([, y]) => y >= LIP)

// Capô: da grade, por cima dos faróis, e pela linha do lado até o para-brisa.
const lip = wrapped(nose, chain([[0, LIP], [eyeTop[lipAt][0], LIP]], eyeTop.slice(lipAt)), .012)
const hoodCorner = last(lip)
const hoodSide = above(flow([[hoodCorner[0], hoodCorner[2]], [.6895, -1.70], [.7045, -1.58], [.7185, -1.38], [.7265, -1.18], [.733, -.965]]))
const onScreen = path => skin.drape("screen", dense(path, .012).map(([x, y]) => [x, y, screen(Math.abs(x), y)]))
const glassSide = onScreen(flow([[.738, .962], [.704, 1.035], [.660, 1.125], [.610, 1.222], [.556, 1.318]]))
const glassTop = onScreen(flow([[.556, 1.318], [.42, 1.335], [.25, 1.3455], [0, 1.3500]]))
const glassFoot = onScreen(flow([[0, .9780], [.30, .9755], [.56, .9695], [.738, .962]]))
const hinge = glassSide[0]
const hoodRear = above(flow([[.733, -.965], [.690, -.988], [.56, -1.028], [.32, -1.066], [0, -1.081]]))
const hoodMiddle = centre(last(hoodRear), lip[0], [0, -1, .7], 90)

// Portas: a moldura do vidro vai junto, até a calha.
// Em cima ela corre colada na coluna, dois dedos atrás do para-brisa.
const raked = y => screen(flank(y, -.5), y) + .027
const shut = side(flow([[raked(.972), .972], [-.806, .915], [-.832, .830], [-.842, .740], [-.846, .640], [-.845, .520], [-.838, .400], [DOOR, SILL]]))
const jamb = [[.2470, SILL], [.2340, .400], [.2210, .500], [.2140, .600], [.2130, .700], [.2180, .790], [.2340, .890], [.2590, 1.020], [.2880, 1.180], [.3130, 1.320], [.3260, 1.3930]]
const post = side(flow(jamb)), postAt = curve(jamb.map(([z, y]) => [y, z]))
const doorFoot = side([[DOOR, SILL], [.2470, SILL]]), rearFoot = side([[.2470, SILL], [.7750, SILL]])
const doorTop = side(flow([[.3260, 1.3930], [.16, 1.3860], [.02, 1.3740], [-.10, 1.3530], [-.19, 1.3270], ...[1.285, 1.235, 1.180, 1.125, 1.070, 1.020, .972].map(y => [raked(y), y])]))
const rearShut = side(flow([[.7750, SILL], [.8070, .400], [.8420, .505], [.8880, .604], [.9440, .674], [1.0050, .735], [1.1000, .800], [1.1900, .868], [1.2450, .922], [1.2610, .962], [1.2560, 1.005], [1.2350, 1.070], [1.1930, 1.148], [1.1420, 1.232], [1.0820, 1.322], [1.0380, 1.3800]]))
const rearTop = side(flow([[1.0380, 1.3800], [.90, 1.3925], [.70, 1.3975], [.50, 1.3975], [.3260, 1.3930]]))
const opening = (path, step = .014) => side(dense(path, step))
const doorHole = opening(glide([[-.744, .878], [-.764, .896], [-.752, .930], [-.700, .982], [-.620, 1.044], [-.520, 1.114], [-.420, 1.184], [-.320, 1.244], [-.220, 1.290], [-.110, 1.322], [.020, 1.3420], [.160, 1.3520], [.252, 1.3550], [.2680, 1.3470], [.2690, 1.3280], [.2410, 1.205], [.2060, 1.040], [.1790, .925], [.1640, .909], [0, .8985], [-.35, .885], [-.70, .8715]], .012, true), .1)
const doorGlass = opening(corners([[-.535, .893, .006], [-.35, .8995, .20], [.1560, .9240, .010], [.2500, 1.3390, .014], [.150, 1.3360, .30], [.02, 1.3260, .20], [-.110, 1.3060, .20], [-.215, 1.2740, .20], [-.315, 1.2290, .20], [-.415, 1.1690, .20], [-.525, 1.0930, .006]], .02), .014)
const sail = opening(corners([[-.742, .886, .012], [-.560, .892, .006], [-.550, 1.0760, .008], [-.620, 1.0270, .10], [-.744, .9200, .018]], .006))
const rearHole = opening(glide([[.300, .9230], [.318, .9180], [.45, .9215], [.70, .9310], [.95, .9410], [1.12, .9490], [1.185, .9560], [1.208, .9740], [1.207, 1.010], [1.190, 1.060], [1.150, 1.136], [1.100, 1.222], [1.056, 1.302], [1.034, 1.3340], [1.000, 1.3490], [.90, 1.3560], [.70, 1.3600], [.50, 1.3600], [.378, 1.3570], [.360, 1.3470], [.354, 1.3200], [.330, 1.180], [.306, 1.020], [.2960, .940]], .012, true), .1)
const rearGlass = opening(corners([[.3180, .9370, .010], [.55, .9440, .3], [.9250, .9590, .006], [.9440, 1.3390, .008], [.75, 1.3440, .5], [.50, 1.3440, .4], [.3740, 1.3410, .014]], .02), .014)
const rearVent = opening(corners([[.9500, .9600, .006], [1.1860, .9710, .022], [1.1900, 1.0100, .05], [1.1340, 1.1320, .08], [1.0400, 1.3000, .05], [1.0180, 1.3290, .020], [.9690, 1.3370, .008]], .006), .014)

const DRIP = z => lerp(.548, .524, clamp((z + .25) / 1.65)), GATE = 1.4035
const roofLine = above(span(36, glassTop[0][2] + .004, GATE).map(z => [DRIP(z), z]), .05)
const pillarTop = [glassTop[0], roofLine[0]]
const roofRear = above(flow([[DRIP(GATE), GATE], [.40, GATE + .012], [.2, GATE + .018], [0, GATE + .020]]))
// Lanterna alta: dobra a esquina e avança no lado com um corte deitado. A tampa contorna o
// lado de dentro dela e o para-choque nasce no pé.
const lampOn = (z, y) => [spot(tail, z, y), y], lampIn = (x, y) => [sTail(x, y), y]
const gateSide = chain([last(roofLine)], side(flow([[1.4300, 1.358], [1.4560, 1.318], [1.5060, 1.240], [1.5570, 1.163], [1.6080, 1.084], [1.6590, .998], [1.7000, .929]])))
const lampBrow = glide([lampOn(1.7000, .929), lampOn(1.75, .9275), lampIn(.660, .9235), lampIn(.600, .9185), lampIn(.566, .9050), lampIn(.550, .8800)], .010)
const lampInner = glide([lampIn(.550, .8800), lampIn(.540, .8300), lampIn(.531, .7700), lampIn(.522, .7120), lampIn(.513, LAMPFOOT)], .010)
const lampFore = glide([lampOn(1.7000, .929), lampOn(1.6900, .876), lampOn(1.6720, .824), lampOn(1.6440, .778), lampOn(1.6100, .732), lampOn(1.5830, .692), lampOn(1.5640, LAMPFOOT)], .010)
const lampFoot = dense([last(lampFore), last(lampInner)], .012)
// A emenda do para-choque desce da lanterna até a caixa da roda.
const CUT = .604, slant = side(flow([[1.5640, LAMPFOOT], [1.5350, .640], [r + reach(CUT), CUT]]))

/* ---------- vincos ---------- */
// Fileiras deitadas onde o lado vira: sem elas o reflexo do horizonte sai picado.
const bands = [.56, .60, .635, .665, .690, .715, .74, .765, .79, .815, .84, .862]
const shoulder = (from, to, high = 2) => bands.filter(y => y < high).flatMap(y => side(span(Math.ceil((to - from) / .024), from, to).map(z => [z, y]), 1))
const nearLamp = [-.30, -.16, -.05, .05, .15, .25, .35, .46, .57, .68, .79, .90].flatMap(t => side(span(46, -1.80, -.88).map(z => [z, lerp(crease(z), rim2(z), t)]), 1))
const foldSeeds = skin.trace("top", rails(span(40, -1.93, -1.06).map(z => [fold(z) + .005, z]), [-.030, -.018, -.007, .004, .015, .028], .016), 1)
// Dobra da aba, em volta de cada roda.
const lips = (w, from, to) => [.400, .414, .428, .442, .456, .470].flatMap(d => { const n = Math.round(d * (to - from) / .022); return side(span(n, from, to).map(a => [w.z + d * Math.cos(a), HUB + d * Math.sin(a)]), 1) })

/* ---------- chapa ---------- */
const PAINT = { gap: .0045, bevel: .0022, depth: .014 }
const paint = car.mesh("pintura")
const twin = (name, draw) => car.pair(name, draw)
twin("pintura", mesh => skin.panel(mesh, { ...PAINT, from: bonnet, halved: true, outline: tidied(chain(lip, hoodSide, hoodRear, hoodMiddle)), seeds: foldSeeds, step: .05, most: 9000 }))

// Para-lama: contorna a ponta do farol, segue a linha do capô e fecha na porta.
const cowl = [last(hoodSide), ...skin.drape(foreside, [scale(add(last(hoodSide), hinge), .5)]), hinge]
const outerEye = wrapped(nose, eyeEnd, .1)
const fender = tidied(chain(rev(hoodSide), [hoodSide[0], ...outerEye], wrapped(nose, [last(eyeEnd), [spot(nose, -1.75, CHIN), CHIN]]), side([[-1.75, CHIN], [f - reach(CHIN), CHIN]]), rev(mouth(WHEELS.front, SILL, CHIN)), side([[f + ARCH, SILL], [DOOR, SILL]]), rev(shut), [shut[0], hinge], rev(cowl)))
twin("pintura", mesh => skin.panel(mesh, { ...PAINT, from: foreside, outline: fender, seeds: [...nearLamp, ...lips(WHEELS.front, .30, 2.30)], most: 12000 }))

// Maçaneta: barra na cor do carro atravessada numa concha redonda.
const CUPS = [[.066, .798], [.968, .842]]
const cup = CUPS.map(([z, y]) => side(ring(1, 40).map(([a, b]) => [z + a * .050, y + b * .0435]), 1))
const frontDoor = chain(rev(shut), rev(doorTop), rev(post), rev(doorFoot)).slice(0, -1)
const rearDoor = chain(rearFoot, rearShut, rearTop, rev(post)).slice(0, -1)
twin("pintura", mesh => skin.panel(mesh, { ...PAINT, from: "roofside", outline: frontDoor, holes: [doorHole, cup[0]], seeds: shoulder(-.82, .19), most: 9000 }))
twin("pintura", mesh => skin.panel(mesh, { ...PAINT, from: "roofside", outline: rearDoor, holes: [rearHole, cup[1]], seeds: [...shoulder(.25, .74), ...shoulder(.75, 1.05).filter(p => p[1] > .79)], most: 9000 }))

// Lateral: colunas, beirada do teto, para-lama de trás e soleira, numa chapa só.
const cap = side(ring(.064, 36, [1.440, .842]))
const quarter = tidied(chain(glassSide, pillarTop, roofLine, gateSide, wrapped(tail, lampFore, .1), [wrapped(tail, [last(lampFore), last(lampFore).map((v, i) => i ? v : v + 1e-4)], 1)[0], ...slant.slice(1)], mouth(WHEELS.rear, CUT, FOOT),
  side([[r - ARCH, FOOT], [f + ARCH, FOOT]]), side([[f + ARCH, FOOT], [f + ARCH, SILL]]), side([[f + ARCH, SILL], [DOOR, SILL]]), doorFoot, rearFoot, rearShut, rearTop, doorTop, [last(doorTop), hinge]))
const wrapBack = [.68, .71, .74, .77, .80, .83, .86, .89].flatMap(y => side(span(12, 1.36, 1.66).map(z => [z, y]), 1).filter(p => p[2] < lerp(1.545, 1.67, (y - .66) / .25)))
const shell = holes => skin.panel(new Mesh(), { ...PAINT, from: hindside, outline: quarter, holes, most: 16000, seeds: [...lips(WHEELS.rear, .72, 2.25).filter(p => p[1] > .63), ...wrapBack, ...side(span(60, -.86, .86).map(z => [z, .268]), 1)] })
car.put("pintura", shell([cap])).put("pintura", shell([]).mirrored())
car.put("pintura", skin.panel(new Mesh(), { ...PAINT, from: "side", outline: cap, gap: .003 }))

const roofFront = above(flow([[0, last(glassTop)[2] + .008], [.3, glassTop[Math.floor(glassTop.length * .5)][2] + .014], [DRIP(-.2) - .010, glassTop[0][2] + .008]]))
skin.panel(paint, { ...PAINT, from: "top", outline: loop(chain(roofFront, above(span(36, glassTop[0][2] + .008, GATE - .004).map(z => [DRIP(z) - .010, z]), .05), above([[DRIP(GATE - .004) - .010, GATE - .004], [DRIP(GATE), GATE]], .02), roofRear)), step: .08 })

// Tampa: moldura pintada em volta do vidro, e chapa lisa até o para-choque.
const PANE = [[0, 1.3270], [.26, 1.3235], [.46, 1.3150], [.535, 1.3050], [.566, 1.2780], [.600, 1.2050], [.636, 1.1150], [.664, 1.0350], [.676, .9960], [.662, .9800], [.56, .9755], [.30, .9730], [0, .9720]]
const lidGlass = onHatch(glide(PANE, .012), .1)
const lidFoot = wrapped(tail, [[sTail(.498, LID), LID], [0, LID]])
// Trinco: um furo atravessado no meio da chapa, metade em cada lado. [meia largura, y, meia altura].
const PULL = [.056, .694, .0165]
const pullHalf = skin.drape("rear", behind(dense(corners([[0, PULL[1] - PULL[2]], [PULL[0], PULL[1] - PULL[2], .010], [PULL[0], PULL[1] + PULL[2], .010], [0, PULL[1] + PULL[2]]], .006).slice(0, -1), .010)))
const gateHalf = tidied(chain(rev(roofRear), gateSide, wrapped(tail, lampBrow, .1), wrapped(tail, lampInner, .1), wrapped(tail, flow([last(lampInner), lampIn(.507, .632), lampIn(.498, LID)])), lidFoot,
  centre(last(lidFoot), [0, PULL[1] - PULL[2], 0], [0, 0, -1], 4), pullHalf, centre([0, PULL[1] + PULL[2], 0], last(lidGlass), [0, 0, -1], 20), rev(lidGlass), centre(lidGlass[0], last(roofRear), [0, -1, -.5], 12)))
const sheen = [.66, .70, .74, .78, .82, .85, .875, .895, .912, .926, .940, .955].flatMap(y => skin.drape("rear", behind(dense([[.02, y], [Math.min(.505 + Math.max(0, y - .88) * 2.2, .64), y]], .030))))
// Em cima, a dobra do teto para a tampa é curta: sem fileiras nela o reflexo sai ondulado.
const across = far => span(Math.round(far / .022), .012, far)
const brow = [...[1.445, 1.468, 1.490, 1.508, 1.522, 1.534, 1.544].flatMap(z => above(across(.488).map(x => [x, z - .012 * (x / .5) ** 2]), 1)), ...[1.338, 1.350, 1.361, 1.371, 1.380].flatMap(y => skin.drape("rear", behind(across(.480).map(x => [x, y - .030 * (x / .5) ** 2.6]))))]
twin("pintura", mesh => skin.panel(mesh, { ...PAINT, from: gate, halved: true, outline: gateHalf, seeds: [...sheen, ...brow], most: 16000 }))

/* ---------- para-choques ---------- */
const chinAt = (x, y) => chinLine(y) + chinBow(Math.abs(x)), heelAt = (x, y) => heelLine(y) - heelBow(Math.abs(x))
const guard = (part, end, w, look, zAt) => {
  const plain = around({ end, ...look })
  const s = (z, y) => plain.flat(part.trace("side", [[z, y], [z + 1e-4, y]], 1)[0])[0]
  const onPlain = (path, step = .014) => dense(path, step).map(q => part.at(plain, q))
  const wheel = y => w.z + end * (reach(y) + .003)
  const rimmed = (from, to) => part.trace("side", span(Math.max(4, Math.ceil(Math.abs(to - from) / .020)), from, to).map(y => [wheel(y), y]), 1)
  const u = (x, y) => plain.flat([x, y, zAt(x, y)])[0]
  const edge = y => plain.flat(rimmed(y, y + 1e-3)[0])[0]
  const front = (path, step) => onPlain(path.map(([x, y]) => [u(x, y), y]), step)
  return { plain, s, onPlain, rimmed, u, edge, front, lap: y => onPlain([[0, y], [edge(y), y]]) }
}
const fore = guard(chin, -1, WHEELS.front, { straight: .42, pivot: -1.74, turn: .32 }, chinAt)
const aft = guard(heel, 1, WHEELS.rear, { straight: .54, pivot: 1.66, turn: .26 }, heelAt)
const SKIRT = { [-1]: .283, 1: .352 }, KEEL = { [-1]: .182, 1: .2125 }
const rows = (g, list) => { const all = list.flatMap(y => g.onPlain([[0, y], [g.edge(y) - .02, y]], .03)); return [...all, ...flipped(all)] }
// Frente: três bocas embaixo, as duas de fora menores, e a barra preta no pé.
const ROUND = (a, b, low, high, k = .016) => corners([[a, high], [b, high], [b, low], [a, low]], k)
const closed = path => [...path, path[0]]
const inlets = [fore.front(closed(ROUND(-.322, .322, .300, .396)), .014).slice(0, -1), fore.front(closed(corners([[.372, .396, .014], [.668, .396, .030], [.640, .300, .030], [.372, .300, .014]])), .014).slice(0, -1)]
chin.panel(paint, { ...PAINT, from: fore.plain, outline: loop(chain(fore.lap(CHIN), fore.rimmed(CHIN, SKIRT[-1]), rev(fore.lap(SKIRT[-1])))), holes: [inlets[0], inlets[1], flipped(inlets[1])], seeds: rows(fore, [.592, .580, .568, .556, .545, .535, .525, .513, .497, .478, .455, .430]), step: .05, most: 14000 })
chin.panel(car.mesh("plasticoEscuro"), { from: fore.plain, outline: loop(chain(fore.lap(SKIRT[-1]), fore.rimmed(SKIRT[-1], KEEL[-1]), rev(fore.lap(KEEL[-1])))), gap: .002, bevel: .002, depth: .012, sink: .004, step: .05, most: 6000 })
chin.panel(car.mesh("preto"), { from: fore.plain, outline: inlets[0], gap: .001, bevel: .001, sink: .024, depth: -.023, step: .05 })
twin("preto", mesh => chin.panel(mesh, { from: fore.plain, outline: inlets[1], gap: .001, bevel: .001, sink: .024, depth: -.023, step: .05 }))
for (const y of [.332, .364]) for (const [a, b] of [[-.318, .318], [.376, .644], [-.644, -.376]]) {
  const soup = new Soup(), line = span(Math.ceil((b - a) / .03), a, b).map(x => { const z = chinAt(x, y); return [[-.0055, .010], [.0055, .012], [.0055, .026], [-.0055, .026]].map(([h, d]) => [x, y + h, z + d]) })
  soup.grid(line.map(q => [...q, q[0]])); car.put("trim", soup)
}
// Trás: liso, com o rebaixo da placa no meio e o pé preto. Em cima, o degrau embaixo da tampa.
const DISH = aft.front(closed(ROUND(-.305, .305, .412, .574, .022)), .014).slice(0, -1)
const sInner = aft.u(.513, LAMPFOOT)
const heelTop = chain(aft.onPlain([[0, LID], [aft.u(.499, LID), LID]]), aft.onPlain(flow([[aft.u(.499, LID), LID], [aft.u(.506, .634), .634], [sInner, LAMPFOOT]])), aft.onPlain([[sInner, LAMPFOOT], [aft.s(1.5640, LAMPFOOT), LAMPFOOT]]), heel.trace("side", flow([[1.5640, LAMPFOOT], [1.5350, .640], [r + reach(CUT) + .003, CUT]])))
heel.panel(paint, { ...PAINT, from: aft.plain, outline: loop(chain(heelTop, aft.rimmed(CUT, SKIRT[1]), rev(aft.lap(SKIRT[1])))), holes: [DISH], seeds: rows(aft, [.604, .594, .582, .568, .550, .530, .505, .475, .440, .400]), step: .05, most: 14000 })
heel.panel(paint, { from: aft.plain, outline: DISH, gap: .001, bevel: 0, sink: .016, depth: -.015, step: .05 })
heel.panel(car.mesh("plasticoEscuro"), { from: aft.plain, outline: loop(chain(aft.lap(SKIRT[1]), aft.rimmed(SKIRT[1], KEEL[1]), rev(aft.lap(KEEL[1])))), gap: .002, bevel: .002, depth: .012, sink: .004, step: .042, most: 6000 })
{
  const tread = new Soup(), xs = span(36, -.499, .499), rim = x => heelAt(x, LID) - .004, deep = x => back(LID) - stern(Math.abs(x)) - .030
  tread.grid([xs.map(x => [x, LID - .0035, rim(x)]), xs.map(x => [x, LID - .0035, deep(x)])]); car.put("pintura", tread)
  // As bochechas do degrau, embaixo de cada lanterna.
  const cheek = span(10, LID - .004, LAMPFOOT - .002), x = .502
  twin("pintura", () => { const soup = new Soup(); soup.grid(cheek.map(y => [[x, y, back(y) - stern(x) - .030], [x + .004, y, heelLine(y) - lerp(stern(x), heelBow(x), smooth((LAMPFOOT - y) / .045)) - .003]])); return soup })
}
// Friso largo na cor do carro: na frente passa por trás da placa, atrás nasce na beirada dela.
const PAD = (high, out) => [[-.003, -high], [out * .40, -high * .96], [out * .80, -high * .80], [out, -high * .50], [out, high * .50], [out * .80, high * .80], [out * .40, high * .96], [-.003, high]]
const strake = (g, part, y, from, z, out = .0105) => part.moulding(new Mesh(), g.onPlain([[from, y], [g.s(z, y), y]], .03), PAD(.0300, out))
car.put("pintura", strake(fore, chin, .5010, -fore.s(-1.655, .5010), -1.655))
{ const own = strake(aft, heel, .5480, .352, 1.700, .0105); car.put("pintura", own).put("pintura", own.mirrored()) }

/* ---------- vidros ---------- */
const PANEL = { gap: 0, bevel: 0, wall: false }, RUBBER = { gap: .002, bevel: .002, depth: .012 }
const shield = loop(chain(rev(glassTop), rev(glassSide), rev(glassFoot)))
const shieldPane = loop(onScreen(flow([[0, 1.330], [.25, 1.3255], [.42, 1.3150], [.528, 1.2990], [.582, 1.2050], [.632, 1.1080], [.676, 1.0150], [.694, .9790], [.56, .9860], [.30, .9920], [0, .9945]])))
skin.panel(car.mesh("trim"), { ...RUBBER, from: "screen", outline: shield, holes: [shieldPane] })
skin.panel(car.mesh("vidroEscuro"), { ...PANEL, from: "screen", outline: shieldPane, sink: .005 })
const lidPane = loop(onHatch(glide(PANE.map(([x, y]) => [x * .962, lerp(1.150, y, .905)]), .012), .1))
skin.panel(car.mesh("trim"), { ...RUBBER, gap: .003, from: "hatch", outline: loop(lidGlass), holes: [lidPane] })
skin.panel(car.mesh("vidroEscuro"), { ...PANEL, from: "hatch", outline: lidPane, sink: .004 })
twin("trim", mesh => skin.panel(mesh, { ...RUBBER, from: "roofside", outline: doorHole, holes: [doorGlass, sail], sink: .002 }))
twin("trim", mesh => skin.panel(mesh, { ...RUBBER, from: "roofside", outline: rearHole, holes: [rearGlass, rearVent], sink: .002 }))
twin("preto", mesh => skin.panel(mesh, { from: "side", outline: sail, gap: .001, bevel: .001, depth: .006 }))
for (const pane of [doorGlass, rearGlass, rearVent]) twin("vidroEscuro", mesh => skin.panel(mesh, { ...PANEL, from: "side", outline: pane, sink: .006 }))
// Grade preta de água entre o capô e o para-brisa.
const gutter = loop(chain(rev(hoodRear), cowl.slice(1), rev(glassFoot)))
skin.panel(car.mesh("preto"), { from: "top", outline: gutter, gap: .003, bevel: .001, depth: .01, sink: .004 })

/* ---------- faróis e grade ---------- */
const eyeMid = [sNose(.560, .672), .672]
const eyeRing = chain(eyeTop, eyeEnd, dense(eyeFoot, .012)).slice(0, -1)
const head = wrapped(nose, eyeRing, .1)
const shrunk = (a, b) => wrapped(nose, eyeRing.map(([s, y]) => [lerp(eyeMid[0], s, a), lerp(eyeMid[1], y, b)]), .1)
twin("trim", mesh => skin.panel(mesh, { from: nose, outline: head, gap: .0010, bevel: .0025, depth: .012, sink: -.0005, holes: [shrunk(.934, .862)], step: .04 }))
twin("cromado", mesh => skin.panel(mesh, { from: nose, outline: head, gap: .004, bevel: 0, sink: .095, depth: -.092 }))
twin("lens", mesh => skin.panel(mesh, { from: nose, outline: shrunk(.938, .870), gap: 0, bevel: .002, depth: .010, sink: .0010, step: .03 }))
// Aro claro na boca de cada refletor grande: sem ele os dois redondos somem no cromado.
const bezel = ({ at, way, size: [a, b] }) => twin("friso", () => {
  const z = scale(way, 1 / Math.hypot(...way)), x = scale([z[2], 0, -z[0]], 1 / Math.hypot(z[0], z[2])), y = [z[1] * x[2], z[2] * x[0] - z[0] * x[2], -z[1] * x[0]], soup = new Soup()
  soup.grid([[.965, -.004], [.985, .0015], [1.045, .0015], [1.065, -.008]].map(([k, w]) => ring(1, 44).map(([c, s]) => add(at, add(add(scale(x, a * k * c), scale(y, b * k * s)), scale(z, w))))), true)
  return soup
})
// Farol alto e de neblina por dentro, baixo por fora, e entre eles o pisca em cima e a
// lanterna de posição embaixo.
for (const eye of [
  { at: [.472, .6620, -2.00], way: [.10, .02, -1], size: [.0500, .0480], deep: .040 },
  { at: [.617, .6700, -1.93], way: [.26, .02, -1], size: [.0620, .0600], deep: .046 },
  { at: [.5440, .6290, -1.98], way: [.16, 0, -1], size: [.0180, .0180], deep: .016, bulb: .5 },
]) { const set = nested(skin, nose, eye); for (const s of [1, -1]) bowl(car, s, set); if (eye.deep > .02) bezel(set) }
{ const set = nested(skin, nose, { at: [.5420, .7080, -1.96], way: [.16, .05, -1], size: [.0200, .0165], deep: .016 }); for (const s of [1, -1]) bowl(car, s, { ...set, lit: "pisca", bulb: .72 }) }
// Grade: fundo preto e três réguas pintadas de farol a farol, com o emblema por cima.
const NET = .386, frameEnd = tidied([...wrapped(nose, [[sNose(NET, LIP), LIP], [eyeTop[lipAt][0], LIP]]), ...wrapped(nose, rev(eyeTop.slice(0, lipAt)), .1), ...wrapped(nose, [[eyeTop[0][0], CHIN], [sNose(NET, CHIN), CHIN]]), ...wrapped(nose, [[sNose(NET, CHIN), CHIN], [sNose(NET, LIP), LIP]])])
twin("pintura", mesh => skin.panel(mesh, { ...PAINT, from: nose, outline: frameEnd, gap: .003, bevel: .002, step: .03 }))
const slot = wrapped(nose, closed(corners([[-sNose(NET, .65), CHIN], [sNose(NET, .65), CHIN], [sNose(NET, .65), LIP], [-sNose(NET, .65), LIP]], .004))).slice(0, -1)
skin.panel(car.mesh("preto"), { from: nose, outline: slot, gap: 0, bevel: 0, sink: .042, depth: -.040 })
for (const y of [.6225, .6515, .6805]) for (const s of [-1, 1]) skin.moulding(car.mesh("pintura"), wrapped(nose, [[s < 0 ? -sNose(NET, .65) : sNose(.060, .65), y], [s < 0 ? -sNose(.060, .65) : sNose(NET, .65), y]], .02), [[-.034, -.0040], [-.0105, -.0056], [-.0062, -.0046], [-.0050, 0], [-.0066, .0042], [-.0120, .0060], [-.034, .0074]])
// Deita uma peça feita em volta da origem: `lean` positivo joga o alto dela para a frente do carro.
const leaning = (lean, [x0, y0, z0], draw) => {
  const own = new Car("galope", WHEELS), c = Math.cos(lean), s = Math.sin(lean)
  draw(own)
  for (const [name, mesh] of own.groups.get("Body")) {
    const turned = new Mesh().join(mesh)
    for (const [list, at] of [[turned.positions, [x0, y0, z0]], [turned.normals, [0, 0, 0]]]) for (let i = 0; i < list.length; i += 3) {
      const [x, y, z] = [list[i], list[i + 1], list[i + 2]]
      list[i] = at[0] + x; list[i + 1] = at[1] + y * c + z * s; list[i + 2] = at[2] + z * c - y * s
    }
    car.put(name, turned)
  }
}
const CREST = [0, .6620, face(.663) + .006]
leaning(-.40, CREST, own => { badge(own, [0, 0, 0], -1, .0585); own.put("preto", lathe([[.057, -.036], [.057, -.001], [0, -.0005]], 36).place(([x, y, z]) => [x, y, -z])) })
// Anel pintado em volta do emblema: a ponta do capô desce em torno dele.
leaning(-.40, CREST, own => own.put("pintura", lathe([[.0590, -.040], [.0590, .0055], [.0625, .0092], [.0680, .0080], [.0730, .0010], [.0750, -.040]], 56).place(([x, y, z]) => [x, y, -z])))

/* ---------- lanternas ---------- */
const lampPath = chain(rev(lampBrow), lampFore, lampFoot, rev(lampInner)).slice(0, -1)
// Pedaço do contorno de um lado de uma reta: `keep(q)` é positivo do lado que fica.
const clip = (path, keep) => path.flatMap((a, i) => {
  const b = path[(i + 1) % path.length], [da, db] = [keep(a), keep(b)], out = da >= 0 ? [a] : []
  if (da * db < 0) { const t = da / (da - db); out.push([lerp(a[0], b[0], t), lerp(a[1], b[1], t)]) }
  return out
})
const tidy = path => dense(closed(path), .012).slice(0, -1).filter((p, i, all) => { const q = all[(i + 1) % all.length]; return Math.hypot(p[0] - q[0], p[1] - q[1]) > .003 })
twin("preto", mesh => skin.panel(mesh, { from: tail, outline: wrapped(tail, tidy(lampPath), .1), gap: 0, bevel: 0, sink: .022, depth: -.019, step: .04 }))
const cell = (name, cuts, rest = {}) => twin(name, mesh => skin.panel(mesh, { from: tail, outline: wrapped(tail, tidy(cuts.reduce(clip, lampPath)), .1), gap: .0012, bevel: .0015, depth: .014, sink: -.001, step: .03, ...rest }))
// Vermelho em cima e embaixo e, no meio, a faixa fumê larga, com o pisca e a ré em fendas.
const SMOKE = [.738, .854]
cell("lanterna", [q => q[1] - SMOKE[1]])
cell("brake", [q => SMOKE[0] - q[1]])
const eyes = [["pisca", .8200, .655], ["lanternaBranca", .7720, .640]].map(([name, y, far]) => [name, wrapped(tail, closed(corners([[sTail(.575, y), y - .0050], [sTail(far, y), y - .0050], [sTail(far, y), y + .0050], [sTail(.575, y), y + .0050]], .004)), .012).slice(0, -1)])
twin("serigrafia", mesh => skin.panel(mesh, { from: tail, outline: wrapped(tail, tidy([q => q[1] - SMOKE[0], q => SMOKE[1] - q[1]].reduce(clip, lampPath)), .1), holes: eyes.map(e => e[1]), gap: .0012, bevel: .0015, depth: .014, sink: -.001, step: .03 }))
for (const [name, outline] of eyes) twin(name, mesh => skin.panel(mesh, { from: tail, outline, gap: .0005, bevel: .001, depth: .008, sink: .007, step: .03 }))

/* ---------- miudezas ---------- */
twin("trim", mesh => skin.moulding(mesh, above(span(36, glassTop[0][2] + .010, GATE - .006).map(z => [DRIP(z) - .005, z]), .05), [[-.004, -.008], [.002, -.007], [.0035, 0], [.002, .007], [-.004, .008]], { up: [1, .2, 0] }))
// Friso da porta, na cor do carro.
const RUB = z => lerp(.518, .530, clamp((z + .85) / 1.65))
for (const [a, b] of [[-.836, .2120], [.2260, .8350]]) twin("pintura", mesh => skin.moulding(mesh, side(span(Math.ceil((b - a) / .04), a, b).map(z => [z, RUB(z)]), 1), PAD(.0205, .0095)))
cup.forEach((oval, i) => {
  twin("pintura", mesh => skin.panel(mesh, { from: "side", outline: oval, gap: .0005, bevel: 0, sink: .021, depth: -.020, step: .012 }))
  const [z, y] = CUPS[i]
  twin("pintura", mesh => {
    const path = span(16, -1, 1).map(t => { const [p] = side([[z + .014 + t * .088, y + .002], [z + .0141 + t * .088, y + .002]], 1); return add(p, [lerp(.0205, .0015, smooth((Math.abs(t) - .66) / .34)), 0, 0]) })
    return tube(path, t => .0080 + .0052 * (1 - Math.abs(2 * t - 1) ** 4), 12).place(([a, b, c]) => [a, y + .002 + (b - y - .002) * 1.32, c])
  })
})
for (const s of [1, -1]) { const p = side([[-.008, .797], [-.0079, .797]], 1)[0]; car.put("friso", lathe([[.0085, -.004], [.0080, .0022], [0, .003]], 16).place(([x, y, z]) => [s * (p[0] + z), p[1] + y, p[2] + x])) }
const blinker = (a, b, low, high, k) => side(closed(ROUND(a, b, low, high, k)), .010).slice(0, -1)
twin("cromado", mesh => skin.panel(mesh, { from: "side", outline: blinker(-.970, -.898, .747, .779, .013), gap: 0, bevel: .002, sink: -.0015, depth: .008 }))
twin("pisca", mesh => skin.panel(mesh, { from: "side", outline: blinker(-.952, -.916, .7555, .7705, .007), gap: 0, bevel: .0015, sink: -.0028, depth: .003 }))
twin("lens", mesh => skin.panel(mesh, { from: "side", outline: blinker(-.968, -.900, .749, .777, .012), gap: 0, bevel: .002, sink: -.0048, depth: .005 }))
mirror(car, { at: [.9150, .986, -.606], size: [.110, .0620, .064], root: [.764, .930, -.640], material: "pintura", square: 3.5, thick: [.036, .026] })
const lay = path => path.map(([x, z]) => above([[x, z], [x, z + 1e-4]], 1)[0])
wiper(car, skin, lay, { from: [-.66, -.800], to: [-.08, -.932], pivot: [-.10, -1.010] })
wiper(car, skin, lay, { from: [.02, -.935], to: [.56, -.835], pivot: [.50, -.945] })
// Limpador de trás, deitado na beirada do vidro.
{
  const lie = path => onHatch(path, .02), arm = lie([[0, .988], [.14, 1.004], [.32, 1.006]]), out = (p, k) => { const n = skin.normal(p); return add(p, scale(n, k)) }
  car.put("preto", tube(arm.map((p, i) => out(p, lerp(.022, .016, i / arm.length))), t => lerp(.008, .0045, t), 8))
  car.put("preto", tube(lie([[.06, 1.004], [.42, 1.002]]).map(p => out(p, .009)), .0045, 6))
  car.put("preto", lathe([[.022, -.004], [.021, .018], [.011, .027], [0, .027]], 20).place(([x, y, z]) => { const p = arm[0]; return [p[0] + x, p[1] + y, p[2] + z] }))
}
// Trinco da tampa: concha funda, com a fechadura do lado.
skin.panel(car.mesh("preto"), { from: "rear", outline: loop(pullHalf), gap: 0, bevel: 0, sink: .024, depth: -.023, step: .03 })
{
  const lipped = (w, h, k) => skin.drape("rear", behind(dense(closed(corners([[-w, PULL[1] - h], [w, PULL[1] - h], [w, PULL[1] + h], [-w, PULL[1] + h]], k)), .008))).slice(0, -1)
  skin.panel(paint, { from: "rear", outline: lipped(PULL[0] + .007, PULL[2] + .007, .016), holes: [lipped(PULL[0] - .003, PULL[2] - .003, .008)], gap: 0, bevel: .0022, depth: .012, sink: -.0026, step: .03 })
}
car.put("friso", lathe([[.0085, -.002], [.0080, .0022], [0, .003]], 18).place(([x, y, z]) => [.078 + x, PULL[1] + y, back(PULL[1]) - stern(.078) - .003 + z]))
leaning(.06, [0, .866, back(.866) + .002], own => badge(own, [0, 0, 0], 1, .050))
// Nome na tampa: GALOPE de um lado e GTI, com o I vermelho, do outro. Cada letra cromada
// leva uma saia preta de dois milímetros, para não sumir na pintura clara.
const GLYPHS = {
  G: [1.10, [[.26, 0], [1.10, 0], [1.10, .56], [.56, .56], [.56, .34], [.84, .34], [.84, .24], [.36, .24], [.26, .34], [.26, .66], [.36, .76], [1.08, .76], [1.08, 1], [.26, 1], [0, .74], [0, .26]]],
  A: [1.16, [[0, 0], [.27, 0], [.35, .18], [.81, .18], [.89, 0], [1.16, 0], [.73, 1], [.43, 1]], [[.44, .38], [.58, .74], [.72, .38]]],
  L: [.86, [[0, 0], [.86, 0], [.86, .24], [.26, .24], [.26, 1], [0, 1]]],
  O: [1.14, corners([[0, 0], [1.14, 0], [1.14, 1], [0, 1]], .30, 4), corners([[.26, .24], [.88, .24], [.88, .76], [.26, .76]], .14, 3)],
  P: [1.0, [[0, 0], [.26, 0], [.26, .30], [.82, .30], [1.0, .46], [1.0, .84], [.82, 1], [0, 1]], [[.26, .52], [.26, .78], [.74, .78], [.74, .52]]],
  E: [.94, [[0, 0], [.94, 0], [.94, .23], [.26, .23], [.26, .39], [.86, .39], [.86, .61], [.26, .61], [.26, .77], [.94, .77], [.94, 1], [0, 1]]],
  T: [1.0, [[.37, 0], [.63, 0], [.63, .76], [1.0, .76], [1.0, 1], [0, 1], [0, .76], [.37, .76]]],
  I: [.26, [[0, 0], [.26, 0], [.26, 1], [0, 1]]],
}
// `from` é onde a palavra começa ou, com `ends`, onde ela acaba, da esquerda para a direita de quem olha.
const write = (text, from, y, size, { ends = false, tone = {} } = {}) => {
  const long = [...text].reduce((sum, key) => sum + (GLYPHS[key][0] + .20) * size, -.20 * size)
  let x = ends ? from - long : from
  for (const key of text) {
    const [wide, ...rings] = GLYPHS[key], start = x
    const lay = (material, rise, depth, bevel) => {
      const [outline, ...holes] = rings.map(path => dense([...path, path[0]], .25).slice(0, -1).map(([a, b]) => [a * size, b * size]))
      const sheet = stamped({ outline, holes, rise: () => rise, depth, step: .02, bevel }), moved = { positions: [], normals: [], indices: sheet.indices }
      for (let i = 0; i < sheet.positions.length; i += 3) {
        const [u, v, w] = sheet.positions.slice(i, i + 3), [foot] = skin.drape("rear", [[start + u, y + v, back(y + v)]]), n = skin.normal(foot)
        moved.positions.push(...add(foot, scale(n, w))); moved.normals.push(...sheet.normals.slice(i, i + 3))
      }
      car.put(material, moved)
    }
    lay("trim", .0026, .006, .0020); lay(tone[key] ?? "friso", .0050, .004, .0007)
    x += (wide + .20) * size
  }
}
write("GALOPE", -.505, .842, .0270)
write("GTI", .505, .842, .0270, { ends: true, tone: { I: "refletor" } })
// Antena no fim do teto, deitada para trás.
{ const p = above([[0, 1.27], [0, 1.2701]], 1)[0]; car.put("preto_Aerial", tube([p, [0, p[1] + .16, p[2] + .085], [0, p[1] + .31, p[2] + .165]], t => lerp(.0038, .0016, t), 6)); car.put("preto_Aerial", tube([[0, p[1] - .004, p[2] - .035], [0, p[1] + .010, p[2] - .012], [0, p[1] + .022, p[2] + .010]], t => lerp(.008, .010, t), 10)) }
plate(car, "PlateFront", { at: [0, .476, chinLine(.490) - .0115], end: -1, tilt: .03 })
plate(car, "PlateRear", { at: [0, .493, heelLine(.493) - .012], end: 1, tilt: -.03 })
// Duas ponteiras juntas do lado esquerdo.
// O fundo escuro fica para dentro do para-choque: some junto quando a oficina troca o escape.
for (const x of [-.475, -.398]) {
  const own = ([a, b, c]) => [x + a, .230 - c * .02 + b, 2.010 + c]
  car.put("cromado_Pipe", lathe([[.0345, -.31], [.0345, -.002], [.0338, .0012], [.0318, .0012], [.0308, -.002], [.0304, -.084]], 28).place(own))
  car.put("preto_Pipe", lathe([[.0310, -.082], [0, -.082]], 24).place(own))
}
car.points.Pipe = [-.437, .230, 2.010]

/* ---------- rodas ---------- */
wheels(car, (put, size) => {
  const width = .205, bead = .2122, w = seat(width)
  tyre(put, { r: size, rim: bead, width })
  brake(put, { rim: bead })
  put("aroAco", barrel(bead, w - .002))
  // Liga leve de cinco raios duplos: os dois braços correm paralelos, com um rasgo no meio,
  // e a janela entre os pares abre em cunha até o aro.
  const swing = (a, path) => path.map(([p, q]) => [Math.cos(a) * p - Math.sin(a) * q, Math.sin(a) * p + Math.cos(a) * q])
  const wide = range(5, i => swing((i + .5) / 5 * Math.PI * 2 + Math.PI / 2, corners([[.0810, -.0070, .006], [.1650, -.0685, .010], [.1865, -.030, .05], [.1865, .030, .05], [.1650, .0685, .010], [.0810, .0070, .006]], .009, 5)))
  const notch = range(5, i => swing(i / 5 * Math.PI * 2 + Math.PI / 2, corners([[.082, -.0062, .003], [.1840, -.0108, .006], [.1840, .0108, .006], [.082, .0062, .003]], .006, 4)))
  const rise = (x, y) => { const d = Math.hypot(x, y); return w - .012 + .013 * smooth((.190 - d) / .090) - .012 * smooth((.066 - d) / .012) + .006 * smooth((d - .1955) / .007) }
  put("aroLiga", stamped({ outline: ring(.2102, 96), holes: [...wide, ...notch], seeds: [.2055, .2005, .1955, .1915, .076, .070, .066, .061, .055, .048, .036].flatMap(d => ring(d, Math.round(d * 420))), rise, depth: .020, step: .022, turn: 14 }))
  put("friso", lathe([[.0285, w - .014], [.0275, w - .006], [.0235, w - .003], [0, w - .0025]], 30))
  put("serigrafia", lathe([[.0215, w - .004], [.0210, w - .0016], [0, w - .0012]], 26))
  for (const i of range(5, k => k)) { const a = (i + .5) / 5 * Math.PI * 2 + Math.PI / 2; put("aroAco", lathe([[.0085, w - .018], [.0080, w - .007], [0, w - .0065]], 10).place(([x, y, z]) => [x + .046 * Math.cos(a), y + .046 * Math.sin(a), z])) }
})

/* ---------- escuro por trás ---------- */
const wells = AXLES.map(w => ({ z: w.z, y: HUB, r: ARCH, deep: .50, low: .20 }))
lining(car, skin, { from: -1.99, to: 1.84, floor: .225, inset: .03, wells, open: [{ from: nose, outline: head }] })
// A caixa chega até a pele de fora: embaixo ela é a do para-choque, e não a da lata.
const hull = { hit: (...ray) => [skin, chin, heel].map(s => s.hit(...ray)).filter(Boolean).sort((a, b) => b[0] - a[0])[0] }
for (const w of wells) well(car, hull, w)

car.tell({
  wide: .868, rim: .2122, tyre: .205, hood: [-.31, 1.24, -.92], exit: [-.88, .15, .74], covered: ["_PlateF"],
  surface: { defogger: [1.01, 1.28, .50, .034], seats: [.35, 1.08, .34, 1.14], far_window: [.92, 1.34, -.70, 1.03], far_post: [.24, .37], sheet: [-2.15, 4.20] },
  optics: { split: 9, bulb: [.617, .670, .050], blinker_bulb: [9, 9] },
})

// Linhas que o interior e as peças da oficina também seguem.
module.exports = {
  skin, chin, heel, car, screen, spine, onScreen, onHatch, side, above, loop, chain, behind, back, stern,
  lines: { glassSide, glassTop, glassFoot, roofLine, roofRear, gateSide, shieldPane, lidPane, doorGlass, rearGlass, rearVent, doorTop, cowl: gutter },
}
if (require.main === module) car.save(process.argv[2] ?? path.resolve(__dirname, "../../../generated/lab"))
