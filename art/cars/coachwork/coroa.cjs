// Toca Coroa 2.0: o sedã de pai de família de 2015. Frente em cunha com a faixa cromada que
// liga um farol ao outro, para-choque com as duas quinas que descem do farol até a boca, vinco
// na altura das maçanetas e lanterna em flecha com a barra cromada na tampa. Medidas e fotos
// de referência no README. Metros, +X à direita, +Y para cima, frente em -Z.

const path = require("node:path")
const { clamp, smooth, lerp, add, sub, scale, unit, dot, cross, range, span, Soup, roundedBox, lathe, tube } = require("../hatch-v3/shapes.cjs")
const { Skin, Mesh, curve, lane, rounded, welded, view, around, dense, flow, glide, corners, rails, arc, flipped, sweep } = require("./skin.cjs")
const { Car, sheet, lining, well, wheels, stamped, ring, seat, tyre, brake, barrel, nested, bowl, wiper, plate, mirror } = require("./details.cjs")
const { badge } = require("./toca.cjs")

const WHEELS = sheet("coroa")
const AXLES = [WHEELS.front, WHEELS.rear], HUB = WHEELS.front.r
const ARCH = .364
// O desenho em vistas tem o teto baixo: da cintura para cima, estica até a altura da ficha.
const tall = y => y + .026 * clamp((y - .95) / .46), taller = path => path.map(([u, y, ...rest]) => [u, tall(y), ...rest])

/* ---------- lados ---------- */
const plan = curve([[-2.30, .74], [-2.10, .782], [-2.00, .800], [-1.94, .813], [-1.85, .836], [-1.70, .862], [-1.54, .875], [-1.35, .879], [-1.0, .876], [0, .876], [1.0, .877], [1.35, .879], [1.50, .874], [1.65, .861], [1.75, .846], [1.88, .822], [2.0, .792], [2.1, .765], [2.2, .725], [2.35, .62]])
// O vinco das maçanetas: nasce em cima da roda da frente e acaba na ponta da lanterna.
const crease = curve([[-2.0, .60], [-1.68, .62], [-1.55, .715], [-1.5, .732], [-1.35, .765], [-1.24, .783], [-.94, .797], [-.5, .826], [-.2, .847], [.17, .868], [.5, .885], [.9, .907], [1.21, .920], [1.5, .927], [1.78, .931], [2.1, .935], [2.3, .93]])
const inset = curve([[-2.0, .004], [-1.5, .006], [-1.2, .010], [-.6, .011], [1.3, .012], [1.6, .016], [1.85, .026], [2.1, .030]])
const bulge = curve([[0, 1], [.012, .891], [.024, .782], [.06, .48], [.11, .19], [.17, .04], [.22, 0], [.7, 0]])
const below = curve([[.14, -.085], [.18, -.058], [.22, -.038], [.27, -.022], [.33, -.012], [.42, -.004], [.55, 0], [1.2, 0]])
// Do vinco para cima: a porta que deita, o degrau dos vidros e a virada do teto.
const cabinSide = curve([[0, 0], [.004, -.00064], [.008, -.00166], [.012, -.0031], [.016, -.0049], [.022, -.0076], [.05, -.0205], [.092, -.047], [.110, -.062], [.170, -.101], [.249, -.133], [.323, -.166], [.407, -.211], [.508, -.266], [.555, -.303], [.576, -.345], [.60, -.42], [.75, -.80]])
// Beirada do vidro de trás e da tampa, de lado, para onde a coluna escorre.
// A média de uma vizinhança apaga os degraus de curvatura, que apareceriam no reflexo da coluna.
const mild = (line, wide) => z => (line(z - wide) + 2 * line(z - wide / 2) + 2 * line(z) + 2 * line(z + wide / 2) + line(z + wide)) / 8
const ledge = {
  x: mild(curve([[1.0, .535], [1.15, .537], [1.25, .552], [1.4, .576], [1.55, .595], [1.7, .607], [1.85, .612], [2.06, .604], [2.2, .59]]), .05),
  y: mild(curve(taller([[.9, 1.415], [1.0, 1.385], [1.1, 1.3525], [1.2, 1.316], [1.3, 1.277], [1.4, 1.235], [1.5, 1.191], [1.6, 1.145], [1.7, 1.100], [1.78, 1.071], [1.87, 1.052], [2.0, 1.032], [2.2, 1.012]])), .04),
}
// Dobra de baixo das portas, que sobe para trás: em cima dela a chapa afunda um pouco.
const fold = curve([[-.95, .175], [-.87, .190], [-.70, .262], [-.55, .293], [.1, .332], [.77, .370], [.86, .395], [.95, .46]])
const scoop = (y, z) => { const up = y - fold(z); return -.012 * smooth(up / .055) * smooth((.36 - up) / .30) * smooth((z + .86) / .2) }
const flare = curve([[-.4, 0], [-.006, 0], [.014, .0050], [.05, .0085], [.4, .0085]])
const flank = (y, z) => {
  const yc = crease(z), wide = plan(z) + below(y), xc = wide - inset(z), up = y - yc
  let x
  const fender = xc - (.30 * up + 1.2 * up * up) * lerp(1, .62, smooth((-1.42 - z) / .25))
  if (up <= 0) x = wide - inset(z) * bulge(-up)
  else if (z < -1.18) x = fender
  else {
    const cabin = xc + cabinSide(up) - .045 * smooth((z - .50) / .70) * smooth(up / .25)
    const k = smooth((z - .98) / .44)
    const tail = k > 0 ? xc - (xc - ledge.x(z)) * clamp(up / (ledge.y(z) - yc), 0, 1.6) ** 1.15 : 0
    x = lerp(cabin, tail, k)
    if (z < -.94) x = lerp(fender, x, smooth((z + 1.18) / .24))
  }
  let near = 9
  for (const w of AXLES) near = Math.min(near, Math.hypot(z - w.z, y - HUB))
  return x + scoop(y, z) * smooth((near - .42) / .07) * smooth((1.30 - Math.abs(z)) / .2) + flare(.430 - near) * smooth((y - .2) / .1)
}

/* ---------- frente ---------- */
// O meio do carro de lado, `deep`, e quanto cada ponto fica para trás dele. De cima são duas
// curvas: a mansa do miolo e a dos cantos, que se cruzam na quina que desce do farol.
const deep = curve([[.12, -2.15], [.17, -2.215], [.204, -2.262], [.22, -2.277], [.24, -2.282], [.265, -2.275], [.30, -2.269], [.36, -2.272], [.42, -2.280], [.48, -2.285], [.50, -2.284], [.53, -2.277], [.555, -2.267], [.575, -2.264], [.60, -2.268], [.65, -2.271], [.68, -2.268], [.72, -2.256], [.80, -2.21], [.95, -2.10]])
// O maior de dois valores, com a quina gasta em `k`.
const soft = (a, b, k) => Math.max(a, b) + Math.max(0, k - Math.abs(a - b)) ** 2 / (4 * k)
const inner = x => .067 * (x / .505) ** 2.2
const outer = curve([[0, -.44], [.40, -.040], [.505, .067], [.61, .160], [.70, .250], [.80, .350], [.84, .425], [.88, .60], [.95, 1.0]])
const edge = curve([[.15, .63], [.22, .607], [.25, .592], [.30, .568], [.42, .520], [.50, .480], [.58, .430], [.7, .430]])
// Em cima do para-choque há uma prateleira, e dali para cima a grade e o farol ficam recuados.
const shelf = curve([[0, .540], [.1, .543], [.2, .555], [.3, .573], [.42, .597], [.5, .613], [.6, .631], [.7, .638], [.785, .633], [.9, .62]])
const wedge = curve([[0, 0], [.1, .004], [.2, .022], [.3, .040], [.42, .050], [.5, .034], [.6, .024], [.7, .004], [.785, .040], [.9, .06]])
const lean = curve([[0, 0], [.1, .04], [.2, .15], [.39, .33], [.6, .28], [.8, .20], [.95, .2]])
const sweepBack = (x, y) => {
  const at = edge(y), k = 1 - smooth((x - .43) / .25)
  return soft(inner(x), outer(x + (.505 - at) * k) + (inner(at) - .067) * k, .008) + wedge(x) * smooth((y - shelf(x) + .016) / .030) + lean(x) * Math.max(0, y - .60)
}
const steep = curve([[0, 0], [.3, .12], [.42, .3], [.52, .9], [.7, 1.0], [.8, 1.15], [.86, 2.2], [.95, 3]])
const prow = (x, y, z) => (deep(y) + sweepBack(x, y) - z) / Math.sqrt(1 + .8 * steep(x) ** 2)

