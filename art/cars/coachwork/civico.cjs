// Marra Cívico Sim: o sedã nervoso de 2007. Para-brisa deitado quase na linha do capô,
// cintura que sobe até a traseira alta, farol em cunha, grade de fresta, aerofólio na tampa
// e lanterna em duas peças. Medidas e fotos de referência no README. Metros, +X à direita,
// +Y para cima, frente em -Z.

const path = require("node:path")
const { clamp, smooth, lerp, add, sub, scale, unit, range, span, Soup, roundedBox, lathe, tube } = require("../hatch-v3/shapes.cjs")
const { Skin, Mesh, curve, lane, rounded, welded, view, around, dense, flow, glide, corners, rails, arc, flipped, sweep } = require("./skin.cjs")
const { Car, sheet, lining, well, wheels, stamped, ring, seat, tyre, brake, barrel, nested, bowl, wiper, plate, mirror } = require("./details.cjs")
const { badge } = require("./marra.cjs")

const WHEELS = sheet("civico")
const AXLES = [WHEELS.front, WHEELS.rear], HUB = WHEELS.front.r
const ARCH = .364

/* ---------- volume ---------- */
const plan = curve([[-2.23, .62], [-2.05, .765], [-1.92, .828], [-1.79, .853], [-1.68, .864], [-1.57, .8685], [-1.24, .8695], [-.47, .870], [1.51, .871], [1.62, .866], [1.73, .855], [1.84, .840], [1.95, .817], [2.06, .781], [2.17, .72], [2.30, .60]])
// Vinco do ombro, que sobe do farol até a lanterna, e quanto ele fica para dentro do bojo.
const crease = curve([[-2.1, .660], [-1.95, .700], [-1.80, .735], [-1.652, .763], [-1.50, .792], [-1.29, .820], [-.896, .857], [-.645, .865], [0, .893], [.92, .933], [1.178, .943], [1.5, .946], [2.11, .950]])
const inset = curve([[-2.1, .040], [-1.74, .037], [-1.31, .036], [-.78, .040], [0, .058], [.63, .067], [1.29, .094], [1.66, .125], [1.85, .125], [2.045, .100], [2.2, .09]])
const bulge = curve([[-.01, 1], [0, 1], [.03, .72], [.06, .49], [.093, .29], [.14, .15], [.20, .05], [.27, 0], [.6, 0]])
const below = curve([[.16, -.090], [.20, -.066], [.23, -.040], [.27, -.027], [.30, -.0235], [.37, -.019], [.41, -.0145], [.527, -.005], [.63, 0]])
// Do ombro para cima: o degrau dos vidros, as portas que deitam e a virada do teto.
const cabinSide = curve([[0, 0], [.018, -.015], [.042, -.038], [.060, -.044], [.092, -.052], [.175, -.074], [.292, -.117], [.397, -.163], [.436, -.184], [.49, -.226], [.55, -.31], [.7, -.60]])
// Dobra de baixo das portas: a chapa entra até ela e volta para a soleira.
const fold = { high: curve([[-.987, .397], [.5, .455], [1.02, .471]]), low: curve([[-.975, .357], [.5, .385], [.992, .397]]) }
const pinch = (y, z) => {
  const high = fold.high(z), low = fold.low(z)
  return -.0115 * (y > high ? smooth((.66 - y) / (.66 - high)) : smooth((y - lerp(low, high, .25)) / (.75 * (high - low))))
}
// Beirada do vidro de trás e da tampa, de lado, para onde a coluna escorre.
const ledge = { x: curve([[1.0, .545], [1.26, .556], [1.5, .580], [1.7, .596], [1.8, .602], [1.95, .604], [2.05, .600], [2.2, .585]]), y: curve([[1.0, 1.385], [1.26, 1.312], [1.5, 1.205], [1.7, 1.118], [1.80, 1.062], [1.9, 1.026], [2.05, 1.006], [2.2, .990]]) }
const flank = (y, z) => {
  const yc = crease(z), wide = plan(z) + below(y), xc = wide - inset(z), up = y - yc
  let x
  if (up <= 0) x = wide - inset(z) * bulge(-up)
  else if (z < -1.08) x = xc - .28 * up
  else {
    const cabin = xc + cabinSide(up) - .036 * smooth((-z - .25) / .6) * smooth(up / .06)
    const k = smooth((z - 1.02) / .46)
    const tail = k > 0 ? xc - (xc - ledge.x(z)) * clamp(up / (ledge.y(z) - yc), 0, 1.6) ** 1.15 : 0
    x = lerp(cabin, tail, k)
    if (z < -.86) x = lerp(xc - .28 * up, x, smooth((z + 1.08) / .22))
  }
  let near = 9
  for (const w of AXLES) near = Math.min(near, Math.hypot(z - w.z, y - HUB))
  return x + pinch(y, z) * smooth((near - .44) / .07) * smooth((1.35 - Math.abs(z)) / .1) + flare(.435 - near) * smooth((y - .2) / .1)
}
const flare = curve([[-.4, 0], [-.006, 0], [.014, .0055], [.05, .0085], [.4, .0085]])

// Frente: um perfil só, do queixo ao pé do para-brisa, puxado para trás nos lados.
const bow = curve([[0, 0], [.18, .002], [.30, .018], [.43, .057], [.53, .093], [.60, .122], [.66, .158], [.70, .187], [.735, .217], [.771, .255], [.80, .292], [.828, .338], [.868, .45], [.95, .70]])
const nosePath = lane([[-1.90, .214], [-2.05, .220], [-2.175, .232], [-2.205, .262], [-2.217, .32], [-2.229, .385], [-2.234, .43], [-2.230, .475], [-2.212, .515], [-2.172, .556], [-2.144, .602], [-2.124, .650], [-2.096, .688], [-2.05, .729], [-2.00, .767], [-1.90, .820], [-1.80, .857], [-1.70, .885], [-1.60, .906], [-1.50, .920], [-1.42, .9225], [-1.34, .918], [-1.15, .906], [-.95, .903]], { soft: 16 })
const seamX = curve([[-2.10, .50], [-2.013, .523], [-1.807, .593], [-1.56, .650], [-1.31, .695], [-1.20, .712], [-.9, .725]])
const drop = curve([[-1.70, 0], [-1.5, .024], [-1.29, .050], [-1.0, .054], [-.8, .05]])
const crown = (x, z) => lerp(.020, .007, smooth((z + 1.62) / .30)) * (x / .70) ** 2 + drop(z) * clamp((x - seamX(z)) / (plan(z) - inset(z) - seamX(z)), 0, 1.35) ** 2.1
const bowSlope = curve([[0, 0], [.3, .2], [.53, .40], [.66, .62], [.735, .9], [.80, 1.2], [.868, 2.5], [.95, 3.5]])
// O farol fica quase em pé, e embaixo dele o para-choque avança numa prateleira inclinada.
const browse = curve([[.36, 0], [.427, .010], [.53, .052], [.63, .088], [.729, .105], [.80, .100], [.9, .10]])
const lampFoot = curve([[.40, .568], [.53, .586], [.63, .607], [.729, .633], [.818, .662]])
const recess = (x, y) => { const up = y - lampFoot(x); return browse(x) * smooth((up + .115) / .105) * smooth((.125 - up) / .115) - .046 * smooth((x - .74) / .07) * smooth((y - .67) / .06) }
const prow = (x, y, z) => nosePath(z - bow(x) - recess(x, y), y + crown(x, z)) / Math.sqrt(1 + .5 * bowSlope(x) ** 2)

