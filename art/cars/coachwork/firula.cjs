// Firula 26: o hatch de duas portas de 2004. Farol puxado para trás, capô com dois vincos,
// teto em arco que desce até a tampa redonda, e lanterna que abraça a esquina. Medidas e
// fotos de referência no README. Metros, +X à direita, +Y para cima, frente em -Z.

const path = require("node:path")
const { clamp, smooth, lerp, add, scale, range, span, Soup, roundedBox, lathe, tube } = require("../hatch-v3/shapes.cjs")
const { Skin, Mesh, curve, rounded, welded, view, around, dense, flow, glide, corners, rails, arc, flipped } = require("./skin.cjs")
const { Car, sheet, lining, well, wheels, stamped, ring, seat, tyre, brake, barrel, nested, bowl, wiper, plate, mirror, emblem } = require("./details.cjs")

const WHEELS = sheet("firula")
const AXLES = [WHEELS.front, WHEELS.rear], HUB = WHEELS.front.r
const ARCH = .340, SILL = .34, FOOT = .200, DOOR = -.750

// O emblema da Firula: um floreio, o S de quem escreve o nome com capricho.
const FLOURISH = (() => {
  const mid = t => [.50 * Math.sin(Math.PI * t) + .10 * t, .74 * t], half = t => .035 + .175 * (1 - t * t) ** .8
  const edge = side => t => { const [a, b] = [mid(t - .01), mid(t + .01)], d = Math.hypot(b[0] - a[0], b[1] - a[1]), [x, y] = mid(t); return [x + side * (b[1] - a[1]) / d * half(t), y - side * (b[0] - a[0]) / d * half(t)] }
  return [...span(24, -1, 1).map(edge(1)), ...span(24, 1, -1).map(edge(-1))]
})()
const badge = (car, at, end, r, tilt = 0) => {
  const c = Math.cos(tilt), s = Math.sin(tilt), { metal, dark } = emblem(FLOURISH, r)
  const place = ([x, y, z]) => [at[0] + x * end, at[1] + y * c + z * s, at[2] + end * (z * c - y * s)]
  car.put("friso", metal.place(place)); car.put("serigrafia", dark.place(place))
}

/* ---------- volume ---------- */
const plan = curve([[-2.05, .690], [-1.90, .735], [-1.75, .766], [-1.54, .791], [-1.34, .808], [-1.03, .820], [-.50, .826], [.90, .826], [1.20, .822], [1.45, .809], [1.60, .790], [1.75, .755], [1.85, .71]])
// Quanto o lado foge da vertical. Debaixo dos vidros há um ombro estreito.
const over = curve([[.5148, 0], [.6736, 0], [.7764, -.0100], [.8516, -.0290], [.9013, -.0480], [.9437, -.0720], [.9882, -.0980], [1.0655, -.1300], [1.1502, -.1670], [1.2879, -.2350], [1.3578, -.2830], [1.415, -.340], [1.5209, -.46]])
const below = curve([[.17, -.082], [.214, -.068], [.262, -.047], [.31, -.031], [.374, -.0175], [.467, -.0065], [.5783, 0]])
const crease = curve([[-1.95, .600], [-1.60, .650], [-1.20, .672], [-.80, .675], [1.7, .675]])
const rim2 = curve([[-2.05, .520], [-1.9382, .6048], [-1.834, .6683], [-1.7297, .716], [-1.6099, .7562], [-1.5212, .7848], [-1.3649, .8325], [-1.2085, .8749], [-1.0521, .9098], [-.95, .9321], [-.80, .9649], [-.6, 1.0125]])
const seam = curve([[-2.05, .600], [-1.83, .660], [-1.6099, .690], [-1.30, .706], [-1.0, .716], [-.80, .722], [-.6, .728]])
const spine = curve([[-1.9695, .5677], [-1.9435, .6313], [-1.9226, .6736], [-1.8757, .716], [-1.7819, .7668], [-1.6255, .8293], [-1.4691, .8823], [-1.3128, .9278], [-1.1564, .9681], [-1.0, .9967], [-.8, 1.0284]])
const flank = (y, z) => {
  const s = crease(z), h = rim2(z), wide = plan(z), low = y < .59 ? below(y) : 0
  const cabin = wide + low + over(y) - .020 * smooth((z - .60) / 1.0) * smooth((y - .92) / .40)
  if (z > -.70) return cabin
  const front = wide + low - (wide - seam(z)) * clamp((y - s + .01) / (h - s + .01), 0, 1.7) ** 2.0
  return lerp(front, cabin, smooth((z + .93) / .22))
}
// Dois vincos no capô, em V, da coluna até o emblema.
const fold = z => lerp(.300, .655, clamp((z + 1.90) / .92))
const hood = (x, z) => {
  const top = spine(z), fall = top - rim2(z), t = x / seam(z)
  return top - (fall - .010) * t ** 2.4 - .010 * smooth((x - fold(z) + .014) / .040)
}
const face = curve([[.2, -1.830], [.4618, -1.935], [.5677, -1.9539], [.6207, -1.9455], [.6736, -1.9257], [.716, -1.8861], [.769, -1.8027], [.85, -1.60]])
const bow = curve([[0, 0], [.20, .005], [.328, .018], [.42, .044], [.508, .080], [.60, .130], [.68, .198], [.725, .255], [.76, .330], [.80, .47]])
const back = curve([[.2, 1.690], [.4618, 1.745], [.6472, 1.7842], [.7266, 1.7644], [.8007, 1.7571], [.8643, 1.7519], [.896, 1.7362], [.9225, 1.7195], [.9596, 1.6789], [.9967, 1.6455], [1.0655, 1.5735], [1.1502, 1.4693], [1.2561, 1.3128], [1.3091, 1.2211], [1.3462, 1.2086], [1.42, 1.206]])
const stern = curve([[0, 0], [.20, .001], [.326, .005], [.445, .015], [.56, .038], [.62, .062], [.67, .096], [.72, .150], [.76, .225], [.79, .320], [.82, .47]])
const ridge = curve([[-.9, 1.0443], [-.45, 1.272], [-.285, 1.344], [-.25, 1.3578], [-.10, 1.3832], [.10, 1.4076], [.30, 1.4224], [.50, 1.4288], [.70, 1.4245], [.90, 1.4076], [1.0521, 1.3853], [1.1356, 1.3684], [1.2086, 1.3462], [1.4, 1.2879]])
const roof = (x, z) => ridge(z) - .020 * (x / .47) ** 2.6
const screen = (x, y) => -1.052 + (y - .9702) * 2.035 + lerp(.185, .080, clamp((y - .97) / .376)) * (x / .70) ** 2.2 - .009 * Math.sin(Math.PI * clamp((y - .97) / .376))

