// Xodó Único Mil: hatch popular de duas portas do começo dos anos 90, caixinha de frente
// alta, com o capô que desce pelos dois lados e a tampa que dobra a esquina atrás. Medidas
// e fotos de referência no README. Metros, +X à direita, +Y para cima, frente em -Z.

const path = require("node:path")
const { clamp, smooth, lerp, add, sub, scale, unit, range, span, Soup, roundedBox, lathe, tube } = require("../hatch-v3/shapes.cjs")
const { Skin, Mesh, curve, folded, rounded, welded, view, around, dense, flow, corners, rails, arc, flipped } = require("./skin.cjs")
const { Car, sheet, lining, well, wheels, stamped, ring, seat, tyre, brake, barrel, nested, bowl, wiper, plate, mirror } = require("./details.cjs")
const { badge } = require("./xodo.cjs")

const WHEELS = sheet("unico")
const AXLES = [WHEELS.front, WHEELS.rear], HUB = WHEELS.front.r
const ARCH = .345, SILL = .345, FOOT = .250, FOLD = .690, LEDGE = .562
// Até onde sobe a chapa estufada em volta de cada roda.
const BLISTER = [.450, .405]

/* ---------- volume ---------- */
const plan = curve([[-1.95, .700], [-1.8, .728], [-1.7, .740], [-1.6, .750], [-1.4, .764], [-1.1, .773], [-.6, .777], [.6, .777], [1.0, .772], [1.3, .760], [1.5, .746], [1.62, .732], [1.8, .705]])
// Da soleira ao teto numa linha só: a porta e a moldura do vidro são a mesma chapa.
const [below, over] = [curve([[.15, -.090], [.25, -.056], [.30, -.041], [.345, -.030], [.42, -.019], [.52, -.011], [.6, -.006], [FOLD, 0]]), curve([[FOLD, 0], [.75, -.006], [.80, -.014], [.85, -.025], [.90, -.040], [.95, -.060], [1.0, -.082], [1.1, -.117], [1.2, -.152], [1.3, -.194], [1.38, -.236], [1.5, -.31]])]
const profile = folded(span(180, .15, 1.5).map(y => [y, y < FOLD ? below(y) : over(y)]), .007)
// A quina entre o lado e o alto do capô, de lado e de cima.
const shoulder = curve([[-1.86, .735], [-1.80, .762], [-1.7, .797], [-1.5, .845], [-1.2, .898], [-1.0, .924], [-.85, .946], [-.7, .968]])
const seam = curve([[-1.85, .640], [-1.6, .656], [-1.2, .668], [-.9, .688], [-.7, .702]])
const spine = curve([[-1.9, .70], [-1.84, .752], [-1.82, .777], [-1.80, .795], [-1.75, .814], [-1.7, .828], [-1.6, .851], [-1.5, .872], [-1.4, .891], [-1.2, .925], [-1.0, .960], [-.9, .984], [-.7, 1.02]])
const swell = (y, z) => {
  const low = smooth((LEDGE - y) / .009)
  const round = AXLES.map((w, i) => smooth((BLISTER[i] - Math.hypot(z - w.z, y - HUB)) / .012))
  return .0055 * (1 - round.reduce((k, v) => k * (1 - v), 1 - low))
}
const flank = (y, z) => {
  const front = plan(z) - (plan(z) - seam(z)) * clamp((y - FOLD) / (shoulder(z) - FOLD), 0, 1.6) ** 2 + (y < FOLD ? profile(y) : 0)
  return lerp(front, plan(z) + profile(y), smooth((z + .86) / .16)) + swell(y, z)
}
const hood = (x, z) => {
  const inner = lerp(.440, .535, clamp((z + 1.82) / .94)), step = .005
  const fall = spine(z) - shoulder(z) - step
  return spine(z) - fall * (x / seam(z)) ** 2.2 - step * smooth((x - inner) / .028)
}
const face = folded([[.2, -1.78], [.5, -1.848], [.575, -1.856], [.752, -1.830], [.765, -1.829], [.79, -1.820], [.82, -1.79], [.9, -1.6]], .006)
const bow = curve([[0, 0], [.3, .004], [.44, .011], [.55, .025], [.62, .044], [.68, .076], [.72, .118], [.78, .25]])
const back = curve([[.2, 1.600], [.5, 1.662], [.56, 1.672], [.69, 1.682], [.80, 1.685], [.87, 1.684], [.91, 1.676], [.95, 1.656], [1.0, 1.619], [1.1, 1.543], [1.2, 1.467], [1.3, 1.391], [1.36, 1.345], [1.5, 1.23]])
const stern = x => .034 * (x / .6) ** 2.2

