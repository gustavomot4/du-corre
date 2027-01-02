// Xodó Dobro Trilha 1.8: o furgãozinho de família de 2007 vestido de trilha. Caixa alta de
// cinco portas, as duas de trás dos lados correndo num trilho, moldura cinza larga em volta
// de tudo, o quebra-mato moldado no para-choque, estribo de alumínio, rack comprido e o
// estepe pendurado atrás. Medidas e fotos de referência em generated/carros/dobro/notas.md.
// Metros, +X à direita, +Y para cima, frente em -Z.

const path = require("node:path")
const { clamp, smooth, lerp, add, scale, range, span, Soup, roundedBox, lathe, tube } = require("../hatch-v3/shapes.cjs")
const { Skin, Mesh, curve, rounded, welded, view, around, dense, flow, glide, corners, rails, flipped } = require("./skin.cjs")
const { inside, apart } = require("./weave.cjs")
const { Car, sheet, lining, well, wheels, stamped, ring, seat, tyre, brake, barrel, nested, bowl, wiper, plate, mirror } = require("./details.cjs")
const { HEART, badge } = require("./xodo.cjs")

const WHEELS = sheet("dobro")
const AXLES = [WHEELS.front, WHEELS.rear], HUB = WHEELS.front.r, [f, r] = [WHEELS.front.z, WHEELS.rear.z]
const ARCH = .402

/* ---------- volume ---------- */
const plan = curve([[-2.10, .720], [-2.0, .764], [-1.9, .795], [-1.8, .816], [-1.7, .831], [-1.5, .847], [-1.2, .856], [-.85, .857], [1.4, .857], [1.7, .853], [1.85, .847], [1.95, .838], [2.06, .822]])
// O lado foge da vertical só da cintura para cima.
const over = curve([[.60, 0], [1.00, 0], [1.06, .0025], [1.12, .0070], [1.18, .0130], [1.25, .0225], [1.358, .0400], [1.458, .0600], [1.558, .0830], [1.608, .0970], [1.658, .1120], [1.708, .1290], [1.758, .1480], [1.808, .1690], [1.87, .197]])
const tuck = curve([[.24, .060], [.30, .036], [.36, .020], [.45, .008], [.55, 0], [.7, 0]])
// Na frente a cabine afina até a coluna do para-brisa.
const pinch = curve([[-1.25, .055], [-1.0, .040], [-.8, .018], [-.55, .004], [-.4, 0]])
const flank = (y, z) => plan(z) - over(y) - tuck(y) - pinch(z) * smooth((y - 1.02) / .25)

const spine = curve([[-2.05, .930], [-2.0, .968], [-1.95, .998], [-1.90, 1.020], [-1.85, 1.037], [-1.8, 1.051], [-1.7, 1.075], [-1.6, 1.095], [-1.5, 1.113], [-1.4, 1.130], [-1.3, 1.147], [-1.2, 1.170], [-1.1, 1.204], [-.9, 1.27]])
const droop = curve([[-2.05, .035], [-1.9, .046], [-1.8, .054], [-1.5, .068], [-1.2, .084], [-1.0, .090]])
// O meio do capô é mais alto, entre dois vincos que saem da grade e vão aos cantos do vidro.
const ribAt = z => lerp(.450, .600, clamp((z + 1.95) / .80))
const hood = (x, z) => spine(z) - droop(z) * (x / .74) ** 2.5 - .010 * smooth((x - ribAt(z) + .012) / .036)
const face = curve([[.2, -2.02], [.5, -2.046], [.66, -2.046], [.74, -2.041], [.81, -2.031], [.858, -2.014], [.908, -1.999], [.958, -1.977], [1.008, -1.938], [1.05, -1.87], [1.1, -1.75], [1.2, -1.40]])
const bow = curve([[0, 0], [.2, .010], [.35, .034], [.5, .078], [.6, .116], [.68, .152], [.74, .186], [.78, .220], [.80, .255], [.82, .33], [.84, .47], [.86, .80]])
const back = curve([[.2, 2.040], [.5, 2.053], [.70, 2.052], [.80, 2.045], [1.0, 2.044], [1.06, 2.048], [1.258, 2.036], [1.358, 2.031], [1.458, 2.026], [1.558, 2.016], [1.658, 2.001], [1.708, 1.992], [1.758, 1.977], [1.808, 1.955], [1.86, 1.925]])
const stern = curve([[0, 0], [.3, .006], [.5, .018], [.6, .030], [.7, .056], [.75, .082], [.80, .128], [.83, .180], [.857, .30]])
const ridge = curve([[-1.0, 1.40], [-.75, 1.60], [-.60, 1.700], [-.50, 1.751], [-.40, 1.779], [-.30, 1.799], [-.2, 1.813], [0, 1.835], [.2, 1.8505], [.6, 1.865], [1.0, 1.870], [1.3, 1.870], [1.5, 1.863], [1.8, 1.849], [1.9, 1.840], [2.0, 1.828]])
const roof = (x, z) => ridge(z) - .044 * (x / .66) ** 2.6
const screen = (x, y) => -1.060 + (y - 1.27) * 1.037 + lerp(.150, .105, clamp((y - 1.20) / .45)) * (Math.min(x, .78) / .72) ** 2.2 - .016 * Math.sin(Math.PI * clamp((y - 1.16) / .55))

const skin = new Skin((x, y, z) => {
  const front = rounded(y - hood(x, z), Math.max(face(y) + bow(x) - z, z + .5), .034)
  const cabin = rounded(y - roof(x, z), Math.max(screen(x, Math.max(y, .95)) - z, z - back(y) + stern(x)), .030)
  return rounded(rounded(x - flank(y, z), welded(front, cabin, .026), lerp(.062, .050, smooth((z + .3) / 1.2))), .24 - y, .02)
})

/* ---------- para-choques ---------- */
const into = (outline, x, y, soft) => {
  const far = apart([x, y], outline)
  return smooth(.5 + (inside([outline], [x, y]) ? far : -far) / soft)
}
// O quebra-mato: uma travessa na altura do farol e dois montantes que abrem para baixo até
// os faróis de milha.
const HOOP = corners([[-.520, .870, .01], [.520, .870, .01], [.478, .775, .03], [.520, .640, .10], [.575, .470, .06], [.582, .360, .04], [.520, .285, .03], [-.520, .285, .03], [-.582, .360, .04], [-.575, .470, .06], [-.520, .640, .10], [-.478, .775, .03]])
const WELLED = corners([[-.398, .772, .035], [.398, .772, .035], [.386, .640, .06], [.368, .480, .03], [.330, .400, .03], [-.330, .400, .03], [-.368, .480, .03], [-.386, .640, .06]])
const chinLine = curve([[.24, -1.990], [.28, -2.028], [.32, -2.058], [.38, -2.074], [.50, -2.080], [.62, -2.078], [.68, -2.070], [.715, -2.060], [.745, -2.050], [.78, -2.046], [.83, -2.038], [.87, -2.024]])
const chinBow = curve([[0, 0], [.2, .010], [.35, .030], [.5, .064], [.6, .100], [.7, .150], [.76, .200], [.80, .255], [.83, .32], [.86, .44], [.89, .70]])
const bulge = curve([[.28, .022], [.36, .048], [.50, .064], [.70, .068], [.76, .078], [.82, .076], [.85, .056], [.87, .030]])
const chinTuck = curve([[.24, .070], [.28, .048], [.33, .026], [.40, .010], [.50, .002], [.60, 0], [.68, .002], [.715, .010], [.745, .016], [.86, .018]])
const PROUD = .030
const chin = new Skin((x, y, z) => {
  const high = smooth((y - .69) / .06)
  const shape = x < .62 ? bulge(y) * (into(HOOP, x, y, .024) - .72 * into(WELLED, x, y, .018)) : 0
  const ahead = chinLine(y) + lerp(chinBow(x), bow(x), high) - shape - z
  return rounded(rounded(x - plan(z) - PROUD + chinTuck(y), ahead, .060), Math.max(y - .862, .25 - y), .010)
})
// Atrás o meio é um degrau baixo, e os cantos sobem até o pé da lanterna.
const heelLine = curve([[.25, 2.095], [.29, 2.132], [.34, 2.158], [.42, 2.170], [.49, 2.172], [.52, 2.166], [.60, 2.150], [.68, 2.126], [.72, 2.108]])
const heelBow = curve([[0, 0], [.4, .012], [.6, .034], [.7, .066], [.76, .104], [.80, .146], [.84, .220], [.87, .34], [.89, .50]])
const heelTuck = curve([[.24, .066], [.28, .046], [.33, .026], [.40, .010], [.50, .002], [.60, 0], [.68, .002], [.73, .008]])
const STEP = .508, HORN = .722
const heelTop = x => lerp(STEP, HORN, smooth((x - .622) / .075))
const heel = new Skin((x, y, z) => rounded(rounded(x - plan(z) - PROUD + heelTuck(y), z - heelLine(y) + heelBow(x), .060), Math.max(y - heelTop(x), .25 - y), .012))

