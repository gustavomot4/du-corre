// Treta Lança Dez: o sedã de briga de 2009. Boca enorme em trapézio, farol estreito, capô
// com três bocas de ar, para-lamas largos e a asa alta de dois pés. Medidas e fotos de
// referência no README. Metros, +X à direita, +Y para cima, frente em -Z.

const path = require("node:path")
const { clamp, smooth, lerp, add, sub, scale, dot, cross, unit, range, span, Soup, roundedBox, lathe, tube } = require("../hatch-v3/shapes.cjs")
const { Skin, Mesh, curve, folded, rounded, welded, view, around, dense, flow, glide, corners, rails, arc, flipped } = require("./skin.cjs")
const { Car, PALETTE, sheet, lining, well, wheels, stamped, ring, seat, tyre, brake, barrel, nested, bowl, wiper, plate, mirror } = require("./details.cjs")
const { badge } = require("./treta.cjs")

const WHEELS = sheet("lanca")
const AXLES = [WHEELS.front, WHEELS.rear], HUB = WHEELS.front.r
const ARCH = .380, SILL = .325, FOOT = .215

/* ---------- volume ---------- */
// Meia largura: a porta é estreita e os dois para-lamas incham em volta das rodas.
const plan = curve([[-2.30, .760], [-2.10, .815], [-1.95, .852], [-1.80, .879], [-1.60, .899], [-1.35, .906], [-1.12, .901], [-.96, .886], [-.82, .869], [-.60, .862], [.55, .862], [.82, .870], [1.05, .891], [1.30, .906], [1.55, .905], [1.75, .893], [1.95, .868], [2.10, .838], [2.30, .780]])
// Vinco da lateral, em cunha: nasce na saída de ar e sobe até a lanterna.
const crease = curve([[-2.3, .700], [-1.5, .745], [-.80, .782], [0, .845], [.5, .872], [1.0, .895], [2.0, .912], [2.4, .912]])
// Quanto o lado foge da vertical, contado do vinco para cima: porta e, atrás, o para-lama
// largo, que começa a deitar mais cedo.
const over = curve([[-.10, 0], [-.012, 0], [.012, -.0045], [.05, -.0170], [.10, -.0370], [.165, -.0650], [.25, -.1050], [.35, -.1540], [.45, -.2080], [.52, -.2500], [.58, -.2950], [.66, -.3800]])
const hip = curve([[-.30, 0], [-.20, -.0012], [-.12, -.0070], [-.04, -.0200], [.02, -.0360], [.08, -.0600], [.14, -.0880], [.20, -.1190], [.30, -.1740], [.40, -.2300], [.50, -.2900], [.60, -.360]])
// Da metade da porta para baixo ela encolhe, e a saia abre de novo, como um degrau.
const low = curve([[.16, -.050], [.20, -.014], [.235, -.002], [.290, -.001], [.325, -.0085], [.370, -.0215], [.420, -.0290], [.49, -.0250], [.58, -.0130], [.68, -.0030], [.76, 0]])
const lowEnds = curve([[.16, -.070], [.20, -.034], [.24, -.014], [.30, -.008], [.45, -.005], [.60, 0]])
// Linha do capô de lado e por cima: onde ele acaba e o para-lama começa.
const rim2 = curve([[-2.30, .650], [-2.20, .705], [-2.10, .738], [-2.0, .762], [-1.90, .784], [-1.70, .836], [-1.50, .878], [-1.30, .903], [-1.10, .918], [-.90, .934], [-.70, .955]])
const seam = curve([[-2.30, .58], [-2.10, .670], [-1.95, .722], [-1.75, .748], [-1.50, .764], [-1.30, .772], [-1.10, .773], [-.80, .773]])
// Rebaixo da boca de ar do canto: a quina de cima é viva e some antes da roda.
const scoop = folded([[.1, 0], [.285, 0], [.318, .019], [.34, .023], [.430, .024], [.462, .019], [.480, 0], [1.4, 0]], .006)
const flank = (y, z) => {
  const wide = plan(z), t = y - crease(z)
  const door = y < .80 ? low(y) : 0, ends = y < .60 ? lowEnds(y) : 0
  const body = lerp(door, ends, smooth((Math.abs(z) - 1.35) / .30))
  const back = smooth((z - .95) / .50), cabin = wide + body + lerp(over(t), hip(t), back) - .034 * smooth((z - .45) / 1.0) * smooth((y - 1.06) / .26)
  let x = cabin
  if (z < -.82) {
    const h = rim2(z), s = .655, front = wide + body - (wide - seam(z)) * clamp((y - s) / (h - s), 0, 1.6) ** 2.5
    x = lerp(front, cabin, smooth((z + 1.06) / .24)) - scoop(y) * smooth((-1.76 - z) / .12)
  }
  // Aba virada na beirada da caixa de roda.
  for (const w of AXLES) if (Math.abs(z - w.z) < .46) x += .0065 * smooth((ARCH + .040 - Math.hypot(z - w.z, y - HUB)) / .022) * smooth((y - .26) / .08)
  return x
}
// O capô é mais alto no meio, com a dobra que vem da coluna até o canto da boca.
const spine = curve([[-2.290, .600], [-2.262, .680], [-2.235, .726], [-2.19, .762], [-2.14, .789], [-2.0, .845], [-1.85, .893], [-1.7, .926], [-1.5, .954], [-1.3, .975], [-1.17, .986], [-1.0, .998], [-.7, 1.02]])
const fold = z => lerp(.345, .665, clamp((z + 2.20) / 1.15))
const hood = (x, z) => {
  const top = spine(z), fall = top - rim2(z), t = x / seam(z)
  return top - (fall - .011) * t ** 2.5 - .011 * smooth((x - fold(z) + .030) / .060)
}
const face = curve([[.16, -2.050], [.205, -2.170], [.235, -2.222], [.262, -2.228], [.295, -2.208], [.33, -2.190], [.42, -2.200], [.55, -2.222], [.66, -2.238], [.725, -2.243], [.765, -2.215], [.80, -2.15], [.86, -2.02], [.95, -1.75]])
const bow = curve([[0, 0], [.20, .005], [.32, .017], [.44, .045], [.55, .092], [.62, .136], [.70, .212], [.76, .296], [.81, .385], [.86, .495], [.90, .660], [.94, .95]])
// Traseira: a parede da tampa e, por baixo dela, o para-choque que sai uns oito centímetros.
const tailWall = curve([[.5, 2.140], [.66, 2.158], [.72, 2.170], [.85, 2.180], [.95, 2.181], [1.03, 2.172], [1.07, 2.160], [1.095, 2.138], [1.12, 2.09], [1.25, 1.85]])
const stern = curve([[0, 0], [.30, .012], [.45, .034], [.55, .062], [.65, .112], [.72, .176], [.77, .256], [.81, .360], [.84, .490], [.88, .80]])
const heelWall = curve([[.14, 2.00], [.20, 2.085], [.26, 2.140], [.32, 2.190], [.40, 2.226], [.50, 2.244], [.56, 2.250], [.62, 2.246], [.66, 2.236], [.72, 2.215]])
const heelBow = curve([[0, 0], [.32, .028], [.53, .076], [.66, .128], [.76, .196], [.82, .266], [.86, .355], [.89, .480], [.92, .75]])
const shelfY = x => .684 - .010 * (x / .8) ** 2
const deck = (x, z) => trunk(z) - .030 * (x / .66) ** 2.4
const trunk = curve([[1.10, 1.130], [1.50, 1.106], [1.75, 1.090], [1.95, 1.088], [2.07, 1.095], [2.15, 1.102], [2.3, 1.108]])
// Teto em arco, que desce até a tampa já como vidro de trás.
const ridge = curve([[-.9, 1.13], [-.5, 1.325], [-.31, 1.400], [-.20, 1.427], [-.05, 1.450], [.12, 1.466], [.35, 1.4755], [.60, 1.4735], [.80, 1.461], [1.0, 1.436], [1.17, 1.401], [1.40, 1.326], [1.60, 1.232], [1.72, 1.163], [1.82, 1.097], [2.0, .95], [2.3, .55]])
const roof = (x, z) => ridge(z + .125 * smooth((z - .85) / .55) * (x / .6) ** 2.2) - .024 * (x / .5) ** 2.6
const screen = (x, y) => -1.155 + (y - .990) * 2.16 + lerp(.170, .112, clamp((y - .99) / .39)) * (x / .70) ** 2.2 - .010 * Math.sin(Math.PI * clamp((y - .99) / .40))