const ridge = curve([[-.7, 1.17], [-.33, 1.352], [-.28, 1.368], [-.2, 1.383], [-.1, 1.393], [0, 1.399], [.25, 1.409], [.5, 1.411], [.8, 1.409], [1.0, 1.402], [1.2, 1.388], [1.3, 1.376], [1.45, 1.35]])
const roof = (x, z) => ridge(z) - .022 * (x / .5) ** 2.2
const screen = (x, y) => -.862 + (y - .995) * 1.5 + .165 * (x / .68) ** 2.2 - .010 * Math.sin(Math.PI * clamp((y - .99) / .36))

// Rebaixo da placa na tampa.
const TRAY = { x: .445, low: .585, high: .735 }
const tray = (x, y) => .009 * smooth((TRAY.x - x) / .012 + .5) * smooth((y - TRAY.low) / .012 + .5) * smooth((TRAY.high - y) / .012 + .5)

// O capô e a cabine se encontram no para-brisa. O lado é um só para os dois.
const skin = new Skin((x, y, z) => {
  const front = rounded(y - hood(x, z), Math.max(face(y) + bow(x) - z, z + .3), .030)
  const cabin = rounded(y - roof(x, z), Math.max(screen(x, y) - z, z - back(y) + stern(x) + tray(x, y)), .034)
  const r = lerp(lerp(.018, .032, smooth((Math.abs(z) - 1.70) / .06)), .040, smooth((y - .96) / .08))
  return rounded(rounded(x - flank(y, z), welded(front, cabin, .010), r), lerp(.225, .262, smooth((Math.abs(z) - 1.50) / .12)) - y, .012)
})

// Para-choques de plástico: a faixa de cima salta por fora da parte de baixo.
const GROOVE = .450
const tuck = folded([[.2, .085], [.285, .055], [.36, .034], [GROOVE - .006, .020], [GROOVE + .004, 0], [.7, 0]], .003)
const chinLine = folded([[.2, -1.72], [.285, -1.790], [.36, -1.845], [.41, -1.870], [GROOVE - .006, -1.882], [GROOVE + .004, -1.899], [.55, -1.903], [.7, -1.900]], .003)
const heelLine = folded([[.2, 1.56], [.285, 1.622], [.36, 1.676], [.41, 1.706], [GROOVE - .006, 1.716], [GROOVE + .004, 1.733], [.55, 1.737], [.7, 1.734]], .003)
const chinBow = curve([[0, 0], [.3, .003], [.5, .015], [.6, .032], [.66, .056], [.72, .100], [.80, .24]])
const heelBow = curve([[0, 0], [.4, .004], [.6, .020], [.68, .044], [.74, .090], [.80, .19]])
const bumper = (ends, wide) => new Skin((x, y, z) =>
  rounded(rounded(x - wide(z) + tuck(y), ends(x, y, z), .045), Math.max(y - .574, .284 - y), .010))
const chin = bumper((x, y, z) => chinLine(y) + chinBow(x) - z, curve([[-2, .752], [-1.8, .757], [-1.6, .772], [-1.4, .784]]))
const heel = bumper((x, y, z) => z - heelLine(y) + heelBow(x), curve([[1.3, .782], [1.5, .770], [1.7, .752], [1.8, .745]]))

const car = new Car("unico", WHEELS)

/* ---------- linhas de corte ---------- */
const nose = around({ end: -1, straight: .610, pivot: -1.735, turn: .09 })
const tail = around({ end: 1, straight: .620, pivot: 1.575, turn: .10 })
// Vistas de três quartos: enxergam o lado, o topo e a ponta da mesma chapa.
const foreside = view([-1, -.6, .5]), hindside = view([-1, -.55, -.4])
const bonnet = view([-.62, -1, .42]), gate = view([-.62, -.45, -1])
const side = (path, step) => skin.trace("side", path, step)
const above = (path, step) => skin.trace("top", path, step)
const ahead = path => path.map(([x, y]) => [x, y, face(y) + bow(Math.abs(x))])
const behind = path => path.map(([x, y]) => [x, y, back(y) - stern(Math.abs(x))])
const onNose = (path, step = .014) => skin.drape(nose, ahead(dense(path, step)))
const onTail = (path, step = .014) => skin.drape(tail, behind(dense(path, step)))
const onHatch = (path, step = .014) => skin.drape("hatch", behind(dense(path, step)))
// Linha na altura `y` que dobra a esquina: de `a` a `b`, cada um um [x, z] perto da chapa.
const across = (look, y, a, b) => dense([a, b].map(([x, z]) => [look.flat([x, y, z])[0], y]), .010).map(q => skin.at(look, q))
const rev = path => [...path].reverse()
const loop = path => [...path, ...rev(flipped(path))].filter((p, i, all) => {
  const q = all[(i + 1) % all.length]
  return Math.hypot(p[0] - q[0], p[1] - q[1], p[2] - q[2]) > 1e-5
})
const chain = (...parts) => parts.flatMap((p, i) => i ? p.slice(1) : p)
const turn = y => Math.asin((y - HUB) / ARCH) * 180 / Math.PI
const rim = (w, from, to, n = 40) => side(arc(w.z, HUB, ARCH, from, to, n), 1)
const reach = y => Math.sqrt(ARCH ** 2 - (y - HUB) ** 2)
const [f, r] = [WHEELS.front.z, WHEELS.rear.z]