const car = new Car("dobro", WHEELS)
// O plástico das molduras deste carro é um cinza mais fechado que o dos outros.
car.colors = { plastico: { color: "#45484a", metalness: 0, roughness: .62 } }

/* ---------- linhas de corte ---------- */
const nose = around({ end: -1, straight: .44, pivot: -1.62, turn: .40 }), tail = around({ end: 1, straight: .50, pivot: 1.64, turn: .36 })
const BONNET = view([0, -.8, .62]), HULL = view([-1, -.5, -.22]), LOFT = view([0, -1, -.42]), POST = view([-.74, -.05, -.66])
const last = list => list[list.length - 1], rev = path => [...path].reverse()
const chain = (...all) => all.flat().filter((p, i, list) => !i || Math.hypot(...p.map((v, k) => v - list[i - 1][k])) > 2e-4)
const loop = points => [...points, ...rev(flipped(points))].filter((p, i, all) => {
  const q = all[(i + 1) % all.length]
  return Math.hypot(p[0] - q[0], p[1] - q[1], p[2] - q[2]) > 1e-5
})
// Folha que dá a volta numa ponta: `x` e `z` acham a coluna de um ponto marcado de frente
// ou de lado, e `lay` leva o caminho para a chapa.
const wrap = (hull, look, end) => ({
  x: (x, y) => [look.flat(hull.hit([x, y, end * 3.2], [0, 0, -end], 2.6))[0], y],
  z: (z, y) => [look.flat(hull.trace("side", [[z, y], [z + 1e-4, y]], 1)[0])[0], y],
  lay: (points, step = .018, closed = false) => dense(points, step, closed).map(q => { const p = hull.at(look, q); if (!p) throw Error(`Nothing at ${q.map(v => v.toFixed(3))}`); return p }),
})
const N = wrap(skin, nose, -1), T = wrap(skin, tail, 1), C = wrap(chin, nose, -1), H = wrap(heel, tail, 1)
const side = (points, step = .020) => skin.trace("side", points, step)
const above = (points, step = .020) => skin.trace("top", points, step)
const closed = (points, step = .018) => dense(points, step, true)
// Anel fechado, `k` metros para dentro do contorno.
const shrink = (points, k, gap = .014) => {
  const line = dense(points, gap, true), n = line.length
  const turn = Math.sign(line.reduce((s, p, i) => { const q = line[(i + 1) % n]; return s + p[0] * q[1] - p[1] * q[0] }, 0))
  return line.map((p, i) => {
    const a = line[(i + n - 1) % n], b = line[(i + 1) % n], d = Math.hypot(b[0] - a[0], b[1] - a[1]) || 1
    return [p[0] - turn * (b[1] - a[1]) / d * k, p[1] + turn * (b[0] - a[0]) / d * k]
  })
}
// A boca da caixa é um arco em cima do cubo e desce reta dali para baixo. `way` é 1 atrás
// da roda e -1 na frente dela.
const reach = y => y <= HUB ? ARCH : Math.sqrt(ARCH ** 2 - (y - HUB) ** 2)
const tilt = y => Math.asin(clamp((y - HUB) / ARCH, 0, 1))
const mouth = (w, from, to) => {
  const [a, b] = [from, to].map(([way, y]) => way > 0 ? tilt(y) : Math.PI - tilt(y)), n = Math.max(3, Math.round(Math.abs(b - a) * ARCH / .022))
  const foot = ([way, y]) => y < HUB - .002 ? [[w.z + way * ARCH, y]] : []
  return [...foot(from), ...span(n, a, b).map(t => [w.z + ARCH * Math.cos(t), HUB + ARCH * Math.sin(t)]), ...foot(to)]
}

// Farol de dois andares: em cima o refletor grande, que afina para trás pelo para-lama, e
// embaixo de uma régua cinza a faixa da seta, que mora no para-choque.
const LIP = .858, BAR = .853, TIP = [-1.772, .986]
const lampInner = N.lay(glide([N.x(.455, LIP), N.x(.468, .905), N.x(.496, .966)], .012))
const lampTop = N.lay(glide([N.x(.496, .966), N.x(.560, .9800), N.x(.640, .9890), N.x(.715, .9930), N.z(...TIP)], .012))
const lampBack = N.lay(glide([N.z(...TIP), N.z(-1.782, .955), N.z(-1.806, .905), N.z(-1.834, LIP)], .012))
const lampFoot = N.lay([N.z(-1.834, LIP), N.x(.455, LIP)])
const lip = N.lay([[0, LIP], N.x(.455, LIP)])
const tip = last(lampTop), heelAt = [.744, -1.080]
const hoodSeam = above(flow([[tip[0], tip[2]], [.800, -1.62], [.788, -1.42], [.768, -1.22], heelAt]))
const hoodRear = above(flow([heelAt, [.60, -1.118], [.32, -1.158], [0, -1.172]]))

// Flanco: as portas param embaixo da calha do teto.
const brim = curve(span(40, -.62, 1.95).map(z => [z, above([[.655, z], [.655, z + 1e-4]], 1)[0][1]]))
const under = (points, less = 0) => points.map(([z, y]) => [z, z > -.6 ? Math.min(y, brim(z) - less) : y])
const climb = points => {
  const line = flow(points, .012), i = line.findIndex(([z, y]) => y > brim(z))
  const [a, b] = [line[i - 1], line[i]], past = ([z, y]) => y - brim(z), t = -past(a) / (past(b) - past(a))
  return [...line.slice(0, i), [lerp(a[0], b[0], t), lerp(a[1], b[1], t)]]
}
const FOOT = .392, SILL = .300
const shutFlat = [[-.908, 1.175], [-.910, 1.08], [-.906, .96], [-.898, .80], [-.886, .62], [-.872, .48], [-.864, FOOT]]
const shutAt = curve([...shutFlat, [-.861, SILL]].map(([z, y]) => [y, z]))
const seamAt = y => .1315 + (y - FOOT) / 1.406 * .111, rearAt = y => 1.080 + (y - .87) / .93 * .018
const shut = side(flow(shutFlat))
const seamFlat = climb([FOOT, .7, 1.0, 1.3, 1.6, 1.95].map(y => [seamAt(y), y])), rearFlat = climb([.60, .9, 1.2, 1.5, 1.95].map(y => [rearAt(y), y]))
const from = (flat, y) => [[flat === seamFlat ? seamAt(y) : rearAt(y), y], ...flat.filter(p => p[1] > y + .004)]
const headFront = side(under(flow([last(seamFlat), [.06, 1.90], [-.10, 1.762], [-.28, 1.722], [-.43, 1.665], [-.55, 1.585], [-.66, 1.482], [-.76, 1.372], [-.84, 1.272], [-.908, 1.175]])))
const headRear = side(under(dense([last(rearFlat), last(seamFlat)], .02).map(([z]) => [z, 2])))