const skin = new Skin((x, y, z) => {
  const front = rounded(y - hood(x, z), Math.max(face(y) + bow(x) - z, z + .4), .040)
  const cabin = rounded(y - roof(x, z), Math.max(screen(x, Math.max(y, .78)) - z, z - back(y) + stern(x)), .016)
  const r = lerp(lerp(.026, .040, smooth((Math.abs(z) - 1.45) / .20)), .050, smooth((y - 1.0) / .12))
  return rounded(rounded(x - flank(y, z), welded(front, cabin, .012), r), .190 - y, .014)
})

// Para-choques: parede pintada com um cordão preto saltado, que afina até sumir na esquina.
const chinWall = curve([[.17, -1.850], [.225, -1.892], [.29, -1.912], [.3559, -1.9278], [.4512, -1.9278], [.5465, -1.9278], [.6207, -1.907]])
const heelWall = curve([[.22, 1.700], [.275, 1.752], [.3241, 1.7665], [.393, 1.7654], [.43, 1.7821], [.5254, 1.7894], [.6207, 1.7894], [.6736, 1.7738]])
const bead = { [-1]: curve([[.411, 0], [.43, .008], [.4565, .034], [.483, .062], [.5148, .077], [.536, .064], [.5497, .040], [.5582, .012], [.5645, 0]]), 1: curve([[.5148, 0], [.5296, .006], [.5677, .034], [.6027, .042], [.626, .033], [.6376, .018], [.6461, 0]]) }
const tuck = curve([[.17, .052], [.214, .038], [.27, .024], [.34, .014], [.45, .005], [.53, .001], [.60, .001], [.66, .010]])
const bowed = { [-1]: curve([[0, 0], [.255, .010], [.40, .034], [.4925, .062], [.60, .112], [.671, .154], [.7355, .232], [.770, .322], [.800, .46], [.83, .74]]), 1: curve([[0, 0], [.326, .004], [.445, .016], [.564, .042], [.671, .085], [.730, .135], [.765, .200], [.795, .310], [.825, .50]]) }
const fade = { [-1]: x => 1 - smooth((x - .62) / .185), 1: x => 1 - smooth((x - .66) / .15) }
const TOP = { [-1]: .5582, 1: .6429 }
const bumper = (end, wall, wide) => new Skin((x, y, z) => rounded(rounded(x - wide(z) + tuck(y) - .010 * bead[end](y) / .06 * smooth((end * z - 1.50) / .20), end * (z - wall(y)) + bowed[end](x) - bead[end](y) * fade[end](x), .045), Math.max(y - TOP[end], .212 - y), .010))
const chin = bumper(-1, chinWall, curve([[-2.0, .740], [-1.85, .772], [-1.65, .796], [-1.45, .810], [-1.2, .820]]))
const heel = bumper(1, heelWall, curve([[1.2, .8275], [1.5, .8190], [1.65, .802], [1.8, .775]]))

const car = new Car("firula", WHEELS)

/* ---------- linhas de corte ---------- */
const nose = around({ end: -1, straight: .400, pivot: -1.620, turn: .28 })
const tail = around({ end: 1, straight: .560, pivot: 1.570, turn: .19 })
const foreside = view([-1, -.6, .5]), hindside = view([-1, -.50, -.45]), bonnet = view([-.25, -1, .55]), gate = view([-.45, -.40, -1])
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
const at = (look, end) => (x, y) => look.flat([x, y, guess[end](x, y)])[0]
const sNose = at(nose, -1), sTail = at(tail, 1)

// Farol: bico do lado da grade, cauda alta em cima do para-lama.
const LIP = .6302, SLOT = .591, eyeAt = (x, y) => [sNose(x, y), y]
const eyeTop = glide([eyeAt(.330, .5847), eyeAt(.352, .6037), eyeAt(.390, .6334), eyeAt(.440, .6641), eyeAt(.508, .698), eyeAt(.572, .7234), eyeAt(.640, .7446), eyeAt(.690, .7547), eyeAt(.716, .7531)], .010)
const eyeFoot = glide([eyeAt(.716, .7531), eyeAt(.727, .7329), eyeAt(.722, .6927), eyeAt(.700, .6503), eyeAt(.660, .6143), eyeAt(.590, .5878), eyeAt(.490, .5762), eyeAt(.390, .573), eyeAt(.345, .5751), eyeAt(.330, .5847)], .010)
const CHEEK = .5042
const sJoin = eyeAt(.690, .7547)[0], lipAt = eyeTop.findIndex(([, y]) => y >= LIP)