// Frente: faróis, piscas e grade numa abertura só, que dobra a esquina debaixo do capô.
const EYE = { low: .578, high: .757, edge: -1.700, inner: .400, cut: .618 }
const DOOR = -.702
const lipFront = onNose([[0, EYE.high], [EYE.cut, EYE.high]])
const lipSide = across(nose, EYE.high, [EYE.cut, -1.9], [.8, EYE.edge])
const footFront = onNose([[0, EYE.low], [EYE.cut, EYE.low]])
const footSide = across(nose, EYE.low, [EYE.cut, -1.9], [.8, EYE.edge])
const eyeEdge = side([[EYE.edge, EYE.high], [EYE.edge, EYE.low]])
// O capô é uma concha: desce pelo lado até uma linha que vai do pisca à porta.
const wrap = side(flow([[EYE.edge, EYE.high], [-1.55, .767], [-1.2, .787], [-.9, .803], [DOOR - .008, .813]]))
const shutTop = side(flow([[DOOR - .008, .813], [DOOR - .005, .88], [DOOR, .935], [DOOR + .006, .966]]))

const onScreen = path => skin.drape("screen", dense(path, .012).map(([x, y]) => [x, y, screen(Math.abs(x), y)]))
const glassSide = onScreen(flow([[.676, .988], [.655, 1.06], [.607, 1.18], [.560, 1.275], [.524, 1.330]]))
const glassTop = onScreen(flow([[.524, 1.330], [.40, 1.341], [.2, 1.349], [0, 1.352]]))
const glassFoot = onScreen(flow([[0, 1.000], [.3, .998], [.55, .991], [.676, .988]]))
const hinge = glassSide[0]
const hoodRear = above(flow([[shutTop[shutTop.length - 1][0] - .004, shutTop[shutTop.length - 1][2] - .002], [.660, -.775], [.560, -.850], [.40, -.905], [.2, -.938], [0, -.950]]))
const cowlEnd = [hoodRear[0], ...skin.drape(foreside, [scale(add(hoodRear[0], hinge), .5)]), hinge]
const middle = view([0, -1, .8])
const hoodMiddle = chain(above([[0, -.950], [0, -1.70]], .03), skin.drape(middle, dense([[0, spine(-1.70), -1.70], [0, .812, -1.755], [0, .790, -1.797], [0, EYE.high, face(EYE.high)]], .012)))

// Porta com a moldura do vidro na mesma chapa.
const shut = side(flow([[DOOR - .008, .813], [-.713, FOLD], [-.706, .50], [-.702, SILL]]))
const doorFoot = side([[-.702, SILL], [.372, SILL]])
const doorRear = side(flow([[.372, SILL], [.392, .47], [.408, LEDGE], [.424, FOLD], [.431, .90], [.440, 1.20], [.445, 1.335]]))
const doorTop = side(corners([[.445, 1.335, 0], [.443, 1.357, .015], [-.150, 1.349, .10], [-.262, 1.300, .05], [DOOR + .006, .966, 0]], .02))
const jamb = [...shutTop]
const opening = (path, step = .014) => side(dense(path, step))
const doorHole = opening(corners([[-.615, .925, .006], [.392, .925, .010], [.402, 1.322, .012], [-.158, 1.316, .05], [-.232, 1.284, .04]], .02))
const doorGlass = opening(corners([[-.484, .945, .006], [.374, .945, .008], [.383, 1.303, .010], [-.152, 1.298, .045], [-.218, 1.270, .035], [-.478, 1.020, .008]], .02))
const sail = opening(corners([[-.566, .942, .004], [-.503, .942, .004], [-.496, .998, .006]], .004))
const rearHole = opening(corners([[.487, .925, .012], [1.292, .925, .040], [1.352, .985, .035], [1.186, 1.326, .055], [.487, 1.348, .012]], .02))
const rearPane = opening(corners([[.507, .945, .008], [1.280, .945, .030], [1.328, .990, .025], [1.172, 1.306, .045], [.507, 1.328, .008]], .02))