// Traseira: tampa curta e alta, face quase em pé e o degrau do para-choque.
const sternAt = curve([[0, 0], [.20, .006], [.30, .015], [.40, .027], [.50, .041], [.60, .060], [.645, .072], [.70, .098], [.76, .145], [.80, .190], [.85, .28], [.9, .40]])
const tailPath = lane([[.9, 1.02], [1.4, 1.045], [1.66, 1.066], [1.78, 1.068], [1.866, 1.056], [2.0, 1.034], [2.095, 1.015], [2.117, .994], [2.124, .950], [2.149, .900], [2.158, .85], [2.165, .786], [2.172, .70], [2.184, .655], [2.208, .618], [2.248, .596], [2.262, .572], [2.262, .53], [2.252, .46], [2.236, .385], [2.222, .32], [2.19, .262], [2.10, .236], [1.9, .222]], { soft: 14 })
const stern = (x, y, z) => tailPath(z + sternAt(x), y + .019 * (x / .60) ** 2)

// Cabine: o para-brisa começa quase em cima da roda e o teto é um arco só até a tampa.
const ridge = curve([[-.75, 1.20], [-.52, 1.290], [-.40, 1.3335], [-.255, 1.366], [0, 1.408], [.14, 1.425], [.46, 1.440], [.80, 1.425], [.92, 1.409], [1.0, 1.396], [1.166, 1.358], [1.3, 1.318], [1.5, 1.24]])
const roof = (x, z) => ridge(z) - .034 * (x / .53) ** 2.4
const glassAt = curve([[.80, -1.56], [.90, -1.335], [.925, -1.287], [.980, -1.180], [1.065, -1.0], [1.153, -.80], [1.237, -.60], [1.311, -.417], [1.40, -.19]])
const screen = (x, y) => glassAt(y) + lerp(.128, .058, clamp((y - .935) / .38)) * (x / .70) ** 2.1
const aftAt = curve([[.90, 2.27], [1.0, 2.02], [1.082, 1.825], [1.137, 1.70], [1.219, 1.500], [1.305, 1.300], [1.355, 1.170], [1.42, .99]])
const aft = (x, y) => aftAt(Math.max(y, 1.045)) - lerp(.088, .045, clamp((y - 1.06) / .28)) * (x / .58) ** 2

// Dobras dos para-choques: atrás do canto da boca a chapa recua um fio dali para baixo, e
// atrás da roda há um rasgo em cunha.
const foreFold = z => lerp(.392, .408, clamp((z + 2.0) / .3)), aftFold = z => .487 + (z - 1.676) * .056
const pleat = (x, y, z) => {
  if (z < -1.5) return .006 * smooth((foreFold(z) + .004 - y) / .016) * smooth((x - .50) / .07)
  if (z < 1.60) return 0
  const high = aftFold(z), low = .445 + (z - 1.70) * .150
  return high - low < .002 ? 0 : .010 * smooth((high + .004 - y) / .016) * smooth((y - low) / (high - low)) * smooth((2.10 - z) / .10)
}

// Rebaixo da placa, na tampa de trás.
const tray = (x, y, z) => z < 2 ? 0 : .009 * smooth((.305 - x) / .034) * smooth((.872 - y) / .020) * smooth((y - .668) / .040)

const skin = new Skin((x, y, z) => {
  const body = z < .3 ? prow(x, y, z) : stern(x, y, z)
  const cabin = rounded(y - roof(x, z), Math.max((screen(x, y) - z) / 2.2, (z - aft(x, y)) / 2.4), .012)
  const r = lerp(lerp(.020, .030, smooth((z - 1.55) / .25)), .050, smooth((y - 1.05) / .12))
  return rounded(rounded(x - flank(y, z), welded(body, cabin, .006), r) + pleat(x, y, z) + tray(x, y, z), .196 - y, .014)
})

const car = new Car("civico", WHEELS)

/* ---------- linhas de corte ---------- */
const nose = around({ end: -1, straight: .45, pivot: -1.78, turn: .30, dive: .12 })
const tail = around({ end: 1, straight: .50, pivot: 1.78, turn: .28, dive: .12 })
const foreside = view([-1, -.6, .5]), hindside = view([-1, -.50, -.45]), bonnet = view([-.20, -1, .50]), gate = view([-.30, -.75, -1])
const side = (path, step) => skin.trace("side", path, step)
const above = (path, step) => skin.trace("top", path, step)
const ahead = (path, step) => skin.trace("front", path, step)
const behind = (path, step) => skin.trace("rear", path, step)
// Pontos da folha que dá a volta na ponta, achados de frente ou de lado.
const sheetAt = look => ({ x: (x, y) => look.flat((look === nose ? ahead : behind)([[x, y], [x + 1e-4, y]], 1)[0]), z: (z, y) => look.flat(side([[z, y], [z + 1e-4, y]], 1)[0]) })
const N = sheetAt(nose), A = sheetAt(tail)
const wrapped = (look, path, step = .012) => dense(path, step).map(q => skin.at(look, q))
const rev = path => [...path].reverse(), last = path => path[path.length - 1]
const tidied = path => path.filter((p, i, all) => { const q = all[(i + 1) % all.length]; return Math.hypot(...p.map((v, k) => v - q[k])) > 1e-4 })
const loop = path => tidied([...path, ...rev(flipped(path))])
const chain = (...parts) => parts.flatMap((p, i) => i ? p.slice(1) : p)
const turn = y => Math.asin((y - HUB) / ARCH) * 180 / Math.PI
const rim = (w, from, to, n = 40) => side(arc(w.z, HUB, ARCH, from, to, n), 1)
const reach = y => Math.sqrt(ARCH ** 2 - (y - HUB) ** 2)
const [f, r] = [WHEELS.front.z, WHEELS.rear.z]
const centre = (a, b, look, n) => { const eye = view(look), [u, v] = [a, b].map(eye.flat); return span(n, 0, 1).map(t => skin.at(eye, [0, lerp(u[1], v[1], t)])).map(p => [0, p[1], p[2]]) }