// Capô: da fresta da grade, por cima dos faróis, e pela linha do lado até o para-brisa.
const lip = wrapped(nose, chain([[0, LIP], [eyeTop[lipAt][0], LIP]], eyeTop.slice(lipAt).filter(([s]) => s <= sJoin + .002)), .012)
const hoodCorner = last(lip)
const hoodSide = above(flow([[hoodCorner[0], hoodCorner[2]], [.698, -1.50], [.706, -1.30], [.714, -1.08], [.7185, -.945]]))
const onScreen = path => skin.drape("screen", dense(path, .012).map(([x, y]) => [x, y, screen(Math.abs(x), y)]))
const glassSide = onScreen(flow([[.722, .9723], [.690, 1.039], [.644, 1.1343], [.592, 1.235], [.538, 1.3282]]))
const glassTop = onScreen(flow([[.538, 1.3282], [.42, 1.3419], [.25, 1.3504], [0, 1.3546]]))
const glassFoot = onScreen(flow([[0, .9935], [.30, .9903], [.56, .9829], [.722, .9723]]))
const hinge = glassSide[0]
const hoodRear = above(flow([[.7185, -.945], [.660, -1.000], [.54, -1.065], [.32, -1.120], [0, -1.140]]))
const hoodMiddle = centre(last(hoodRear), lip[0], [0, -1, .7], 90)

// Porta: a frente é um arco, e a moldura do vidro sobe até a calha.
const shut = side(flow([[-.803, .9172], [-.818, .8325], [-.8235, .7584], [-.8185, .6419], [-.8020, .5148], [-.7790, .4089], [DOOR, SILL]]))
const doorFoot = side(flow([[DOOR, SILL], [-.722, .3178], [-.650, .3061], [-.40, .2987], [0, .3019], [.432, .322]]))
const jamb = [[.432, .322], [.4650, .4089], [.4910, .5148], [.5070, .6207], [.5130, .7266], [.5070, .8219], [.4920, .896], [.4780, .9437], [.4760, .9914], [.4800, 1.0655], [.4930, 1.2244], [.5060, 1.3652]]
const doorRear = side(flow(jamb)), postAt = curve(jamb.slice(8).map(([z, y]) => [y, z]))
const doorTop = side(flow([[.5060, 1.3652], [.30, 1.3631], [.10, 1.3525], [-.05, 1.3345], [-.20, 1.3017], [-.30, 1.2678], [-.40, 1.2201], [-.50, 1.1619], [-.60, 1.0952], [-.70, 1.0147], [-.803, .9172]]))
const opening = (path, step = .014) => side(dense(path, step))
const doorHole = opening(glide([[-.742, .913], [-.722, .8833], [-.55, .8833], [-.35, .8897], [0, .913], [.35, .9405], [.452, .949], [.462, .9649], [.464, 1.0655], [.478, 1.2244], [.488, 1.325], [.470, 1.3419], [.20, 1.3345], [0, 1.3133], [-.20, 1.271], [-.35, 1.2095], [-.50, 1.1269], [-.65, 1.0168]], .012, true), .1)
const doorGlass = opening(corners([[-.548, .9024, .006], [-.35, .9066, .20], [.3660, .9607, .010], [.4180, 1.3218, .014], [.20, 1.3176, .30], [0, 1.2964, .20], [-.195, 1.2545, .20], [-.345, 1.1937, .20], [-.495, 1.111, .20], [-.542, 1.0782, .006]], .02), .014)
const sail = opening(corners([[-.722, .9024, .008], [-.572, .9003, .006], [-.566, 1.057, .008], [-.642, .9977, .10], [-.724, .9236, .006]], .006))
const rearHole = opening(glide([[.494, .9702], [.497, 1.0655], [.511, 1.2244], [.522, 1.3282], [.545, 1.3451], [.70, 1.3419], [.85, 1.3239], [.94, 1.2996], [.990, 1.2688], [1.004, 1.2244], [.995, 1.1396], [.976, 1.057], [.950, 1.0231], [.85, .9903], [.70, .9702], [.56, .9575], [.503, .9543]], .012, true), .1)
const rearPane = opening(glide([[.516, .9861], [.519, 1.0655], [.533, 1.2244], [.543, 1.3112], [.562, 1.3239], [.70, 1.3207], [.842, 1.3033], [.925, 1.2805], [.970, 1.253], [.983, 1.2169], [.974, 1.1418], [.957, 1.0676], [.936, 1.0422], [.842, 1.0115], [.70, .9914], [.57, .9792], [.524, .9765]], .012, true), .1)
// Coluna do meio preta, uma metade na porta e outra na lateral.
const blind = [
  opening(corners([[.371, .9575], [postAt(.9628) - .0040, .9628], [postAt(1.1502) - .0040, 1.1502], [postAt(1.3366) - .0040, 1.3366], [.4240, 1.3324]], .003)),
  opening(corners([[postAt(.9659) + .0040, .9659], [.5130, .9691], [.5170, 1.0655], [.5400, 1.3324], [postAt(1.3366) + .0040, 1.3366], [postAt(1.1502) + .0040, 1.1502]], .003)),
]

const DRIP = z => lerp(.520, .482, clamp((z + .21) / 1.0) ** .7), GATE = 1.186
const roofLine = above(span(30, glassTop[0][2] + .004, 1.112).map(z => [DRIP(z), z]), .05)
const pillarTop = [glassTop[0], roofLine[0]]
const roofRear = above(flow([[DRIP(1.112), 1.112], [.462, 1.150], [.42, GATE - .012], [.30, GATE - .003], [0, GATE]]))
// Lanterna em amêndoa, em volta da esquina. A tampa contorna o lado de dentro dela.
const lampOn = (z, y) => [spot(tail, z, y), y], lampIn = (x, y) => [sTail(x, y), y]
const lampTop = glide([lampIn(.632, .9188), lampIn(.672, .9225), lampOn(1.6153, .9204), lampOn(1.4901, .9215), lampOn(1.4171, .9162), lampOn(1.3775, .9045), lampOn(1.3608, .8876), lampOn(1.3712, .8674), lampOn(1.4088, .8389), lampOn(1.4797, .805), lampOn(1.5735, .7705), lampIn(.660, .751), lampIn(.604, .7382)], .010)
const lampInner = glide([lampIn(.632, .9188), lampIn(.600, .9045), lampIn(.570, .8759), lampIn(.550, .8357), lampIn(.540, .7901), lampIn(.543, .7584), lampIn(.560, .7414), lampIn(.604, .7382)], .010)
const gateSide = chain([last(roofLine)], side(flow([[1.1564, 1.2943], [1.2086, 1.2381], [1.3128, 1.1354], [1.4171, 1.0464], [1.4797, 1.0094], [1.5527, .9871]])), wrapped(tail, flow([lampOn(1.5527, .9871), lampIn(.655, .9723), lampIn(.634, .9522), lampIn(.632, .9188)])))
const shelfLine = onHatch(flow([[.652, .9702], [.55, .9638], [.30, .9596], [0, .9585]]))
const LOW = .573, skirtCut = wrapped(tail, flow([lampIn(.604, .7382), lampIn(.600, .6842), lampIn(.582, .6207), lampIn(.560, LOW)]))