const DRIP = .478, GATE = 1.262
const roofLine = above([[DRIP, glassTop[0][2] + .004], [DRIP, GATE]])
const pillarTop = [glassTop[0], roofLine[0]]
const roofRear = above([[DRIP, GATE], [.3, GATE + .006], [0, GATE + .008]])
const LAMP = { low: .583, high: .826, inner: .497, edge: 1.566 }
const gateSide = chain([roofLine[roofLine.length - 1], ...side(flow([[1.300, 1.328], [1.42, 1.128], [1.528, .955], [1.556, .895], [LAMP.edge, LAMP.high]]))])
const lampBrow = across(tail, LAMP.high, [LAMP.inner, 1.9], [.8, LAMP.edge])
const lampInner = onTail([[LAMP.inner, LAMP.high], [LAMP.inner, LAMP.low]])
const lampEdge = side([[LAMP.edge, LAMP.high], [LAMP.edge, LAMP.low]])
const lampFoot = across(tail, LAMP.low, [LAMP.inner, 1.9], [.8, LAMP.edge])
const LOW = .545

/* ---------- vincos ---------- */
const lineOf = (y, offsets, from, to) => skin.trace("side", rails([[from, y], [to, y]], offsets, .016), 1)
const creases = [...lineOf(FOLD, [-.012, -.004, .004, .012], -1.69, 1.55), ...lineOf(LEDGE - .0045, [-.010, -.0045, 0, .0045, .010], -.75, .82)]
// Linhas deitadas onde a porta começa a virar: sem elas o reflexo do horizonte sai picado.
const bands = [.715, .74, .765, .79, .815, .845, .875].flatMap(y => side([[-.68, y], [1.54, y]], .045))
const blisters = AXLES.map((w, i) => skin.trace("side", rails(arc(w.z, HUB, BLISTER[i] - .006, 22, 158, 60), [-.012, -.006, 0, .006, .012], .011), 1))
const hoodEdge = skin.trace("top", rails(span(40, -1.78, -.80).map(z => [seam(z), z]), [-.024, -.012, 0, .012], .018), 1)
const hoodStep = skin.trace("top", rails([[.454, -1.80], [.549, -.90]], [-.016, -.008, 0, .008, .016], .016), 1)

/* ---------- chapa ---------- */
const PAINT = { gap: .0045, bevel: .0022, depth: .014 }
const paint = car.mesh("pintura")
const twin = (name, draw) => car.pair(name, draw)
const slots = range(11, i => {
  const x = .014 + i * .0262
  return above([[x, -1.066], [x + .013, -1.066], [x + .013, -.994], [x, -.994], [x, -1.066]], .02).slice(0, -1)
})
twin("pintura", mesh => skin.panel(mesh, { ...PAINT, from: bonnet, halved: true, outline: chain(lipFront, lipSide, wrap, shutTop, [hoodRear[0]], hoodRear, hoodMiddle).slice(0, -1), holes: slots, seeds: [...hoodEdge, ...hoodStep], step: .06, most: 9000 }))
for (const slot of slots) twin("preto", mesh => skin.panel(mesh, { from: "top", outline: slot, gap: 0, bevel: 0, sink: .010, depth: -.009, step: .05 }))

const fender = chain(rev(wrap), eyeEdge, side([[EYE.edge, EYE.low], [EYE.edge, LOW], [f - reach(LOW), LOW]]), rev(rim(WHEELS.front, turn(SILL), 180 - turn(LOW))), side([[f + reach(SILL), SILL], [-.702, SILL]]), rev(shut)).slice(0, -1)
twin("pintura", mesh => skin.panel(mesh, { ...PAINT, from: "side", outline: fender, seeds: [...creases, ...blisters[0]] }))
// Embaixo dos faróis a chapa some atrás do para-choque.
twin("pintura", mesh => skin.panel(mesh, { ...PAINT, from: nose, outline: chain(footFront, footSide, side([[EYE.edge, EYE.low], [EYE.edge, LOW]]), rev(across(nose, LOW, [0, -1.9], [.8, EYE.edge]))).slice(0), halved: true }))

const door = chain(shut, doorFoot, doorRear, doorTop, rev(jamb)).slice(0, -1)
twin("pintura", mesh => skin.panel(mesh, { ...PAINT, from: "roofside", outline: door, holes: [doorHole], seeds: [...creases, ...bands], most: 8000 }))