// Farol em cunha: alto do lado da grade, e a ponta já em cima do para-lama.
const eyeTop = glide([N.x(.500, .700), N.x(.530, .709), N.x(.630, .7265), N.x(.729, .7455), N.z(-1.725, .7575), N.z(-1.672, .7625)], .010)
const eyeTip = glide([N.z(-1.672, .7625), N.z(-1.653, .756), N.z(-1.651, .738), N.z(-1.670, .698), N.z(-1.700, .6735), N.z(-1.737, .653)], .010)
const eyeFoot = glide([N.z(-1.737, .653), N.x(.729, .633), N.x(.630, .607), N.x(.530, .586), N.x(.427, .571)], .010)
const eyeInner = glide([N.x(.427, .571), N.x(.461, .635), N.x(.500, .700)], .010)
const eyeLine = [eyeTop, eyeTip, eyeFoot, eyeInner].map(path => wrapped(nose, path, .1))

// Capô curto: da borda em cima da grade, pela linha do para-lama, até a grade de água.
const lip = chain(wrapped(nose, glide([[0, N.x(0, .677)[1]], N.x(.15, .679), N.x(.30, .684), N.x(.45, .692), N.x(.500, .700)], .012), .1))
const corner = last(lip)
const hoodSide = above(flow([[corner[0], corner[2]], [.527, -1.962], [.557, -1.88], [.593, -1.775], [.650, -1.55], [.695, -1.31], [.713, -1.19]]))
const onScreen = path => skin.drape("screen", dense(path, .012).map(([x, y]) => [x, y, screen(Math.abs(x), y)]))
const glassSide = onScreen(flow([[.706, .938], [.690, 1.000], [.664, 1.090], [.630, 1.185], [.584, 1.300]]))
const glassTop = onScreen(flow([[.584, 1.300], [.45, 1.314], [.25, 1.324], [0, 1.329]]))
const glassFoot = onScreen(flow([[0, .922], [.30, .922], [.56, .927], [.706, .938]]))
const hinge = glassSide[0]
const hoodRear = above(flow([[.713, -1.19], [.650, -1.270], [.50, -1.362], [.30, -1.418], [0, -1.440]]))
const hoodMiddle = centre(last(hoodRear), lip[0], [0, -1, .7], 90)

// Portas: a cintura sobe reta, e a porta de trás foge da roda.
const beltY = curve([[-1.044, .893], [-.897, .8975], [-.5, .9175], [0, .939], [.5, .960], [.916, .981], [1.268, .997]])
const belt = (a, b) => side(span(Math.max(2, Math.ceil(Math.abs(b - a) / .02)), a, b).map(z => [z, beltY(z)]), 1)
const DOOR = -.853, POST = .287, TAIL = 1.268
const shut = side(flow([[DOOR, beltY(DOOR)], [-.887, .824], [-.904, .690], [-.901, .519], [-.880, .385], [-.852, .312], [-.820, .290]]))
const post = side(flow([[POST, beltY(POST)], [.252, .870], [.229, .760], [.225, .640], [.236, .500], [.248, .390], [.259, .296]]))
const doorFoot = side(flow([[-.820, .290], [-.3, .2915], [.259, .296]]))
const rearFoot = side(flow([[.259, .296], [.50, .302], [.69, .315], [.774, .331]]))
const rearShut = side(flow([[.774, .331], [.832, .357], [.921, .462], [1.000, .556], [1.081, .645], [1.148, .724], [1.203, .812], [1.245, .910], [TAIL, beltY(TAIL)]]))
// Vão dos vidros: uma moldura preta só, da ponta em cima do para-lama até a coluna de trás.
const TIP = [-1.046, .908]
const houseTop = side(flow([TIP, [-1.006, .950], [-.897, 1.013], [-.80, 1.062], [-.69, 1.112], [-.50, 1.191], [-.38, 1.235], [-.24, 1.274], [0, 1.318], [.22, 1.339], [.45, 1.345], [.68, 1.337], [.90, 1.313], [1.00, 1.297], [1.09, 1.262], [1.165, 1.216], [1.222, 1.160], [1.256, 1.100], [1.271, 1.050], [TAIL, beltY(TAIL)]]))
const beltTip = [side([TIP, [TIP[0] + 1e-4, TIP[1]]], 1)[0], ...belt(-1.030, DOOR)]

// Calha do teto, e o vidro de trás que desce até a tampa.
const DRIP = curve([[-.33, .584], [0, .556], [.5, .529], [1.0, .526], [1.2, .538]])
const onAft = path => skin.drape("hatch", dense(path, .012).map(([x, y]) => [x, y, aft(Math.abs(x), y)]))
const aftSide = onAft(flow([[.536, 1.338], [.556, 1.270], [.576, 1.195], [.592, 1.125], [.602, 1.072]]))
const aftTop = onAft(flow([[.536, 1.338], [.40, 1.346], [.20, 1.352], [0, 1.354]]))
const aftFoot = onAft(flow([[.602, 1.072], [.45, 1.074], [.20, 1.077], [0, 1.078]]))
const roofLine = above(span(30, glassTop[0][2] + .004, aftSide[0][2] - .004).map(z => [DRIP(z), z]), .05)
const pillarTop = [glassTop[0], roofLine[0]]

// Tampa do porta-malas: desce pela lanterna e fecha em curva em cima do para-choque.
const lidCorner = last(aftSide)
const lidTop = above(flow([[lidCorner[0], lidCorner[2]], [.604, 1.90], [.602, 2.00], [.600, 2.045]]))
const LAMP = { top: .9265, foot: .731 }
const seamX2 = curve([[.700, .530], [LAMP.foot, .537], [.80, .552], [.86, .567], [LAMP.top, .586], [.98, .597]])
const seam = (from, to, n = 14) => span(n, from, to).map(y => A.x(seamX2(y), y))
const lidDown = wrapped(tail, flow([tail.flat(last(lidTop)), A.x(.5975, .985), ...seam(.960, LAMP.top, 3)]), .012)
const lampSeam = seam(LAMP.top, LAMP.foot)
const lidLow = flow([A.x(.537, LAMP.foot), A.x(.530, .700), A.x(.508, .664), A.x(.470, .631), A.x(.425, .6185), [A.x(.34, .6175)[0], .6175 + A.x(.34, .6175)[1] - .6175]], .010)
const lidFoot = chain(wrapped(tail, lidLow, .1), behind([[.34, .6175], [0, .6175]], .014))
// Lanterna de fora, na lateral, e a de dentro, na tampa.
const outerTop = glide([A.x(.586, LAMP.top), A.x(.618, .9245), A.x(.650, .914), A.z(2.035, .874), A.z(1.985, .792), A.z(1.965, .745)], .010)
const outerFoot = glide([A.z(1.965, .745), A.z(1.972, .733), A.x(.780, LAMP.foot), A.x(.650, LAMP.foot), A.x(.537, LAMP.foot)], .010)
const innerLamp = glide([A.x(.586, LAMP.top), A.x(.50, .9275), A.x(.437, .9275), A.x(.402, .922), A.x(.383, .906), A.x(.362, .866), A.x(.348, .838), A.x(.356, .831), A.x(.427, .8295), A.x(.467, .812), A.x(.506, .769), A.x(.537, LAMP.foot)], .010)