/* ---------- vincos ---------- */
// Fileiras deitadas onde o lado vira: sem elas o reflexo do horizonte sai picado.
const bands = [.53, .57, .61, .645, .675, .705, .735, .765, .79, .815, .84, .862, .884, .905, .925]
const shoulder = (from, to, high = 2) => bands.filter(y => y < high).flatMap(y => side(span(Math.ceil((to - from) / .024), from, to).map(z => [z, y]), 1))
const nearLamp = [-.30, -.16, -.05, .05, .15, .25, .35, .46, .57, .68, .79, .90].flatMap(t => side(span(40, -1.56, -.84).map(z => [z, lerp(crease(z), rim2(z), t)]), 1))
const foldSeeds = skin.trace("top", rails(span(40, -1.86, -1.02).map(z => [fold(z) + .006, z]), [-.030, -.018, -.007, .004, .015, .028], .016), 1)
const turnBack = span(56, sTail(.62, .62), spot(tail, 1.12, .72)).flatMap(s => span(20, .600, .872).map(y => skin.at(tail, [s, y])))

/* ---------- chapa ---------- */
const PAINT = { gap: .0045, bevel: .0022, depth: .014 }
const paint = car.mesh("pintura")
const twin = (name, draw) => car.pair(name, draw)
twin("pintura", mesh => skin.panel(mesh, { ...PAINT, from: bonnet, halved: true, outline: tidied(chain(lip, hoodSide, hoodRear, hoodMiddle)), seeds: foldSeeds, step: .05, most: 9000 }))

// Para-lama: contorna a cauda do farol, segue a linha do capô e fecha na porta.
const kneeAt = eyeFoot.findIndex(([s, y]) => y < .6207 && s < eyeAt(.62, .5995)[0]), knee = eyeFoot[kneeAt]
const outerEye = wrapped(nose, chain(eyeTop.filter(([s]) => s >= sJoin - .001), eyeFoot.slice(0, kneeAt + 1)), .1)
const cowl = [last(hoodSide), ...skin.drape(foreside, [scale(add(last(hoodSide), hinge), .5)]), hinge]
const fender = tidied(chain(rev(hoodSide), [hoodSide[0], ...outerEye], wrapped(nose, [knee, [knee[0], CHEEK]]), wrapped(nose, [[knee[0], CHEEK], [spot(nose, -1.60, CHEEK), CHEEK]]), side([[-1.60, CHEEK], [f - reach(CHEEK), CHEEK]]), rev(rim(WHEELS.front, turn(SILL), 180 - turn(CHEEK))), side([[f + reach(SILL), SILL], [DOOR, SILL]]), rev(shut), [shut[0], hinge], rev(cowl)))
twin("pintura", mesh => skin.panel(mesh, { ...PAINT, from: foreside, outline: fender, seeds: nearLamp, most: 9000 }))
// Tira pintada embaixo da grade e dos faróis, até sumir atrás do cordão.
const slotEnd = sNose(.318, SLOT)
const strip = tidied(chain(wrapped(nose, [[0, SLOT], [slotEnd, SLOT]]), wrapped(nose, [[slotEnd, SLOT], last(eyeFoot)]), wrapped(nose, rev(eyeFoot.slice(kneeAt)), .1), wrapped(nose, [knee, [knee[0], CHEEK]]), wrapped(nose, [[knee[0], CHEEK], [0, CHEEK]])))
twin("pintura", mesh => skin.panel(mesh, { ...PAINT, from: nose, halved: true, outline: strip }))

const CUP = [.392, .790], cup = side(ring(1, 36).map(([a, b]) => [CUP[0] + a * .058, CUP[1] + b * .040]), 1)
const door = chain(rev(shut), rev(doorTop), rev(doorRear), rev(doorFoot)).slice(0, -1)
twin("pintura", mesh => skin.panel(mesh, { ...PAINT, from: "roofside", outline: door, holes: [doorHole, cup], seeds: shoulder(-.79, .47, .87), most: 9000 }))

// Lateral: colunas, beirada do teto, para-lama de trás e soleira, numa chapa só.
const cap = side(ring(.047, 32, [1.205, .892]))
const quarter = tidied(chain(glassSide, pillarTop, roofLine, gateSide, wrapped(tail, lampTop, .1), skirtCut, wrapped(tail, [last(skirtCut.map(tail.flat)), [spot(tail, 1.64, LOW), LOW]]), side([[1.64, LOW], [r + reach(LOW), LOW]]), rim(WHEELS.rear, turn(LOW), 180 - turn(FOOT)),
  side([[r - reach(FOOT), FOOT], [f + reach(FOOT), FOOT]]), rim(WHEELS.front, turn(FOOT), turn(SILL), 10), side([[f + reach(SILL), SILL], [DOOR, SILL]]), doorFoot, doorRear, doorTop, [last(doorTop), hinge]))