const skin = new Skin((x, y, z) => {
  const nose = Math.max(face(y) + bow(x) + scoop(y) * smooth((x - .495) / .05) - z, z + .3)
  const front = rounded(y - hood(x, z), nose, .030)
  const upper = z - tailWall(y) + stern(x), lower = rounded(z - heelWall(y) + heelBow(x), y - shelfY(x), .020)
  const rear = rounded(y - deck(x, z), Math.max(welded(upper, lower, .018), .5 - z), .018)
  const cabin = rounded(y - roof(x, z), Math.max(screen(x, Math.max(y, .955)) - z, z - 2.0), .030)
  const r = lerp(lerp(.026, .034, smooth((-z - 1.5) / .25)) - .012 * smooth((z - 1.75) / .2), .050, smooth((y - 1.10) / .15))
  const shell = welded(welded(front, rear, .001), cabin, lerp(.012, .030, smooth((z - 1.2) / .3)))
  // Entre o capô e a tampa a cintura é das portas: ali o volume sobe um dedo acima dela.
  const waist = Math.max(y - crease(z) - .190, Math.max(-1.02 - z, z - 1.45))
  return rounded(rounded(x - flank(y, z), Math.min(shell, waist), r), .205 - y, .014)
})
// Para-choques na mesma superfície da lataria.
const chin = skin, heel = skin

// Pinça vermelha de fábrica.
PALETTE.caliper = { ...PALETTE.caliper, color: "#b0121b" }
const car = new Car("lanca", WHEELS)

/* ---------- linhas de corte ---------- */
const nose = around({ end: -1, straight: .480, pivot: -1.740, turn: .30 }), noseHigh = around({ end: -1, straight: .480, pivot: -1.740, turn: .30, dive: .35 })
const tail = around({ end: 1, straight: .560, pivot: 1.780, turn: .24 }), tailHigh = around({ end: 1, straight: .560, pivot: 1.780, turn: .24, dive: .35 })
const foreside = view([-1, -.6, .5]), hindside = view([-1, -.50, -.45]), bonnet = view([-.25, -1, .50]), gate = view([-.35, -.60, -1])
const side = (path, step) => skin.trace("side", path, step)
const above = (path, step) => skin.trace("top", path, step)
const guess = { [-1]: (x, y) => face(y) + bow(Math.abs(x)), 1: (x, y) => tailWall(y) - stern(Math.abs(x)) }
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
const sNose = (x, y) => nose.flat([x, y, guess[-1](x, y)])[0], sTail = (x, y) => tail.flat([x, y, guess[1](x, y)])[0]
// Um ponto na frente ou atrás: por [x, y], de frente, ou por [z, y], já na lateral.
const noseIn = (x, y) => [sNose(x, y), y], noseOn = (z, y) => [spot(nose, z, y), y]
const lampIn = (x, y) => [sTail(x, y), y], lampOn = (z, y) => [spot(tail, z, y), y]

// Farol: alto na ponta de fora, estreito do lado da boca.
const TIP = [-1.838, .646]
const eyeTop = glide([noseIn(.424, .688), noseIn(.446, .706), noseIn(.500, .726), noseIn(.58, .748), noseIn(.68, .770), noseOn(-1.93, .7800), noseOn(-1.85, .7880), noseOn(-1.768, .8000), noseOn(-1.755, .7965)], .010)
const eyeBack = glide([noseOn(-1.755, .7965), noseOn(-1.763, .780), noseOn(-1.786, .735), noseOn(-1.818, .680), noseOn(...TIP)], .010)
const eyeFoot = glide([noseOn(...TIP), noseOn(-1.875, .634), noseIn(.74, .6285), noseIn(.62, .6235), noseIn(.54, .6230), noseIn(.480, .6290), noseIn(.436, .6420), noseIn(.418, .6620), noseIn(.424, .688)], .010)
const sSeam = noseIn(.705, .78)[0], seamAt = eyeTop.findIndex(([s]) => s >= sSeam), edgeAt = eyeTop.findIndex(([, y]) => y >= .715)

// Capô: a beirada da frente faz um arco em cima da boca e desce até o farol.
const hoodLip = wrapped(nose, flow([[0, .790], [.15, .7875], [.28, .7800], [.375, .7640], [.425, .7430], eyeTop[edgeAt]]), .012)
const lip = chain(hoodLip, wrapped(nose, eyeTop.slice(edgeAt, seamAt + 1), .1))
const hoodCorner = last(lip)
const hoodSide = above(flow([[hoodCorner[0], hoodCorner[2]], [.744, -1.72], [.762, -1.50], [.774, -1.30], [.778, -1.12], [.772, -1.020]]))
const onScreen = path => skin.drape("screen", dense(path, .012).map(([x, y]) => [x, y, screen(Math.abs(x), y)]))
const glassSide = onScreen(flow([[.732, .995], [.704, 1.050], [.668, 1.130], [.622, 1.235], [.578, 1.335], [.567, 1.360]]))
const glassTop = onScreen(flow([[.567, 1.360], [.45, 1.374], [.25, 1.384], [0, 1.388]]))
const glassFoot = onScreen(flow([[0, 1.006], [.30, 1.005], [.55, 1.000], [.732, .995]]))
const hinge = glassSide[0]
const hoodRear = above(flow([[.772, -1.020], [.720, -1.070], [.60, -1.140], [.40, -1.200], [.20, -1.228], [0, -1.236]]))

// Portas: as molduras dos vidros vão junto, até a calha.
const shut = side(flow([[-.812, .962], [-.812, .90], [-.821, .80], [-.826, .70], [-.822, .56], [-.811, .43], [-.795, SILL]]))
const jamb = [[.285, SILL], [.267, .46], [.259, .62], [.259, .76], [.265, .87], [.283, 1.01], [.315, 1.22], [.352, 1.412]]
const post = side(flow(jamb)), postAt = curve(jamb.slice(4).map(([z, y]) => [y, z]))
const doorFoot = side([[-.795, SILL], [.285, SILL]]), rearFoot = side([[.285, SILL], [.780, SILL]])
const doorTop = side(flow([[.352, 1.412], [.10, 1.404], [-.10, 1.378], [-.30, 1.316], [-.50, 1.208], [-.62, 1.126], [-.74, 1.032], [-.812, .962]]))
const rearShut = side(flow([[.780, SILL], [.852, .365], [.906, .445], [.948, .530], [1.016, .622], [1.100, .712], [1.150, .775], [1.212, .880], [1.262, .985], [1.292, 1.080], [1.286, 1.160], [1.230, 1.240], [1.120, 1.312], [.980, 1.364], [.80, 1.400], [.60, 1.412]]))
const rearTop = side(flow([[.60, 1.412], [.352, 1.412]]))
const opening = (path, step = .014) => side(dense(path, step))
const doorHole = opening(glide([[-.742, .966], [-.60, .9745], [-.30, .990], [0, 1.0085], [.235, 1.0225], [.262, 1.036], [.284, 1.17], [.320, 1.352], [.305, 1.3745], [.10, 1.3710], [-.10, 1.3440], [-.30, 1.2810], [-.50, 1.1750], [-.63, 1.0860], [-.738, .995]], .012, true), .1)
const doorGlass = opening(corners([[-.560, .9910, .006], [-.20, 1.0100, .3], [.196, 1.0330, .010], [.262, 1.3620, .014], [.10, 1.3570, .30], [-.10, 1.3290, .20], [-.30, 1.2660, .20], [-.49, 1.1640, .20], [-.556, 1.1210, .006]], .02), .014)
const sail = opening(corners([[-.720, .9820, .010], [-.582, .9895, .006], [-.578, 1.1030, .008], [-.640, 1.0600, .08], [-.718, .9960, .012]], .006))
const rearHole = opening(glide([[.330, 1.0275], [.60, 1.0400], [.90, 1.0530], [1.160, 1.0640], [1.214, 1.0810], [1.232, 1.1180], [1.212, 1.1640], [1.150, 1.2240], [1.040, 1.2900], [.920, 1.3350], [.75, 1.3670], [.55, 1.3765], [.410, 1.3775], [.386, 1.3600], [.348, 1.1700], [.318, 1.0400]], .012, true), .1)
const rearGlass = opening(corners([[.386, 1.0450, .010], [.955, 1.0705, .006], [.990, 1.2960, .008], [.90, 1.3260, .20], [.75, 1.3530, .20], [.55, 1.3620, .5], [.430, 1.3625, .014]], .02), .014)
const rearSail = opening(corners([[.986, 1.0720, .006], [1.180, 1.0800, .030], [1.214, 1.1180, .03], [1.140, 1.2120, .06], [1.021, 1.2810, .006]], .006), .012)
// Coluna do meio preta, uma metade em cada porta.
const blind = [
  opening(corners([[.200, 1.0330], [postAt(1.0340) - .0040, 1.0340], [postAt(1.20) - .0040, 1.20], [postAt(1.379) - .0040, 1.379], [.267, 1.3740]], .003)),
  opening(corners([[postAt(1.0380) + .0040, 1.0380], [.381, 1.0420], [.424, 1.3770], [postAt(1.381) + .0040, 1.3810], [postAt(1.20) + .0040, 1.20]], .003)),
]