// Lateral: coluna da frente, beirada do teto, coluna de trás, para-lama e soleira.
const catchLine = side(corners([[.452, .815, .006], [.482, .806, .010], [.474, .706, .010], [.4445, .706, .004]], .006))
const cap = side(ring(.038, 28, [1.165, .806]))
const quarter = chain(glassSide, pillarTop, roofLine, gateSide, lampEdge, side([[LAMP.edge, LAMP.low], [LAMP.edge, LOW], [r + reach(LOW), LOW]]), rim(WHEELS.rear, turn(LOW), 180 - turn(FOOT)),
  side([[r - reach(FOOT), FOOT], [f + reach(FOOT), FOOT]]), rim(WHEELS.front, turn(FOOT), turn(SILL), 10), side([[f + reach(SILL), SILL], [-.702, SILL]]), doorFoot, doorRear, doorTop, cowlEnd).slice(0, -1)
const shell = holes => skin.panel(new Mesh(), { ...PAINT, from: hindside, outline: quarter, holes, most: 12000, seeds: [...creases, ...bands, ...blisters[1]] })
car.put("pintura", shell([rearHole, catchLine])).put("pintura", shell([rearHole, catchLine, cap]).mirrored())

const roofFront = above([[0, glassTop[glassTop.length - 1][2] + .008], [.3, glassTop[glassTop.length - 1][2] + .012], [DRIP - .010, glassTop[0][2] + .006]])
skin.panel(paint, { ...PAINT, from: "top", outline: loop(chain(roofFront, above([[DRIP - .010, glassTop[0][2] + .006], [DRIP - .010, GATE - .002]]), roofRear)), step: .08 })

// Tampa: do teto ao para-choque, dobrando a esquina por cima das lanternas.
const GLASS = [[.470, 1.340, .040], [.590, .960, .045]]
const lidEdge = [[0, 1.340], ...corners([[-.470, 1.340, .040], [.470, 1.340, .040], [.590, .960, .045], [-.590, .960, .045]], .04).filter(([x]) => x > 0), [0, .960]]
const lidHalf = onHatch(lidEdge)
const lidGlass = loop(lidHalf)
const lidPane = onHatch(corners([[-.448, 1.320], [.448, 1.320], [.566, .980], [-.566, .980]], .032))
const gateFoot = onTail([[LAMP.inner, LAMP.low], [LAMP.inner, .568], [0, .568]])
const gateHalf = chain(rev(roofRear), gateSide, rev(lampBrow), lampInner, gateFoot, onHatch([[0, .568], [0, .960]], .02), rev(lidHalf), onHatch([[0, 1.340], [0, 1.366]], .01), [roofRear[roofRear.length - 1]]).slice(0, -1)
const trayLine = skin.drape("rear", behind(rails([[.0, TRAY.high], [TRAY.x, TRAY.high], [TRAY.x, TRAY.low], [0, TRAY.low]], [-.009, -.0045, 0, .0045, .009], .014)))
const sheen = [.745, .762, .780, .798, .820, .845, .862, .880, .898, .916, .934].flatMap(y => skin.drape("rear", behind(dense([[.02, y], [.66, y]], .045))))
twin("pintura", mesh => skin.panel(mesh, { ...PAINT, from: gate, halved: true, outline: gateHalf, seeds: [...trayLine, ...sheen], most: 12000 }))
twin("pintura", mesh => skin.panel(mesh, { ...PAINT, from: tail, halved: true, outline: chain(rev(gateFoot), lampInner.slice(-1), lampFoot, side([[LAMP.edge, LAMP.low], [LAMP.edge, .535]]), rev(across(tail, .535, [0, 1.9], [.8, LAMP.edge]))) }))