const shell = holes => skin.panel(new Mesh(), { ...PAINT, from: hindside, outline: quarter, holes, most: 14000, seeds: [...shoulder(.53, 1.10, .90), ...turnBack] })
car.put("pintura", shell([rearHole, cap])).put("pintura", shell([rearHole]).mirrored())
car.put("pintura", skin.panel(new Mesh(), { ...PAINT, from: "side", outline: cap, gap: .003 }))
{ const p = side([[1.205, .892], [1.2051, .892]], 1)[0]; car.put("cromado", lathe([[.0085, 0], [.0075, .003], [0, .0035]], 16).place(([x, y, z]) => [p[0] + z, p[1] + y, p[2] + x])) }

const roofFront = above(flow([[0, last(glassTop)[2] + .008], [.3, glassTop[Math.floor(glassTop.length * .5)][2] + .014], [DRIP(-.2) - .010, glassTop[0][2] + .008]]))
skin.panel(paint, { ...PAINT, from: "top", outline: loop(chain(roofFront, above(span(30, glassTop[0][2] + .008, 1.108).map(z => [DRIP(z) - .010, z]), .05), above([[DRIP(1.108) - .010, 1.108], [DRIP(1.112), 1.112]], .02), roofRear)), step: .08 })

// Tampa: vidro redondo em cima e chapa embaixo, com a placa no meio.
const gateHalf = tidied(chain(rev(shelfLine), wrapped(tail, flow([[sTail(.652, .9702), .9702], lampIn(.634, .9522), lampIn(.632, .9188)])), wrapped(tail, lampInner, .1), skirtCut, wrapped(tail, [[tail.flat(last(skirtCut))[0], LOW], [0, LOW]]), centre(skin.at(tail, [0, LOW]), last(shelfLine), [0, 0, -1], 26)))
const sheen = [.60, .64, .68, .72, .755, .785, .810, .832, .851, .868, .882, .894, .904, .914, .924, .934, .944].flatMap(y => skin.drape("rear", behind(dense([[.02, y], [.530, y]], .022))))
twin("pintura", mesh => skin.panel(mesh, { ...PAINT, from: gate, halved: true, outline: gateHalf, seeds: sheen, most: 14000 }))
const lidGlass = loop(chain(rev(roofRear), gateSide.slice(0, gateSide.findIndex(p => p[1] < .9707)), [gateSide[gateSide.findIndex(p => p[1] < .9707)], ...shelfLine.slice(1)]))
const lidPane = loop(onHatch(flow([[0, 1.3017], [.24, 1.2996], [.400, 1.29], [.448, 1.2688], [.492, 1.1926], [.535, 1.092], [.560, 1.0178], [.545, .9988], [.40, .9892], [0, .985]])))

/* ---------- para-choques ---------- */
// O corpo na altura do para-choque, um dedo para dentro: é ali que a prateleira de cima acaba.
const shelf = (end, z) => {
  const look = end < 0 ? nose : tail, y = TOP[end] - .006, far = spot(look, z, y)
  return span(60, far, 0).map(s => { const p = skin.at(look, [s, y]), n = skin.normal(p), d = Math.hypot(n[0], n[2]); return [p[0] - n[0] / d * .007, p[2] - n[2] / d * .007] })
}
// Contorno do cordão, de lado: por cima e por baixo, até a ponta.
const TIP = { [-1]: [-1.6099, .5021], 1: [1.5214, .5847] }
const guard = (part, end, w, over2, under2) => {
  const look = end < 0 ? { end, straight: .40, pivot: -1.62, turn: .30 } : { end, straight: .56, pivot: 1.57, turn: .20 }
  const high = around({ ...look, dive: .45 }), plain = around(look)
  const s = (z, y) => plain.flat(part.trace("side", [[z, y], [z + 1e-4, y]], 1)[0])[0]
  const onPlain = path => dense(path, .014).map(q => part.at(plain, q))
  const front = path => part.drape(plain, dense(path, .016).map(([x, y]) => [x, y, end * -1.0 * (end < 0 ? 1.95 : -1.80) + end * 0]))
  const wheel = y => w.z + end * (reach(y) + .004), rimmed = (from, to) => part.trace("side", span(12, from, to).map(y => [wheel(y), y]), 1)
  const [tz, ty] = TIP[end], tip = [s(tz, ty), ty]
  const above2 = onPlain(flow([...over2.map(([z, y]) => [s(z, y), y]), tip])), below2 = onPlain(flow([[0, under2[0][1]], [.40, under2[0][1]], ...under2.slice(1).map(([z, y]) => [s(z, y), y]), tip]))
  const ledge = part.trace("top", shelf(end, over2[0][0]), .02)
  const crest = [.12, .25, .38, .5, .62, .75, .87].flatMap(t => onPlain([[0, lerp(under2[0][1], TOP[end], t)], [s(over2[0][0], TOP[end] - .02), lerp(under2[0][1], TOP[end], t)]]).filter((_, i) => i % 2 === 0))
  part.panel(car.mesh("plasticoEscuro"), { from: high, outline: loop(chain(below2, rev(above2), [above2[0], ...ledge])), seeds: [...crest, ...flipped(crest)], gap: .002, bevel: .0015, depth: .010, step: .05, most: 9000 })
  return { plain, onPlain, rimmed, s, below2, tip }
}
const fore = guard(chin, -1, WHEELS.front, [[-1.7923, .5520], [-1.745, .5480], [-1.70, .5400], [-1.655, .5270]], [[0, .4269], [-1.834, .4205], [-1.7506, .4343], [-1.6776, .4597], [-1.6307, .483]])
const aft = guard(heel, 1, WHEELS.rear, [[1.6882, .6365], [1.650, .6320], [1.605, .6230], [1.565, .6090]], [[0, .5296], [1.7091, .5328], [1.6257, .5413], [1.5631, .5603]])
// Chapa pintada de baixo do cordão até a barra, com a emenda da ponta até a roda.
// Fileiras deitadas nos vincos da chapa, para o reflexo correr reto.
const creases = (g, rows) => { const all = rows.flatMap(y => { const to = g.plain.flat(g.rimmed(y, y + 1e-3)[0])[0]; return g.onPlain([[0, y], [to - .012, y]]) }); return [...all, ...flipped(all)] }
const wall = (g, foot, seamY) => loop(chain(g.below2, g.onPlain([g.tip, [g.plain.flat(g.rimmed(seamY, seamY + 1e-3)[0])[0], seamY]]), rev(g.rimmed(foot, seamY)), rev(g.onPlain([[0, foot], [g.plain.flat(g.rimmed(foot, foot + 1e-3)[0])[0], foot]]))))
const mouthPath = flow([[.560, .411], [.545, .4004], [.50, .3792], [.40, .3559], [.20, .3411], [0, .3379]])
const inlet = fore.onPlain([...mouthPath, ...rev(mouthPath).slice(1).map(([x, y]) => [-x, y]), [-.560, .411], [.560, .411]]).slice(0, -1)
const fogAt = [fore.plain.flat([.664, .36, chinWall(.36) + bowed[-1](.664)])[0], .358], pit = fore.onPlain(ring(1, 36).map(([a, b]) => [fogAt[0] + a * .052, fogAt[1] + b * .050]).concat([[fogAt[0] + .052, fogAt[1]]])).slice(0, -1)
chin.panel(car.mesh("pintura"), { ...PAINT, gap: .001, from: fore.plain, outline: wall(fore, .222, .5021), holes: [inlet, pit, flipped(pit)], step: .05, most: 9000 })
chin.panel(car.mesh("preto"), { from: fore.plain, outline: inlet, gap: .001, bevel: .001, sink: .036, depth: -.035, step: .05 })
twin("preto", mesh => chin.panel(mesh, { from: fore.plain, outline: pit, gap: .0005, bevel: .001, sink: .034, depth: -.033, step: .03 }))
heel.panel(car.mesh("pintura"), { ...PAINT, gap: .001, from: aft.plain, seeds: creases(aft, [.285, .298, .312, .326, .340, .354, .368, .382, .394, .405, .416, .427, .438, .450, .465, .482, .500, .516]), outline: wall(aft, .272, .5847), step: .05, most: 9000 })
// Régua preta por dentro da boca, e o farol de neblina no fundo do buraco.
const chinAt = (x, y) => chinWall(y) + bowed[-1](Math.abs(x))
for (const [y, far] of [[.372, .43], [.396, .505]]) {
  const soup = new Soup(), rows = span(40, -far, far).map(x => { const z = chinAt(x, y); return [[-.0055, .008], [.0055, .008], [.0055, .034], [-.0055, .034]].map(([h, d]) => [x, y + h, z + d]) })
  soup.grid(rows.map(q => [...q, q[0]])); car.put("plasticoEscuro", soup)
}
for (const s of [1, -1]) {
  const out = [.42, 0, -.907], at = ([x, y, z]) => [s * (.655 + x * .907 + z * out[0]), .360 + y, chinAt(.655, .36) + .012 + x * .42 + z * out[2]]
  car.put("cromado", lathe([[.036, -.018], [.043, .002], [.041, .005], [.037, .003], [.022, -.012], [0, -.016]], 32).place(at))
  car.put("friso", lathe([[.038, .003], [.031, .008], [0, .010]], 32).place(at))
}