// Capô: a linha do meio, e dois ombros que vão do canto da grade ao pé das colunas.
const spine = curve([[-2.40, .612], [-2.27, .688], [-2.225, .715], [-2.1, .784], [-2.0, .833], [-1.9, .867], [-1.8, .891], [-1.7, .911], [-1.6, .929], [-1.5, .946], [-1.4, .960], [-1.3, .970], [-1.2, .976], [-1.0, .985], [-.8, .99]])
const shoulderX = curve([[-2.3, .30], [-2.12, .39], [-1.9, .56], [-1.62, .65], [-1.3, .705], [-1.0, .72]])
const shoulderDrop = curve([[-2.3, .030], [-2.12, .030], [-1.9, .043], [-1.62, .030], [-1.3, .008], [-1.0, .004]])
const shoulderFall = curve([[-2.3, .15], [-2.12, .17], [-1.9, .185], [-1.62, .33], [-1.3, .80], [-1.0, .95]])
const drop = (x, z) => { const r = shoulderX(z), d = shoulderDrop(z); return x < r ? d * (x / r) ** 2.2 : d + shoulderFall(z) * (x - r) }
const bonnetTop = (x, z) => spine(z) - drop(x, z)
const front = (x, y, z) => rounded(prow(x, y, z), (y - bonnetTop(x, z)) / 1.12, lerp(.030, .008, smooth((x - .25) / .35)))

/* ---------- traseira ---------- */
// Tampa curta, face que foge para dentro embaixo da barra cromada e para-choque saltado.
const sternAt = curve([[0, 0], [.2, .004], [.3, .012], [.45, .037], [.51, .055], [.59, .095], [.65, .125], [.70, .158], [.735, .188], [.775, .245], [.80, .32], [.83, .46], [.87, .68]])
const tailPath = lane([[.9, 1.00], [1.4, 1.05], [1.70, 1.072], [1.82, 1.076], [1.90, 1.070], [2.0, 1.058], [2.1, 1.050], [2.155, 1.047], [2.185, 1.035], [2.218, .99], [2.243, .935], [2.251, .90], [2.246, .86], [2.237, .80], [2.232, .74], [2.238, .68], [2.266, .642], [2.300, .608], [2.322, .583], [2.331, .55], [2.332, .50], [2.326, .43], [2.314, .36], [2.308, .31], [2.290, .262], [2.22, .228], [1.9, .215]], { soft: 10 })
const stern = (x, y, z) => tailPath(z + sternAt(x), y + (.021 * smooth((y - .85) / .15) - .012 * smooth((.72 - y) / .1)) * (x / .60) ** 2)

/* ---------- cabine ---------- */
const ridge = curve(taller([[-.8, 1.222], [-.6, 1.292], [-.45, 1.337], [-.38, 1.356], [-.3, 1.376], [-.2, 1.396], [-.1, 1.412], [0, 1.423], [.1, 1.430], [.2, 1.434], [.3, 1.4355], [.4, 1.435], [.5, 1.432], [.6, 1.429], [.7, 1.423], [.8, 1.414], [.9, 1.402], [1.0, 1.388], [1.1, 1.370], [1.17, 1.354], [1.3, 1.318], [1.5, 1.25]]))
const roof = (x, z) => ridge(z) - .026 * (x / .48) ** 2.2
const byHeight = points => curve(points.map(([y, z]) => [tall(y), z]))
const glassAt = byHeight([[.80, -1.60], [.90, -1.37], [.96, -1.245], [1.01, -1.140], [1.085, -1.0], [1.18, -.80], [1.265, -.60], [1.343, -.40], [1.42, -.18]])
const screen = (x, y) => glassAt(y) + lerp(.105, .068, clamp((y - 1.0) / .34)) * (x / .70) ** 2.1
const aftAt = byHeight([[.9, 2.27], [1.0, 2.03], [1.072, 1.85], [1.095, 1.80], [1.138, 1.70], [1.18, 1.60], [1.222, 1.50], [1.26, 1.40], [1.30, 1.30], [1.347, 1.17], [1.42, .96]])
const aft = (x, y) => aftAt(Math.max(y, 1.06)) - lerp(.095, .050, clamp((y - 1.06) / .28)) * (x / .58) ** 2

// Dobra do para-choque de trás, no fim da linha da roda, e o rebaixo da placa.
const pleat = (x, y, z) => z < 1.72 ? 0 : .007 * smooth((.432 - y) / .012) * smooth((y - .29) / .05) * smooth((x - .60) / .05) * smooth((z - 1.78) / .08)
const tray = (x, y, z) => z < 2 ? 0 : .011 * smooth((lerp(.415, .345, (y - .675) / .125) - x) / .030) * smooth((.910 - y) / .020) * smooth((y - .655) / .035)

// `whole` é a mesma chapa sem o rebaixo da placa: a barra cromada passa por cima dele.
const hull = recess => new Skin((x, y, z) => {
  const body = z < .3 ? front(x, y, z) : stern(x, y, z)
  const cabin = rounded(y - roof(x, z), Math.max((screen(x, y) - z) / 2.1, (z - aft(x, y)) / 2.5), .012)
  const r = lerp(lerp(.022, .030, smooth((z - 1.55) / .25)), .045, smooth((y - 1.06) / .12))
  return rounded(rounded(x - flank(y, z), welded(body, cabin, .006), r) + pleat(x, y, z) + recess(x, y, z), .168 - y, .012)
})
const skin = hull(tray), whole = hull(() => 0)

const car = new Car("coroa", WHEELS)