// Emendas dos para-choques com a lateral.
const foreSeam = side(flow([[-1.737, .653], [-1.712, .632], [-1.66, .6265], [f - reach(.624), .624]]))
const aftSeam = side(flow([[1.965, .745], [1.940, .694], [1.915, .668], [1.880, .655], [1.72, .646], [r + reach(.637), .637]]))

/* ---------- vincos ---------- */
// Fileiras ao longo do ombro, da dobra das portas e das quinas: sem elas o reflexo sai picado.
const ALONG = [-.20, -.16, -.125, -.095, -.07, -.048, -.030, -.016, -.006, .004, .014, .026, .040]
const shoulder = (from, to, offsets = ALONG) => offsets.flatMap(d => side(span(Math.ceil((to - from) / .024), from, to).map(z => [z, crease(z) + d]), 1))
const creased = (from, to) => [-.05, .18, .30, .42, .54, .66, .78, .90, 1.02, 1.35, 1.9].flatMap(t => side(span(Math.ceil((to - from) / .028), from, to).map(z => [z, lerp(fold.low(z), fold.high(z), t)]), 1))
const lips = AXLES.map(w => side(rails(arc(w.z, HUB, .428, -2, 182, 60), [-.022, -.010, .002, .010], .022), 1))

/* ---------- chapa ---------- */
const PAINT = { gap: .0045, bevel: .0022, depth: .014 }
const paint = car.mesh("pintura")
const twin = (name, draw) => car.pair(name, draw)
twin("pintura", mesh => skin.panel(mesh, { ...PAINT, from: bonnet, halved: true, outline: tidied(chain(lip, hoodSide, hoodRear, hoodMiddle)), step: .05, most: 9000 }))

// Para-lama: por cima do farol, pela linha do capô, e para cima até a ponta do vidro.
const cowl = [last(hoodSide), ...skin.drape(foreside, [scale(add(last(hoodSide), hinge), .5)]), hinge]
const SILL = .290, FOOT = .214
const fender = tidied(chain(rev(hoodSide), [hoodSide[0], ...eyeLine[0]], eyeLine[1], foreSeam, rev(rim(WHEELS.front, turn(SILL), 180 - turn(.624))), side([[f + reach(SILL), SILL], [-.820, SILL]]), rev(shut), rev(beltTip), [beltTip[0], hinge], rev(cowl)))
twin("pintura", mesh => skin.panel(mesh, { ...PAINT, from: foreside, outline: fender, seeds: [...lips[0], ...shoulder(-1.62, -.88)], most: 9000 }))

const CUPS = [[.040, .828], [.968, .872]]
const cup = CUPS.map(([z, y]) => side(ring(1, 36).map(([a, b]) => [z + a * .052, y + b * .036]), 1))
const frontDoor = chain(rev(shut), belt(DOOR, POST), post, rev(doorFoot)).slice(0, -1)
const rearDoor = chain(rearFoot, rearShut, belt(TAIL, POST), post).slice(0, -1)
twin("pintura", mesh => skin.panel(mesh, { ...PAINT, from: "shoulder", outline: frontDoor, holes: [cup[0]], seeds: [...shoulder(-.84, .22), ...creased(-.86, .22)], most: 9000 }))
twin("pintura", mesh => skin.panel(mesh, { ...PAINT, from: "shoulder", outline: rearDoor, holes: [cup[1]], seeds: [...shoulder(.31, 1.16), ...creased(.27, .86), ...lips[1]], most: 9000 }))

// Lateral: coluna da frente, beirada do teto, coluna de trás, para-lama e soleira.
const cap = side(ring(.078, 40, [1.418, .870]))
const quarter = tidied(chain(glassSide, pillarTop, roofLine, [last(roofLine), ...aftSide], lidTop, lidDown, wrapped(tail, outerTop, .1), aftSeam, rim(WHEELS.rear, turn(.637), 180 - turn(FOOT)),
  side([[r - reach(FOOT), FOOT], [f + reach(FOOT), FOOT]]), rim(WHEELS.front, turn(FOOT), turn(SILL), 6), side([[f + reach(SILL), SILL], [-.820, SILL]]), doorFoot, rearFoot, rearShut, rev(houseTop), [beltTip[0], hinge]))
const haunch = span(26, 1.08, 2.02).flatMap(z => [.10, .28, .46, .64, .82].map(t => { const yc = crease(z); return side([[z, lerp(yc, ledge.y(z), t)], [z + 1e-4, lerp(yc, ledge.y(z), t)]], 1)[0] }))
const shell = holes => skin.panel(new Mesh(), { ...PAINT, from: hindside, outline: quarter, holes, turn: 10.5, most: 14500, seeds: [...shoulder(1.30, 1.94), ...lips[1], ...haunch] })
// A tampa do tanque fica do lado esquerdo.
car.put("pintura", shell([])).put("pintura", shell([cap]).mirrored())
car.put("pintura", skin.panel(new Mesh(), { ...PAINT, from: "side", outline: cap, gap: .003 }).mirrored())

// Teto, entre as duas calhas pretas.
const roofFront = above(flow([[0, last(glassTop)[2] + .010], [.3, glassTop[Math.floor(glassTop.length * .5)][2] + .010], [DRIP(-.3) - .010, glassTop[0][2] + .010]]))
const roofRear = above(flow([[DRIP(1.14) - .010, aftSide[0][2] - .010], [.35, aftTop[Math.floor(aftTop.length * .36)][2] - .010], [0, last(aftTop)[2] - .010]]))
skin.panel(paint, { ...PAINT, from: "top", outline: loop(chain(roofFront, above(span(30, glassTop[0][2] + .010, aftSide[0][2] - .010).map(z => [DRIP(z) - .010, z]), .05), roofRear)), step: .07 })

// Tampa de trás, com a dobra na altura das lanternas.
const lidFront = above(flow([[0, last(aftFoot)[2] + .012], [.30, aftFoot[Math.floor(aftFoot.length * .5)][2] + .012], [lidCorner[0], lidCorner[2]]]))
const lidHalf = tidied(chain(lidFront, lidTop, lidDown, wrapped(tail, innerLamp, .1), lidFoot, centre([0, .6175, last(lidFoot)[2]], lidFront[0], [0, -.8, -1], 40)))
const sheen = [[.64, .44], [.668, .30], [.682, .30], [.696, .30], [.712, .48], [.76, .30], [.80, .30], [.845, .34], [.852, .34], [.857, .34], [.862, .34], [.867, .34], [.873, .34], [.882, .34], [.895, .34], [.910, .34], [.930, .36], [.950, .56], [.970, .56], [.985, .56]].flatMap(([y, far]) => behind([[.012, y], [far, y]], .022))
  .concat([.268, .277, .286, .295, .305, .316].flatMap(x => behind([[x, .69], [x, .845]], .022)))