/* ---------- para-choques ---------- */
const guard = (part, end, w, line, bowed) => {
  const look = { end, straight: .60, pivot: end < 0 ? -1.735 : 1.585, turn: .10 }
  const over = around({ ...look, dive: .35 }), plain = around(look)
  const front = path => part.drape(plain, dense(path, .016).map(([x, y]) => [x, y, line(y) - end * bowed(Math.abs(x))]))
  const flat = path => part.trace("side", path, .016)
  const wheel = y => w.z + end * (reach(y) + .004)
  const rimmed = (from, to) => part.trace("side", span(12, from, to).map(y => [wheel(y), y]), 1)
  const around2 = y => chain(front([[0, y], [.70, y]]), flat([[end * (Math.abs(line(y)) - .16), y], [wheel(y), y]]))
  const ledge = part.trace("top", [[.762, wheel(.560)], [.752, end * (end < 0 ? 1.68 : 1.60)], [.722, end * (end < 0 ? 1.76 : 1.635)], [.66, end * (end < 0 ? 1.80 : 1.675)], [0, end * (end < 0 ? 1.866 : 1.694)]], .02)
  // A quina de cima é redonda e pega todo o reflexo do céu: ganha as próprias fileiras de pontos.
  const crest = [[.556, 0], [.561, .0005], [.5655, .002], [.570, .0045], [.5728, .008], [.574, .013]].flatMap(([y, deep]) =>
    part.drape(over, dense([[0, y], [.735, y]], .016).map(([x, h]) => [x, h, line(h) - end * (bowed(Math.abs(x)) + deep)])))
  part.panel(car.mesh("plasticoEscuro"), { from: over, outline: loop(chain(around2(GROOVE + .006), rimmed(GROOVE + .006, .566), ledge)), seeds: [...crest, ...flipped(crest)], gap: .0005, bevel: .001, depth: .034, step: .05, most: 7000 })
  return { front, plain, over, around2, rimmed }
}
const fore = guard(chin, -1, WHEELS.front, chinLine, chinBow), aft = guard(heel, 1, WHEELS.rear, heelLine, heelBow)
const under = (g, foot) => loop(chain(g.around2(GROOVE + .004), rev(g.rimmed(foot, GROOVE + .004)), rev(g.around2(foot))))
// Três rasgos de cada lado e a boca do meio, onde vai a placa.
const cuts = [.300, .420, .540].flatMap(x => [.352, .376, .400].map(y => fore.front(corners([[x, y - .006], [x + .098, y - .006], [x + .098, y + .006], [x, y + .006]], .004, 2))))
const mouthLow = fore.front(corners([[-.262, .335], [.262, .335], [.262, .438], [-.262, .438]], .012))
chin.panel(car.mesh("plasticoEscuro"), { ...PAINT, depth: .034, gap: .0005, bevel: .001, from: fore.plain, outline: under(fore, .300), holes: [...cuts, ...cuts.map(flipped), mouthLow], step: .05, most: 9000 })
heel.panel(car.mesh("plasticoEscuro"), { ...PAINT, depth: .034, gap: .0005, bevel: .001, from: aft.plain, outline: under(aft, .300), step: .05, most: 7000 })
for (const hole of [...cuts, ...cuts.map(flipped)]) chin.panel(car.mesh("serigrafia"), { from: fore.plain, outline: hole, gap: 0, bevel: 0, sink: .012, depth: -.0115, step: .05 })
chin.panel(car.mesh("preto"), { from: fore.plain, outline: mouthLow, gap: .001, bevel: .001, sink: .016, depth: -.015, step: .05 })

/* ---------- vidros ---------- */
const PANE = { gap: 0, bevel: 0, wall: false }
const RUBBER = { gap: .002, bevel: .002, depth: .012 }
const shield = loop(chain(rev(glassTop), rev(glassSide), rev(glassFoot)))
const shieldPane = onScreen(corners([[-.504, 1.322], [-.25, 1.334, .2], [.25, 1.334, .2], [.504, 1.322], [.592, 1.175, .2], [.654, 1.012], [-.654, 1.012], [-.592, 1.175, .2]], .03))
skin.panel(car.mesh("trim"), { ...RUBBER, from: "screen", outline: shield, holes: [shieldPane] })
skin.panel(car.mesh("vidroEscuro"), { ...PANE, from: "screen", outline: shieldPane, sink: .005 })
skin.panel(car.mesh("trim"), { ...RUBBER, from: "hatch", outline: lidGlass, holes: [lidPane] })
skin.panel(car.mesh("vidroEscuro"), { ...PANE, from: "hatch", outline: lidPane, sink: .005 })
twin("trim", mesh => skin.panel(mesh, { ...RUBBER, from: "roofside", outline: doorHole, holes: [doorGlass, sail], sink: .002 }))
twin("preto", mesh => skin.panel(mesh, { from: "side", outline: sail, gap: .001, bevel: .001, depth: .006 }))
twin("trim", mesh => skin.panel(mesh, { ...RUBBER, from: "roofside", outline: rearHole, holes: [rearPane], sink: .001 }))
for (const pane of [doorGlass, rearPane]) twin("vidroEscuro", mesh => skin.panel(mesh, { ...PANE, from: "side", outline: pane, sink: .006 }))
// Borracha entre o capô e o para-brisa.
skin.panel(car.mesh("preto"), { from: "top", outline: loop(chain(rev(hoodRear), cowlEnd, rev(glassFoot))), gap: .003, bevel: .001, depth: .01, sink: .005 })