/* ---------- linhas de corte ---------- */
const nose = around({ end: -1, straight: .45, pivot: -1.80, turn: .32, dive: .12 })
const tail = around({ end: 1, straight: .50, pivot: 1.80, turn: .28, dive: .12 })
const foreside = view([-1, -.6, .5]), hindside = view([-1, -.50, -.45]), bonnet = view([-.20, -1, .50]), gate = view([-.30, -.75, -1])
const side = (path, step) => skin.trace("side", path, step)
const above = (path, step) => skin.trace("top", path, step)
const ahead = (path, step) => skin.trace("front", path, step)
const behind = (path, step) => skin.trace("rear", path, step)
// Pontos da folha que dá a volta na ponta, achados de frente ou de lado.
const sheetAt = look => ({ x: (x, y) => look.flat((look === nose ? ahead : behind)([[x, y], [x + 1e-4, y]], 1)[0]), z: (z, y) => look.flat(side([[z, y], [z + 1e-4, y]], 1)[0]) })
const N = sheetAt(nose), A = sheetAt(tail)
const wrapped = (look, path, step = .012) => dense(path, step).map(q => skin.at(look, q))
const closed = (look, path, step = .012) => wrapped(look, dense(path, step, true), .1)
const rev = path => [...path].reverse(), last = path => path[path.length - 1]
const tidied = path => path.filter((p, i, all) => { const q = all[(i + 1) % all.length]; return Math.hypot(...p.map((v, k) => v - q[k])) > 1e-4 })
const loop = path => tidied([...path, ...rev(flipped(path))])
const chain = (...parts) => parts.flatMap((p, i) => i ? p.slice(1) : p)
const turn = y => Math.asin((y - HUB) / ARCH) * 180 / Math.PI
const rim = (w, from, to, n = 40) => side(arc(w.z, HUB, ARCH, from, to, n), 1)
const reach = y => Math.sqrt(ARCH ** 2 - (y - HUB) ** 2)
const [f, r] = [WHEELS.front.z, WHEELS.rear.z]
const centre = (a, b, look, n) => { const eye = view(look), [u, v] = [a, b].map(eye.flat); return span(n, 0, 1).map(t => skin.at(eye, [0, lerp(u[1], v[1], t)])).map(p => [0, p[1], p[2]]) }

// A faixa cromada vai do emblema à ponta do farol: `brow` é a borda do capô, `lash`, a de baixo.
const brow = glide([[0, N.x(0, .699)[1]], N.x(.20, .708), N.x(.40, .730), N.x(.60, .760), N.x(.70, .781), N.z(-1.84, .803), N.z(-1.70, .830), N.z(-1.60, .849), N.z(-1.548, .859)], .012)
const lash = glide([N.z(-1.553, .846), N.z(-1.60, .833), N.z(-1.70, .813), N.z(-1.84, .784), N.x(.70, .763), N.x(.60, .743), N.x(.372, .699)], .012)
const arch3 = glide([N.x(.372, .699), N.x(.20, .668), N.x(.125, .652), N.x(.090, .643), N.x(.062, .664), N.x(.034, .678), [0, N.x(0, .682)[1]]], .010)
const lampTip = glide([N.z(-1.553, .846), N.z(-1.566, .815), N.z(-1.592, .792), N.z(-1.680, .752)], .010)
const lampFoot = glide([N.z(-1.680, .752), N.z(-1.80, .697), N.z(-1.875, .660), N.x(.782, .632), N.x(.70, .638), N.x(.60, .631), N.x(.50, .613), N.x(.415, .596)], .010)
const lampInner = glide([N.x(.415, .596), N.x(.395, .645), N.x(.372, .699)], .010)
const pout = glide([N.x(.415, .596), N.x(.30, .572), N.x(.20, .554), N.x(.10, .542), [0, N.x(0, .537)[1]]], .012)
const on = path => wrapped(nose, path, .1)

// Capô: da faixa cromada, pela linha do para-lama, até a grade de água.
const lip = on(brow), corner = last(lip)
const hoodSide = above(flow([[corner[0], corner[2]], [.7915, -1.45], [.789, -1.35], [.772, -1.272], [.728, -1.212]]))
const onScreen = path => skin.drape("screen", dense(path, .012).map(([x, y]) => [x, y, screen(Math.abs(x), y)]))
const glassSide = onScreen(flow(taller([[.706, .986], [.699, 1.03], [.668, 1.115], [.612, 1.235], [.553, 1.331]])))
const glassTop = onScreen(flow(taller([[.553, 1.331], [.45, 1.334], [.25, 1.338], [0, 1.340]])))
const glassFoot = onScreen(flow(taller([[0, .988], [.30, .987], [.56, .985], [.706, .986]])))
const hinge = glassSide[0]
const hoodRear = above(flow([[.728, -1.212], [.66, -1.258], [.50, -1.305], [.30, -1.335], [0, -1.348]]))
const hoodMiddle = centre(last(hoodRear), lip[0], [0, -1, .7], 90)

// Portas: a cintura sobe reta e só levanta no vidro pequeno de trás.
const beltY = curve([[-1.0, .8985], [-.95, .8995], [-.8, .912], [-.5, .930], [-.15, .957], [0, .968], [.1, .974], [.3, .985], [.5, .992], [.7, .998], [.9, 1.008], [1.0, 1.022], [1.1, 1.047], [1.2, 1.082], [1.262, 1.104]])
const belt = (a, b) => side(span(Math.max(2, Math.ceil(Math.abs(b - a) / .02)), a, b).map(z => [z, beltY(z)]), 1)
const DOOR = -.920, POST = .195, TAIL = 1.262
const shut = side(flow([[DOOR, beltY(DOOR)], [-.935, .850], [-.943, .760], [-.945, .680], [-.940, .600], [-.925, .460], [-.905, .360], [-.889, .310], [-.866, .272], [-.820, .252]]))
const post = side(flow([[POST, beltY(POST)], [.186, .870], [.175, .780], [.170, .650], [.176, .500], [.180, .340], [.197, .252]]))
const doorFoot = side(flow([[-.820, .252], [-.3, .251], [.197, .252]]))
const rearFoot = side(flow([[.197, .252], [.50, .252], [.760, .253]]))
const rearShut = side(flow([[.760, .253], [.848, .262], [.898, .292], [.944, .370], [.984, .460], [1.045, .552], [1.136, .670], [1.198, .750], [1.240, .815], [1.270, .870], [1.292, .930], [1.311, .990], [1.311, 1.028], [1.297, 1.066], [TAIL, beltY(TAIL)]]))
// Vão dos vidros: uma moldura preta só, da ponta em cima do para-lama até a coluna de trás.
const TIP = [-.994, .926]
const houseTop = side(flow([TIP, ...taller([[-.980, .955], [-.94, 1.000], [-.88, 1.040], [-.80, 1.085], [-.70, 1.140], [-.60, 1.190], [-.50, 1.235], [-.40, 1.274], [-.30, 1.307], [-.20, 1.331], [-.10, 1.350], [0, 1.360], [.10, 1.366], [.20, 1.369], [.40, 1.368], [.60, 1.360], [.80, 1.340], [.90, 1.315], [1.00, 1.270], [1.10, 1.205], [1.20, 1.140]]), [TAIL, beltY(TAIL)]]))
const beltTip = [...side([TIP, [-.988, .906]], 1), ...belt(-.962, DOOR)]

// Calha do teto, e o vidro de trás que desce até a tampa.
const DRIP = curve([[-.42, .556], [-.37, .551], [-.2, .527], [0, .511], [.3, .498], [1.0, .498], [1.2, .512]])
const onAft = path => skin.drape("hatch", dense(path, .012).map(([x, y]) => [x, y, aft(Math.abs(x), y)]))
const aftSide = onAft(flow(taller([[.512, 1.332], [.553, 1.300], [.580, 1.220], [.600, 1.150], [.612, 1.084], [.613, 1.062]])))
const aftTop = onAft(flow(taller([[.512, 1.332], [.40, 1.340], [.20, 1.346], [0, 1.348]])))
const aftFoot = onAft(flow(taller([[.613, 1.062], [.45, 1.068], [.20, 1.073], [0, 1.074]])))
const roofLine = above(span(30, glassTop[0][2] + .004, aftSide[0][2] - .004).map(z => [DRIP(z), z]), .05)
const pillarTop = [glassTop[0], roofLine[0]]