/* ---------- vidros ---------- */
const PANEL = { gap: 0, bevel: 0, wall: false }, RUBBER = { gap: .002, bevel: .002, depth: .012 }
const shield = loop(chain(rev(glassTop), rev(glassSide), rev(glassFoot)))
const shieldPane = loop(onScreen(flow([[0, 1.326], [.25, 1.322], [.42, 1.313], [.505, 1.298], [.562, 1.205], [.614, 1.105], [.657, 1.018], [.680, .984], [.56, .994], [.30, 1.004], [0, 1.008]])))
skin.panel(car.mesh("trim"), { ...RUBBER, from: "screen", outline: shield, holes: [shieldPane] })
skin.panel(car.mesh("vidroEscuro"), { ...PANEL, from: "screen", outline: shieldPane, sink: .005 })
skin.panel(car.mesh("trim"), { ...RUBBER, gap: .003, from: "hatch", outline: lidGlass, holes: [lidPane] })
skin.panel(car.mesh("vidroEscuro"), { ...PANEL, from: "hatch", outline: lidPane, sink: .004 })
twin("trim", mesh => skin.panel(mesh, { ...RUBBER, from: "roofside", outline: doorHole, holes: [doorGlass, sail], sink: .002 }))
twin("trim", mesh => skin.panel(mesh, { ...RUBBER, from: "roofside", outline: rearHole, holes: [rearPane], sink: .001 }))
twin("preto", mesh => skin.panel(mesh, { from: "side", outline: sail, gap: .001, bevel: .001, depth: .006 }))
for (const part of blind) twin("trim", mesh => skin.panel(mesh, { from: "side", outline: part, gap: 0, bevel: .001, sink: -.003, depth: .008 }))
for (const pane of [doorGlass, rearPane]) twin("vidroEscuro", mesh => skin.panel(mesh, { ...PANEL, from: "side", outline: pane, sink: .006 }))
// Grade preta de água entre o capô e o para-brisa.
skin.panel(car.mesh("preto"), { from: "top", outline: loop(chain(rev(hoodRear), cowl.slice(1), rev(glassFoot))), gap: .003, bevel: .001, depth: .01, sink: .004 })