const ROOFEND = 1.112
const DRIP = z => lerp(.580, .545, clamp((z + .28) / 1.39) ** 1.4)
const roofLine = above(span(30, glassTop[0][2] + .004, ROOFEND).map(z => [DRIP(z), z]), .05)
const pillarTop = [glassTop[0], roofLine[0]]
const roofRear = above(flow([[DRIP(ROOFEND), ROOFEND], [.42, 1.142], [.25, 1.163], [0, 1.172]]))
// Vidro de trás: abre até a tampa, com o pé em arco.
const aftSide = above(flow([[DRIP(ROOFEND), ROOFEND], [.588, 1.25], [.624, 1.42], [.646, 1.58], [.648, 1.655]]))
const aftFoot = above(flow([[.648, 1.655], [.630, 1.698], [.56, 1.742], [.40, 1.785], [.20, 1.808], [0, 1.814]]))

// Tampa do porta-malas: a fresta sai do canto do vidro, corta a lanterna e fecha em cima
// do para-choque.
const LID = .702
const lidSide = chain(above(flow([[.648, 1.655], [.646, 1.78], [.638, 1.92], [.626, 2.02]])), skin.drape(gate, flow([add(last(above([[.627, 2.01], [.626, 2.02]], .02)), [0, 0, 0]), [.617, 1.048, 2.072], [.602, 1.020, 2.096]], .012)))
const seamTop = tail.flat(last(lidSide)), seamLow = lampIn(.566, .905), lidFoot = lampIn(.505, LID)
// Lanterna: uma amêndoa de ponta para fora, partida ao meio pela fresta da tampa.
const lampCut = wrapped(tail, flow([seamTop, lampIn(.585, .970), seamLow]))
const lampInner = glide([seamTop, lampIn(.52, 1.0080), lampIn(.42, .9890), lampIn(.345, .9740), lampIn(.314, .9620), lampIn(.314, .9440), lampIn(.336, .9220), lampIn(.366, .9080), lampIn(.42, .9045), seamLow], .010)
const lampOuter = glide([seamLow, lampIn(.68, .9060), lampOn(2.00, .9070), lampOn(1.900, .9065), lampOn(1.862, .9085), lampOn(1.870, .9260), lampOn(1.925, .9860), lampOn(1.980, 1.0330), lampOn(2.010, 1.0420), lampIn(.70, 1.0400), lampIn(.65, 1.0320), seamTop], .010)
// Ponta da frente da lanterna, onde a lateral passa a vez para o para-choque.
const nearest = (path, [s, y]) => path.reduce((best, p, i) => Math.hypot(p[0] - s, p[1] - y) < Math.hypot(path[best][0] - s, path[best][1] - y) ? i : best, 0)
const tipAt = nearest(lampOuter, lampOn(1.862, .9085))
const lidDown = wrapped(tail, flow([seamLow, lampIn(.540, .810), lidFoot]))
// Emenda do para-choque de trás: da caixa de roda até a ponta da lanterna.
const LOW = .676
const heelSeam = side(flow([[r + reach(LOW), LOW], [1.60, .692], [1.70, .728], [1.79, .808], [1.862, .9085]]))

/* ---------- vincos ---------- */
// Fileiras deitadas onde o lado vira: sem elas o reflexo do horizonte sai picado.
const bands = [-.10, -.06, -.03, -.012, 0, .012, .030, .055, .085, .12]
const shoulder = (from, to, rows = bands) => rows.flatMap(t => side(span(Math.ceil((to - from) / .036), from, to).map(z => [z, crease(z) + t]), 1))
const skirtRows = (from, to) => [.345, .37, .395, .42, .45, .49, .54, .60].flatMap(y => side(span(Math.ceil((to - from) / .045), from, to).map(z => [z, y]), 1))
const nearLamp = [0, .12, .24, .36, .48, .60, .72, .84, .94].flatMap(t => side(span(50, -1.74, -.86).map(z => [z, lerp(.70, rim2(z), t)]), 1))
const foldSeeds = skin.trace("top", rails(span(46, -2.10, -1.12).map(z => [fold(z), z]), [-.045, -.028, -.012, .004, .020, .036, .052], .018), 1)
const lips = AXLES.map(w => side(rails(arc(w.z, HUB, ARCH + .030, 2, 178, 60), [-.016, -.008, 0, .008], .02), 1))

/* ---------- chapa ---------- */
const PAINT = { gap: .0045, bevel: .0022, depth: .014, turn: 10, fine: .010 }
const paint = car.mesh("pintura")
const twin = (name, draw) => car.pair(name, draw)
// Bocas do capô: duas saídas de ar perto da frente e, no meio, a tomada com rampa.
const vent = above(dense(corners([[.088, -1.900], [.372, -1.878], [.425, -1.768], [.088, -1.776]], .016, 6), .012, true), 1)
const intakeHalf = above(flow([[0, -1.712], [.050, -1.711], [.070, -1.700], [.126, -1.520], [.140, -1.466], [.132, -1.452], [0, -1.450]], .012), 1)
const hoodMiddle = [...centre(last(hoodRear), last(intakeHalf), [0, -1, .2], 20), ...rev(intakeHalf).slice(1), ...centre(intakeHalf[0], lip[0], [0, -1, .7], 50).slice(1)]
twin("pintura", mesh => skin.panel(mesh, { ...PAINT, depth: .030, from: bonnet, halved: true, outline: tidied(chain(lip, hoodSide, hoodRear, hoodMiddle)), holes: [vent], seeds: foldSeeds, step: .05, most: 9000 }))

// Para-lama: contorna a ponta do farol, segue o capô e fecha na porta.
const outerEye = wrapped(nose, chain(eyeTop.slice(seamAt), eyeBack), .1)
const CHIN = .662
const chinSeam = side(flow([TIP, [-1.74, .6540], [-1.62, .6600], [f - reach(CHIN), CHIN]]))
const cowl = [last(hoodSide), ...skin.drape(foreside, [scale(add(last(hoodSide), hinge), .5)]), hinge]
const gill = side(dense(glide([[-1.078, .752], [-1.000, .694], [-.940, .602], [-.902, .500], [-.884, .418], [-.866, .404], [-.850, .420], [-.872, .530], [-.920, .640], [-.982, .722], [-1.036, .766], [-1.066, .770]], .012, true), .1), 1)
const fender = tidied(chain(rev(hoodSide), outerEye, chinSeam, rev(rim(WHEELS.front, turn(SILL), 180 - turn(CHIN))), side([[f + reach(SILL), SILL], [-.795, SILL]]), rev(shut), [shut[0], hinge], rev(cowl)))
twin("pintura", mesh => skin.panel(mesh, { ...PAINT, from: foreside, outline: fender, holes: [gill], seeds: [...nearLamp, ...lips[0]], step: .04, most: 9000 }))