twin("pintura", mesh => skin.panel(mesh, { ...PAINT, from: gate, halved: true, outline: lidHalf, seeds: sheen, most: 14000 }))

// Fileira de pontos numa altura que muda ao longo da folha: `line(z)` diz qual.
const level = (look, from, to, line, n) => span(n, from, to).map(s => {
  let v = .4, p
  for (let k = 0; k < 8; k++) { p = skin.at(look, [s, v]); v += line(p[2]) - p[1] }
  return p
})

/* ---------- para-choques ---------- */
const CHIN = .236, HEEL = .262
const at = (look, path, step = .012) => wrapped(look, flow(path, step), .1)
const grow = (path, r) => corners(path.map(([s, v], i) => [s, v, Array.isArray(r) ? r[i] : r]), .02, 5)
const closed = (look, path, step = .012) => wrapped(look, dense(path, step, true), .1)
// Duas frestas finas, que sobem até o canto do farol e mergulham no emblema.
const slit = glide([N.x(.060, .600), N.x(.070, .624), N.x(.110, .6355), N.x(.200, .6410), N.x(.300, .6480), N.x(.385, .6590), N.x(.430, .6690), N.x(.442, .667), N.x(.436, .653), N.x(.405, .629), N.x(.340, .607), N.x(.240, .590), N.x(.150, .5790), N.x(.090, .575), N.x(.064, .580)], .010, true)
const grilles = [slit, slit.map(([s, v]) => [-s, v])].map(path => wrapped(nose, path, .1))
const MOUTH = [[-.497, .410], [0, .415], [.497, .410], [.526, .306], [.500, .294], [0, .290], [-.500, .294], [-.526, .306]]
const mouth = closed(nose, corners(MOUTH.map(([x, y], i) => [Math.sign(x) * N.x(Math.abs(x), y)[0], N.x(Math.abs(x), y)[1], [.030, .3, .030, .012, .03, .3, .03, .012][i]]), .02, 5))
const chinFoot = wrapped(nose, [N.z(f - reach(CHIN), CHIN), N.x(.60, CHIN), [0, N.x(0, CHIN)[1]]])
const fore = loop(chain(lip, rev(eyeLine[3]), rev(eyeLine[2]), foreSeam, rim(WHEELS.front, 180 - turn(.624), 180 - turn(CHIN)), chinFoot))
const bands = (look, rows) => { const all = rows.flatMap(([y, x]) => { const [s, v] = look === nose ? N.x(x, y) : A.x(x, y); return wrapped(look, [[0, v], [s, v]], .02) }); return [...all, ...flipped(all)] }
const foreCrease = [-.016, -.010, -.004, .002, .008].flatMap(d => level(nose, N.x(.545, .40)[0], N.z(-1.725, .40)[0], z => foreFold(z) + d, 30))
skin.panel(paint, { ...PAINT, from: nose, outline: fore, holes: [...grilles, mouth], seeds: bands(nose, [[.47, .74], [.50, .72], [.525, .70], [.548, .68], [.565, .40], [.430, .76]]).concat(foreCrease, flipped(foreCrease)), step: .045, turn: 9.5, most: 14500 })

const aftEdge = A.z(r + reach(HEEL), HEEL)
const heelFoot = chain(wrapped(tail, [aftEdge, A.x(.735, HEEL)]), at(tail, [A.x(.735, HEEL), A.x(.700, .284), A.x(.655, .345), A.x(.615, .3625)]), wrapped(tail, [A.x(.615, .3625), [0, A.x(0, .366)[1]]]))
const rump = loop(chain(rev(lidFoot), rev(wrapped(tail, outerFoot, .1)), aftSeam, rim(WHEELS.rear, turn(.637), turn(HEEL)), heelFoot))
const aftCrease = [-.030, -.020, -.014, -.008, -.002, .004, .010].flatMap(d => level(tail, A.z(1.715, .48)[0], A.z(2.06, .48)[0], z => aftFold(z) + d, 26))
skin.panel(paint, { ...PAINT, from: tail, outline: rump, seeds: bands(tail, [[.606, .60], [.598, .66], [.588, .70], [.575, .72], [.55, .72], [.50, .74]]).concat(aftCrease, flipped(aftCrease)), step: .045, most: 14000 })
// Por baixo, o difusor de plástico preto, mais para dentro.
skin.panel(car.mesh("plasticoEscuro"), { from: tail, outline: loop(chain(wrapped(tail, [[0, A.x(0, .374)[1]], A.x(.612, .372)]), wrapped(tail, [A.x(.612, .372), A.x(.705, .292), A.x(.715, .241)]), wrapped(tail, [A.x(.715, .241), [0, A.x(0, .241)[1]]]))), gap: 0, bevel: 0, sink: .030, depth: .010, step: .10, turn: 22 })

/* ---------- vidros ---------- */
const PANEL = { gap: 0, bevel: 0, wall: false }, RUBBER = { gap: .002, bevel: .002, depth: .012 }
const shield = loop(chain(rev(glassTop), rev(glassSide), rev(glassFoot)))
const shieldPane = loop(onScreen(flow([[0, 1.306], [.25, 1.302], [.45, 1.291], [.553, 1.278], [.598, 1.190], [.635, 1.090], [.661, 1.000], [.674, .960], [.56, .951], [.30, .946], [0, .946]])))
skin.panel(car.mesh("trim"), { ...RUBBER, from: "screen", outline: shield, holes: [shieldPane] })
skin.panel(car.mesh("vidroEscuro"), { ...PANEL, from: "screen", outline: shieldPane, sink: .005 })
const aftGlass = loop(chain(rev(aftTop), aftSide, aftFoot))
const aftPane = loop(onAft(flow([[0, 1.332], [.24, 1.330], [.43, 1.323], [.508, 1.312], [.533, 1.250], [.554, 1.180], [.570, 1.118], [.574, 1.098], [.45, 1.100], [.20, 1.103], [0, 1.104]])))
skin.panel(car.mesh("trim"), { ...RUBBER, gap: .003, from: "hatch", outline: aftGlass, holes: [aftPane] })
skin.panel(car.mesh("vidroEscuro"), { ...PANEL, from: "hatch", outline: aftPane, sink: .004 })