// Tampa do porta-malas: desce no meio da lanterna e fecha em tigela em cima do para-choque.
const lidCorner = last(aftSide)
const lidTop = above(flow([[lidCorner[0], lidCorner[2]], [.611, 1.94], [.606, 2.01], [.601, 2.055]]))
const LAMP = { top: .952, foot: .807 }
const seamX = curve([[.70, .530], [.73, .555], [.76, .572], [.79, .583], [LAMP.foot, .5865], [.86, .591], [.90, .595], [LAMP.top, .599], [1.02, .601]])
const seam = (from, to, n = 14) => span(n, from, to).map(y => A.x(seamX(y), y))
const lidDown = wrapped(tail, flow([tail.flat(last(lidTop)), A.x(.6008, 1.002), ...seam(.978, LAMP.top, 2)]), .012)
const lampSeam = seam(LAMP.top, LAMP.foot)
const lidLow = flow([A.x(.5865, LAMP.foot), A.x(.583, .790), A.x(.572, .760), A.x(.555, .730), A.x(.530, .700), A.x(.490, .666), A.x(.445, .638), A.x(.40, .6205), A.x(.34, .6075)], .010)
const lidFoot = chain(wrapped(tail, lidLow, .1), behind([[.34, .6075], [.2, .6025], [0, .6015]], .014))
// Lanterna: a flecha de fora, na lateral, e a de dentro, na tampa.
const outerTop = glide([A.x(.599, LAMP.top), A.x(.65, .957), A.x(.69, .962), A.z(2.04, .962), A.z(1.95, .963), A.z(1.86, .956), A.z(1.805, .946), A.z(1.779, .931), A.z(1.803, .915), A.z(1.90, .868), A.z(2.028, .801)], .010)
const outerFoot = glide([A.z(2.028, .801), A.x(.735, .782), A.x(.690, .792), A.x(.650, .801), A.x(.5865, LAMP.foot)], .010)
const innerLamp = glide([A.x(.599, LAMP.top), A.x(.50, .9475), A.x(.42, .943), A.x(.39, .9345), A.x(.36, .9185), A.x(.30, .870), A.x(.288, .851), A.x(.304, .826), A.x(.330, .807), A.x(.355, .8005), A.x(.47, .804), A.x(.5865, LAMP.foot)], .010)

// Emendas dos para-choques com a lateral.
const foreSeam = side(flow([[-1.680, .752], [-1.612, .690], [f - reach(.622), .622]]))
const aftSeam = side(flow([[2.028, .801], [2.000, .772], [1.90, .711], [1.80, .679], [1.65, .657], [r + reach(.638), .638]]))

/* ---------- vincos ---------- */
// Fileiras ao longo do vinco, da dobra das portas e das quinas: sem elas o reflexo sai picado.
const ALONG = [-.16, -.11, -.072, -.044, -.022, -.007, 0, .006, .012, .019, .034, .054, .078]
const shoulder = (from, to, offsets = ALONG) => offsets.flatMap(d => side(span(Math.ceil((to - from) / .018), from, to).map(z => [z, crease(z) + d]), 1))
const creased = (from, to) => [-.022, -.002, .006, .013, .022, .034, .041, .047, .055, .072, .11, .18, .28].flatMap(d => side(span(Math.ceil((to - from) / .028), from, to).map(z => [z, fold(z) + d]).filter(([, y]) => y > .262), 1))
const lips = AXLES.map(w => side(rails(arc(w.z, HUB, .424, -2, 182, 60), [-.022, -.010, .002, .010], .022), 1))

/* ---------- chapa ---------- */
const PAINT = { gap: .0045, bevel: .0022, depth: .014 }
const paint = car.mesh("pintura")
const twin = (name, draw) => car.pair(name, draw)
const ridges = [-.030, -.014, 0, .014, .030].flatMap(d => above(span(40, -2.06, -1.36).map(z => [shoulderX(z) + d, z]), 1))
twin("pintura", mesh => skin.panel(mesh, { ...PAINT, from: bonnet, halved: true, outline: tidied(chain(lip, hoodSide, hoodRear, hoodMiddle)), seeds: ridges, step: .05, most: 9000 }))

// Para-lama: da ponta do farol, pela linha do capô, e para cima até a ponta do vidro.
const cowl = [last(hoodSide), ...skin.drape(foreside, [scale(add(last(hoodSide), hinge), .5)]), hinge]
const SILL = .250, FOOT = .198
const fender = tidied(chain(rev(hoodSide), [hoodSide[0], ...on(lampTip)], foreSeam, rev(rim(WHEELS.front, turn(SILL), 180 - turn(.622))), side([[f + reach(SILL), SILL], [-.820, .252]]), rev(shut), rev(beltTip), [beltTip[0], hinge], rev(cowl)))
twin("pintura", mesh => skin.panel(mesh, { ...PAINT, from: foreside, outline: fender, seeds: [...lips[0], ...shoulder(-1.44, -.96)], most: 9000 }))

const CUPS = [[.026, .840], [1.072, .890]]
const cup = CUPS.map(([z, y]) => side(ring(1, 44).map(([a, b]) => [z + a * .134, y + a * .005 + b * .040]), 1))
const frontDoor = chain(rev(shut), belt(DOOR, POST), post, rev(doorFoot)).slice(0, -1)
const rearDoor = chain(rearFoot, rearShut, belt(TAIL, POST), post).slice(0, -1)
twin("pintura", mesh => skin.panel(mesh, { ...PAINT, from: "shoulder", outline: frontDoor, holes: [cup[0]], seeds: [...shoulder(-.91, .15), ...creased(-.80, .15)], most: 9000 }))
twin("pintura", mesh => skin.panel(mesh, { ...PAINT, from: "shoulder", outline: rearDoor, holes: [cup[1]], seeds: [...shoulder(.215, 1.26), ...creased(.21, .88), ...lips[1]], most: 9000 }))

// Lateral: coluna da frente, beirada do teto, coluna de trás, para-lama e soleira.
const cap = side(dense(corners([[1.435, .842], [1.612, .846], [1.616, .982], [1.439, .978]], .034, 6), .014, true), 1)
const quarter = tidied(chain(glassSide, pillarTop, roofLine, [last(roofLine), ...aftSide], lidTop, lidDown, wrapped(tail, outerTop, .1), aftSeam, rim(WHEELS.rear, turn(.638), 180 - turn(FOOT)),
  side([[r - reach(FOOT), FOOT], [f + reach(FOOT), FOOT]]), rim(WHEELS.front, turn(FOOT), turn(SILL), 6), side([[f + reach(SILL), SILL], [-.820, .252]]), doorFoot, rearFoot, rearShut, rev(houseTop), [beltTip[0], hinge]))
const haunch = span(26, 1.10, 2.02).flatMap(z => [.10, .28, .46, .64, .82].map(t => { const yc = crease(z); return side([[z, lerp(yc, ledge.y(z), t)], [z + 1e-4, lerp(yc, ledge.y(z), t)]], 1)[0] }))
const shell = holes => skin.panel(new Mesh(), { ...PAINT, from: hindside, outline: quarter, holes, turn: 10.5, most: 14500, seeds: [...shoulder(1.34, 1.78), ...lips[1], ...haunch] })
// A tampa do tanque fica do lado esquerdo.
car.put("pintura", shell([])).put("pintura", shell([cap]).mirrored())
car.put("pintura", skin.panel(new Mesh(), { ...PAINT, from: "side", outline: cap, gap: .003 }).mirrored())