// Para-choque da frente: do capô ao chão, com a boca aberta no meio.
const MOUTH = { high: .722, top: .350, low: .284, foot: .487, base: .502 }
const mouthEdge = flow([[MOUTH.foot, MOUTH.low], [.476, .34], [.446, .47], [.410, .59], [.378, .672], [.362, .700], [.338, .7165], [.300, .7215], [.15, .7235], [0, .7240]])
const frontLow = y => noseOn(f - reach(y), y)
const intake = wrapped(nose, dense(corners([noseIn(.546, .444), noseIn(.594, .318), noseIn(.822, .324), noseIn(.812, .444)].map(([s, y], i) => [s, y, [.026, .030, .050, .040][i]]), .03, 7), .012, true), 1)
const chinHalf = tidied(chain(hoodLip, wrapped(nose, rev(eyeTop.slice(0, edgeAt + 1)), .1), wrapped(nose, rev(eyeFoot), .1), chinSeam, rim(WHEELS.front, 180 - turn(CHIN), 180 - turn(FOOT), 24),
  wrapped(nose, [frontLow(FOOT), [MOUTH.base, FOOT]]), wrapped(nose, chain([[MOUTH.base, FOOT], [MOUTH.foot, MOUTH.low]], mouthEdge)), centre(skin.at(nose, last(mouthEdge)), hoodLip[0], [0, -.35, 1], 6)))
const cheeks = [.300, .318, .340, .385, .430, .448, .462, .474, .486].flatMap(y => wrapped(nose, [[sNose(.53, y), y], noseOn(-1.79, y)], .030))
twin("pintura", mesh => skin.panel(mesh, { ...PAINT, from: noseHigh, halved: true, outline: chinHalf, holes: [intake], seeds: cheeks, step: .045, most: 12000 }))

const CUPS = [[.105, .874], [1.062, .936]]
const cup = CUPS.map(([z, y]) => side(ring(1, 36).map(([a, b]) => [z + a * .066, y + b * .058]), 1))
const frontDoor = chain(rev(shut), rev(doorTop), rev(post), rev(doorFoot)).slice(0, -1)
const rearDoor = chain(rearFoot, rearShut, rearTop, rev(post)).slice(0, -1)
twin("pintura", mesh => skin.panel(mesh, { ...PAINT, from: "roofside", outline: frontDoor, holes: [doorHole, cup[0]], seeds: [...shoulder(-.79, .24), ...skirtRows(-.79, .24)], most: 9000 }))
twin("pintura", mesh => skin.panel(mesh, { ...PAINT, from: "roofside", outline: rearDoor, holes: [rearHole, cup[1]], seeds: [...shoulder(.29, 1.16), ...skirtRows(.29, .86)], most: 9000 }))

// Lateral: colunas, para-lama de trás e a saia que vai de roda a roda.
const cap = side(corners([[1.368, .884], [1.556, .886], [1.560, 1.024], [1.372, 1.022]], .032, 6))
const quarter = tidied(chain(glassSide, pillarTop, roofLine, aftSide, lidSide, wrapped(tail, rev(lampOuter.slice(tipAt)), .1), rev(heelSeam), rim(WHEELS.rear, turn(LOW), 180 - turn(FOOT)),
  side([[r - reach(FOOT), FOOT], [f + reach(FOOT), FOOT]]), rim(WHEELS.front, turn(FOOT), turn(SILL), 8), side([[f + reach(SILL), SILL], [-.795, SILL]]), doorFoot, rearFoot, rearShut, rearTop, doorTop, [last(doorTop), hinge]))
const haunch = [-.24, -.19, -.15, -.11, -.07, -.03, 0, .03, .06, .09, .12, .15]
const shell = holes => skin.panel(new Mesh(), { ...PAINT, from: hindside, outline: quarter, holes, most: 15000, step: .04, seeds: [...shoulder(1.32, 1.84, haunch), ...lips[1], ...[.225, .245, .27, .295].flatMap(y => side(span(70, f + reach(FOOT) + .03, r - reach(FOOT) - .03).map(z => [z, y]), 1))] })
car.put("pintura", shell([])).put("pintura", shell([cap]).mirrored())
car.put("pintura", skin.panel(new Mesh(), { ...PAINT, from: "side", outline: cap, gap: .003 }).mirrored())

const roofFront = above(flow([[0, last(glassTop)[2] + .008], [.3, glassTop[Math.floor(glassTop.length * .5)][2] + .012], [DRIP(-.28) - .012, glassTop[0][2] + .010]]))
skin.panel(paint, { ...PAINT, from: "top", outline: loop(chain(roofFront, above(span(30, glassTop[0][2] + .010, ROOFEND - .002).map(z => [DRIP(z) - .012, z]), .05), above([[DRIP(ROOFEND) - .012, ROOFEND - .002], [.42, 1.140]], .02), above(flow([[.42, 1.140], [.25, 1.161], [0, 1.170]])))), step: .08 })

const lidHalf = tidied(chain(rev(aftFoot), lidSide, wrapped(tail, lampInner, .1), lidDown, wrapped(tail, [lidFoot, [0, LID]]), centre(skin.at(tail, [0, LID]), last(aftFoot), [0, -.6, -1], 50)))
const ledge = [1.088, 1.078, 1.066, 1.050, 1.030].flatMap(y => wrapped(tail, [[.02, y], [sTail(.59, y), y]], .03))
twin("pintura", mesh => skin.panel(mesh, { ...PAINT, from: gate, halved: true, outline: lidHalf, seeds: ledge, step: .05, most: 9000 }))

// Para-choque de trás: sobe até a lanterna e acaba no difusor preto.
const DIFF = [[r + reach(.262), .262], [1.755, .262], [1.90, .302], [2.00, .342], [2.045, .415], [2.070, .490]]
const diffEdge = chain(side(flow(DIFF, .012), 1), wrapped(tail, flow([lampOn(2.070, .490), lampOn(2.100, .5130), lampIn(.62, .5240), lampIn(.32, .5290), [0, .5300]])))
const heelHalf = tidied(chain(rev(lidDown), wrapped(tail, lampOuter.slice(0, tipAt + 1), .1), rev(heelSeam), rim(WHEELS.rear, turn(LOW), turn(.262), 24), diffEdge, centre(last(diffEdge), skin.at(tail, [0, LID]), [0, -.4, -1], 16), wrapped(tail, [[0, LID], lidFoot])))
const shelfSeeds = [.560, .600, .635, .655, .668, .678, .688].flatMap(y => wrapped(tail, [[.02, y], lampOn(1.72, y)], .034))
twin("pintura", mesh => skin.panel(mesh, { ...PAINT, from: tailHigh, halved: true, outline: heelHalf, seeds: shelfSeeds, step: .045, most: 12000 }))