/* ---------- faróis e grade ---------- */
const head = onNose(corners([[EYE.inner + .006, EYE.low + .005], [EYE.cut - .003, EYE.low + .005], [EYE.cut - .003, EYE.high - .006], [EYE.inner + .006, EYE.high - .006]], .008))
twin("cromado", mesh => skin.panel(mesh, { from: nose, outline: head, gap: .004, bevel: 0, sink: .068, depth: -.065 }))
twin("lens", mesh => skin.panel(mesh, { from: nose, outline: head, gap: .002, bevel: .003, depth: .012, sink: -.002 }))
const eye = nested(skin, nose, { at: [.510, .667, -1.80], way: [0, 0, -1], size: [.092, .072], deep: .05, square: 5 })
for (const s of [1, -1]) bowl(car, s, eye)
const amber = (low, high) => chain(onNose([[EYE.cut + .003, low], [EYE.cut + .003, high]]), across(nose, high, [EYE.cut + .003, -1.9], [.8, EYE.edge - .003]), side([[EYE.edge - .003, high], [EYE.edge - .003, low]]), across(nose, low, [.8, EYE.edge - .003], [EYE.cut + .003, -1.9])).slice(0, -1)
twin("pisca", mesh => skin.panel(mesh, { from: nose, outline: amber(EYE.low + .005, EYE.high - .006), gap: .002, bevel: .003, depth: .014, sink: -.001, step: .03 }))
const mouth = onNose(corners([[-EYE.inner, EYE.low + .003], [EYE.inner, EYE.low + .003], [EYE.inner, EYE.high - .003], [-EYE.inner, EYE.high - .003]], .004))
skin.panel(car.mesh("preto"), { from: nose, outline: mouth, gap: .001, bevel: 0, sink: .045, depth: -.044 })
for (const y of span(8, EYE.low + .014, EYE.high - .016)) {
  car.put("preto", roundedBox([EYE.inner * 2 - .004, .0095, .030], .003, 1).place(([x, v, z]) => [x, y + v - z * .2, face(y) + bow(Math.abs(x)) + .020 + z]))
}
for (const x of [-.2, .2]) car.put("preto", roundedBox([.007, EYE.high - EYE.low - .01, .016], .002, 1).place(([u, v, z]) => [x + u, .667 + v, face(.667) + bow(.2) + .028 + z]))
badge(car, [0, .667, face(.667) + .003], -1, .047, .13)

/* ---------- lanternas ---------- */
// Âmbar e ré em cima, freio e lanterna embaixo.
const MID = .705, CUT = .592
const cell = (name, path) => twin(name, mesh => skin.panel(mesh, { from: tail, outline: path, gap: .004, bevel: .002, depth: .014, sink: -.001, step: .03 }))
const box = (a, b, low, high) => onTail([[a, low], [b, low], [b, high], [a, high], [a, low]]).slice(0, -1)
const around3 = (a, low, high) => chain(onTail([[a, high], [a, low]]), across(tail, low, [a, 1.9], [.8, LAMP.edge + .003]), side([[LAMP.edge + .003, low], [LAMP.edge + .003, high]]), across(tail, high, [.8, LAMP.edge + .003], [a, 1.9])).slice(0, -1)
// Fundo escuro, para a fresta em volta da lanterna não deixar ver o outro lado do carro.
twin("preto", mesh => skin.panel(mesh, { from: tail, outline: around3(LAMP.inner, LAMP.low, LAMP.high), gap: 0, bevel: 0, sink: .020, depth: -.017, step: .04 }))
cell("lanternaBranca", box(LAMP.inner + .003, CUT, MID, LAMP.high - .003))
cell("pisca", around3(CUT, MID, LAMP.high - .003))
cell("brake", box(LAMP.inner + .003, CUT, LAMP.low + .003, MID))
cell("lanterna", around3(CUT, LAMP.low + .003, MID))