/* ---------- faróis e grade ---------- */
const head = wrapped(nose, chain(eyeTop, eyeFoot).slice(0, -1), .1)
twin("cromado", mesh => skin.panel(mesh, { from: nose, outline: head, gap: .004, bevel: 0, sink: .100, depth: -.097 }))
twin("lens", mesh => skin.panel(mesh, { from: nose, outline: head, gap: .0025, bevel: .003, depth: .012, sink: -.001, step: .03 }))
for (const eye of [
  { at: [.462, .628, -1.86], way: [.26, .10, -1], size: [.050, .037], deep: .034, square: 2.4 },
  { at: [.588, .664, -1.80], way: [.50, .22, -1], size: [.068, .058], deep: .042 },
]) { const set = nested(skin, nose, eye); bowl(car, 1, set); bowl(car, -1, set) }
{ const set = nested(skin, nose, { at: [.683, .700, -1.70], way: [.90, .25, -1], size: [.026, .034], deep: .030 }); for (const s of [1, -1]) bowl(car, s, { ...set, lit: "pisca", bulb: .42 }) }
// Fresta entre o capô e a tira de baixo, com uma régua e o escudo no meio.
const gap = wrapped(nose, corners([[-.318, SLOT], [.318, SLOT], [.318, LIP], [-.318, LIP]], .004))
skin.panel(car.mesh("preto"), { from: nose, outline: gap, gap: 0, bevel: 0, sink: .036, depth: -.033 })
skin.moulding(car.mesh("plasticoEscuro"), wrapped(nose, [[-.312, (SLOT + LIP) / 2], [.312, (SLOT + LIP) / 2]], .02), [[-.030, -.004], [-.008, -.004], [-.005, 0], [-.008, .004], [-.030, .004]])
{
  const crest = corners([[-.056, .652], [.056, .652], [.050, .590], [.020, .556], [-.020, .556], [-.050, .590]], .014, 6), lay = grow => wrapped(nose, crest.map(([x, y]) => [x * grow, .610 + (y - .610) * grow]), .1)
  skin.panel(car.mesh("plasticoEscuro"), { from: nose, outline: lay(1), gap: 0, bevel: .003, sink: -.010, depth: .040, step: .02 })
  badge(car, [0, .609, face(.609) - .011], -1, .042)
}

/* ---------- lanternas ---------- */
const lampPath = chain(lampTop, rev(lampInner)).slice(0, -1)
const round = ([x, y], w, h) => wrapped(tail, ring(1, 40).map(([a, b]) => [sTail(x, y) + a * w, y + b * h]).concat([[sTail(x, y) + w, y]]), .1).slice(0, -1)
const LIGHTS = [["brake", [.612, .815], .044, .048], ["pisca", [.700, .866], .028, .026], ["lanternaBranca", [.682, .802], .021, .022]]
twin("preto", mesh => skin.panel(mesh, { from: tail, outline: wrapped(tail, lampPath, .1), gap: 0, bevel: 0, sink: .024, depth: -.021, step: .04 }))
twin("lanterna", mesh => skin.panel(mesh, { from: tail, outline: wrapped(tail, lampPath, .1), holes: LIGHTS.map(([, ...eye]) => round(...eye)), gap: .003, bevel: .003, depth: .014, sink: -.001, step: .03 }))
for (const [name, ...eye] of LIGHTS) twin(name, mesh => skin.panel(mesh, { from: tail, outline: round(...eye), gap: .0025, bevel: .006, depth: .018, sink: -.004, step: .02 }))

/* ---------- miudezas ---------- */
twin("trim", mesh => skin.moulding(mesh, above(span(30, glassTop[0][2] + .010, 1.106).map(z => [DRIP(z) - .005, z]), .05), [[-.004, -.008], [.002, -.007], [.0035, 0], [.002, .007], [-.004, .008]], { up: [1, .2, 0] }))
// Friso da lateral, cortado na porta, com as duas pontas arredondadas.
const RUB = z => lerp(.505, .560, clamp((z + .76) / 1.62)), rib = k => [[-.003, -.025 * k], [.006, -.0225 * k], [.0100, -.013 * k], [.0115, 0], [.0100, .013 * k], [.006, .0225 * k], [-.003, .025 * k]]
for (const [a, b] of [[-.745, .4915], [.5035, .870]]) twin("plasticoEscuro", mesh => skin.moulding(mesh, side(span(Math.ceil((b - a) / .04), a, b).map(z => [z, RUB(z)]), 1), rib(1)))
// Maçaneta: concha redonda, com a aba atravessada por cima.
twin("preto", mesh => skin.panel(mesh, { from: "side", outline: cup, gap: .001, bevel: 0, sink: .022, depth: -.021 }))
{
  const flap = ring(1, 48).map(([a, b]) => [CUP[0] + a * .0555, Math.max(CUP[1] + b * .0375, CUP[1] - .009 + a * .002)]).filter((p, k, all) => Math.hypot(p[0] - all[(k + 1) % 48][0], p[1] - all[(k + 1) % 48][1]) > .0015)
  twin("pintura", mesh => skin.panel(mesh, { from: "side", outline: side(flap, 1), gap: .001, bevel: .003, sink: -.004, depth: .012 }))
}
for (const s of [1, -1]) { const p = side([[.432, .716], [.4321, .716]], 1)[0]; car.put("friso", lathe([[.009, -.004], [.0085, .002], [0, .003]], 16).place(([x, y, z]) => [s * (p[0] + z), p[1] + y, p[2] + x])) }
twin("pisca", mesh => skin.panel(mesh, { from: "side", outline: side(ring(1, 28).map(([a, b]) => [-.905 + a * .024, .690 + b * .012]), 1), gap: 0, bevel: .003, sink: -.004, depth: .010 }))
// Duas tomadas de ar no capô, do lado direito.
for (const [x, z] of [[.300, -1.180], [.430, -1.160]]) skin.panel(car.mesh("plasticoEscuro"), { from: "top", outline: above(corners([[x - .052, z - .028], [x + .040, z - .020], [x + .052, z + .030], [x - .040, z + .022]], .016, 6), 1), gap: 0, bevel: .003, sink: -.004, depth: .010 })
mirror(car, { at: [.878, .945, -.640], size: [.098, .060, .054], root: [.752, .905, -.640], material: "plasticoEscuro", square: 2.5 })
const lay = path => path.map(([x, z]) => above([[x, z], [x, z + 1e-4]], 1)[0])
wiper(car, skin, lay, { from: [-.64, -.800], to: [-.08, -.950], pivot: [-.10, -1.040] })
wiper(car, skin, lay, { from: [.00, -.955], to: [.54, -.850], pivot: [.46, -.975] })
// Limpador de trás, deitado na beirada do vidro.
{
  const lie = path => onHatch(path, .02), arm = lie([[-.05, .985], [.10, 1.004], [.30, 1.010]]), out = (p, k) => { const n = skin.normal(p); return add(p, scale(n, k)) }
  car.put("preto", tube(arm.map((p, i) => out(p, lerp(.022, .016, i / arm.length))), t => lerp(.008, .0045, t), 8))
  car.put("preto", tube(lie([[.03, 1.010], [.38, 1.006]]).map(p => out(p, .009)), .0045, 6))
  car.put("preto", lathe([[.020, -.004], [.019, .018], [.010, .026], [0, .026]], 20).place(([x, y, z]) => { const p = arm[0]; return [p[0] + x, p[1] + y, p[2] + z] }))
}
// Barra da tampa, em cima da placa: esconde a luz e o trinco.
skin.moulding(car.mesh("pintura"), wrapped(tail, [[-.285, .838], [-.27, .842], [0, .846], [.27, .842], [.285, .838]], .03), [[-.004, -.016], [.012, -.014], [.021, -.006], [.021, .003], [.012, .011], [-.004, .014]])
badge(car, [0, .902, back(.902) + .001], 1, .038, .30)
// Antena atrás no teto, deitada para trás.
{ const p = above([[0, 1.02], [0, 1.0201]], 1)[0]; car.put("preto_Aerial", tube([p, [0, p[1] + .20, p[2] + .13], [0, p[1] + .36, p[2] + .25]], t => lerp(.0035, .0016, t), 6)); car.put("preto_Aerial", lathe([[.016, -.004], [.014, .006], [.006, .012], [0, .012]], 16).place(([x, y, z]) => [p[0] + x, p[1] + z, p[2] - y])) }
plate(car, "PlateFront", { at: [0, .400, chinWall(.400) - .012], end: -1, tilt: .04 })
plate(car, "PlateRear", { at: [0, .752, back(.752) + .004], end: 1 })
car.put("cromado_Pipe", tube([[-.43, .232, 1.48], [-.43, .230, 1.68], [-.43, .226, 1.800]], .021, 16))
car.points.Pipe = [-.43, .226, 1.800]