/* ---------- vidros ---------- */
const PANEL = { gap: 0, bevel: 0, wall: false }, RUBBER = { gap: .002, bevel: .002, depth: .012, turn: 14, fine: .012 }
const shield = loop(chain(rev(glassTop), rev(glassSide), rev(glassFoot)))
const shieldPane = loop(onScreen(flow([[0, 1.364], [.25, 1.360], [.44, 1.348], [.535, 1.330], [.590, 1.225], [.634, 1.125], [.668, 1.050], [.688, 1.016], [.56, 1.016], [.30, 1.022], [0, 1.024]])))
skin.panel(car.mesh("trim"), { ...RUBBER, from: "screen", outline: shield, holes: [shieldPane] })
skin.panel(car.mesh("vidroEscuro"), { ...PANEL, from: "screen", outline: shieldPane, sink: .005 })
const aftGlass = loop(chain(rev(roofRear), aftSide, aftFoot)), aftPane = loop(above(flow([[0, 1.215], [.25, 1.206], [.42, 1.188], [.505, 1.178], [.545, 1.27], [.582, 1.42], [.602, 1.56], [.600, 1.630], [.54, 1.678], [.40, 1.718], [.20, 1.741], [0, 1.746]])))
skin.panel(car.mesh("trim"), { ...RUBBER, gap: .003, from: "hatch", outline: aftGlass, holes: [aftPane] })
skin.panel(car.mesh("vidroEscuro"), { ...PANEL, from: "hatch", outline: aftPane, sink: .004 })
twin("trim", mesh => skin.panel(mesh, { ...RUBBER, from: "roofside", outline: doorHole, holes: [doorGlass, sail], sink: .002 }))
twin("trim", mesh => skin.panel(mesh, { ...RUBBER, from: "roofside", outline: rearHole, holes: [rearGlass, rearSail], sink: .002 }))
twin("preto", mesh => skin.panel(mesh, { from: "side", outline: sail, gap: .001, bevel: .001, turn: 20, fine: .014, depth: .006 }))
for (const part of blind) twin("trim", mesh => skin.panel(mesh, { from: "side", outline: part, gap: 0, bevel: .001, turn: 20, fine: .014, sink: -.003, depth: .008 }))
for (const pane of [doorGlass, rearGlass, rearSail]) twin("vidroEscuro", mesh => skin.panel(mesh, { ...PANEL, from: "side", outline: pane, sink: .006 }))
// Grade preta de água entre o capô e o para-brisa.
skin.panel(car.mesh("preto"), { from: "top", outline: loop(chain(rev(hoodRear), cowl.slice(1), rev(glassFoot))), gap: .003, bevel: .001, turn: 20, fine: .014, depth: .01, sink: .004 })

/* ---------- bocas de ar ---------- */
// Colmeia: fios cruzados cortados por um contorno convexo, no fundo de uma boca.
const lattice = (name, look, poly, { pitch, sink, thick }, both) => {
  const soup = new Soup(), n = poly.length, mid = poly.reduce((s, p) => [s[0] + p[0] / n, s[1] + p[1] / n], [0, 0])
  for (const lean of [-1, 1]) {
    const d = unit([1, lean * .62, 0]), across = [-d[1], d[0]], far = Math.max(...poly.map(p => Math.abs((p[0] - mid[0]) * across[0] + (p[1] - mid[1]) * across[1])))
    for (let k = -Math.floor(far / pitch); k * pitch < far; k++) {
      const base = [mid[0] + across[0] * k * pitch, mid[1] + across[1] * k * pitch], cuts = []
      poly.forEach((a, i) => {
        const b = poly[(i + 1) % n], e = [b[0] - a[0], b[1] - a[1]], whole = d[0] * e[1] - d[1] * e[0]
        if (Math.abs(whole) < 1e-9) return
        const q = [a[0] - base[0], a[1] - base[1]], u = (q[0] * d[1] - q[1] * d[0]) / whole
        if (u >= 0 && u < 1) cuts.push((q[0] * e[1] - q[1] * e[0]) / whole)
      })
      if (cuts.length < 2) continue
      const [from, to] = [Math.min(...cuts), Math.max(...cuts)]
      if (to - from < .02) continue
      const line = span(Math.max(1, Math.round((to - from) / .09)), from, to).map(t => skin.at(look, [base[0] + d[0] * t, base[1] + d[1] * t])).map(p => add(p, scale(skin.normal(p), -sink)))
      soup.join(tube(line, thick, 3))
    }
  }
  if (both) twin(name, () => soup); else car.put(name, soup)
}
// Boca: moldura preta com a travessa no meio, duas fendas nela, e colmeia em cima e embaixo.
const mouthHalf = [[0, MOUTH.low], ...mouthEdge]
const mouth = loop(wrapped(nose, dense(mouthHalf, .012)))
const both = path => [...path, ...rev(path).map(([x, y]) => [-x, y])]
const UPPER = both([[0, .702], [.322, .7000], [.346, .682], [.374, .6130], [.360, .6020], [0, .6020]]), LOWER = both([[0, .458], [.392, .458], [.408, .446], [.446, .318], [.436, .306], [0, .306]])
const ringOf = (path, r = .012) => wrapped(nose, dense(corners(path, r, 4), .012, true), 1)
const clean = path => path.filter((p, i, all) => { const q = all[(i + 1) % all.length]; return Math.hypot(p[0] - q[0], p[1] - q[1]) > 1e-4 })
const upper = ringOf(clean(UPPER)), lower = ringOf(clean(LOWER)), slot = ringOf([[.082, .556], [.300, .5520], [.318, .5060], [.112, .5040]], .010)
const wideAt = curve([[.28, .487], [.34, .476], [.47, .446], [.59, .410], [.672, .378], [.73, .33]])
const beak = ([x, y]) => .012 - .020 * smooth((.60 - y) / .018) * smooth((y - .462) / .018) * smooth((wideAt(y) - Math.abs(x) - .012) / .030)
skin.panel(car.mesh("plasticoEscuro"), { from: nose, outline: mouth, holes: [upper, lower, slot, flipped(slot)], gap: .003, bevel: .003, sink: beak, depth: .016, step: .04, turn: 16 })
// Fundo da boca: uma bandeja reta para trás. Afundada pela chapa, ela dobrava sobre si
// mesma no alto, onde o bico vira capô.
{
  const soup = new Soup(), rim = mouth.map(([x, y, z]) => [x, y, z + .004]), deep = mouth.map(([x, y, z]) => [x * .985, lerp(.5, y, .985), z + .095]), heart = [0, .5, -2.40]
  const tri = (a, b, c) => { const m = scale(add(add(a, b), c), 1 / 3); dot(cross(sub(b, a), sub(c, a)), sub(heart, m)) > 0 ? soup.tri(a, b, c) : soup.tri(a, c, b) }
  rim.forEach((a, i) => { const j = (i + 1) % rim.length; tri(a, rim[j], deep[j]); tri(a, deep[j], deep[i]); tri(deep[i], deep[j], [0, .5, face(.5) + .095]) })
  car.put("preto", soup)
}
lattice("plasticoEscuro", nose, clean(UPPER), { pitch: .0210, sink: .030, thick: .0020 })
lattice("plasticoEscuro", nose, clean(LOWER), { pitch: .0230, sink: .036, thick: .0022 })
// O radiador do turbo aparece atrás da colmeia de baixo.
{
  const soup = new Soup(), z = y => face(y) + .074
  soup.join(roundedBox([.60, .140, .012], .003).place(([u, v, w]) => [u, .382 + v, z(.382) + w]))
  for (const y of span(6, .326, .438)) soup.join(roundedBox([.596, .0100, .010], .002, 1).place(([u, v, w]) => [u, y + v, z(.382) - .010 + w]))
  car.put("aluminio", soup)
}
// Contorno da boca: uma fita de metal fosco, que só brilha no pé.
const BEZEL = [[-.016, -.0060], [.002, -.0052], [.0042, 0], [.002, .0052], [-.016, .0060]]
twin("saia", mesh => skin.moulding(mesh, wrapped(nose, mouthEdge.map(([x, y]) => [Math.max(0, x - .007), y - (y > .68 ? .007 : 0)]), .018), BEZEL, { up: [1, 1, 0] }))
skin.moulding(car.mesh("saia"), wrapped(nose, dense([[-MOUTH.foot + .008, MOUTH.low + .006], [MOUTH.foot - .008, MOUTH.low + .006]], .030)), BEZEL, { up: [0, 1, 0] })
badge(car, [0, .652, face(.652) - .004], -1, .037)
// Lábio preto embaixo da boca, entre os dois cantos pintados.
skin.panel(car.mesh("plasticoEscuro"), { from: noseHigh, outline: loop(chain(wrapped(nose, [[0, MOUTH.low - .001], [MOUTH.foot, MOUTH.low - .001]]), wrapped(nose, [[MOUTH.foot, MOUTH.low - .001], [MOUTH.base, FOOT]]), wrapped(nose, [[MOUTH.base, FOOT], [0, FOOT]]))), gap: .003, bevel: .002, depth: .014, sink: -.004, step: .05, turn: 15, fine: .014 })
// Cantos: poço preto com o farol de neblina do lado de fora e colmeia do lado da boca.
twin("preto", mesh => skin.panel(mesh, { from: nose, outline: intake, gap: .001, bevel: .001, sink: .060, depth: -.058, step: .08, turn: 24, fine: .02 }))
{
  const [a, b, c, d] = [noseIn(.556, .438), noseIn(.602, .326), noseIn(.705, .326), noseIn(.705, .438)]
  lattice("plasticoEscuro", nose, [a, d, c, b], { pitch: .0175, sink: .026, thick: .0019 }, true)
  twin("plasticoEscuro", mesh => skin.panel(mesh, { from: nose, outline: wrapped(nose, dense(corners([noseIn(.700, .440), noseIn(.700, .322), noseIn(.817, .328), noseIn(.807, .440)].map(([s, y], i) => [s, y, [.010, .010, .046, .036][i]]), .018, 6), .012, true), 1), gap: .001, bevel: .002, sink: .018, depth: .030, step: .03 }))
  const way = unit([.50, 0, -1]), at = skin.at(nose, noseIn(.760, .383))
  for (const s of [1, -1]) {
    const place = ([x, y, z]) => [s * (at[0] + x * -way[2] + z * way[0]), at[1] + y, at[2] + x * way[0] + z * way[2] + .010]
    car.put("cromado_Fog", lathe([[.034, -.030], [.043, -.008], [.045, .002], [.041, .004], [.036, -.002], [.022, -.016], [0, -.020]], 32).place(place))
    car.put("friso_Fog", lathe([[.036, .000], [.028, .006], [0, .009]], 32).place(place))
  }
}
// Saídas de ar do capô: fundo preto e quatro lâminas deitadas. Embaixo do fundo vai uma
// chapa que ninguém vê: sem ela o capô da oficina lê um buraco e desce nele.
twin("preto", mesh => skin.panel(mesh, { from: "top", outline: vent, gap: .001, bevel: 0, turn: 20, fine: .014, sink: .016, depth: -.014, step: .05 }))
twin("pintura_Duct", mesh => skin.panel(mesh, { from: "top", outline: vent, gap: -.010, bevel: 0, wall: false, sink: .018, step: .08 }))
for (const t of [.14, .38, .62, .86]) twin("plasticoEscuro", () => {
  const z = lerp(-1.898, -1.776, t), line = above(span(8, .096, lerp(.372, .420, t) - .006).map(x => [x, z + .020 * (x - .09) * (1 - t)]), 1), soup = new Soup()
  const rows = line.map(p => { const n = skin.normal(p); return [[-.011, -.003], [.009, .0005], [.011, -.002], [-.009, -.0065]].map(([k, h]) => add(add(p, scale(n, h)), [0, 0, k])) })
  soup.grid(rows, true); return soup
})
// Tomada do meio: a rampa desce para trás e some debaixo do capô. Ela passa um dedo por
// baixo da beirada, para não ficar fresta. Tem nome à parte porque a oficina acha a folha
// do capô pela peça pintada do meio.
const ramp = z => .0035 + .0125 * smooth((z + 1.700) / .190)
twin("pintura_Duct", mesh => skin.panel(mesh, { from: "top", halved: true, outline: tidied([...intakeHalf, ...centre(last(intakeHalf), intakeHalf[0], [0, -1, 0], 16).slice(1)]), gap: -.016, bevel: 0, wall: false, sink: p => ramp(p[2]), step: .02 }))
skin.panel(car.mesh("preto"), { from: "top", outline: above(dense(corners([[-.128, -1.512], [.128, -1.512], [.137, -1.462], [-.137, -1.462]], .010, 4), .012, true), 1), gap: 0, bevel: 0, turn: 20, fine: .014, wall: false, sink: p => ramp(p[2]) - .0025, step: .03 })
// Saída do para-lama, atrás da roda.
twin("preto", mesh => skin.panel(mesh, { from: "side", outline: gill, gap: .001, bevel: 0, turn: 20, fine: .014, sink: .024, depth: -.022, step: .03 }))
for (const t of span(16, .06, .94)) twin("plasticoEscuro", () => {
  const [z, y] = [lerp(-1.040, -.870, t ** .62), lerp(.752, .425, t)]
  const line = side([[z - .030, y - .020], [z + .034, y + .012]], .02).map(p => add(p, scale(skin.normal(p), -.012)))
  return tube(line, .003, 4)
})