// Molduras pretas das portas, com a emenda na coluna do meio.
const splitAt = [.376, 1.3435], cutTop = houseTop.findIndex(p => p[2] >= splitAt[0])
const split = side([[POST, beltY(POST)], [.3335, 1.170], splitAt])
const frames = [
  tidied(chain(beltTip, belt(DOOR, POST), split, [houseTop[cutTop], ...rev(houseTop.slice(0, cutTop))])),
  tidied(chain(rev(split), belt(POST, TAIL), rev(houseTop.slice(cutTop)))),
]
const opening = (path, r) => side(dense(corners(path, r), .014, true), .1)
const sill = z => beltY(z) + .024
const sail = opening([[-.985, .928, .010], [-.712, sill(-.712), .006], [-.706, 1.081, .006], [-.80, 1.041, .10], [-.90, .992, .10]], .01)
const doorGlass = opening([[-.655, sill(-.655), .008], [.198, sill(.198), .010], [.296, 1.3165, .012], [.20, 1.3160, .30], [0, 1.2965, .30], [-.26, 1.2460, .30], [-.48, 1.1760, .30], [-.648, 1.1060, .008]], .01)
const rearGlass = opening([[.362, sill(.362), .010], [1.046, sill(1.046), .006], [1.086, 1.2385, .008], [1.00, 1.2740, .10], [.90, 1.2910, .20], [.68, 1.3145, .40], [.45, 1.3220, .40], [.420, 1.3215, .012]], .01)
const quarterGlass = opening([[1.076, sill(1.076), .006], [1.246, sill(1.246), .016], [1.233, 1.106, .10], [1.196, 1.168, .06], [1.114, 1.2255, .006]], .01)
twin("trim", mesh => skin.panel(mesh, { ...RUBBER, from: "roofside", outline: frames[0], holes: [sail, doorGlass], sink: .002 }))
twin("trim", mesh => skin.panel(mesh, { ...RUBBER, from: "roofside", outline: frames[1], holes: [rearGlass, quarterGlass], sink: .002 }))
for (const pane of [sail, doorGlass, rearGlass, quarterGlass]) twin("vidroEscuro", mesh => skin.panel(mesh, { ...PANEL, from: "side", outline: pane, sink: .006 }))
// Borracha da cintura e contorno do vão.
for (const [a, b] of [[-.840, POST - .004], [POST + .004, 1.262]]) twin("trim", mesh => skin.moulding(mesh, side(span(Math.ceil((b - a) / .03), a, b).map(z => [z, beltY(z) + .0115]), 1), [[-.003, -.0095], [.004, -.008], [.006, 0], [.004, .008], [-.003, .0095]]))
// Grade preta de água entre o capô e o para-brisa.
skin.panel(car.mesh("preto"), { from: "top", outline: loop(chain(rev(hoodRear), cowl.slice(1), rev(glassFoot))), gap: .003, bevel: .001, depth: .01, sink: .005, turn: 14 })
// Calhas do teto, que seguem pela beirada do vidro de trás.
const gutter = z => DRIP(z) - .005
twin("trim", mesh => skin.moulding(mesh, above(span(36, glassTop[0][2] + .012, aftSide[0][2] - .012).map(z => [gutter(z), z]), .05), [[-.004, -.008], [.002, -.007], [.0035, 0], [.002, .007], [-.004, .008]], { up: [1, .2, 0] }))

/* ---------- faróis e grade ---------- */
const head = wrapped(nose, chain(eyeTop, eyeTip, eyeFoot, eyeInner).slice(0, -1), .1)
twin("cromado", mesh => skin.panel(mesh, { from: nose, outline: head, gap: .004, bevel: 0, sink: .095, depth: -.092 }))
twin("lens", mesh => skin.panel(mesh, { from: nose, outline: head, gap: .0025, bevel: .003, depth: .012, sink: -.001, step: .03 }))
// Aro preto em volta de cada canhão: é ele que desenha o farol de longe.
const bezel = ({ at, way, size: [a, b], square = 2 }) => twin("preto", () => {
  const z = unit(way), x = unit([z[2], 0, -z[0]]), y = [z[1] * x[2], z[2] * x[0] - z[0] * x[2], -z[1] * x[0]]
  const power = (v, e) => Math.sign(v) * Math.abs(v) ** e, soup = new Soup()
  soup.grid([[.985, -.003], [1.0, .0015], [1.10, .0015], [1.13, -.010]].map(([k, w]) => ring(1, 40).map(([c, s]) => add(at, add(add(scale(x, a * k * power(c, 2 / square)), scale(y, b * k * power(s, 2 / square))), scale(z, w))))), true)
  return soup
})
for (const eye of [
  { at: [.512, .641, -2.00], way: [.10, .06, -1], size: [.040, .040], deep: .034 },
  { at: [.632, .668, -1.88], way: [.24, .10, -1], size: [.062, .044], deep: .044, square: 3.2 },
]) { const set = nested(skin, nose, eye); bowl(car, 1, set); bowl(car, -1, set); bezel(set) }
{ const set = nested(skin, nose, { at: [.752, .700, -1.76], way: [.62, .14, -1], size: [.030, .030], deep: .028, square: 2.6 }); for (const s of [1, -1]) bowl(car, s, { ...set, lit: "pisca", bulb: .42 }); bezel(set) }
for (const path of grilles) skin.panel(car.mesh("preto"), { from: nose, outline: path, gap: 0, bevel: 0, sink: .034, depth: -.032, step: .04 })
twin("plasticoEscuro", mesh => skin.moulding(mesh, wrapped(nose, [N.x(.090, .6055), N.x(.24, .6155), N.x(.400, .643)], .02), [[-.033, -.0035], [-.016, -.0035], [-.014, 0], [-.016, .0035], [-.033, .0035]]))
skin.panel(car.mesh("caixaRoda"), { from: nose, outline: mouth, gap: .001, bevel: .001, sink: .055, depth: -.054, step: .05 })
const frontZ = (x, y) => ahead([[Math.abs(x), y], [Math.abs(x) + 1e-4, y]], 1)[0][2]
for (const y of [.322, .350, .378]) {
  const soup = new Soup(), far = y < .33 ? .500 : .345, rows = span(36, -far, far).map(x => { const z = frontZ(x, y); return [[-.0045, .020], [.0045, .020], [.0045, .050], [-.0045, .050]].map(([h, d]) => [x, y + h, z + d]) })
  soup.grid(rows.map(q => [...q, q[0]])); car.put("plasticoEscuro", soup)
}
// Faróis de neblina ovais, nas pontas da boca.
for (const s of [1, -1]) {
  const lean = .34, place = ([x, y, z]) => [s * (.428 + x * 1.55 * Math.cos(lean) - z * Math.sin(lean)), .352 + y, frontZ(.428, .352) + .020 + x * 1.55 * Math.sin(lean) - z * Math.cos(lean)]
  car.put("cromado", lathe([[.029, -.020], [.0325, .002], [.031, .005], [.028, .003], [.017, -.012], [0, -.016]], 32).place(place))
  car.put("lens", lathe([[.0285, .003], [.022, .007], [0, .009]], 32).place(place))
}
{
  const shield = corners([[-.062, .655], [.062, .655], [.066, .610], [.046, .566], [0, .552], [-.046, .566], [-.066, .610]], .016, 6)
  const lay = k => wrapped(nose, shield.map(([x, y]) => [x * k, N.x(0, .607 + (y - .607) * k)[1]]), .1)
  skin.panel(car.mesh("preto"), { from: nose, outline: lay(1), gap: 0, bevel: .003, sink: -.004, depth: .030, step: .02 })
  badge(car, [0, .607, frontZ(0, .607) - .010], -1, .043, .30)
}