// Teto, entre as duas calhas pretas.
const roofFront = above(flow([[0, last(glassTop)[2] + .010], [.3, glassTop[Math.floor(glassTop.length * .5)][2] + .010], [DRIP(-.36) - .010, glassTop[0][2] + .010]]))
const roofRear = above(flow([[DRIP(1.18) - .010, aftSide[0][2] - .010], [.35, aftTop[Math.floor(aftTop.length * .36)][2] - .010], [0, last(aftTop)[2] - .010]]))
skin.panel(paint, { ...PAINT, from: "top", outline: loop(chain(roofFront, above(span(30, glassTop[0][2] + .010, aftSide[0][2] - .010).map(z => [DRIP(z) - .010, z]), .05), roofRear)), step: .07 })

// Tampa de trás: a barra cromada passa por cima, e a placa fica num rebaixo.
const lidFront = above(flow([[0, last(aftFoot)[2] + .012], [.30, aftFoot[Math.floor(aftFoot.length * .5)][2] + .012], [lidCorner[0], lidCorner[2]]]))
const lidHalf = tidied(chain(lidFront, lidTop, lidDown, wrapped(tail, innerLamp, .1), lidFoot, centre([0, .6015, last(lidFoot)[2]], lidFront[0], [0, -.8, -1], 40)))
const trayRim = [-.006, .004, .014, .024, .034].flatMap(d => behind(span(12, .69, .795).map(y => [lerp(.415, .345, (y - .675) / .125) - d, y]), 1))
const sheen = [[.618, .30], [.630, .36], [.642, .40], [.655, .42], [.664, .36], [.674, .36], [.684, .36], [.694, .36], [.780, .30], [.825, .27], [.862, .26], [.880, .27], [.888, .28], [.894, .29], [.900, .30], [.906, .31], [.912, .31], [.926, .32], [.955, .55], [.975, .56], [.995, .56], [1.012, .56], [1.026, .56], [1.036, .56], [1.043, .56]].flatMap(([y, far]) => behind([[.012, y], [far, y]], .022)).concat(trayRim)
twin("pintura", mesh => skin.panel(mesh, { ...PAINT, from: gate, halved: true, outline: lidHalf, seeds: sheen, most: 14000 }))
// A barra cromada, de uma lanterna à outra, saltada da chapa.
const bar = loop(whole.trace("rear", [[0, .9245], [.353, .9245], [.302, .8745], [.284, .8735], [.200, .8865], [0, .8875]], .012))
whole.panel(car.mesh("friso"), { from: tail, outline: bar, gap: 0, bevel: .004, sink: -.010, depth: .024, step: .03 })

// Fileira de pontos numa altura que muda ao longo da folha: `line(z)` diz qual.
const level = (look, from, to, line, n) => span(n, from, to).map(s => {
  let v = .4, p
  for (let k = 0; k < 8; k++) { p = skin.at(look, [s, v]); v += line(p[2]) - p[1] }
  return p
})

/* ---------- para-choques ---------- */
const CHIN = .205, HEEL = .242
const both = points => [...points, ...flipped(points)]
// A boca em trapézio, e os nichos dos faróis de neblina, com a ponta de punhal para o meio.
const MOUTH = [[-.497, .397], [0, .393], [.497, .397], [.546, .268], [.508, .246], [0, .245], [-.508, .246], [-.546, .268]]
const mouth = closed(nose, corners(MOUTH.map(([x, y], i) => [Math.sign(x) * N.x(Math.abs(x), y)[0], N.x(Math.abs(x), y)[1], [.016, .3, .016, .030, .03, .3, .03, .030][i]]), .02, 5))
const niche = corners([[...N.x(.560, .404), .004], [...N.x(.770, .430), .03], [...N.z(-1.950, .424), .022], [...N.z(-1.946, .262), .018], [...N.x(.732, .240), .05], [...N.x(.675, .285), .06], [...N.x(.628, .396), .014]], .02, 6)
const nicheLoop = closed(nose, niche, .01)
const chinFoot = wrapped(nose, [N.z(f - reach(CHIN), CHIN), N.x(.60, CHIN), [0, N.x(0, CHIN)[1]]])
const fore = loop(chain(rev(on(pout)), rev(on(lampFoot)), foreSeam, rim(WHEELS.front, 180 - turn(.622), 180 - turn(CHIN)), chinFoot))
// As duas quinas que descem do farol até o queixo, o canto antes da roda e a prateleira.
const keel = [-.030, -.016, -.007, 0, .007, .016, .030].flatMap(d => wrapped(nose, span(30, .225, .575).map(y => N.x(edge(y) + d, y)), .1))
const cheek = [-.034, -.020, -.010, 0, .010, .020, .034].flatMap(d => side(span(26, .225, .62).map(y => [-1.926 + d, y]), 1))
const ledgeRow = [-.034, -.026, -.019, -.012, -.006].flatMap(d => wrapped(nose, span(40, .02, .74).map(x => N.x(x, shelf(x) + d)), .1))
skin.panel(paint, { ...PAINT, from: nose, outline: fore, holes: [mouth, nicheLoop, flipped(nicheLoop)], seeds: both([...keel, ...cheek, ...ledgeRow]), step: .045, turn: 9.5, most: 14500 })

const bands = (look, rows) => both(rows.flatMap(([y, x]) => { const [s, v] = look === nose ? N.x(x, y) : A.x(x, y); return wrapped(look, [[0, v], [s, v]], .02) }))
const aftEdge = A.z(r + reach(HEEL), HEEL)
const heelFoot = chain(wrapped(tail, [aftEdge, A.x(.79, .240)]), wrapped(tail, flow([A.x(.79, .240), A.x(.742, .240), A.x(.722, .254), A.x(.700, .276)])), wrapped(tail, [A.x(.700, .276), [0, A.x(0, .276)[1]]]))
const rump = loop(chain(rev(lidFoot), rev(wrapped(tail, outerFoot, .1)), aftSeam, rim(WHEELS.rear, turn(.638), turn(HEEL)), heelFoot))
const aftCrease = [-.030, -.018, -.010, -.004, .002, .008].flatMap(d => level(tail, A.z(1.80, .43)[0], A.x(.62, .43)[0], () => .432 + d, 24))
// Nicho estreito do refletor, no canto de baixo.
const glint = closed(tail, corners([[...A.x(.612, .4065), .004], [...A.x(.775, .4065), .012], [...A.x(.778, .352), .012], [...A.x(.640, .350), .016]], .01, 5), .01)
skin.panel(paint, { ...PAINT, from: tail, outline: rump, holes: [glint, flipped(glint)], seeds: bands(tail, [[.605, .36], [.597, .60], [.588, .68], [.576, .72], [.562, .74], [.52, .76]]).concat(both(aftCrease)), step: .045, most: 14000 })
for (const cup of [glint]) {
  twin("preto", mesh => skin.panel(mesh, { from: tail, outline: cup, gap: 0, bevel: 0, sink: .020, depth: -.018, step: .04 }))
  twin("refletor", mesh => skin.panel(mesh, { from: tail, outline: closed(tail, corners([[...A.x(.652, .3985), .012], [...A.x(.768, .3985), .008], [...A.x(.771, .360), .008], [...A.x(.672, .3585), .010]], .01, 5), .01), gap: 0, bevel: .002, sink: .005, depth: .012, step: .04 }))
}
// Por baixo, a saia preta, mais para dentro.
skin.panel(car.mesh("plasticoEscuro"), { from: tail, outline: loop(chain(wrapped(tail, [[0, A.x(0, .290)[1]], A.x(.700, .290)]), wrapped(tail, [A.x(.700, .290), A.x(.706, .236)]), wrapped(tail, [A.x(.706, .236), [0, A.x(0, .236)[1]]]))), gap: 0, bevel: 0, sink: .024, depth: .010, step: .10, turn: 22 })