/* ---------- faróis ---------- */
const head = wrapped(nose, chain(eyeTop, eyeBack, eyeFoot).slice(0, -1), .1)
// Fundo cromado, moldura preta em volta e, dentro, projetor, farol alto, um vão escuro e o
// bloco canelado do lado da boca.
const inset = (path, k) => { const n = path.length, sum = path.reduce((a, p, i) => { const q = path[(i + 1) % n]; return a + p[0] * q[1] - p[1] * q[0] }, 0), turnBy = Math.sign(sum); return path.map((p, i) => { const a = path[(i + n - 1) % n], b = path[(i + 1) % n], d = Math.hypot(b[0] - a[0], b[1] - a[1]) || 1; return [p[0] - (b[1] - a[1]) / d * k * turnBy, p[1] + (b[0] - a[0]) / d * k * turnBy] }) }
const halo = ({ at, way, size: [a] }) => {
  const z = unit(way), x = unit([z[2], 0, -z[0]]), y = [z[1] * x[2] - z[2] * x[1], z[2] * x[0] - z[0] * x[2], z[0] * x[1] - z[1] * x[0]]
  for (const s of [1, -1]) car.put("friso", lathe([[a + .005, -.006], [a + .005, .001], [a + .001, .003], [a - .004, -.003]], 36).place(([u, v, w]) => { const p = add(at, add(add(scale(x, u), scale(y, v)), scale(z, w))); return [p[0] * s, p[1], p[2]] }))
}
const eyeLine = chain(eyeTop, eyeBack, eyeFoot).slice(0, -1)
// No canto agudo o recuo encosta na beirada: esses pontos saem.
const headIn = wrapped(nose, inset(eyeLine, .0085).filter(p => eyeLine.every((a, i) => {
  const b = eyeLine[(i + 1) % eyeLine.length], d = [b[0] - a[0], b[1] - a[1]], t = clamp(((p[0] - a[0]) * d[0] + (p[1] - a[1]) * d[1]) / (d[0] ** 2 + d[1] ** 2))
  return Math.hypot(p[0] - a[0] - d[0] * t, p[1] - a[1] - d[1] * t) > .0068
})), .1)
twin("cromado", mesh => skin.panel(mesh, { from: nose, outline: head, gap: .004, bevel: 0, sink: .095, depth: -.092 }))
twin("serigrafia", mesh => skin.panel(mesh, { from: nose, outline: head, holes: [headIn], gap: .0025, bevel: .002, depth: .020, sink: .001, step: .03 }))
twin("lens", mesh => skin.panel(mesh, { from: nose, outline: headIn, gap: 0, bevel: .002, depth: .010, sink: .001, step: .03 }))
for (const eye of [
  { at: [.672, .703, -1.98], way: [.30, .04, -1], size: [.056, .056], deep: .046 },
  { at: [.560, .682, -2.07], way: [.20, .02, -1], size: [.046, .046], deep: .036 },
]) { const set = nested(skin, nose, eye, .012); bowl(car, 1, set); bowl(car, -1, set); halo(set) }
{ const set = nested(skin, nose, { at: [.462, .668, -2.13], way: [.12, 0, -1], size: [.030, .026], deep: .022, square: 4 }); for (const s of [1, -1]) bowl(car, s, { ...set, bulb: .30, ribs: 14 }) }
twin("preto", mesh => skin.panel(mesh, { from: nose, outline: wrapped(nose, dense(corners([noseIn(.498, .7135), noseIn(.496, .638), noseIn(.512, .634), noseIn(.518, .7180)].map(([s, y]) => [s, y, .004]), .004, 3), .012, true), 1), gap: 0, bevel: .001, turn: 20, fine: .014, sink: .016, depth: .030, step: .03 }))
// Pisca âmbar em pé, na ponta de fora.
twin("pisca", mesh => skin.panel(mesh, { from: nose, outline: wrapped(nose, dense(corners([noseOn(-1.800, .776), noseOn(-1.838, .778), noseOn(-1.872, .660), noseOn(-1.836, .664)].map(([s, y]) => [s, y, .008]), .008, 4), .010, true), 1), gap: 0, bevel: .003, sink: .012, depth: .020, step: .02 }))