/* ---------- lanternas ---------- */
// Uma peça na lateral, com a faixa clara embaixo, e outra na tampa, em ponta.
const seamPath = lampSeam.map(([s, v], i) => [s, v])
const outerLamp = [...outerTop, ...outerFoot.slice(1), ...rev(seamPath).slice(1, -1)]
const innerPath = [...innerLamp, ...rev(seamPath).slice(1, -1)]
const clear = corners([[...A.x(.5625, .7455), .008], [...A.x(.7770, .7455), .010], [...A.x(.7700, .7800), .016], [...A.x(.7450, .7980), .012], [...A.x(.5760, .7980), .010]], .01, 5)
const bulb = ring(1, 32).map(([a, b]) => { const [s, v] = A.x(.607, .7715); return [s + a * .0170, v + b * .0150] })
const flash = ring(1, 28).map(([a, b]) => { const [s, v] = A.x(.712, .7710); return [s + a * .0270, v + b * .0125] })
const cell = (name, outline, holes = [], sink = -.001) => twin(name, mesh => skin.panel(mesh, { from: tail, outline: closed(tail, outline, .01), holes: holes.map(h => closed(tail, h, .01)), gap: .0018, bevel: .002, depth: .014, sink, step: .03 }))
for (const path of [outerLamp, innerPath]) twin("preto", mesh => skin.panel(mesh, { from: tail, outline: closed(tail, path, .01), gap: 0, bevel: 0, sink: .026, depth: -.023, step: .04 }))
const stop = corners([[...A.x(.598, .815), .014], [...A.x(.748, .815), .020], [...A.x(.712, .868), .020], [...A.x(.640, .902), .016], [...A.x(.606, .908), .012]], .012, 5)
cell("lanterna", outerLamp, [clear, stop])
cell("brake", stop)
cell("lanternaBranca", clear, [bulb, flash])
cell("lanternaBranca", bulb)
cell("pisca", flash)
cell("lanterna", innerPath)

/* ---------- aerofólio ---------- */
const WING = {
  front: curve([[0, 1.972], [.30, 1.960], [.52, 1.920], [.62, 1.895], [.70, 1.900]]), rear: curve([[0, 2.196], [.25, 2.188], [.45, 2.166], [.58, 2.132], [.65, 2.090], [.70, 2.030]]),
  nose: curve([[0, 1.0800], [.30, 1.0785], [.52, 1.0760], [.60, 1.0560], [.66, 1.012], [.70, .972]]), lip: curve([[0, 1.0540], [.35, 1.0520], [.52, 1.0455], [.60, 1.0200], [.66, .972], [.70, .948]]),
  thick: curve([[0, .024], [.45, .024], [.56, .040], [.63, .050], [.70, .040]]),
}
const foil = [...span(9, 0, 1).map(t => [t ** 1.3, 1]), ...span(9, 1, 0).map(t => [t ** 1.3, 0])]
sweep(car.mesh("pintura_Wing"), span(60, -1, 1).map(t => {
  const x = .705 * Math.sign(t) * (1 - (1 - Math.abs(t)) ** 1.35), a = Math.abs(x), [z0, z1, y0, y1, h] = ["front", "rear", "nose", "lip", "thick"].map(k => WING[k](a))
  return foil.map(([u, up]) => {
    const body = lerp(y0, y1, u) + .010 * Math.sin(Math.PI * u) * (1 - u), edge = Math.sqrt(clamp(1 - ((.10 - u) / .10 > 0 ? (.10 - u) / .10 : 0) ** 2)) * (u > .96 ? lerp(1, .72, (u - .96) / .04) : 1)
    return [x, up ? body - h * .30 * (1 - edge) : body - h * (.30 + .70 * edge), lerp(z0, z1, u)]
  })
}), { round: true })
// A terceira luz de freio acompanha a curva da lâmina.
sweep(car.mesh("refletor_Wing"), span(18, -.168, .168).map(x => {
  const z = WING.rear(Math.abs(x)), y = WING.lip(Math.abs(x)) - .0125
  return corners([[-.0060, -.010, .001], [-.0060, .0030, .002], [.0060, .0030, .002], [.0060, -.010, .001]], .002, 3).map(([h, d]) => [x, y + h, z + d])
}), { round: false })

/* ---------- nome da versão ---------- */
// SIM em letras inclinadas: vermelho com contorno cromado na tampa e na fresta, e um
// adesivo no pé da porta de trás. `place` leva [ao longo, para cima], em metros, à chapa.
const LETTERS = {
  S: [[0, 0], [.68, 0], [.68, .61], [.23, .61], [.23, .78], [.68, .78], [.68, 1], [0, 1], [0, .39], [.45, .39], [.45, .22], [0, .22]],
  I: [[0, 0], [.24, 0], [.24, 1], [0, 1]],
  M: [[0, 0], [.22, 0], [.22, .60], [.48, .18], [.74, .60], [.74, 0], [.96, 0], [.96, 1], [.76, 1], [.48, .54], [.20, 1], [0, 1]],
}
const word = (text, high, place) => {
  const wide = k => Math.max(...LETTERS[k].map(p => p[0])), long = [...text].reduce((sum, k) => sum + wide(k) + .17, -.17)
  let x = -long / 2
  return [...text].map(k => {
    const from = x
    x += wide(k) + .17
    return place(dense(corners(LETTERS[k].map(([u, v]) => [(from + u + .20 * (v - .5)) * high, (v - .5) * high]), .05 * high, 2), high * .3, true))
  })
}
const NAMES = [
  [tail, word("SIM", .034, path => behind(path.map(([u, v]) => [.392 + u, .668 + v]), 1)), 0],
  [nose, word("SIM", .0195, path => ahead(path.map(([u, v]) => [-.312 - u, .6265 + v + u * .09]).map(([x, y]) => [-x, y]), 1).map(([x, y, z]) => [-x, y, z])), .0035],
]
for (const [look, outlines, sink] of NAMES) for (const outline of outlines) {
  skin.panel(car.mesh("friso"), { from: look, outline, gap: -.0032, bevel: .0006, sink: sink - .0012, depth: .006, step: .05 })
  skin.panel(car.mesh("refletor"), { from: look, outline, gap: 0, bevel: .0006, sink: sink - .0024, depth: .003, step: .05 })
}
for (const right of [true, false]) for (const outline of word("SIM", .044, path => side(path.map(([u, v]) => [.640 + (right ? -u : u), .512 + v]), 1))) {
  const film = skin.panel(new Mesh(), { from: "side", outline, gap: 0, bevel: 0, wall: false, sink: -.0011, step: .05 })
  car.put("faixa_Decal", right ? film : film.mirrored())
}