/* ---------- vidros ---------- */
const PANEL = { gap: 0, bevel: 0, wall: false }, RUBBER = { gap: .002, bevel: .002, depth: .012 }
const shield = loop(chain(rev(glassTop), rev(glassSide), rev(glassFoot)))
const shieldPane = loop(onScreen(flow(taller([[0, 1.318], [.25, 1.315], [.45, 1.308], [.522, 1.296], [.574, 1.215], [.628, 1.110], [.660, 1.034], [.668, 1.010], [.56, 1.007], [.30, 1.008], [0, 1.009]]))))
skin.panel(car.mesh("trim"), { ...RUBBER, from: "screen", outline: shield, holes: [shieldPane] })
skin.panel(car.mesh("vidroEscuro"), { ...PANEL, from: "screen", outline: shieldPane, sink: .005 })
const aftGlass = loop(chain(rev(aftTop), aftSide, aftFoot))
const aftPane = loop(onAft(flow(taller([[0, 1.326], [.24, 1.324], [.42, 1.318], [.494, 1.308], [.527, 1.272], [.556, 1.190], [.578, 1.120], [.583, 1.098], [.45, 1.098], [.20, 1.103], [0, 1.104]]))))
skin.panel(car.mesh("trim"), { ...RUBBER, gap: .003, from: "hatch", outline: aftGlass, holes: [aftPane] })
skin.panel(car.mesh("vidroEscuro"), { ...PANEL, from: "hatch", outline: aftPane, sink: .004 })
// Terceira luz de freio, no pé do vidro.
skin.panel(car.mesh("refletor"), { from: "hatch", outline: onAft(corners(taller([[-.085, 1.106], [.085, 1.106], [.080, 1.118], [-.080, 1.118]]), .004, 3)), gap: 0, bevel: .001, sink: .002, depth: .004 })

// Molduras pretas das portas, com a emenda na coluna do meio.
const splitAt = [.255, tall(1.3685)], cutTop = houseTop.findIndex(p => p[2] >= splitAt[0])
const split = side([[POST, beltY(POST)], [.225, 1.18], splitAt])
const frames = [
  tidied(chain(beltTip, belt(DOOR, POST), split, [houseTop[cutTop], ...rev(houseTop.slice(0, cutTop))])),
  tidied(chain(rev(split), belt(POST, TAIL), rev(houseTop.slice(cutTop)))),
]
const opening = (path, r) => side(dense(corners(taller(path), r), .014, true), .1)
const sill = z => beltY(z) + .020
const doorGlass = opening([[-.715, sill(-.715), .010], [.098, sill(.098), .010], [.170, 1.3215, .016], [0, 1.3145, .30], [-.10, 1.3020, .30], [-.30, 1.2590, .30], [-.50, 1.1840, .30], [-.715, 1.0740, .010]], .01)
const rearGlass = opening([[.299, sill(.299), .010], [.922, sill(.922), .006], [.940, 1.2440, .008], [.85, 1.2760, .15], [.70, 1.3040, .30], [.50, 1.3180, .30], [.318, 1.3215, .016]], .01)
const quarterGlass = opening([[.965, sill(.965) + .002, .006], [1.10, sill(1.10) + .002, .10], [1.183, 1.0950, .012], [.980, 1.2310, .008]], .01)
twin("trim", mesh => skin.panel(mesh, { ...RUBBER, from: "roofside", outline: frames[0], holes: [doorGlass], sink: .002 }))
twin("trim", mesh => skin.panel(mesh, { ...RUBBER, from: "roofside", outline: frames[1], holes: [rearGlass, quarterGlass], sink: .002 }))
for (const pane of [doorGlass, rearGlass, quarterGlass]) twin("vidroEscuro", mesh => skin.panel(mesh, { ...PANEL, from: "side", outline: pane, sink: .006 }))
// Borracha da cintura, e o friso cromado fino no pé das portas.
const strip = (name, y, [a, b], section) => twin(name, mesh => skin.moulding(mesh, side(span(Math.ceil((b - a) / .03), a, b).map(z => [z, y(z)]), 1), section))
for (const [a, b] of [[-.905, POST - .004], [POST + .004, 1.225]]) strip("trim", z => beltY(z) + .0095, [a, b], [[-.003, -.0085], [.004, -.007], [.006, 0], [.004, .007], [-.003, .0085]])
for (const ends of [[-.790, .190], [.203, .800]]) strip("friso", () => .2665, ends, [[-.002, -.0045], [.0030, -.0035], [.0042, 0], [.0030, .0035], [-.002, .0045]])
// Grade preta de água entre o capô e o para-brisa.
skin.panel(car.mesh("preto"), { from: "top", outline: loop(chain(rev(hoodRear), cowl.slice(1), rev(glassFoot))), gap: .003, bevel: .001, depth: .01, sink: .005, turn: 14 })
// Calhas do teto, que seguem pela beirada do vidro de trás.
twin("trim", mesh => skin.moulding(mesh, above(span(36, glassTop[0][2] + .034, aftSide[0][2] - .030).map(z => [DRIP(z) - .005, z]), .05), [[-.004, -.008], [.002, -.007], [.0035, 0], [.002, .007], [-.004, .008]], { up: [1, .2, 0] }))

/* ---------- faróis e grade ---------- */
// A faixa cromada inteira, de ponta a ponta, por cima do emblema.
skin.panel(car.mesh("friso"), { from: nose, outline: loop(chain(lip, [lip[lip.length - 1], ...on(lash)], on(arch3))), gap: .003, bevel: .003, depth: .016, sink: -.003, step: .03 })
const lamp = chain(rev(lash), lampTip, lampFoot, lampInner).slice(0, -1), head = on(lamp)
twin("lens", mesh => skin.panel(mesh, { from: nose, outline: head, gap: .0025, bevel: .003, depth: .012, sink: -.001, step: .03 }))
// Aro preto em volta de cada canhão: é ele que desenha o farol de longe.
const bezel = ({ at, way, size: [a, b], square = 2 }) => twin("preto", () => {
  const z = unit(way), x = unit([z[2], 0, -z[0]]), y = [z[1] * x[2], z[2] * x[0] - z[0] * x[2], -z[1] * x[0]]
  const power = (v, e) => Math.sign(v) * Math.abs(v) ** e, soup = new Soup()
  soup.grid([[.985, -.003], [1.0, .0015], [1.08, .0015], [1.10, -.010]].map(([k, w]) => ring(1, 40).map(([c, s]) => add(at, add(add(scale(x, a * k * power(c, 2 / square)), scale(y, b * k * power(s, 2 / square))), scale(z, w))))), true)
  return soup
})
const eyes = [
  { at: [.553, .678, -2.05], way: [.36, .07, -1], size: [.049, .043], deep: .038 },
  { at: [.684, .695, -1.95], way: [.64, .08, -1], size: [.056, .049], deep: .042 },
].map(eye => nested(skin, nose, eye))
for (const set of eyes) { bowl(car, 1, set); bowl(car, -1, set); bezel(set) }
{ const set = nested(skin, nose, { at: [.452, .638, -2.12], way: [.16, .05, -1], size: [.029, .020], deep: .018, square: 5 }); for (const s of [1, -1]) bowl(car, s, { ...set, lit: "pisca", bulb: .62 }) }
// Fundo cromado. A chapa deita em cima do farol, e um fundo afundado pela normal desceria na
// frente dos canhões: este recua no rumo da vista, com a parede em volta virada para dentro.
const HOLLOW = .088
const back = (p, d) => add(p, scale(nose.way(nose.flat(p)), d))
twin("cromado", mesh => {
  skin.panel(mesh, { from: nose, outline: head, gap: .002, bevel: 0, wall: false })
  for (let i = 0; i < mesh.positions.length; i += 3) mesh.positions.splice(i, 3, ...back(mesh.positions.slice(i, i + 3), HOLLOW))
  const [high, low] = [.005, HOLLOW].map(d => head.map(p => back(p, d))), middle = scale(high.reduce(add), 1 / high.length)
  const facing = cross(sub(high[1], high[0]), sub(low[0], high[0])), wall = new Soup()
  wall.grid(dot(facing, sub(middle, high[0])) > 0 ? [high, low] : [low, high], true)
  mesh.join(wall.bake())
})
// A ponta do farol é escura, com um risco prateado em seta.
const dusk = on(dense(corners([[...N.z(-1.855, .772), .01], [...N.z(-1.700, .803), .2], [...N.z(-1.588, .826), .006], [...N.z(-1.606, .797), .02], [...N.z(-1.690, .758), .1], [...N.z(-1.840, .688), .01]], .01, 5), .012, true))
twin("preto", mesh => skin.panel(mesh, { from: nose, outline: dusk, gap: 0, bevel: 0, sink: .022, depth: .020, step: .04 }))
twin("friso", mesh => skin.moulding(mesh, on(glide([N.z(-1.835, .758), N.z(-1.74, .781), N.z(-1.668, .795), N.z(-1.662, .783), N.z(-1.72, .754), N.z(-1.815, .712)], .012)), [[-.021, -.0045], [-.013, -.0045], [-.012, 0], [-.013, .0045], [-.021, .0045]]))