/* ---------- molduras ---------- */
// O cinza cobre o para-lama inteiro na frente, o pé das portas e a caixa de trás. Ele passa
// um dedo por cima da pintura: o que fica por baixo não aparece.
const foreLine = curve([[-1.95, .846], [-1.845, .857], [-1.75, .867], [-1.6, .880], [-1.45, .889], [-1.2, .896], [-.85, .899]])
const strip = z => .500 + (z + .87) * .0165
const turnUp = glide([[.560, strip(.560)], [.700, .534], [.780, .572], [.832, .650], [.878, .738], [.940, .812], [1.010, .856], [1.080, .876]], .012)
const aftLine = curve([[1.08, .876], [1.2, .885], [1.35, .889], [1.9, .889]])
const LAP = .012, HEM = .712
const lowered = path => path.map((p, i) => { const a = path[Math.max(i - 1, 0)], b = path[Math.min(i + 1, path.length - 1)], d = Math.hypot(b[0] - a[0], b[1] - a[1]); return [p[0] + (b[1] - a[1]) / d * LAP, p[1] - (b[0] - a[0]) / d * LAP] })
const raise = ([, y, z]) => {
  const d = Math.min(...AXLES.map(w => Math.hypot(z - w.z, Math.max(y - HUB, 0))))
  return -(.011 + .015 * smooth((ARCH + .085 - d) / .075) * smooth((y - .25) / .1))
}

/* ---------- vidros da frente ---------- */
const onScreen = (points, step = .020, ring = false) => skin.drape("screen", dense(points, step, ring).map(([x, y]) => [x, y, screen(Math.abs(x), y)]))
const glassSide = onScreen(flow([[.734, 1.152], [.727, 1.25], [.711, 1.42], [.691, 1.56], [.668, 1.672]]))
const glassTop = onScreen(flow([[.668, 1.672], [.50, 1.6905], [.25, 1.7020], [0, 1.7055]]))
const glassFoot = onScreen(flow([[0, 1.226], [.35, 1.214], [.734, 1.152]]))
const hinge = glassSide[0], root = skin.drape("shoulder", dense([shut[0], hinge], .012))
const cowlEnd = above([heelAt, [hinge[0] + .002, hinge[2]]])

/* ---------- traseira ---------- */
// Borda das portas de trás. Em cima ela dobra para o teto.
const GATE = { foot: .476, top: 1.776, split: .140 }
const edge = curve([[.4, .652], [1.45, .652], [1.58, .647], [1.70, .640], [1.9, .630]])
const gateEdge = (low, high) => T.lay(span(Math.ceil((high - low) / .02), low, high).map(y => T.x(edge(y), y)), .03)
const DRIP = z => .622 - .010 * smooth((z - 1.5) / .4)
const drip = above([[DRIP(0), glassTop[0][2] + .016], ...span(8, -.3, 1.88).map(z => [DRIP(z), z])], .03)
const roofCorner = T.lay([T.x(.612, GATE.top)])[0]
const roofDrop = skin.drape(view([-.35, -1, -.9]), dense([last(drip), roofCorner], .012))
const roofRear = T.lay([T.x(.612, GATE.top), [0, GATE.top]])
// Coluna cinza: do teto ao para-choque, com a lanterna encaixada nela.
const columnAt = curve([[.60, 1.842], [.885, 1.853], [1.15, 1.867], [1.72, 1.898], [1.8, 1.903]])
const LAMP = { foot: .842, top: 1.480 }, COPE = 1.738
const lampOut = glide([[.663, LAMP.top], [.684, 1.435], [.712, 1.355], [.742, 1.262], [.767, 1.165], [.782, 1.065], [.789, .960], [.788, LAMP.foot]], .012)
const lampSide = T.lay(lampOut.map(([x, y]) => T.x(x, y)), .03), lampHeel = T.lay([T.x(.788, LAMP.foot), T.x(edge(LAMP.foot) + .006, LAMP.foot)])
const lampIn = T.lay(span(40, LAMP.foot, LAMP.top).map(y => T.x(edge(y) + .006, y)), .03)
const column = (low, high, less = 0) => side(span(Math.ceil((high - low) / .02), low, high).map(y => [columnAt(y) - less, y]), .03)

/* ---------- vincos ---------- */
const ribs = [1, -1].flatMap(s => rails(span(28, -1.95, -1.10).map(z => [(ribAt(z) + .006) * s, z]), [-.030, -.014, 0, .014, .030], .03)).map(([x, z]) => skin.drape(BONNET, [[x, spine(z), z]])[0])
const waist = [1.03, 1.06, 1.10, 1.15, 1.20]
const beltRows = (a, b) => waist.flatMap(y => side(span(Math.ceil((b - a) / .04), a, b).map(z => [z, y]), 1))

/* ---------- chapa ---------- */
const PAINT = { gap: .0048, bevel: .0026, depth: .014 }
const paint = car.mesh("pintura")
const signed = (sheetOn, [x, y, ...k]) => [Math.sign(x || 1) * sheetOn.x(Math.abs(x) || 1e-4, y)[0], y, ...k]
const grille = N.lay(corners([[-.436, .962, .030], [-.2, .972, .2], [.2, .972, .2], [.436, .962, .030], [.404, .874, .022], [-.404, .874, .022]].map(p => signed(N, p)), .02), .012, true)
skin.panel(paint, { ...PAINT, from: BONNET, outline: loop(chain(lip, lampInner, lampTop, hoodSeam, hoodRear)), holes: [grille], step: .06, seeds: ribs, most: 9000 })
const fenderFoot = side(span(40, -1.836, shutAt(.887)).map(z => [z, foreLine(z) - LAP]))
const shutHigh = shut.filter(p => p[1] > .889)
car.pair("pintura", mesh => skin.panel(mesh, { ...PAINT, from: "shoulder", outline: chain(lampBack, fenderFoot, rev(shutHigh), root, rev(cowlEnd), rev(hoodSeam)).slice(0, -1) }))