/* ---------- rodas ---------- */
wheels(car, (put, size) => {
  const width = .178, bead = .187, w = seat(width)
  tyre(put, { r: size, rim: bead, width })
  brake(put, { rim: bead })
  put("aroAco", barrel(bead, w - .002))
  // Liga leve de cinco raios largos, que abrem em Y perto da beirada.
  const swing = (a, path) => path.map(([p, q]) => [Math.cos(a) * p - Math.sin(a) * q, Math.sin(a) * p + Math.cos(a) * q])
  const wide = range(5, i => swing((i + .5) / 5 * Math.PI * 2, corners([[.074, -.013, .009], [.150, -.052, .014], [.164, -.030, .02], [.164, .030, .02], [.150, .052, .014], [.074, .013, .009]], .009, 4)))
  const notch = range(5, i => swing(i / 5 * Math.PI * 2, corners([[.120, 0, .004], [.162, -.013, .006], [.162, .013, .006]], .008, 4)))
  const rise = (x, y) => { const d = Math.hypot(x, y); return w - .010 + .012 * smooth((.165 - d) / .060) - .010 * smooth((.050 - d) / .014) + .005 * smooth((.180 - d) / .007) }
  put("aroLiga", stamped({ outline: ring(.185, 84), holes: [...wide, ...notch], seeds: [.180, .175, .170, .110, .090, .066, .058, .052, .046, .038].flatMap(d => ring(d, Math.round(d * 420))), rise, depth: .016, step: .022, turn: 14 }))
  put("friso", lathe([[.027, w - .013], [.026, w - .008], [.022, w - .006], [0, w - .0055]], 28))
  for (const i of range(4, k => k)) { const a = (i + .5) / 4 * Math.PI * 2; put("aroAco", lathe([[.0080, w - .016], [.0075, w - .006], [0, w - .0055]], 10).place(([x, y, z]) => [x + .044 * Math.cos(a), y + .044 * Math.sin(a), z])) }
})

/* ---------- escuro por trás ---------- */
const wells = AXLES.map(w => ({ z: w.z, y: HUB, r: ARCH, deep: .47, low: .20 }))
lining(car, skin, { from: -1.80, to: 1.69, floor: .220, inset: .03, wells, open: [{ from: nose, outline: head }] })
for (const w of wells) well(car, skin, w)

car.tell({
  wide: .826, rim: .187, tyre: .178, hood: [-.30, 1.23, -.90], exit: [-.84, .15, .72], covered: ["_PlateF"],
  surface: { defogger: [1.02, 1.25, .44, .034], seats: [.33, 1.05, .32, 1.10], far_window: [.90, 1.32, -.66, 1.01], far_post: [.37, .55], sheet: [-2.05, 3.90] },
  optics: { split: 9, bulb: [.585, .662, .050], blinker_bulb: [9, 9] },
})

// Linhas que o interior e as peças da oficina também seguem.
module.exports = {
  FLOURISH, skin, chin, heel, car, screen, spine, onScreen, onHatch, side, above, loop, chain, behind, back, stern,
  lines: { glassSide, glassTop, glassFoot, roofLine, roofRear, gateSide, shieldPane, lidPane, doorGlass, rearPane, doorTop },
}
if (require.main === module) car.save(process.argv[2] ?? path.resolve(__dirname, "../../../generated/lab"))