// Grade: fundo preto e duas barras cromadas de cada lado, afinando para o farol.
const mesh3 = loop(chain(on(rev(arch3)), rev(on(lampInner)), on(pout)))
skin.panel(car.mesh("preto"), { from: nose, outline: mesh3, gap: 0, bevel: 0, sink: .030, depth: -.028, step: .04 })
for (const path of [[[.088, .6115], [.121, .6385], [.25, .6580], [.382, .6775], [.390, .6600], [.25, .6355]], [[.064, .5665], [.099, .5925], [.25, .6135], [.400, .6335], [.409, .6160], [.25, .5900]]])
  twin("friso", mesh => skin.panel(mesh, { from: nose, outline: closed(nose, corners(path.map(([x, y]) => N.x(x, y)), .004, 3)), gap: 0, bevel: .0045, sink: -.002, depth: .026, step: .03 }))
const frontZ = (x, y) => ahead([[Math.abs(x), y], [Math.abs(x) + 1e-4, y]], 1)[0][2]
{
  const lay = k => wrapped(nose, dense(ring(1, 44).map(([a, b]) => { const q = N.x(Math.abs(a * .070 * k), .620 + b * .051 * k); return [Math.sign(a) * q[0], q[1]] }), .01, true), .1)
  skin.panel(car.mesh("preto"), { from: nose, outline: lay(1), gap: 0, bevel: .003, sink: -.002, depth: .030, step: .02 })
  badge(car, [0, .620, frontZ(0, .620) - .006], -1, .046, .06)
}
skin.panel(car.mesh("caixaRoda"), { from: nose, outline: mouth, gap: .001, bevel: .001, sink: .055, depth: -.054, step: .05 })
for (const y of [.276, .306, .336, .366]) {
  const soup = new Soup(), far = lerp(.525, .490, (y - .276) / .09), rows = span(36, -far, far).map(x => { const high = y + .013 * (x / .5) ** 2, z = frontZ(x, high); return [[-.0055, .016], [.0055, .016], [.0055, .050], [-.0055, .050]].map(([h, d]) => [x, high + h, z + d]) })
  soup.grid(rows.map(q => [...q, q[0]])); car.put("plasticoEscuro", soup)
}
// Faróis de neblina redondos, no fundo do nicho.
twin("plasticoEscuro", mesh => skin.panel(mesh, { from: nose, outline: nicheLoop, gap: 0, bevel: .001, sink: .026, depth: -.025, step: .03 }))
for (const s of [1, -1]) {
  const lean2 = .52, place = ([x, y, z]) => [s * (.722 + x * Math.cos(lean2) - z * Math.sin(lean2)), .332 + y, frontZ(.722, .332) + .020 + x * Math.sin(lean2) - z * Math.cos(lean2)]
  car.put("plasticoEscuro", lathe([[.056, -.020], [.053, .006], [.047, .008], [.045, .002]], 36).place(place))
  car.put("cromado", lathe([[.0455, -.006], [.045, .004], [.043, .004], [.026, -.016], [0, -.020]], 36).place(place))
  car.put("lens", lathe([[.0445, .004], [.034, .010], [0, .013]], 36).place(place))
}

/* ---------- lanternas ---------- */
// Cada metade tem um fio vermelho em cima, a faixa clara e, embaixo, o vermelho com a luz de freio.
const outerLamp = [...outerTop, ...outerFoot.slice(1), ...rev(lampSeam).slice(1, -1)]
const innerPath = [...innerLamp, ...rev(lampSeam).slice(1, -1)]
const cell = (name, outline, holes = [], sink = -.001) => twin(name, mesh => skin.panel(mesh, { from: tail, outline: closed(tail, outline, .01), holes: holes.map(h => closed(tail, h, .01)), gap: .0018, bevel: .002, depth: .014, sink, step: .03 }))
for (const path of [outerLamp, innerPath]) twin("preto", mesh => skin.panel(mesh, { from: tail, outline: closed(tail, path, .01), gap: 0, bevel: 0, sink: .026, depth: -.023, step: .04 }))
const clearOut = corners([[...A.x(.6075, .9385), .003], [...A.x(.690, .9460), .03], [...A.z(1.985, .944), .03], [...A.z(1.905, .935), .006], [...A.z(1.985, .914), .03], [...A.x(.700, .9040), .03], [...A.x(.6055, .9010), .003]], .01, 5)
const clearIn = corners([[...A.x(.5900, .9365), .003], [...A.x(.440, .9320), .02], [...A.x(.378, .9170), .012], [...A.x(.322, .8720), .006], [...A.x(.400, .8830), .02], [...A.x(.5860, .8990), .003]], .01, 5)
const flash = corners([[...A.x(.640, .9330), .006], [...A.x(.715, .9370), .006], [...A.x(.718, .9160), .006], [...A.x(.642, .9120), .006]], .006, 4)
const bulb = corners([[...A.x(.560, .9280), .005], [...A.x(.470, .9240), .005], [...A.x(.470, .9000), .005], [...A.x(.558, .9050), .005]], .006, 4)
const stopOut = corners([[...A.x(.6045, .8880), .004], [...A.x(.700, .8890), .02], [...A.z(2.000, .884), .010], [...A.z(2.050, .840), .020], [...A.x(.690, .8280), .03], [...A.x(.6000, .8340), .004]], .01, 5)
const stopIn = corners([[...A.x(.5820, .8860), .004], [...A.x(.470, .8740), .02], [...A.x(.365, .8590), .012], [...A.x(.385, .8300), .012], [...A.x(.470, .8280), .02], [...A.x(.5760, .8320), .004]], .01, 5)
cell("lanterna", outerLamp, [clearOut, stopOut]); cell("lanterna", innerPath, [clearIn, stopIn])
cell("lanternaBranca", clearOut, [flash]); cell("pisca", flash)
cell("lanternaBranca", clearIn, [bulb]); cell("lanternaBranca", bulb)
cell("brake", stopOut); cell("brake", stopIn)