// Portas: o vidro e o copo da maçaneta são recortes.
const windowFront = glide([[-.868, 1.046], [-.852, 1.022], [-.80, 1.018], [-.60, 1.028], [-.30, 1.042], [-.12, 1.056], [-.02, 1.090], [.050, 1.146], [.118, 1.192], [.152, 1.222], [.165, 1.270], [.180, 1.45], [.195, 1.650], [.186, 1.692], [.140, 1.708], [0, 1.702], [-.20, 1.676], [-.35, 1.636], [-.47, 1.584], [-.60, 1.486], [-.70, 1.368], [-.78, 1.248], [-.846, 1.122]], .012, true)
const windowRear = corners([[.272, 1.148, .030], [1.030, 1.148, .030], [1.044, 1.714, .035], [.302, 1.714, .035]])
const quarter = corners([[1.126, 1.150, .040], [columnAt(1.15) - .006, 1.150, .006], [columnAt(1.716) - .006, 1.716, .006], [1.140, 1.716, .040]])
const sail = corners([[-.846, 1.044, .010], [-.734, 1.044, .006], [-.734, 1.300, .006], [-.778, 1.226, .03], [-.836, 1.116, .03]], .01)
const paneFront = shrink(windowFront, .022).filter(([z]) => z > -.712)
const barAt = .662
const paneA = corners([[.296, 1.172, .016], [barAt - .014, 1.172, .004], [barAt - .006, 1.690, .004], [.325, 1.690, .018]]), paneB = corners([[barAt + .014, 1.172, .004], [1.007, 1.172, .016], [1.020, 1.690, .018], [barAt + .022, 1.690, .004]])
const PULLS = [[.006, .990], [.346, .990]], CUP = .058
const cups = PULLS.map(([z, y]) => side(ring(CUP, 36, [z, y]), 1))
const sideRing = (points, step = .018) => side(closed(points, step), 1)
const KNEE = strip(-.87) - LAP, SHIN = strip(.14) - LAP
const doorFront = chain(shutHigh, side([.887, .80, .70, .60, KNEE].map(y => [shutAt(y), y]), .014), side([[shutAt(KNEE), KNEE], [seamAt(SHIN), SHIN]]), side(from(seamFlat, SHIN)), headFront).slice(0, -1)
const sweepUp = lowered(turnUp), CREST = last(sweepUp)[1]
const doorRear = chain(side([[seamAt(SHIN), SHIN], ...sweepUp.slice(0, -1), [rearAt(CREST), CREST]], .014), side(from(rearFlat, CREST)), headRear, rev(side(from(seamFlat, SHIN)))).slice(0, -1)
car.pair("pintura", mesh => skin.panel(mesh, { ...PAINT, from: "roofside", outline: doorFront, holes: [sideRing(windowFront), cups[0]], most: 9000, seeds: beltRows(-.86, .17) }))
car.pair("pintura", mesh => skin.panel(mesh, { ...PAINT, from: "roofside", outline: doorRear, holes: [sideRing(windowRear), cups[1]], most: 9000, seeds: beltRows(.22, 1.06) }))

// O resto do lado é uma peça só: coluna da frente, beirada do teto e a lateral de trás, com
// o trilho da porta de correr.
const TRACK = corners([[1.118, 1.078, .006], [1.846, 1.078, .006], [1.849, 1.124, .006], [1.118, 1.124, .006]])
const flap = side(ring(.072, 40, [1.300, .990]))
const LOW = aftLine(1.1) - LAP
const shoulderDrop = skin.drape(POST, dense([roofCorner, T.lay([T.x(edge(COPE), COPE)])[0]], .012))
const shell = holes => skin.panel(new Mesh(), {
  ...PAINT, from: HULL, holes: [sideRing(quarter), sideRing(TRACK), ...holes], most: 9000, seeds: beltRows(1.12, 1.84),
  outline: chain(glassSide, drip, roofDrop, shoulderDrop, T.lay([T.x(edge(COPE), COPE), T.z(columnAt(COPE) + .012, COPE)]), rev(column(LOW, COPE, -.012)), side(span(50, columnAt(LOW) + .012, rearAt(LOW)).map(z => [z, LOW])), side(from(rearFlat, LOW)), headRear, headFront, root).slice(0, -1),
})
car.put("pintura", shell([])).put("pintura", shell([flap]).mirrored())
car.put("pintura", skin.panel(new Mesh(), { ...PAINT, from: "side", outline: flap, gap: .004 }).mirrored())
skin.panel(paint, { ...PAINT, from: LOFT, outline: loop(chain(rev(glassTop), above([[glassTop[0][0], glassTop[0][2]], [DRIP(0), glassTop[0][2] + .016]]), drip, roofDrop, roofRear)), step: .07 })

/* ---------- cinza ---------- */
const GREY = { gap: .004, bevel: .005, depth: .030, sink: raise, from: "side", step: .05 }
const lug = "plastico"
const grey = outline => car.pair(lug, mesh => skin.panel(mesh, { ...GREY, outline: outline.slice(0, -1) }))
grey(chain(side(span(44, -1.846, shutAt(.899)).map(z => [z, foreLine(z)])), side(span(30, .897, SILL).map(y => [shutAt(y), y])), side([[shutAt(SILL), SILL], [f + ARCH, SILL]]), side(mouth(WHEELS.front, [1, SILL], [-1, HEM])), side([[f - reach(HEM), HEM], [-1.874, HEM], [-1.846, foreLine(-1.846)]])))
const seamLow = side(span(6, FOOT, strip(.14)).map(y => [seamAt(y), y]))
grey(chain(side(span(6, strip(-.87), FOOT).map(y => [shutAt(y), y])), side([[shutAt(FOOT), FOOT], [seamAt(FOOT), FOOT]]), seamLow, side([[seamAt(strip(.14)), strip(.14)], [shutAt(strip(-.87)), strip(-.87)]])))
const wheelDoor = HUB + Math.sqrt(ARCH ** 2 - (r - 1.0765) ** 2)
grey(chain(seamLow, side([[seamAt(strip(.14)), strip(.14)], ...turnUp]), side([[1.080, .876], [1.0765, wheelDoor]]), side(mouth(WHEELS.rear, [-1, wheelDoor], [-1, FOOT])), side([[r - reach(FOOT), FOOT], [seamAt(FOOT), FOOT]])))
grey(chain(side(span(34, 1.080, columnAt(.889)).map(z => [z, aftLine(z)])), rev(column(HEM, .889)), side([[columnAt(HEM), HEM], [r + reach(HEM), HEM]]), side(mouth(WHEELS.rear, [1, HEM], [-1, wheelDoor])), side([[1.0765, wheelDoor], [1.080, .876]])))
car.pair("plasticoEscuro", mesh => skin.panel(mesh, { from: "side", outline: side([[-.858, SILL], [.884, SILL], [.884, .386], [-.861, .386], [-.858, SILL]]).slice(0, -1), gap: .002, bevel: .003, depth: .02, sink: .004 }))
// Coluna de trás: contorna a lanterna e fecha embaixo dela.
const post = chain(column(HEM, COPE), T.lay([T.z(columnAt(COPE), COPE), T.x(edge(COPE), COPE)]), rev(gateEdge(LAMP.top + .004, COPE)), lampSide, lampHeel, rev(gateEdge(.500, LAMP.foot)), T.lay([T.x(edge(.5), .500), T.x(.745, .500), T.x(.775, HEM), T.z(columnAt(HEM), HEM)])).slice(0, -1)
car.pair(lug, mesh => skin.panel(mesh, { ...GREY, sink: -.007, from: POST, outline: post }))

/* ---------- para-choque da frente ---------- */
const chinSide = (points, step) => chin.trace("side", points, step), FOG = [.486, .424]
const mouthLow = C.lay(corners([[-.372, .756, .022], [.372, .756, .022], [.350, .634, .030], [-.350, .634, .030]].map(p => signed(C, p)), .02), .012, true)
const blink = C.lay(corners([[...C.x(.462, .748), .010], [...C.x(.468, .811), .008], [...C.z(-1.870, .811), .012], [...C.z(-1.887, .748), .022]], .01), .012, true)
const fogRing = C.lay(ring(.055, 36).map(([a, b]) => C.x(FOG[0] + a, FOG[1] + b)), .1)
const chinFoot = C.lay(flow([[0, .404], [.30, .402], [.375, .388], [.430, .352], [.490, .316], [.560, SILL]].map(([x, y]) => x ? C.x(x, y) : [0, y])))
const frontOf = (hull, end) => ([x, y]) => hull.hit([x, y, end * 3.2], [0, 0, -end], 2.6)
chin.panel(car.mesh(lug), {
  from: nose, gap: .004, bevel: .005, depth: .055, step: .045, most: 11000, holes: [mouthLow, blink, flipped(blink), fogRing, flipped(fogRing)],
  seeds: [HOOP, WELLED].flatMap(path => rails(path, [-.014, -.005, .005, .014], .018, true)).filter(([, y]) => y < .84 && y > .32).map(frontOf(chin, -1)),
  outline: loop(chain(C.lay([[0, BAR], C.x(.452, BAR), C.z(-1.838, BAR)]), chinSide([[-1.838, BAR], [-1.872, .722], [f - reach(.722), .722]]), chinSide(mouth(WHEELS.front, [-1, .722], [-1, SILL])), C.lay([C.z(f - ARCH, SILL), C.x(.560, SILL)]), rev(chinFoot))),
})
// Prateleira entre a travessa do quebra-mato e a lata.
{
  const xs = span(40, -.80, .80), near = x => frontOf(chin, -1)([x, BAR - .006])[2] + .006, deep = x => frontOf(skin, -1)([x, BAR])[2] + .012
  const shelf = new Soup(); shelf.grid([xs.map(x => [x, BAR - .0035, deep(x)]), xs.map(x => [x, BAR - .0035, near(x)])]); car.put(lug, shelf)
}
chin.panel(car.mesh("aluminio_Skid"), { from: nose, gap: .006, bevel: .004, depth: .03, sink: -.003, step: .05, outline: loop(chain(chinFoot.slice(0, -6), C.lay([C.x(.512, .292), C.x(.470, .276), [0, .272]]))) })