/* ---------- lanternas ---------- */
// Caixa escura com os olhos redondos: freio e pisca na lateral, freio e ré na tampa.
const disc = ([x, y], w, h = w) => { const s = sTail(x, y); return wrapped(tail, dense(ring(1, 40).map(([a, b]) => [s + a * w, y + b * h]), .1, true), 1) }
const AMBER = corners([lampIn(.745, .917), lampIn(.700, .9175), lampIn(.715, .980), lampIn(.702, 1.0240), lampOn(1.990, 1.0210)].map(([s, y]) => [s, y, .008]), .008, 4)
const TIPRED = corners([lampOn(1.893, .9175), lampOn(1.962, .9175), lampOn(1.962, .9900), lampOn(1.932, .9650)].map(([s, y]) => [s, y, .010]), .010, 4)
const outerLamp = chain(lampOuter, rev(lampCut.map(tail.flat))).slice(0, -1), innerLamp = chain(lampInner, rev(lampCut.map(tail.flat)).reverse().reverse()).slice(0, -1)
const EYES = { outer: [["brake", disc([.655, .965], .038, .040)], ["pisca", wrapped(tail, dense(AMBER, .010, true), 1)], ["lanterna", wrapped(tail, dense(TIPRED, .010, true), 1)]], inner: [["brake", disc([.512, .953], .036, .037)], ["lanternaBranca", disc([.424, .9455], .028, .029)]] }
for (const [outline, eyes] of [[outerLamp, EYES.outer], [innerLamp, EYES.inner]]) {
  const skinOf = wrapped(tail, outline, .1)
  twin("serigrafia", mesh => skin.panel(mesh, { from: tail, outline: skinOf, holes: eyes.map(([, eye]) => eye), gap: .004, bevel: .003, depth: .016, sink: 0, step: .03 }))
  for (const [name, eye] of eyes) twin(name, mesh => skin.panel(mesh, { from: tail, outline: eye, gap: .0015, bevel: .004, depth: .016, sink: .003, step: .02 }))
}
// Terceira luz de freio, na beirada de cima da tampa.
skin.panel(car.mesh("brake_Brake"), { from: tail, outline: wrapped(tail, dense(corners([[-.118, 1.056], [.118, 1.056], [.118, 1.038], [-.118, 1.038]], .007, 4), .012, true), 1), gap: 0, bevel: .002, sink: -.003, depth: .010, step: .03 })

// Olhos de gato no para-choque, embaixo de cada lanterna.
twin("refletor", mesh => skin.panel(mesh, { from: tail, outline: wrapped(tail, dense(corners([lampIn(.500, .626), lampIn(.680, .6285), lampIn(.690, .6060), lampIn(.500, .6020)].map(([s, y]) => [s, y, .006]), .006, 4), .012, true), 1), gap: 0, bevel: .002, sink: -.002, depth: .008, step: .03 }))

/* ---------- difusor, asa e escape ---------- */
const PIPE = [.430, .330]
const pipeHole = wrapped(tail, dense(ring(1, 40).map(([a, b]) => [sTail(PIPE[0], .5) + Math.sign(a) * Math.abs(a) ** .8 * .078, PIPE[1] + Math.sign(b) * Math.abs(b) ** .8 * .054]), .1, true), 1)
const bay = wrapped(tail, dense(corners([[-.275, .505], [.275, .505], [.262, .312], [-.262, .312]], .016, 5), .012, true), 1)
const diffuser = loop(chain(rev(diffEdge), side(flow([[r + reach(.262), .262], [1.76, .240], [1.84, .232]]), 1), wrapped(tail, [lampOn(1.84, .232), [0, .232]])))
skin.panel(car.mesh("plasticoEscuro"), { from: tail, outline: diffuser, holes: [pipeHole, flipped(pipeHole), bay], gap: .003, bevel: .003, sink: .007, depth: .030, step: .05, turn: 16, fine: .012 })
skin.panel(car.mesh("preto"), { from: tail, outline: bay, gap: .001, bevel: 0, turn: 20, fine: .014, sink: .040, depth: -.032, step: .05 })
twin("preto", mesh => skin.panel(mesh, { from: tail, outline: pipeHole, gap: .001, bevel: 0, turn: 20, fine: .014, sink: .075, depth: -.067, step: .04 }))
const heelAt = (x, y) => heelWall(y) - heelBow(Math.abs(x))
for (const y of [.338, .366, .394, .422]) twin("plasticoEscuro", () => roundedBox([.046, .010, .026], .003).place(([u, v, w]) => [.238 + u, y + v, heelAt(.238, y) - .022 + w]))
// Aletas em pé, duas de cada lado, que saem do difusor para trás. Saem junto quando a
// oficina põe outro para-choque.
for (const x of [.560, .680]) twin("plasticoEscuro_PlateRG", () => {
  const rows = span(6, .236, .470).map(y => { const z = heelAt(x, y) - .012, w = lerp(.010, .004, (y - .236) / .234), far = .030 * smooth((.480 - y) / .12); return [[x - w, y, z], [x - w * .6, y, z + far], [x + w * .6, y, z + far], [x + w, y, z]] })
  const soup = new Soup(); soup.grid(rows); soup.fan(rows[0]); return soup
})
// Asa: nasce dos dois lados da tampa, sobe deitando para trás e vira lâmina.
{
  const line = glide([[.694, 1.030], [.688, 1.085], [.672, 1.150], [.640, 1.212], [.590, 1.254], [.520, 1.279], [.40, 1.294], [.20, 1.303], [0, 1.306]], .030)
  const whole = [...line, ...rev(line).slice(1).map(([x, y]) => [-x, y])], rise = y => smooth((y - 1.055) / .225)
  const ring2 = whole.map(([x, y], i) => {
    const a = whole[Math.max(i - 1, 0)], b = whole[Math.min(i + 1, whole.length - 1)], d = Math.hypot(b[0] - a[0], b[1] - a[1]), out = [-(b[1] - a[1]) / d, (b[0] - a[0]) / d].map(v => -v)
    const t = rise(y), from = lerp(1.735, 1.950, t), to = lerp(2.030, 2.158, t), fat = lerp(.019, .0125, t)
    const at = (c, h) => [x + out[0] * h, y + out[1] * h + .006 * (c - .5) * t, lerp(from, to, c)]
    const CHORD = [0, .04, .12, .28, .50, .74, .92, 1], HALF = [.0, .55, .90, 1, .92, .66, .36, .14]
    return { top: CHORD.map((c, k) => at(c, fat * HALF[k])), low: CHORD.map((c, k) => at(c, -fat * HALF[k] * .9)) }
  })
  const paintSoup = new Soup(), dark = new Soup()
  paintSoup.grid(ring2.map(q => q.top)); dark.grid(ring2.map(q => [...q.low].reverse()))
  paintSoup.grid(ring2.map(q => [q.top[7], q.low[7]]))
  for (const q of [ring2[0], last(ring2)]) dark.fan([...q.top, ...rev(q.low)])
  car.put("pintura_Wing", paintSoup); car.put("plasticoEscuro_Wing", dark)
}
for (const s of [1, -1]) {
  const at = heelAt(PIPE[0], PIPE[1]), place = ([x, y, z]) => [s * PIPE[0] + x, PIPE[1] + y * .70, z]
  const outer = span(2, at - .30, at + .006).map(z => ring(.050, 36).map(([a, b]) => place([a, b, z]))), inner = [at + .006, at - .014].map(z => ring(.045, 36).map(([a, b]) => place([a, b, z])))
  const soup = new Soup(); soup.grid([...outer, ...inner], true); car.put("cromado_Pipe", soup)
  const back = new Soup(); back.grid([at - .012, at - .10].map(z => ring(.0445, 24).map(([a, b]) => place([a, b, z]))), true); back.fan(ring(.046, 24).map(([a, b]) => place([a, b, at - .098]))); car.put("preto_Pipe", back)
}
car.points.Pipe = [PIPE[0], PIPE[1], heelAt(...PIPE) + .006]