/* ---------- miudezas ---------- */
// Maçanetas na cor do carro: a concha redonda e a alça atravessada.
cup.forEach((oval, i) => {
  twin("pintura", mesh => skin.panel(mesh, { from: "side", outline: oval, gap: 0, bevel: .003, sink: .020, depth: -.020, step: .02 }))
  const [z, y] = CUPS[i]
  twin("pintura", mesh => {
    const rows = span(20, -.112, .112).map(t => {
      const q = side([[z + .020 + t, y + .006 + t * .030], [z + .0201 + t, y + .006 + t * .030]], 1)[0], k = Math.abs(t) / .112, high = lerp(.0135, .0100, k ** 2), out = .021 * (1 - k ** 5) + .004
      return ring(1, 14).map(([a, b]) => [q[0] + out - .008 + a * .0095, q[1] + b * high, q[2]])
    })
    sweep(mesh, rows, { round: true })
  })
})
for (const s of [1, -1]) { const p = side([[.150, .812], [.1501, .812]], 1)[0]; car.put("friso", lathe([[.0085, -.004], [.008, .002], [0, .003]], 16).place(([x, y, z]) => [s * (p[0] + z), p[1] + y, p[2] + x])) }
mirror(car, { at: [.935, .985, -.690], size: [.112, .068, .074], root: [.775, .915, -.705], material: "pintura", arm: "pintura", square: 2.6, thick: [.040, .030] })
const lay = path => path.map(([x, z]) => above([[x, z], [x, z + 1e-4]], 1)[0])
wiper(car, skin, lay, { from: [-.62, -1.090], to: [-.02, -1.232], pivot: [-.06, -1.345] })
wiper(car, skin, lay, { from: [.06, -1.236], to: [.56, -1.130], pivot: [.50, -1.285] })
badge(car, [0, .938, behind([[0, .938], [1e-4, .938]], 1)[0][2] + .001], 1, .036, .40)
// Antena curta atrás no teto, deitada.
{ const p = above([[0, 1.03], [0, 1.0301]], 1)[0]; car.put("preto_Aerial", tube([p, [0, p[1] + .09, p[2] + .055], [0, p[1] + .19, p[2] + .125]], t => lerp(.0042, .0024, t), 8)); car.put("preto_Aerial", lathe([[.022, -.006], [.019, .006], [.009, .016], [0, .017]], 18).place(([x, y, z]) => [p[0] + x, p[1] + z, p[2] - y * 1.5])) }
plate(car, "PlateFront", { at: [0, .378, frontZ(0, .43) - .006], end: -1, tilt: .03 })
plate(car, "PlateRear", { at: [0, .768, behind([[0, .768], [1e-4, .768]], 1)[0][2] + .003], end: 1 })
const oval = ([x, y, z]) => [.410 + (x - .410) * 1.35, y, z]
car.put("cromado_Pipe", lathe([[.034, -.36], [.036, -.10], [.037, 0], [.0355, .002], [.0325, -.002], [.0315, -.09]], 28).place(([x, y, z]) => oval([.410 + x, .290 + y, 2.238 + z])))
car.put("preto_Pipe", lathe([[.0318, -.085], [0, -.085]], 24).place(([x, y, z]) => oval([.410 + x, .290 + y, 2.238 + z])))
car.points.Pipe = [.410, .290, 2.238]

/* ---------- rodas ---------- */
wheels(car, (put, size) => {
  const width = .215, bead = .225, w = seat(width)
  tyre(put, { r: size, rim: bead, width })
  brake(put, { rim: bead })
  put("aroLiga", barrel(bead, w - .002))
  // Cinco pares de raios: uma fresta estreita em cada par e uma janela larga entre eles.
  const swing = (a, path) => path.map(([p, q]) => [Math.cos(a) * p - Math.sin(a) * q, Math.sin(a) * p + Math.cos(a) * q])
  const wide = range(5, i => swing((i + .5) / 5 * Math.PI * 2 + Math.PI / 2, dense(corners([[.074, -.010, .009], [.120, -.036, .03], [.197, -.0775, .012], [.208, -.040, .03], [.210, 0, .05], [.208, .040, .03], [.197, .0775, .012], [.120, .036, .03], [.074, .010, .009]], .01, 4), .012, true)))
  const thin = range(5, i => swing(i / 5 * Math.PI * 2 + Math.PI / 2, dense(corners([[.086, -.0060, .005], [.197, -.0270, .010], [.206, 0, .04], [.197, .0270, .010], [.086, .0060, .005]], .005, 4), .012, true)))
  const rise = (x, y) => { const d = Math.hypot(x, y); return w - .006 - .016 * smooth((.20 - d) / .11) - .008 * smooth((.072 - d) / .012) + .006 * smooth((.038 - d) / .006) + .004 * smooth((d - .208) / .008) }
  put("aroLiga", stamped({ outline: ring(.222, 96), holes: [...wide, ...thin], seeds: [.218, .213, .209, .082, .074, .067, .060, .044, .038, .032].flatMap(d => ring(d, Math.round(d * 420))), rise, depth: .020, step: .020, turn: 14, bevel: .0026 }))
  for (const p of ring(.0535, 5)) put("bolt", lathe([[.0095, w - .034], [.0095, w - .018], [.0065, w - .014], [0, w - .014]], 6).place(q => add(q, [p[0], p[1], 0])))
  put("friso", lathe([[.0300, w - .026], [.0295, w - .021], [.0255, w - .0195], [0, w - .0190]], 32))
  put("trim", lathe([[.0215, w - .0200], [.0210, w - .0186], [.0180, w - .0184], [.0175, w - .0200]], 28))
})

/* ---------- escuro por trás ---------- */
const wells = AXLES.map(w => ({ z: w.z, y: HUB, r: ARCH, deep: .47, low: .20 }))
lining(car, skin, { from: -2.03, to: 2.06, floor: .216, inset: .032, wells, open: [{ from: nose, outline: head }] })
for (const w of wells) well(car, skin, w)

car.tell({
  wide: .871, rim: .225, tyre: .215, hood: [-.30, 1.20, -1.02], exit: [.86, .15, .78], covered: ["_PlateF"],
  surface: { defogger: [1.12, 1.315, .50, .030], seats: [.35, 1.06, .36, 1.18], far_window: [.94, 1.32, -.66, 1.06], far_post: [.21, .37], sheet: [-2.24, 4.50] },
  optics: { split: 9, bulb: [.632, .668, .050], blinker_bulb: [9, 9] },
})

// Linhas que o interior e as peças da oficina também seguem.
module.exports = {
  skin, chin: skin, heel: skin, car, belt: beltY, screen, spine: z => above([[0, z], [1e-4, z]], 1)[0][1], onScreen, onAft, side, above, loop, chain, behind,
  lines: { glassSide, glassTop, glassFoot, roofLine, aftTop, aftSide, aftFoot, houseTop, split, shieldPane, aftPane, sail, doorGlass, rearGlass, quarterGlass },
}
if (require.main === module) car.save(process.argv[2] ?? path.resolve(__dirname, "../../../generated/lab"))