/* ---------- para-choque de trás ---------- */
const heelSide = (points, step) => heel.trace("side", points, step)
const hornLine = H.lay(span(24, .590, .735).map(x => H.x(x, heelTop(x - .007) - lerp(.012, .014, smooth((x - .622) / .075)))))
const spotRear = s => H.lay(corners([[.470, .452], [.580, .452], [.580, .420], [.470, .420]].map(([x, y]) => [s * H.x(x, y)[0], y, .006])), .012, true)
const hornBack = H.lay([H.x(.735, .708), H.z(1.90, .708)])
heel.panel(car.mesh(lug), {
  from: tail, gap: .004, bevel: .005, depth: .050, step: .05, most: 9000, holes: [spotRear(1), spotRear(-1)],
  outline: loop(chain(H.lay([[0, .496], H.x(.590, .496)]), hornLine, hornBack, heelSide([[last(hornBack)[2], .708], [r + reach(.708), .708]]), heelSide(mouth(WHEELS.rear, [1, .708], [1, SILL])).slice(0, -1), H.lay([H.z(r + ARCH, SILL), [0, SILL]]))),
})
for (const s of [1, -1]) heel.panel(car.mesh("refletor"), { from: tail, outline: spotRear(s), gap: .003, bevel: .002, depth: .012, sink: .002 })

/* ---------- alumínio xadrez ---------- */
// Losangos em pé e deitados, alternados, sobre uma chapa: `place(u, v, h)` põe cada ponto.
const tread = (long, wide, place, pitch = .034) => {
  const soup = new Soup(), rows = Math.max(2, Math.round(wide / pitch)), cols = Math.round(long / pitch)
  for (let i = 0; i < cols; i++) for (let j = 0; j < rows; j++) {
    const u = (i + .5) / cols * long - long / 2, v = (j + .5) / rows * wide - wide / 2, turn = (i + j) % 2 ? .785 : -.785, c = Math.cos(turn), s = Math.sin(turn)
    const at = (a, b, h) => place(u + a * c - b * s, v + a * s + b * c, h), [a, b] = [pitch * .46, pitch * .13], top = at(0, 0, .0028)
    const rim = [at(-a, 0, 0), at(0, -b, 0), at(a, 0, 0), at(0, b, 0)]
    rim.forEach((p, k) => soup.tri(p, rim[(k + 1) % 4], top))
  }
  return soup
}
{
  const xs = span(30, -.612, .612), rim = x => heelLine(.496) - heelBow(Math.abs(x)) - .002, deep = x => back(STEP) - stern(Math.abs(x)) + .006, high = STEP + .004
  const slab = new Soup(); slab.grid([xs.map(x => [x, high - .012, rim(x) + .003]), xs.map(x => [x, high, rim(x)]), xs.map(x => [x, high, deep(x)])]); car.put("aluminio", slab)
  const mid = x => (rim(x) + deep(x)) / 2, half = x => (rim(x) - deep(x)) / 2 - .006
  car.put("aluminio", tread(1.20, .09, (u, v, h) => [u, high + h, mid(u) + v / .045 * half(u)]))
}
// Estribo entre as rodas, com as pontas de plástico. O nome em `_Guard` diz às saias da
// oficina que elas se prendem na caixa de ar, e não nele.
const BOARD = { x: .872, y: .352, half: .058, z: .700 }
car.pair("aluminio_Guard", () => {
  const lean = (u, v, h) => [BOARD.x + v, BOARD.y - .10 * v + h, u], soup = new Soup()
  const profile = [[-BOARD.half, 0], [BOARD.half, 0], [BOARD.half + .005, -.006], [BOARD.half + .005, -.022], [-BOARD.half, -.022]]
  soup.grid(span(1, -BOARD.z, BOARD.z).map(z => profile.map(([v, h]) => lean(z, v, h))), true)
  return soup.join(tread(2 * BOARD.z, 2 * BOARD.half - .008, lean))
})
car.pair("plastico_Guard", () => {
  const soup = new Soup()
  for (const s of [1, -1]) {
    const rows = span(8, 0, 1).map(t => {
      const z = s * (BOARD.z - .004 + .150 * t), close = Math.sqrt(Math.max(0, 1 - t ** 3)), x0 = BOARD.x - BOARD.half - .02, x1 = lerp(x0 + .03, BOARD.x + BOARD.half + .010, close), y1 = BOARD.y + .008 - .012 * t, y0 = BOARD.y - .040 + .014 * t
      return [[x0, y1 + .004], [x1 - .012, y1], [x1, y1 - .010], [x1, y0 + .012], [x1 - .014, y0], [x0, y0]].map(([x, y]) => [x, y, z])
    })
    soup.grid(s > 0 ? rows : rev(rows), true); soup.fan(s > 0 ? last(rows) : [...last(rows)].reverse())
  }
  return soup
})
car.pair("plasticoEscuro_Guard", () => roundedBox([.10, .016, 1.44], .006).place(([x, y, z]) => [x + .850, y + .325, z]))

/* ---------- vidros ---------- */
const PANE = { gap: 0, bevel: 0, wall: false }, RIM = { gap: .002, bevel: .001, depth: .012 }
const shield = loop(chain(rev(glassTop), rev(glassSide), rev(glassFoot)))
const shieldPane = onScreen(corners([[-.632, 1.648, .05], [-.25, 1.668, .3], [.25, 1.668, .3], [.632, 1.648, .05], [.676, 1.45, .3], [.690, 1.222, .05], [.35, 1.262, .3], [-.35, 1.262, .3], [-.690, 1.222, .05], [-.676, 1.45, .3]], .03), .014, true)
skin.panel(car.mesh("serigrafia"), { ...RIM, from: "screen", outline: shield, holes: [shieldPane], sink: .004 })
skin.panel(car.mesh("vidroEscuro"), { ...PANE, from: "screen", outline: shieldPane, sink: .0045 })
car.pair("trim", mesh => skin.panel(mesh, { ...RIM, from: "side", outline: sideRing(windowFront), holes: [sideRing(paneFront), sideRing(sail)], sink: .003 }))
car.pair("trim", mesh => skin.panel(mesh, { ...RIM, from: "side", outline: sideRing(windowRear), holes: [sideRing(paneA), sideRing(paneB)], sink: .003 }))
const paneQuarter = shrink(quarter, .030)
car.pair("serigrafia", mesh => skin.panel(mesh, { ...RIM, from: "side", outline: sideRing(quarter), holes: [sideRing(paneQuarter)], sink: .002 }))
for (const [pane, sink] of [[paneFront, .006], [paneA, .006], [paneB, .008], [paneQuarter, .0025]]) car.pair("vidroEscuro", mesh => skin.panel(mesh, { ...PANE, from: "side", outline: sideRing(pane), sink }))
car.pair("preto", mesh => skin.panel(mesh, { from: "side", outline: sideRing(sail), gap: .001, bevel: .001, depth: .006, sink: -.002 }))
skin.panel(car.mesh("preto"), { from: "top", outline: loop(chain(rev(hoodRear), cowlEnd, rev(glassFoot))), gap: .003, bevel: .001, depth: .01, sink: .006 })