/* ---------- miudezas ---------- */
twin("trim", mesh => skin.moulding(mesh, above(span(30, glassTop[0][2] + .012, ROOFEND - .004).map(z => [DRIP(z) - .006, z]), .05), [[-.004, -.009], [.001, -.008], [.0025, 0], [.001, .008], [-.004, .009]], { up: [1, .2, 0] }))
// Friso na base dos vidros.
twin("friso", mesh => skin.moulding(mesh, side(flow([[-.728, .9630], [-.30, .9865], [0, 1.0045], [.255, 1.0190]], .03), 1), [[-.002, -.0045], [.0045, -.0035], [.0055, 0], [.0045, .0035], [-.002, .0045]]))
twin("friso", mesh => skin.moulding(mesh, side(flow([[.335, 1.0235], [.60, 1.0355], [.90, 1.0485], [1.170, 1.0600]], .03), 1), [[-.002, -.0045], [.0045, -.0035], [.0055, 0], [.0045, .0035], [-.002, .0045]]))
// Maçaneta de alça, na cor do carro, atravessada na concha.
cup.forEach((oval, i) => {
  const [z, y] = CUPS[i]
  twin("pintura", mesh => skin.panel(mesh, { from: "side", outline: oval, gap: .001, bevel: 0, sink: .020, depth: -.019, step: .03 }))
  twin("pintura", () => {
    const rows = span(18, -.118, .122).map(t => {
      const k = Math.min(1, Math.min(t + .118, .122 - t) / .030), p = side([[z + t, y + t * .05], [z + t + 1e-4, y + t * .05]], 1)[0], h = .0135 * Math.sqrt(Math.max(.10, 1 - (1 - k) ** 2)), out = .006 + .017 * smooth(k)
      return range(12, j => { const a = j / 12 * Math.PI * 2; return [p[0] + out + .0075 * Math.cos(a) * (.5 + .5 * k), p[1] + h * Math.sin(a), p[2]] })
    })
    const soup = new Soup(); soup.grid(rows, true); soup.fan([...rows[0]].reverse()); soup.fan(last(rows)); return soup
  })
})
// Pisca no para-lama, em cima da saída de ar.
twin("pisca", mesh => skin.panel(mesh, { from: "side", outline: side(ring(1, 28).map(([a, b]) => [-.890 + Math.sign(a) * Math.abs(a) ** .8 * .040, .740 + b * .0125 + a * .002]), 1), gap: 0, bevel: .003, sink: -.004, depth: .010 }))
mirror(car, { at: [.950, 1.048, -.662], size: [.110, .072, .064], root: [.792, .985, -.690], material: "pintura", square: 3.6, thick: [.034, .028] })
const lay = path => path.map(([x, z]) => above([[x, z], [x, z + 1e-4]], 1)[0])
wiper(car, skin, lay, { from: [-.66, -.930], to: [-.06, -1.090], pivot: [-.16, -1.170] })
wiper(car, skin, lay, { from: [.04, -1.092], to: [.56, -.985], pivot: [.50, -1.110] })
badge(car, [0, .972, tailWall(.972) + .001], 1, .042)
// Fechadura da tampa, como no de verdade: à direita, embaixo da lanterna.
car.put("friso", lathe([[.014, 0], [.012, .004], [0, .0045]], 20).place(([x, y, z]) => [.315 + x, .825 + y, tailWall(.825) - stern(.315) + .001 + z]))
// Antena curta atrás no teto, deitada para trás.
{ const p = above([[0, 1.02], [0, 1.0201]], 1)[0]; car.put("preto_Aerial", tube([p, [0, p[1] + .055, p[2] + .075], [0, p[1] + .125, p[2] + .175]], t => lerp(.0055, .0035, t), 8)); car.put("preto_Aerial", lathe([[.026, -.006], [.022, .008], [.010, .020], [0, .022]], 20).place(([x, y, z]) => [p[0] + x * .8, p[1] + z, p[2] - y * 1.5])) }
plate(car, "PlateFront", { at: [0, .530, face(.530) - .014], end: -1, tilt: -.05 })
plate(car, "PlateRear", { at: [0, .412, heelWall(.412) - .030], end: 1, tilt: -.20 })

/* ---------- rodas ---------- */
wheels(car, (put, size) => {
  const width = .245, bead = .231, w = seat(width)
  tyre(put, { r: size, rim: bead, width })
  put("cubo", lathe([[bead - .012, -.04], [0, -.04]], 32))
  put("freio", lathe([[.175, -.016], [.175, .004], [.100, .004], [.094, .012], [0, .012]], 44))
  put("caliper", roundedBox([.060, .190, .050], .014).place(([x, y, z]) => [x - .150 + .9 * y * y, y, z + .012]))
  put("aroLiga", barrel(bead, w - .002))
  // Doze raios finos, direto do cubo à beirada.
  const gap = range(12, i => {
    const a = (i + .5) / 12 * Math.PI * 2, swing = ([p, q]) => [Math.cos(a) * p - Math.sin(a) * q, Math.sin(a) * p + Math.cos(a) * q]
    return corners([[.092, -.0135, .009], [.196, -.0385, .010], [.209, -.030, .012], [.209, .030, .012], [.196, .0385, .010], [.092, .0135, .009]], .010, 4).map(swing)
  })
  const rise = (x, y) => {
    const d = Math.hypot(x, y), a = Math.atan2(y, x) / (Math.PI * 2) * 12, near = Math.abs(a - Math.round(a)) * Math.PI * 2 / 12 * d
    return w - .004 - .030 * smooth((.222 - d) / .150) + .012 * smooth((.088 - d) / .030) - .012 * smooth((.036 - d) / .008) + .0035 * smooth((.008 - near) / .007) * smooth((d - .09) / .02)
  }
  put("aroLiga", stamped({ outline: ring(.229, 96), holes: gap, seeds: [.222, .216, .084, .072, .060, .046, .038, .032, .024].flatMap(d => ring(d, Math.round(d * 300))), rise, depth: .030, step: .034, turn: 16, bevel: .0025 }))
  for (const p of ring(.057, 5)) {
    put("preto", lathe([[.0135, w - .0225], [0, w - .0225]], 16).place(q => add(q, [p[0], p[1], 0])))
    put("bolt", lathe([[.0095, w - .026], [.0095, w - .012], [.006, w - .008], [0, w - .008]], 6).place(q => add(q, [p[0], p[1], 0])))
  }
  put("friso", lathe([[.031, w - .036], [.030, w - .030], [.025, w - .027], [0, w - .026]], 32))
})

/* ---------- escuro por trás ---------- */
const wells = AXLES.map(w => ({ z: w.z, y: HUB, r: ARCH, deep: .50, low: .20 }))
lining(car, skin, { from: -2.06, to: 2.08, floor: .230, inset: .034, wells, open: [{ from: nose, outline: head }, { from: nose, outline: mouth }, { from: nose, outline: intake }] })
for (const w of wells) well(car, skin, w)

car.tell({
  wide: .906, rim: .231, tyre: .245, hood: [-.30, 1.27, -1.00], exit: [.92, .15, .78], covered: ["_PlateF", "_Fog", "_PlateRG"],
  surface: { defogger: [1.13, 1.365, .48, .030], seats: [.36, 1.12, .34, 1.12], far_window: [.97, 1.37, -.74, 1.23], far_post: [.19, .44], sheet: [-2.26, 4.52] },
  optics: { split: 9, bulb: [.690, .702, .050], blinker_bulb: [9, 9] },
})

// Linhas que o interior e as peças da oficina também seguem.
module.exports = {
  skin, chin, heel, car, screen, spine, roof, onScreen, side, above, loop, chain, tailWall, stern, heelWall, heelBow,
  lines: { glassSide, glassTop, glassFoot, roofLine, roofRear, aftSide, aftFoot, shieldPane, aftPane, doorGlass, rearGlass, rearSail, doorTop },
}
if (require.main === module) car.save(process.argv[2] ?? path.resolve(__dirname, "../../../generated/lab"))