/* ---------- miudezas ---------- */
// Calha preta do teto, do para-brisa à tampa, e a emenda atrás.
twin("trim", mesh => skin.moulding(mesh, above([[DRIP - .004, glassTop[0][2] + .010], [DRIP - .004, GATE - .004]], .03), [[-.004, -.010], [.003, -.009], [.0045, 0], [.003, .009], [-.004, .010]], { up: [1, .2, 0] }))
skin.panel(car.mesh("preto"), { from: "side", outline: flipped(cap), gap: .003, bevel: .004, depth: .02, sink: -.004 })
twin("preto", mesh => skin.panel(mesh, { from: "side", outline: catchLine, gap: .001, bevel: 0, sink: .020, depth: -.019 }))
twin("preto", () => {
  const p = side([[.462, .757], [.463, .757]], 1)[0]
  return roundedBox([.018, .094, .018], .006).place(([x, y, z]) => [p[0] - .001 + x, p[1] + y, p[2] + z + .004])
})
const knob = (at, r) => lathe([[r, -.004], [r, .003], [r * .7, .005], [0, .005]], 20).place(([x, y, z]) => [at[0] + z, at[1] + y, at[2] + x])
twin("preto", () => knob(side([[.388, .845], [.389, .845]], 1)[0], .013))
mirror(car, { at: [.800, .985, -.560], size: [.072, .048, .040], root: [.690, .965, -.545], material: "preto", square: 5 })
const lay = path => path.map(([x, z]) => above([[x, z], [x, z + 1e-4]], 1)[0])
wiper(car, skin, lay, { from: [-.60, -.735], to: [-.12, -.842], pivot: [-.09, -.902] })
wiper(car, skin, lay, { from: [.02, -.846], to: [.48, -.775], pivot: [.44, -.862] })
car.put("preto", lathe([[.013, -.004], [.013, .004], [.009, .006], [0, .005]], 20).place(([x, y, z]) => [x, .905 + y, back(.905) + .001 + z]))
// Puxador da tampa, à direita da placa.
car.put("preto", roundedBox([.150, .042, .016], .006).place(([x, y, z]) => [.352 + x, .672 + y, back(.672) - .016 + z]))
car.put("friso", lathe([[.010, 0], [.009, .003], [0, .003]], 16).place(([x, y, z]) => [.408 + x, .672 + y, back(.672) - .008 + z]))
badge(car, [-.545, .868, back(.868) - stern(.545) + .001], 1, .026)
plate(car, "PlateFront", { at: [0, .392, chinLine(.392) + .006], end: -1, tilt: .10 })
plate(car, "PlateRear", { at: [0, .660, back(.660) - .010], end: 1 })
car.put("escape_Pipe".replace("escape", "cromado"), tube([[-.46, .262, 1.40], [-.46, .258, 1.58], [-.46, .250, 1.720]], .019, 16))
car.points.Pipe = [-.46, .250, 1.720]

/* ---------- rodas ---------- */
wheels(car, (put, size) => {
  const width = .145, bead = .171, w = seat(width)
  tyre(put, { r: size, rim: bead, width })
  brake(put, { rim: bead })
  put("aroLiga", barrel(bead, w - .002))
  // Aço estampado: dezesseis rasgos na beirada e o miolo fundo com a calotinha preta.
  const holes = range(16, i => {
    const a = (i + .5) / 16 * Math.PI * 2
    return corners([[.116, -.0065, .006], [.146, -.0085, .008], [.146, .0085, .008], [.116, .0065, .006]], .006, 4).map(([p, q]) => [Math.cos(a) * p - Math.sin(a) * q, Math.sin(a) * p + Math.cos(a) * q])
  })
  const rise = (x, y) => {
    const d = Math.hypot(x, y)
    return w - .026 + .014 * smooth((d - .148) / .012) + .010 * smooth((.114 - d) / .016) - .014 * smooth((.078 - d) / .014)
  }
  put("aroLiga", stamped({ outline: ring(.165, 72), holes, seeds: [.158, .152, .147, .112, .104, .097, .077, .070, .064].flatMap(d => ring(d, Math.round(d * 420))), rise, depth: .014, step: .022, turn: 14 }))
  for (const p of ring(.049, 4)) put("bolt", lathe([[.0085, w - .032], [.0085, w - .020], [.006, w - .018], [0, w - .018]], 6).place(q => add(q, [p[0], p[1], 0])))
  put("trim", lathe([[.029, w - .032], [.028, w - .014], [.023, w - .009], [0, w - .008]], 28))
})

/* ---------- escuro por trás ---------- */
const wells = AXLES.map(w => ({ z: w.z, y: HUB, r: ARCH, deep: .45, low: .24 }))
lining(car, skin, { from: -1.78, to: 1.64, floor: .250, inset: .03, wells, open: [{ from: nose, outline: head }] })
for (const w of wells) well(car, skin, w)

car.tell({
  wide: .785, rim: .171, tyre: .145, hood: [-.29, 1.27, -.80], exit: [-.80, .15, .70], covered: ["_PlateF"],
  surface: { defogger: [1.02, 1.30, .45, .036], seats: [.32, 1.08, .33, 1.10], far_window: [.93, 1.33, -.62, 1.33], far_post: [.41, .70], sheet: [-1.95, 3.75] },
  optics: { split: 9, bulb: [.510, .667, .050], blinker_bulb: [9, 9] },
})

// Linhas que o interior e as peças da oficina também seguem.
module.exports = {
  skin, chin, heel, car, screen, spine, onScreen, onHatch, side, above, loop, chain, behind, back, stern,
  lines: { glassSide, glassTop, glassFoot, roofLine, roofRear, gateSide, shieldPane, lidPane, doorGlass, rearPane },
}
if (require.main === module) car.save(process.argv[2] ?? path.resolve(__dirname, "../../../generated/lab"))