/* ---------- portas de trás ---------- */
// Duas folhas que abrem para os lados. A da esquerda é mais larga e carrega o estepe.
const PANEL = { low: 1.150, high: 1.700 }, FRAME = .046
const leaf = (s, split) => {
  // `u` cresce para a dobradiça.
  const at = (u, y, k = 0) => [s * Math.sign(u) * T.x(Math.abs(u), y)[0], y, k]
  const wall = (a, b) => span(Math.ceil(Math.abs(b - a) / .03), a, b).map(y => at(edge(y), y))
  const tin = [at(split, GATE.foot, .012), at(.4, GATE.foot), at(edge(.5) - .004, GATE.foot, .045), ...wall(.56, PANEL.low), at(split + FRAME, PANEL.low, .030), at(split + FRAME, PANEL.high, .030), ...wall(PANEL.high, COPE), at(.612, GATE.top, .03), at(.3, GATE.top), at(split, GATE.top, .012)]
  const glass = [at(split + FRAME + .002, PANEL.low + .002, .030), ...wall(PANEL.low + .002, PANEL.high - .002), at(split + FRAME + .002, PANEL.high - .002, .030)]
  return { tin: T.lay(corners(tin), .013, true), glass: T.lay(corners(glass), .013, true), flat: corners(glass) }
}
const leaves = [leaf(-1, -GATE.split), leaf(1, GATE.split)]
for (const { tin, glass, flat } of leaves) {
  skin.panel(paint, { ...PAINT, from: tail, outline: tin, step: .055 })
  const pane = T.lay(shrink(flat, .030), .1)
  skin.panel(car.mesh("serigrafia"), { ...RIM, from: tail, outline: glass, holes: [pane], sink: .001 })
  skin.panel(car.mesh("vidroEscuro"), { ...PANE, from: tail, outline: pane, sink: .0015 })
}

/* ---------- faróis ---------- */
const lamp = chain(lampInner, lampTop, lampBack, lampFoot).slice(0, -1)
car.pair("cromado", mesh => skin.panel(mesh, { from: nose, outline: lamp, gap: .008, bevel: 0, sink: .088, depth: -.085, step: .05 }))
car.pair("lens", mesh => skin.panel(mesh, { from: nose, outline: lamp, gap: .005, bevel: .002, depth: .006, sink: .001 }))
const lampMiddle = scale(lamp.reduce(add), 1 / lamp.length)
car.pair("preto", mesh => skin.moulding(mesh, lamp, [[-.006, .003], [.0006, .003], [.0006, .0062], [-.006, .0062]], { closed: true, up: p => add(lampMiddle, scale(p, -1)) }))
const MAIN = [.590, .917]
const eyes = [
  nested(skin, nose, { at: [...MAIN, -1.90], way: [.18, .04, -1], size: [.066, .047], deep: .056 }),
  nested(skin, nose, { at: [.716, .925, -1.80], way: [.50, .04, -1], size: [.038, .040], deep: .040 }),
]
for (const s of [1, -1]) for (const eye of eyes) bowl(car, s, eye)
// O andar de baixo, no para-choque.
car.pair("cromado", mesh => chin.panel(mesh, { from: nose, outline: blink, gap: .006, bevel: 0, sink: .040, depth: -.036, step: .05 }))
car.pair("lens", mesh => chin.panel(mesh, { from: nose, outline: blink, gap: .005, bevel: .002, depth: .006, sink: .006 }))
for (const s of [1, -1]) {
  bowl(car, s, nested(chin, nose, { at: [.560, .780, -1.93], way: [.15, 0, -1], size: [.060, .024], deep: .024, square: 4, bulb: .20 }, .014))
  bowl(car, s, nested(chin, nose, { at: [.700, .780, -1.84], way: [.42, 0, -1], size: [.056, .024], deep: .022, square: 4, bulb: .72, lit: "pisca" }, .014))
}
// Faróis de milha no pé do quebra-mato.
{
  const at = add(frontOf(chin, -1)(FOG), [0, 0, .010]), place = ([x, y, z]) => [at[0] + x, at[1] + y, at[2] - z]
  car.pair("preto", () => lathe([[.040, -.050], [.0545, -.050], [.0545, .004], [.051, .008], [.045, .004], [.043, -.004]], 32).place(place))
  car.pair("lens", () => lathe([[.045, .001], [.036, .006], [0, .009]], 28).place(place))
  for (const s of [1, -1]) bowl(car, s, { at, way: [0, 0, -1], size: [.044, .044], deep: .030, bulb: .24 })
}

/* ---------- lanternas ---------- */
const outAt = curve(lampOut.map(([x, y]) => [y, x]))
const cell = (high, low) => {
  const n = Math.ceil((high - low) / .016)
  return T.lay([...span(n, low, high).map(y => T.x(edge(y) + .006, y)), ...span(n, high, low).map(y => T.x(outAt(y), y))], .014, true)
}
const lens = chain(lampIn, T.lay([T.x(edge(LAMP.top) + .006, LAMP.top), T.x(.663, LAMP.top)]), lampSide, lampHeel).slice(0, -1)
car.pair("serigrafia", mesh => skin.panel(mesh, { from: POST, outline: lens, gap: .003, bevel: .0014, depth: .016, sink: .0028, step: .03 }))
for (const [name, high, low] of [["lanterna", LAMP.top, 1.228], ["pisca", 1.228, 1.136], ["lanternaBranca", 1.136, 1.043], ["brake", 1.043, LAMP.foot]]) car.pair(name, mesh => skin.panel(mesh, { from: POST, outline: cell(high, low), gap: .006, bevel: .0016, depth: .006, sink: -.0014, step: .03 }))
skin.panel(car.mesh("brake_Brake"), { from: tail, outline: T.lay(corners([[-.090, 1.752], [.090, 1.752], [.090, 1.728], [-.090, 1.728]], .010, 4), .012, true), gap: 0, bevel: .003, sink: -.010, depth: .016, step: .03 })

/* ---------- grades e emblema ---------- */
skin.panel(car.mesh("preto"), { from: nose, outline: grille, gap: .001, bevel: 0, sink: .050, depth: -.048 })
chin.panel(car.mesh("preto"), { from: nose, outline: mouthLow, gap: .001, bevel: 0, sink: .050, depth: -.048 })
{
  const middle = scale(grille.reduce(add), 1 / grille.length)
  skin.moulding(car.mesh("plasticoEscuro"), grille, [[-.008, -.003], [.003, -.003], [.005, .003], [.004, .011], [-.010, .015]], { closed: true, up: p => add(middle, scale(p, -1)) })
}
// Dentes em pé e duas réguas deitadas, nas duas bocas.
const bar = (hull, sheetOn, points, [wide, deep], sink) => hull.moulding(new Mesh(), sheetOn.lay(points.map(p => signed(sheetOn, p)), .03), [[-sink - deep, -wide], [-sink, -wide * .7], [-sink, wide * .7], [-sink - deep, wide]], { up: [1, .6, 0] })
for (const x of [-.345, -.245, -.145, .145, .245, .345]) car.put("preto", bar(skin, N, [[x * .97, .880], [x, .966]], [.0095, .026], .004))
for (const x of [-.322, -.230, -.138, -.046, .046, .138, .230, .322]) car.put("preto", bar(chin, C, [[x * .96, .638], [x, .752]], [.0105, .028], .004))
for (const y of [.904, .936]) car.put("preto", bar(skin, N, [[-.420, y], [0, y], [.420, y]], [.0060, .022], .011))
for (const y of [.676, .716]) car.put("preto", bar(chin, C, [[-.362, y], [0, y], [.362, y]], [.0060, .022], .011))
badge(car, [0, .924, face(.924) - .006], -1, .046, .30)
const LOGO = [-.505, 1.060]
badge(car, [...LOGO, back(LOGO[1]) - stern(-LOGO[0]) + .002], 1, .042)