/* ---------- miudezas ---------- */
// O 2.0 cromado, debaixo da lanterna. Cada algarismo é [volta, furo].
const DIGITS = {
  2: [[[0, 0], [.70, 0], [.70, .20], [.32, .20], [.70, .56], [.70, 1], [0, 1], [0, .70], [.22, .70], [.22, .81], [.47, .81], [.47, .66], [0, .22]]],
  0: [[[0, 0], [.72, 0], [.72, 1], [0, 1]], [[.22, .19], [.50, .19], [.50, .81], [.22, .81]]],
  ".": [[[0, 0], [.22, 0], [.22, .22], [0, .22]]],
}
let pen = 0
for (const key of "2.0") {
  const high = .024, from = pen, lay = path => behind(corners(path.map(([u, v]) => [.452 + (from + u + .18 * v) * high, .742 + v * high]), .07 * high, 2), 1)
  const [outline, hole] = DIGITS[key]
  skin.panel(car.mesh("friso"), { from: tail, outline: lay(outline), holes: hole ? [lay(hole)] : [], gap: 0, bevel: .0007, sink: -.0030, depth: .004, step: .05 })
  pen += Math.max(...outline.map(p => p[0])) + .16
}
// Maçanetas na cor do carro: a concha oval e a alça atravessada, em cima do vinco.
cup.forEach((oval, i) => {
  twin("pintura", mesh => skin.panel(mesh, { from: "side", outline: oval, gap: 0, bevel: .003, sink: .022, depth: -.022, step: .02 }))
  const [z, y] = CUPS[i]
  twin("pintura", mesh => {
    const rows = span(22, -.130, .130).map(t => {
      const q = side([[z + t, y + .018 + t * .036], [z + .0001 + t, y + .018 + t * .036]], 1)[0], k = Math.abs(t) / .130, high = lerp(.0150, .0105, k ** 2), out = .019 * (1 - k ** 5) + .003
      return ring(1, 14).map(([a, b]) => [q[0] + out - .008 + a * .0095, q[1] + b * high, q[2]])
    })
    sweep(mesh, rows, { round: true })
  })
})
mirror(car, { at: [.922, 1.012, -.742], size: [.116, .074, .078], root: [.785, .940, -.770], material: "pintura", arm: "pintura", square: 2.5, thick: [.036, .028] })
const lay = path => path.map(([x, z]) => above([[x, z], [x, z + 1e-4]], 1)[0])
wiper(car, skin, lay, { from: [-.62, -1.010], to: [-.02, -1.105], pivot: [-.06, -1.222] })
wiper(car, skin, lay, { from: [.06, -1.108], to: [.56, -1.030], pivot: [.50, -1.178] })
badge(car, [0, .978, behind([[0, .978], [1e-4, .978]], 1)[0][2] + .001], 1, .037, .42)
plate(car, "PlateFront", { at: [0, .432, frontZ(0, .47) - .004], end: -1, tilt: .03 })
plate(car, "PlateRear", { at: [0, .768, behind([[0, .768], [1e-4, .768]], 1)[0][2] + .003], end: 1 })
// A ponteira fina, virada para baixo, do lado direito.
const PIPE = [.440, .232, 2.215], spout = ([x, y, z]) => { const c = Math.cos(.16), s = Math.sin(.16); return [PIPE[0] + x, PIPE[1] + y * c - z * s, PIPE[2] + y * s + z * c] }
car.put("cromado_Pipe", lathe([[.0245, -.30], [.0255, -.10], [.0265, 0], [.0252, .002], [.0228, -.002], [.0222, -.08]], 28).place(spout))
car.put("preto_Pipe", lathe([[.0225, -.075], [0, -.075]], 24).place(spout))
car.points.Pipe = PIPE

/* ---------- rodas ---------- */
wheels(car, (put, size) => {
  const width = .205, bead = .212, w = seat(width)
  tyre(put, { r: size, rim: bead, width })
  brake(put, { rim: bead })
  put("aroLiga", barrel(bead, w - .002))
  // Cinco pares de raios quase paralelos: o vão fundo no meio do par e a janela larga entre eles.
  const swing = (a, path) => path.map(([p, q]) => [Math.cos(a) * p - Math.sin(a) * q, Math.sin(a) * p + Math.cos(a) * q])
  const wide = range(5, i => swing((i + .5) / 5 * Math.PI * 2 + Math.PI / 2, dense(corners([[.080, -.012, .008], [.120, -.040, .03], [.183, -.0780, .010], [.1945, -.040, .03], [.1965, 0, .05], [.1945, .040, .03], [.183, .0780, .010], [.120, .040, .03], [.080, .012, .008]], .01, 4), .012, true)))
  const thin = range(5, i => swing(i / 5 * Math.PI * 2 + Math.PI / 2, dense(corners([[.078, -.0062, .005], [.188, -.0150, .008], [.1955, 0, .03], [.188, .0150, .008], [.078, .0062, .005]], .005, 4), .012, true)))
  const rise = (x, y) => { const d = Math.hypot(x, y); return w - .005 - .015 * smooth((.19 - d) / .11) - .009 * smooth((.070 - d) / .012) + .007 * smooth((.036 - d) / .006) + .004 * smooth((d - .196) / .008) }
  put("aroLiga", stamped({ outline: ring(.209, 96), holes: [...wide, ...thin], seeds: [.205, .200, .090, .080, .072, .065, .058, .042, .036, .030].flatMap(d => ring(d, Math.round(d * 420))), rise, depth: .022, step: .020, turn: 14, bevel: .0030 }))
  for (const p of ring(.0505, 5)) put("bolt", lathe([[.0095, w - .034], [.0095, w - .018], [.0065, w - .014], [0, w - .014]], 6).place(q => add(q, [p[0], p[1], 0])))
  put("friso", lathe([[.0290, w - .024], [.0285, w - .019], [.0245, w - .0175], [0, w - .0170]], 32))
  put("trim", lathe([[.0205, w - .0180], [.0200, w - .0166], [.0170, w - .0164], [.0165, w - .0180]], 28))
})

/* ---------- escuro por trás ---------- */
const wells = AXLES.map(w => ({ z: w.z, y: HUB, r: ARCH, deep: .47, low: .185 }))
lining(car, skin, { from: -2.10, to: 2.12, floor: .190, inset: .030, wells, open: [{ from: nose, outline: head }] })
for (const w of wells) well(car, skin, w)

car.tell({
  wide: .887, rim: .212, tyre: .205, hood: [-.30, 1.22, -1.00], exit: [.87, .145, .78], covered: ["_PlateF"],
  surface: { defogger: [1.13, 1.325, .50, .028], seats: [.35, 1.06, .36, 1.18], far_window: [.96, 1.335, -.70, .93], far_post: [.10, .31], sheet: [-2.29, 4.62] },
  optics: { split: 9, bulb: [.684, .702, .050], blinker_bulb: [9, 9] },
})

// Linhas que o interior e as peças da oficina também seguem.
module.exports = {
  skin, chin: skin, heel: skin, car, belt: beltY, tall, screen, spine: z => above([[0, z], [1e-4, z]], 1)[0][1], onScreen, onAft, side, above, loop, chain, behind,
  lines: { glassSide, glassTop, glassFoot, roofLine, aftTop, aftSide, aftFoot, houseTop, split, shieldPane, aftPane, doorGlass, rearGlass, quarterGlass },
}
if (require.main === module) car.save(process.argv[2] ?? path.resolve(__dirname, "../../../generated/lab"))