/* ---------- estepe ---------- */
// Capa preta com a tampa na cor do carro, num braço de tubo com dobradiça do lado esquerdo.
const SPARE = { x: .010, y: .852, r: .336, near: 2.118, far: 2.346 }
const onSpare = ([x, y, z]) => [SPARE.x + x, SPARE.y + y, z]
car.put("preto", lathe([[.10, SPARE.near], [.300, SPARE.near], [.328, SPARE.near + .016], [SPARE.r, SPARE.near + .046], [SPARE.r + .002, 2.226], [SPARE.r + .005, 2.230], [SPARE.r + .002, 2.234], [SPARE.r, SPARE.far - .052], [.326, SPARE.far - .020], [.306, SPARE.far - .008], [.290, SPARE.far - .006]], 52).place(onSpare))
car.put("pintura_Spare", lathe([[.292, SPARE.far - .008], [.290, SPARE.far - .003], [.270, SPARE.far], [0, SPARE.far + .002]], 52).place(onSpare))
{
  const heart = stamped({ outline: dense(HEART.map(([a, b]) => [a * .150, b * .150 + .045]), .012, true), rise: () => 0, depth: .003, step: .03, bevel: .001 }), moved = { positions: [], normals: heart.normals, indices: heart.indices }
  for (let i = 0; i < heart.positions.length; i += 3) moved.positions.push(...onSpare([heart.positions[i], heart.positions[i + 1], heart.positions[i + 2] + SPARE.far + .0035]))
  car.put("faixa", moved)
}
const ARM = { x: -.618, z: 2.082 }
car.put("preto", tube([[ARM.x, .560, ARM.z], [ARM.x, 1.395, ARM.z - .014]], .019, 14))
for (const y of [.690, .960]) car.put("preto", tube([[ARM.x, y, ARM.z], [ARM.x + .12, y, ARM.z + .010], [SPARE.x - .12, lerp(y, SPARE.y, .4), SPARE.near - .012], [SPARE.x, SPARE.y, SPARE.near + .002]], .017, 12))
for (const y of [.600, 1.350]) {
  car.put("preto", roundedBox([.052, .050, .044], .007).place(([x, b, z]) => [ARM.x - .022 + x, y + b, ARM.z - .030 + z]))
  car.put("preto", lathe([[.026, -.030], [.026, .030], [0, .032]], 16).place(([a, b, c]) => [ARM.x + a, y + c, ARM.z + b]))
}

/* ---------- miudezas ---------- */
cups.forEach((cup, i) => {
  const [z, y] = PULLS[i], p = side([[z, y], [z + .001, y]], 1)[0], way = i ? 1 : -1
  car.pair("preto", mesh => skin.panel(mesh, { from: "side", outline: cup, gap: .0006, bevel: 0, sink: .016, depth: -.0165, step: .03 }))
  car.pair("preto", mesh => skin.moulding(mesh, cup, [[-.004, -.006], [.0025, -.005], [.0030, .002], [-.004, .003]], { closed: true, up: q => add(q, scale(p, -1)) }))
  car.pair("preto", () => roundedBox([.018, .034, .150], .007).place(([a, b, c]) => [p[0] + .004 + a - 1.4 * c * c, p[1] + b, p[2] + c - way * .012]))
})
const RUB = .718, PAD = [[-.003, -.020], [.005, -.018], [.0085, -.009], [.0085, .009], [.005, .018], [-.003, .020]]
for (const [a, b] of [[shutAt(RUB) + .012, seamAt(RUB) - .010], [seamAt(RUB) + .010, .800]]) car.pair("pintura", mesh => skin.moulding(mesh, side(span(Math.ceil((b - a) / .05), a, b).map(z => [z, RUB]), 1), PAD))
car.pair("preto", mesh => skin.panel(mesh, { from: "side", outline: sideRing(TRACK), gap: .0006, bevel: 0, sink: .020, depth: -.0195, step: .04 }))
car.pair("aluminio", mesh => skin.moulding(mesh, side([[1.128, 1.090], [1.838, 1.090]], .05), [[-.018, -.004], [-.010, -.004], [-.010, .004], [-.018, .004]]))
// Retrovisor alto, na cor do carro, em dois braços pretos.
mirror(car, { at: [.950, 1.205, -.712], size: [.082, .120, .062], root: [.826, 1.096, -.786], material: "pintura", square: 3.6, thick: [.017, .015] })
car.pair("preto", () => tube([[.816, 1.232, -.770], [.872, 1.246, -.752], [.920, 1.250, -.716]], .016, 12))
car.pair("preto", () => roundedBox([.020, .225, .060], .008).place(([x, y, z]) => [.833 + x - y * .09, 1.160 + y, -.784 + z - y * .2]))
const lay = points => points.map(([x, z]) => above([[x, z], [x, z + 1e-4]], 1)[0])
wiper(car, skin, lay, { from: [-.64, -.935], to: [-.02, -1.060], pivot: [-.06, -1.118] })
wiper(car, skin, lay, { from: [.04, -1.058], to: [.62, -.950], pivot: [.50, -1.090] })
wiper(car, skin, points => T.lay(points.map(p => signed(T, p)), 1), { from: [.018, 1.230], to: [.030, 1.560], pivot: [.030, 1.172] })
// Antena no meio da beirada da frente do teto.
{ const p = above([[0, -.44], [0, -.4399]], 1)[0]; car.put("preto_Aerial", tube([add(p, [0, -.004, 0]), add(p, [0, .024, .014])], t => lerp(.015, .007, t), 12)); car.put("preto_Aerial", tube([add(p, [0, .020, .011]), add(p, [0, .170, .170]), add(p, [0, .300, .330])], t => lerp(.0038, .0018, t), 6)) }
// Rack: um arco comprido de cada lado, com um pé no meio.
const LUG = { x: .640, high: .104 }, RACK = glide([[.02, 0], [.14, .046], [.30, .084], [.50, .100], [.80, .104], [1.10, .104], [1.40, .100], [1.62, .090], [1.76, .066], [1.85, .030], [1.895, -.004]], .05)
const roofAt = z => skin.hit([LUG.x, 3, z], [0, -1, 0], 2)
car.pair("plasticoEscuro", () => {
  const rows = RACK.map(([z, h], i) => {
    const a = RACK[Math.max(i - 1, 0)], b = RACK[Math.min(i + 1, RACK.length - 1)], d = Math.hypot(b[0] - a[0], b[1] - a[1]), up = [(b[0] - a[0]) / d, -(b[1] - a[1]) / d], p = roofAt(z), grow = lerp(1.5, 1, smooth(h / .05))
    return range(14, k => { const t = k / 14 * Math.PI * 2, u = Math.cos(t) * .019 * grow, v = Math.sin(t) * .016; return [LUG.x - .012 * h / LUG.high + u, p[1] + .012 + h + v * up[0], z + v * up[1]] })
  })
  const soup = new Soup(); soup.grid(rows, true); soup.fan([...rows[0]].reverse()); soup.fan(last(rows)); return soup
})
car.pair("plasticoEscuro", () => { const p = roofAt(.96); return tube([[LUG.x, p[1] - .006, .96], [LUG.x - .004, p[1] + .05, .965], [LUG.x - .012, p[1] + .112, .975]], t => lerp(.030, .018, t), 12) })

// TRILHA embaixo do trilho da porta, dos dois lados.
const GLYPHS = {
  T: [1.0, [[.36, 0], [.64, 0], [.64, .74], [1.0, .74], [1.0, 1], [0, 1], [0, .74], [.36, .74]]],
  R: [1.04, [[0, 0], [.28, 0], [.28, .30], [.50, .30], [.72, 0], [1.04, 0], [.79, .34], [1.0, .48], [1.0, .84], [.82, 1], [0, 1]], [[.28, .53], [.28, .77], [.72, .77], [.72, .53]]],
  I: [.28, [[0, 0], [.28, 0], [.28, 1], [0, 1]]],
  L: [.86, [[0, 0], [.86, 0], [.86, .26], [.28, .26], [.28, 1], [0, 1]]],
  H: [1.04, [[0, 0], [.28, 0], [.28, .37], [.76, .37], [.76, 0], [1.04, 0], [1.04, 1], [.76, 1], [.76, .63], [.28, .63], [.28, 1], [0, 1]]],
  A: [1.16, [[0, 0], [.29, 0], [.37, .19], [.79, .19], [.87, 0], [1.16, 0], [.74, 1], [.42, 1]], [[.46, .40], [.58, .70], [.70, .40]]],
}
const decal = (text, z, y, size, right) => {
  const long = [...text].reduce((sum, key) => sum + (GLYPHS[key][0] + .16) * size, -.16 * size), out = new Mesh()
  let u = -long / 2
  for (const key of text) {
    const [wide, ...rings] = GLYPHS[key], start = u
    // Do lado direito quem lê vê o carro andando para a direita: a palavra corre contra o Z.
    const put = ([a, b]) => { const along = start + a * size + .22 * b * size; return [z + (right ? -along : along), y + b * size] }
    const [outline, ...holes] = rings.map(path => side(dense([...path, path[0]], .25).slice(0, -1).map(put), 1))
    skin.panel(out, { from: "side", outline, holes, gap: 0, bevel: .0004, depth: .0012, sink: -.0012, step: .05 })
    u += (wide + .16) * size
  }
  return right ? out : out.mirrored()
}
car.put("serigrafia", decal("TRILHA", 1.640, .955, .046, true)).put("serigrafia", decal("TRILHA", 1.640, .955, .046, false))

plate(car, "PlateFront", { at: [0, .552, frontOf(chin, -1)([0, .552])[2] + .004], end: -1 })
plate(car, "PlateRear", { at: [0, .395, heelLine(.395) - .006], end: 1, tilt: .04 })
car.put("cromado_Pipe", tube([[-.42, .292, 1.80], [-.42, .288, 1.95], [-.42, .276, 2.110]], .023, 16))
car.points.Pipe = [-.42, .276, 2.110]

/* ---------- rodas ---------- */
wheels(car, (put, size) => {
  const width = .205, bead = .1985, w = seat(width)
  tyre(put, { r: size, rim: bead, width })
  brake(put, { rim: bead })
  put("aroAco", barrel(bead, w - .004))
  // Liga leve de cinco raios largos, cada um com dois sulcos, e um aro liso em volta.
  const swing = (a, points) => points.map(([p, q]) => [Math.cos(a) * p - Math.sin(a) * q, Math.sin(a) * p + Math.cos(a) * q]), turn = i => i / 5 * Math.PI * 2 + Math.PI / 2
  const open = range(5, i => swing(turn(i + .5), corners([[.086, -.012, .010], [.128, -.034, .02], [.174, -.046, .012], [.1795, 0, .06], [.174, .046, .012], [.128, .034, .02], [.086, .012, .010]], .009, 5)))
  const slots = range(5, i => [-1, 1].map(k => swing(turn(i), corners([[.084, k * .0165 - .0030], [.168, k * .0185 - .0036], [.168, k * .0185 + .0036], [.084, k * .0165 + .0030]], .0028, 3)))).flat()
  const nuts = range(4, i => ring(.0115, 14, [.046 * Math.cos((i + .5) * Math.PI / 2), .046 * Math.sin((i + .5) * Math.PI / 2)]))
  const rise = (x, y) => {
    const d = Math.hypot(x, y)
    return w - .014 + .012 * smooth((.180 - d) / .09) - .010 * smooth((.066 - d) / .012) + .006 * smooth((.027 - d) / .004) + .007 * smooth((d - .1815) / .004)
  }
  const seeds = [.190, .184, .180, .070, .060, .030, .026].flatMap(d => ring(d, Math.round(d * 380)))
  put("aroLiga", stamped({ outline: ring(.2025, 76), holes: [...open, ...slots, ...nuts], seeds, rise, depth: .012, step: .024, turn: 16 }))
  // O fundo dos sulcos.
  for (let i = 0; i < 5; i++) { const a = turn(i), c = Math.cos(a), t = Math.sin(a); put("aroLiga", roundedBox([.100, .052, .002], .0008, 1).place(([x, y, z]) => [(x + .126) * c - y * t, (x + .126) * t + y * c, w - .0135 + .012 * smooth((.180 - x - .126) / .09) + z])) }
  put("bolt", range(4, i => lathe([[.0085, -.008], [.0085, .002], [.006, .004], [0, .004]], 6).place(([x, y, z]) => [.046 * Math.cos((i + .5) * Math.PI / 2) + x, .046 * Math.sin((i + .5) * Math.PI / 2) + y, w - .016 + z])).reduce((a, b) => a.join(b)))
  put("serigrafia", lathe([[.0215, w - .006], [.021, w - .0015], [0, w - .0005]], 24))
})

/* ---------- escuro por trás ---------- */
const wells = AXLES.map(w => ({ z: w.z, y: HUB, r: ARCH, deep: .53, low: .270 }))
lining(car, skin, { from: -1.99, to: 2.02, floor: .270, inset: .032, wells, open: [{ from: nose, outline: lamp }] })
for (const w of wells) well(car, skin, w)

car.tell({
  wide: .884, rim: .1985, tyre: .205, hood: [-.29, 1.58, -.86], exit: [-.900, .20, .76], covered: ["_Skid", "_PlateF"],
  surface: { defogger: [9, 10, .45, .04], seats: [.33, 1.24, .28, 1.42], far_window: [1.10, 1.70, -.80, 1.86], far_post: [.235, .80], sheet: [-2.13, 4.48] },
  optics: { split: 9, bulb: [...MAIN, .056], blinker_bulb: [9, 9] },
})

// Linhas que o interior e as peças da oficina também seguem.
module.exports = { skin, car, chin, heel, lines: {
    windowFront, paneFront, windowRear, paneA, paneB, quarter, paneQuarter, seamAt, rearAt, shutAt, brim, leaves, SPARE, GATE,
    glassSide, glassTop, glassFoot, shieldPane, drip, roofDrop, shoulderDrop, roofRear, root, gateEdge, column, columnAt, edge, COPE, cowl: loop(chain(rev(hoodRear), cowlEnd, rev(glassFoot))), rearPanes: leaves.map(({ flat }) => T.lay(shrink(flat, .030), .1)),
  }, looks: [HULL, LOFT, POST, tail], onScreen, side, sideRing, loop, chain, shrink, N, T, C, H, roofAt }
if (require.main === module) car.save(process.argv[2] ?? path.resolve(__dirname, "../../../generated/lab"))
