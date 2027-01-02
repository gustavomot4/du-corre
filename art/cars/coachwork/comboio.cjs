// Folga Comboio 1600 (1994), perua de cabine avançada com motor atrás. Medidas e fotos de
// referência em generated/carros/comboio/notas.md. Metros, +X à direita, +Y para cima,
// frente em -Z. O casco é um volume só: a caixa de canto redondo, com o ombro que dá a
// volta inteira embaixo dos vidros e a calha que dá a volta em cima deles.

const path = require("node:path")
const { clamp, smooth, lerp, add, sub, scale, cross, unit, range, span, Soup, roundedBox, lathe, tube, bend } = require("../hatch-v3/shapes.cjs")
const { Skin, Mesh, curve, rounded, view, around, dense, flow, corners, rails, arc, flipped, sweep } = require("./skin.cjs")
const { inside, apart } = require("./weave.cjs")
const { Car, sheet, lining, well, wheels, stamped, emblem, ring, seat, tyre, brake, barrel, bowl, wiper, plate, mirror } = require("./details.cjs")
const { LETTER } = require("./folga.cjs")

const WHEELS = sheet("comboio")
const f = WHEELS.front.z, r = WHEELS.rear.z, HUB = WHEELS.front.r
// Vinco do ombro, pé dos vidros, calha do teto e beirada de baixo da lata.
const CREASE = 1.207, SILL = 1.286, EAVE = 1.742, LOW = .392

/* ---------- volume ---------- */
const WIDE = .862
const plan = curve([[-2.2, .836], [-1.9, .850], [-1.5, .858], [-.6, WIDE], [.8, WIDE], [1.5, .857], [2.0, .844]])
// Quanto a lateral recua da parte mais larga. No vinco a chapa de cima passa por cima
// da de baixo, e dali ela rola para dentro até o pé dos vidros.
const under = curve([[.34, .062], [.40, .040], [.48, .022], [.60, .008], [.76, 0], [.95, .001], [1.10, .006], [1.24, .011]])
const over = curve([[1.18, .002], [1.225, .002], [1.245, .006], [1.265, .016], [1.286, .029], [1.31, .036], [1.40, .048], [1.50, .063], [1.60, .081], [1.70, .102], [1.76, .117], [1.84, .145]])
const step = y => smooth(.5 + (y - CREASE) / .020)
const inset = y => lerp(under(y), over(y), step(y))
const pinch = (y, z) => .010 * smooth((-1.35 - z) / .55) * smooth((y - 1.22) / .12)
const FA = [-1.215, .372, .352] // boca da roda da frente: centro e raio
const rim = (y, z) => .006 * smooth((.398 - Math.hypot(z - FA[0], y - FA[1])) / .010) * smooth((-.80 - z) / .01) * smooth((-z - .8) / .05)
const flank = (y, z) => plan(z) - inset(y) - pinch(y, z) + rim(y, z)

// Frente: o nariz quase reto, o ombro e o para-brisa deitado, numa linha só.
const nose = curve([[.33, -1.99], [.38, -2.055], [.44, -2.108], [.50, -2.142], [.56, -2.160], [.62, -2.172], [.72, -2.186], [.85, -2.193], [1.0, -2.191], [1.10, -2.184], [1.17, -2.175], [1.215, -2.170], [1.245, -2.160], [1.27, -2.144], [1.30, -2.120], [1.36, -2.083], [1.45, -2.025], [1.55, -1.957], [1.65, -1.888], [1.75, -1.815], [1.80, -1.772], [1.86, -1.70]])
const corner = curve([[0, 0], [.15, .003], [.30, .012], [.42, .026], [.52, .044], [.60, .066], [.67, .094], [.73, .122], [.78, .164], [.82, .218], [.845, .284], [.858, .36], [.88, .56]])
const bowed = curve([[1.20, .185], [1.29, .158], [1.45, .126], [1.60, .094], [1.75, .064]])
const bow = (x, y) => lerp(corner(x + inset(y)), bowed(y) * (x / .745) ** 2.5, smooth((y - 1.20) / .12))
// Fora ou dentro de um desenho visto de frente, de 0 a 1, com a beirada em `soft` metros.
const into = (outline, x, y, soft) => smooth(.5 + (inside([outline], [x, y]) ? 1 : -1) * apart([x, y], outline) / soft)
// O quadro estufado que leva a grade, os faróis e o emblema.
const BOARD = corners([[-.660, 1.166, .05], [.660, 1.166, .05], [.702, .870, .2], [.644, .668, .14], [.25, .618, .2], [-.25, .618, .2], [-.644, .668, .14], [-.702, .870, .2]], .05, 8)
const LAMP = { x: .552, y: .800, r: .098 }
const boardAt = (x, y) => y < .57 || y > 1.20 || x > .76 ? 0 : .016 * into(BOARD, x, y, .030)
const plain = (x, y) => nose(y) + bow(x, y) - boardAt(x, y)
// Em volta do farol a chapa fica de frente para a rua, mesmo no canto.
const LAMPFACE = nose(LAMP.y) + bow(.505, LAMP.y) - .016
const front = (x, y) => {
  const d = Math.hypot(x - LAMP.x, y - LAMP.y)
  return d > .17 ? plain(x, y) : lerp(plain(x, y), LAMPFACE, smooth((.158 - d) / .040))
}

// Traseira quase a prumo, com o canto aberto que os vidros de trás acompanham.
const back = curve([[.33, 1.865], [.40, 1.915], [.48, 1.952], [.58, 1.975], [.72, 1.987], [.90, 1.992], [1.10, 1.990], [1.20, 1.987], [1.24, 1.990], [1.265, 1.980], [1.286, 1.968], [1.35, 1.955], [1.50, 1.930], [1.65, 1.899], [1.742, 1.876], [1.84, 1.845]])
const stern = curve([[0, 0], [.20, .002], [.40, .011], [.52, .026], [.60, .048], [.66, .078], [.72, .124], [.77, .180], [.81, .248], [.838, .33], [.855, .42], [.88, .62]])
// Lanterna em pé no canto: a chapa sobe num calço virado um pouco para fora.
const TAIL = { x: .706, y: .735, turn: 26 * Math.PI / 180, w: .146, h: .312 }
const TAILFACE = back(TAIL.y) - stern(TAIL.x) + .004
const tailward = (x, y) => {
  const bare = back(y) - stern(x + inset(y)), u = (x - TAIL.x) / Math.cos(TAIL.turn), v = y - TAIL.y
  if (Math.abs(u) > .15 || Math.abs(v) > .23) return bare
  const a = Math.max(Math.abs(u) - TAIL.w / 2 + .020, 0), b = Math.max(Math.abs(v) - TAIL.h / 2 + .020, 0)
  return lerp(bare, TAILFACE - (x - TAIL.x) * Math.tan(TAIL.turn), smooth((.046 - Math.hypot(a, b)) / .018))
}
// A tampa do motor tem um rebaixo para a placa.
const DISH = corners([[-.244, .806, .03], [.244, .806, .03], [.238, .548, .03], [-.238, .548, .03]], .03)
const tail = (x, y) => tailward(x, y) - (y > .84 || y < .51 || x > .30 ? 0 : .020 * into(DISH, x, y, .034))

const ridge = curve([[-2.0, 1.70], [-1.82, 1.800], [-1.74, 1.838], [-1.64, 1.868], [-1.50, 1.891], [-1.30, 1.905], [-1.0, 1.911], [-.5, 1.912], [.6, 1.910], [1.0, 1.904], [1.3, 1.892], [1.55, 1.873], [1.75, 1.846], [1.90, 1.812], [2.0, 1.78]])
const roof = (x, z) => ridge(z) - .128 * (x / .74) ** 2.5

const hull = new Skin((x, y, z) => {
  const across = rounded(x - flank(y, z), y - roof(x, z), .055)
  const ends = z < 0 ? front(x, y) - z : z - tail(x, y)
  const high = smooth((y - 1.55) / .18)
  return rounded(rounded(across, ends, lerp(.040, .055, high)), .372 - y, .02)
})

const car = new Car("comboio", WHEELS)

/* ---------- linhas ---------- */
const noseView = around({ end: -1, straight: .40, pivot: -1.48, turn: .42 })
const tailView = around({ end: 1, straight: .42, pivot: 1.42, turn: .42 })
const SCREEN = view([0, -.5, 1]), HATCH = view([0, -.14, -1])
const onSide = (points, gap = .018) => hull.trace("side", points, gap)
const onNose = (points, gap = .018) => hull.drape(noseView, dense(points, gap).map(([x, y]) => [x, y, front(Math.abs(x), y)]))
const onTail = (points, gap = .018) => hull.drape(tailView, dense(points, gap).map(([x, y]) => [x, y, tail(Math.abs(x), y)]))
const onScreen = (points, gap = .018) => hull.drape(SCREEN, dense(points, gap).map(([x, y]) => [x, y, front(Math.abs(x), y)]))
const rev = points => [...points].reverse(), last = list => list[list.length - 1], flat = p => [p[2], p[1]]
const chain = (...all) => all.flat().filter((p, i, list) => !i || Math.hypot(...p.map((v, k) => v - list[i - 1][k])) > 2e-4)
const loop = points => [...points, ...rev(flipped(points))].filter((p, i, all) => {
  const q = all[(i + 1) % all.length]
  return Math.hypot(p[0] - q[0], p[1] - q[1], p[2] - q[2]) > 1e-5
})
const box = (x0, y0, x1, y1, r) => corners([[x0, y0], [x1, y0], [x1, y1], [x0, y1]], r, 6)
// Anel fechado, `k` metros para dentro do contorno.
const shrink = (path, k, gap = .018) => {
  const line = dense(path, gap, true), n = line.length
  const turn = Math.sign(line.reduce((s, p, i) => { const q = line[(i + 1) % n]; return s + p[0] * q[1] - p[1] * q[0] }, 0))
  return line.map((p, i) => {
    const a = line[(i + n - 1) % n], b = line[(i + 1) % n], d = Math.hypot(b[0] - a[0], b[1] - a[1]) || 1
    return [p[0] - turn * (b[1] - a[1]) / d * k, p[1] + turn * (b[0] - a[0]) / d * k]
  })
}

// Calha: a linha em que o teto encosta na lateral e na traseira.
const SEAM = 1.690, FORE = -1.735
const eave = span(90, FORE, SEAM).map(z => hull.hit([2, EAVE, z], [-1, 0, 0], 2))
const hook = (() => {
  const from = Math.atan2(last(eave)[0] - .42, SEAM - 1.42), line = span(22, from, 0).slice(1).map(a => hull.hit([.42 + 2 * Math.sin(a), EAVE, 1.42 + 2 * Math.cos(a)], [-Math.sin(a), 0, -Math.cos(a)], 2))
  return [last(eave), ...line, ...span(14, .42, 0).slice(1).map(x => hull.hit([x, EAVE, 4], [0, 0, -1], 3))]
})()
const brow = hull.drape(noseView, flow([[0, 1.822], [.25, 1.817], [.45, 1.802], [.60, 1.778], [.70, 1.753], [eave[0][0], EAVE]], .02).map(([x, y]) => [x, y, front(x, y)]))
brow[brow.length - 1] = eave[0]

// Porta da cabine: a beirada de baixo contorna a boca da roda e desce até a soleira.
const BACK = -.855, FOOT = .430, TOE = -1.625
const shutBack = onSide([[BACK, EAVE], [BACK, .763]]); shutBack[0] = eave.reduce((a, b) => Math.abs(b[2] - BACK) < Math.abs(a[2] - BACK) ? b : a)
const shutLow = onSide(flow([[BACK, .763], [-1.02, .763], [-1.20, .762], [-1.33, .741], [-1.45, .682], [-1.54, .594], [-1.595, .505], [TOE, FOOT]]))
const shutFoot = onSide([[TOE, FOOT], [-2.022, FOOT]])
const shutFore = onSide(flow([[-2.022, FOOT], [-2.030, .60], [-2.034, .80], [-2.034, 1.0], [-2.026, 1.14], [-2.006, 1.215], [-1.940, 1.290], [-1.885, 1.40], [-1.800, 1.60], [FORE, EAVE]]))
shutFore[shutFore.length - 1] = eave[0]
const cut = (from, to) => eave.filter(p => p[2] > from + .004 && p[2] < to - .004)
const doorTop = [shutBack[0], ...rev(cut(FORE, shutBack[0][2])), eave[0]]
const archF = onSide(arc(FA[0], FA[1], FA[2], 3.3, 176.7, 70))
const ARCHR = flow([[.735, LOW], [.795, .490], [.862, .543], [.96, .556], [1.20, .558], [1.45, .556], [1.560, .543], [1.625, .500], [1.660, .440], [1.676, LOW]])
const iSeam = ARCHR.findIndex(([z, y]) => z > 1.60 && y < .505)
const archR = onSide(ARCHR.slice(0, iSeam + 1)), archTail = onSide(ARCHR.slice(iSeam))
const seam = onSide(flow([ARCHR[iSeam], [1.668, .60], [1.684, .80], [SEAM, 1.10], [SEAM, EAVE]])); seam[seam.length - 1] = last(eave)
const skirtF = onSide([[-2.022, LOW], flat(last(archF))]), skirtM = onSide([flat(archF[0]), [.735, LOW]])
const chin = (() => { const end = onSide([[-2.022, LOW], [-2.0221, LOW]], 1)[0]; const p = onNose([[0, LOW], [end[0], LOW]], .03); p[p.length - 1] = end; return p })()
const tailEnd = last(archTail), heel = onTail([[0, LOW], [tailEnd[0], LOW]], .03); heel[heel.length - 1] = tailEnd

/* ---------- vidros: contornos ---------- */
const SHIELD = flow([[0, 1.790], [.22, 1.786], [.40, 1.772], [.52, 1.748], [.610, 1.706], [.668, 1.645], [.708, 1.56], [.738, 1.46], [.760, 1.37], [.764, 1.322], [.746, 1.298], [.71, 1.290], [.45, 1.287], [0, 1.285]], .014)
const shieldPath = [...SHIELD, ...rev(SHIELD).slice(1, -1).map(([x, y]) => [-x, y])]
const SIDES = [[-.752, -.238], [-.128, .390], [.524, 1.044], [1.140, 1.664]].map(([a, b]) => box(a, 1.286, b, 1.694, .055))
const CAB = corners([[-1.842, 1.300, .035], [-.937, 1.288, .05], [-.937, 1.690, .05], [-1.668, 1.690, .045]], .05, 6)
const REARGLASS = box(-.418, 1.292, .418, 1.704, .060)
// O vidro do canto é desenhado na vista que dá a volta nele.
const bent = (points, gap = .014) => dense(points, gap).map(q => hull.at(tailView, q))
const CORNER = (() => {
  const a = tailView.flat(onTail([[.546, 1.5], [.5461, 1.5]], 1)[0])[0], b = tailView.flat(onSide([[1.752, 1.5], [1.7521, 1.5]], 1)[0])[0]
  return corners([[a, 1.290, .05], [b, 1.290, .05], [b, 1.694, .05], [a, 1.694, .05]], .05, 6)
})()

/* ---------- chapa ---------- */
const PAINT = { gap: .0050, bevel: .0026, depth: .014 }, SEAMLESS = { gap: 0, bevel: 0, depth: .012 }
const paint = car.mesh("pintura")
// Alturas em que a chapa virou `limit` graus desde a última: a malha anda em fileiras ao
// longo do vinco, e a luz não faz dente de serra nele.
const folds = (at, from, to, limit = 6) => {
  const e = .0004, slant = v => Math.atan((at(v + e) - at(v - e)) / (2 * e)) * 180 / Math.PI, rows = [from]
  for (let v = from, last = slant(from); v < to; v += .0003) if (Math.abs(slant(v) - last) >= limit) { rows.push(v); last = slant(v) }
  return [...rows, to]
}
const beltRows = folds(inset, CREASE - .030, CREASE + .085).map(y => y - CREASE)
const beltSide = beltRows.flatMap(k => onSide([[-1.98, CREASE + k], [1.72, CREASE + k]], .070))
const beltNose = [-.040, ...beltRows].flatMap(k => onNose([[-.74, CREASE + k], [.74, CREASE + k]], .034))
const beltTail = beltRows.flatMap(k => onTail([[-.72, CREASE + k], [.72, CREASE + k]], .055))

const GRILLE = box(-.632, 1.000, .632, 1.130, .010)
const lampHole = s => ring(LAMP.r + .004, 44).map(([x, y]) => [s * (LAMP.x + x), LAMP.y + y])
const noseSeeds = [
  ...beltNose, ...onNose(rails(BOARD, folds(k => .016 * smooth(.5 + k / .030), -.017, .017, 8), .024, true), 1),
  ...[1, -1].flatMap(s => [.112, .124, .136, .148, .160].flatMap(k => onNose(ring(k, 40).map(([x, y]) => [s * (LAMP.x + x), LAMP.y + y]), 1))),
]
hull.panel(paint, {
  ...SEAMLESS, from: noseView, outline: loop(chain(brow, rev(shutFore), rev(chin))),
  holes: [onScreen(shieldPath, 9), onNose(GRILLE), onNose(lampHole(1), 1), onNose(lampHole(-1), 1)], seeds: noseSeeds, step: .062, most: 16000,
})
hull.panel(paint, { ...SEAMLESS, from: "top", outline: loop(chain(brow, eave, hook)), step: .100, turn: 15, most: 9000 })

const doorHole = onSide(CAB)
const door = chain(shutBack, shutLow, shutFoot, shutFore, rev(doorTop)).slice(0, -1)
car.pair("pintura", mesh => hull.panel(mesh, { ...PAINT, from: "side", outline: door, holes: [doorHole], seeds: beltSide.filter(p => p[2] < BACK), step: .068, most: 9000 }))

// Lateral inteira. A da direita tem a boca das duas portas de carga.
const frame = chain(shutBack, shutLow, shutFoot, [onSide([[-2.022, LOW], [-2.0221, LOW]], 1)[0]], skirtF, rev(archF), skirtM, archR, seam, rev([shutBack[0], ...cut(shutBack[0][2], SEAM)])).slice(0, -1)
const LEAF = { from: -.826, mid: -.163, to: .482, low: .436, high: 1.716 }
const seedsSide = [...beltSide.filter(p => p[2] > BACK), ...onSide(arc(FA[0], FA[1], FA[2] + .046, 20, 165, 50), 1), ...onSide(arc(FA[0], FA[1], FA[2] + .036, 20, 165, 50), 1)]
const shell = holes => hull.panel(new Mesh(), { ...PAINT, from: "side", outline: frame, holes, seeds: seedsSide, step: .078, most: 12000 })
const mouth = onSide(box(LEAF.from, LEAF.low, LEAF.to, LEAF.high, .022))
const glassHoles = SIDES.map(path => onSide(path))
car.put("pintura", shell([mouth, glassHoles[2], glassHoles[3]])).put("pintura", shell(glassHoles).mirrored())
for (const [a, b, i] of [[LEAF.from, LEAF.mid, 0], [LEAF.mid, LEAF.to, 1]]) {
  const k = [.020, .003]
  const outline = onSide(corners([[a, LEAF.low, i ? k[1] : k[0]], [b, LEAF.low, i ? k[0] : k[1]], [b, LEAF.high, i ? k[0] : k[1]], [a, LEAF.high, i ? k[1] : k[0]]], .02))
  hull.panel(paint, { ...PAINT, from: "side", outline, holes: [glassHoles[i]], seeds: beltSide.filter(p => p[2] > a && p[2] < b), step: .068 })
}

// Traseira de canto a canto, com a boca da tampa de cima e a da tampa do motor.
const GATE = box(-.480, .930, .480, 1.728, .024), LID = box(-.476, .506, .476, .886, .022)
const cornerHole = bent(CORNER)
const podSeeds = [1, -1].flatMap(s => [-.022, -.010, 0].flatMap(k => onTail(box(TAIL.x - TAIL.w / 2 - .012 + k, TAIL.y - TAIL.h / 2 - .012 + k, TAIL.x + TAIL.w / 2 + .008 - k, TAIL.y + TAIL.h / 2 + .012 - k, .03).map(([x, y]) => [s * x, y]), .03)))
hull.panel(paint, {
  ...PAINT, from: tailView, outline: loop(chain(rev(hook), rev(seam), archTail, rev(heel))),
  holes: [onTail(GATE), onTail(LID), cornerHole, flipped(cornerHole)], seeds: [...beltTail, ...podSeeds], step: .05, most: 14000,
})
hull.panel(paint, { ...PAINT, from: HATCH, outline: onTail(GATE), holes: [onTail(REARGLASS)], seeds: beltTail.filter(p => Math.abs(p[0]) < .46), step: .068 })
hull.panel(paint, { ...PAINT, from: "rear", outline: onTail(LID), seeds: onTail(rails(DISH, folds(k => .020 * smooth(.5 + k / .034), -.019, .019, 8), .024, true), 1), step: .05 })
/* ---------- vidros ---------- */
const PANE = { gap: 0, bevel: 0, wall: false }, RUBBER = { gap: .001, bevel: .0024, depth: .014, sink: -.0016 }
const CHROME = [[-.002, -.0040], [.0036, -.0034], [.0046, 0], [.0036, .0034], [-.002, .0040]]
const panes = {}
// Borracha, vidro e, quando pedido, o filete de alumínio da janela que corre.
const glaze = (name, from, lay, path, wide, { sides = 1, thin = false } = {}) => {
  const draw = (material, make) => sides === 2 ? car.pair(material, make) : make(car.mesh(material))
  const pane = panes[name] = lay(shrink(path, wide))
  draw("trim", mesh => hull.panel(mesh, { ...RUBBER, from, outline: lay(path), holes: [pane], step: .05 }))
  draw("vidroEscuro", mesh => hull.panel(mesh, { ...PANE, from, outline: pane, sink: .006, step: .09 }))
  if (thin) draw("friso", mesh => hull.moulding(mesh, lay(shrink(path, wide + .003)), CHROME.map(([a, b]) => [a - .003, b]), { closed: true, up: [0, 1, .1] }))
}
glaze("Front", SCREEN, p => onScreen(p, 9), shieldPath, .022)
glaze("Rear", HATCH, p => onTail(p, 9), dense(REARGLASS, .014, true), .020)
glaze("Corner", tailView, p => p.map(q => hull.at(tailView, q)), dense(CORNER, .014, true), .018, { sides: 2 })
SIDES.forEach((path, i) => glaze("Side" + (i + 1), "side", p => onSide(p, 9), dense(path, .014, true), .017, { sides: 2, thin: i % 2 === 0 }))
glaze("Door", "side", p => onSide(p, 9), dense(CAB, .014, true), .018, { sides: 2 })
// O montante das janelas de correr e o do quebra-vento.
const bar = (points, wide = .009) => mesh => hull.moulding(mesh, onSide(points, .05), [[-.010, -wide], [.001, -wide], [.003, 0], [.001, wide], [-.010, wide]], { up: [0, 0, 1] })
for (const i of [0, 2]) { const z = (SIDES[i][0][0] + SIDES[i][20][0]) / 2; car.pair("friso", bar([[z - .012, 1.308], [z - .012, 1.672]], .008)) }
car.pair("friso", bar([[-1.594, 1.314], [-1.590, 1.676]], .010))

/* ---------- calha, puxadores e dobradiças ---------- */
// A calha nasce no canto do para-brisa e dá a volta por trás.
const gutter = chain(eave, hook)
const drip = [...gutter, ...rev(flipped(gutter)).slice(1)].filter((_, i) => i % 2 === 0)
hull.moulding(car.mesh("pintura_Rail"), drip, [[-.006, -.012], [.008, -.012], [.0155, -.008], [.0175, .001], [.0150, .006], [.0120, .001], [.006, -.003], [-.006, .006]], { up: [0, 1, 0] })
const spot = (z, y) => onSide([[z, y], [z + 1e-4, y]], 1)[0]
// Maçaneta de puxar: a barra preta sobre dois pés, com o botão numa ponta.
const handle = (z0, z1, y) => {
  const a = spot(z0, y), b = spot(z1, y), soup = new Soup()
  soup.join(tube(bend([add(a, [-.004, 0, 0]), add(a, [.030, 0, .004]), add(lerp3(a, b, .5), [.034, 0, 0]), add(b, [.022, 0, 0]), add(b, [-.004, 0, -.002])], .014, 4), t => lerp(.0115, .0085, t), 10))
  soup.join(lathe([[.021, -.004], [.021, .004], [.016, .008], [0, .009]], 20).place(([x, y2, d]) => add(a, [d, y2, x])))
  return soup
}
function lerp3(a, b, t) { return a.map((v, i) => lerp(v, b[i], t)) }
car.pair("plasticoEscuro", () => handle(-.878, -1.030, 1.036))
car.put("plasticoEscuro", handle(-.208, -.318, 1.036))
// As portas de carga, só do lado direito, têm as dobradiças por fora.
for (const [z, s] of [[LEAF.from, 1], [LEAF.to, -1]]) for (const y of [.585, 1.520]) {
  const p = spot(z, y)
  car.put("pintura_Rail", roundedBox([.022, .052, .062], .005).place(([a, b, c]) => [p[0] + .006 + a, y + b, z + c - s * .004]))
  car.put("pintura_Rail", tube([[p[0] + .012, y - .034, z], [p[0] + .012, y + .034, z]], .0085, 10))
}
// Bocal do tanque.
{ const p = spot(1.268, .966), n = hull.normal(p); car.put("plasticoEscuro", lathe([[.060, -.006], [.060, .004], [.055, .009], [.046, .010], [.044, .006], [.016, .006], [.014, .013], [0, .014]], 40).place(([x, y, z]) => add(p, [n[0] * z, y, x]))) }
// Dez rasgos de ar para o motor, de cada lado.
const VENTS = { from: 1.362, to: 1.662, low: .822, pitch: .0368 }
for (let i = 0; i < 10; i++) {
  const line = onSide([[VENTS.from, VENTS.low + i * VENTS.pitch], [VENTS.to, VENTS.low + i * VENTS.pitch]], .05)
  car.pair("pintura_Rail", mesh => hull.moulding(mesh, line, [[-.003, .015], [.002, .0135], [.0095, .001], [.0110, -.005], [.0095, -.0085], [.0070, -.0085], [-.003, -.002]]))
  car.pair("preto", mesh => hull.moulding(mesh, line, [[-.002, -.0155], [.0012, -.0155], [.0012, -.001], [-.002, -.001]]))
}

/* ---------- frente ---------- */
const unitAt = (at, way) => { const w = unit(way), u = unit(cross([0, 1, 0], w)), v = cross(w, u); return ([x, y, z]) => add(at, add(add(scale(u, x), scale(v, y)), scale(w, z))) }
// Grade preta, com duas fileiras de fendas em pé, e o pisca em cada ponta.
const DEEP = .024
hull.panel(car.mesh("preto"), { from: noseView, outline: onNose(GRILLE), gap: .001, bevel: 0, sink: DEEP, depth: -DEEP * .96, step: .06 })
const BANKS = [box(.034, 1.016, .462, 1.114, .006), box(-.462, 1.016, -.034, 1.114, .006)]
hull.panel(car.mesh("plasticoEscuro"), { from: noseView, outline: onNose(box(-.485, 1.002, .485, 1.128, .006)), holes: BANKS.map(b => onNose(b)), gap: .001, bevel: .002, depth: .016, sink: -.003, step: .05 })
for (const s of [1, -1]) for (let i = 0; i < 24; i++) {
  const x = s * (.0455 + i * .01757), [a, b] = onNose([[x, 1.016], [x, 1.114]], 9), out = hull.normal(a)
  const row = p => [[-.0044, -.014], [-.0044, .0005], [0, .0022], [.0044, .0005], [.0044, -.014]].map(([u, w]) => add(p, add([u, 0, 0], scale(out, w))))
  const soup = new Soup(); soup.grid([row(a), row(b)]); car.put("plasticoEscuro", soup)
}
for (const s of [1, -1]) {
  const lamp = box(Math.min(s * .492, s * .626), 1.008, Math.max(s * .492, s * .626), 1.122, .008)
  hull.panel(car.mesh("trim"), { from: noseView, outline: onNose(box(Math.min(s * .486, s * .631), 1.002, Math.max(s * .486, s * .631), 1.128, .008)), gap: .001, bevel: .002, depth: .018, sink: -.002, step: .05 })
  hull.panel(car.mesh(s > 0 ? "pisca_IndicatorR" : "pisca_IndicatorL"), { from: noseView, outline: onNose(lamp), gap: .001, bevel: .006, depth: .016, sink: -.015, step: .04 })
}
// Farol redondo com o aro preto.
const onLamp = unitAt([LAMP.x, LAMP.y, LAMPFACE], [0, 0, -1]), R = LAMP.r
car.pair("plasticoEscuro", () => lathe([[R - .004, -.05], [R + .016, -.006], [R + .0185, .006], [R + .016, .016], [R + .009, .0215], [R + .001, .0215], [R - .005, .015], [R - .006, .004]], 56).place(onLamp))
car.pair("lens", () => lathe([[R - .005, .010], [R - .012, .016], [.060, .023], [.030, .0275], [0, .029]], 48).place(onLamp))
car.pair("cromado", () => lathe([[R - .005, .006], [R - .005, -.054], [0, -.058]], 40).place(onLamp))
for (const s of [1, -1]) bowl(car, s, { at: add([LAMP.x, LAMP.y, LAMPFACE], [0, 0, -.004]), way: [0, 0, -1], size: [R - .009, R - .009], deep: .052 })
// O emblema grande no meio, estampado na chapa e da cor dela.
{ const { metal } = emblem(LETTER, .104); car.put("pintura_Badge", metal.place(([x, y, z]) => [x, y, z * 1.6]).place(unitAt([0, LAMP.y, front(0, LAMP.y) + .002], [0, 0, -1]))) }

/* ---------- lanternas, tampas e placa ---------- */
const LAMPVIEW = view([-Math.sin(TAIL.turn), 0, -Math.cos(TAIL.turn)]), lampMid = LAMPVIEW.flat([TAIL.x, TAIL.y, TAILFACE])
const onPod = (path, gap = .012) => dense(path, gap, true).map(([u, v]) => hull.at(LAMPVIEW, [lampMid[0] + u, lampMid[1] + v]))
const [W, H] = [TAIL.w / 2, TAIL.h / 2]
car.pair("trim", mesh => hull.panel(mesh, { from: LAMPVIEW, outline: onPod(box(-W, -H, W, H, .022)), gap: 0, bevel: .003, depth: .010, sink: -.006, step: .05 }))
const cap = (low, high, a, b) => corners([[-W + .005, low, a], [W - .005, low, a], [W - .005, high, b], [-W + .005, high, b]], .01, 5)
const bands = [["pisca", .36, 1, .002, .018], ["brake", .005, .35, .002, .002], ["lanterna", -.56, -.005, .002, .002], ["lanternaBranca", -1, -.57, .018, .002]]
for (const [name, a, b, ra, rb] of bands) car.pair(name, mesh => hull.panel(mesh, { from: LAMPVIEW, outline: onPod(cap(a * (H - .005), b * (H - .005), ra, rb)), gap: .0012, bevel: .0045, depth: .012, sink: -.017, step: .035 }))
const behind = (x, y) => [x, y, tail(Math.abs(x), y)]
// Trinco da tampa de cima, puxador da de baixo e as duas luzes da placa.
car.put("plasticoEscuro", roundedBox([.122, .020, .014], .006).place(([a, b, c]) => add(behind(0, .972), [a, b, c + .024])))
car.put("plasticoEscuro", lathe([[.020, -.004], [.019, .016], [.012, .026], [0, .027]], 20).place(([a, b, c]) => add(behind(0, .974), [a, b, c])))
car.put("plasticoEscuro", roundedBox([.026, .030, .016], .006).place(([a, b, c]) => add(behind(0, .560), [a, b + .010, c + .006])))
car.put("plasticoEscuro", roundedBox([.015, .066, .012], .005).place(([a, b, c]) => add(behind(0, .548), [a, b - .004, c + .020])))
for (const s of [1, -1]) {
  car.put("plasticoEscuro", roundedBox([.070, .020, .022], .007).place(([a, b, c]) => add(behind(s * .100, .824), [a, b, c + .006])))
  car.put("pintura_Rail", roundedBox([.034, .020, .012], .005).place(([a, b, c]) => add(behind(s * .345, .880), [a, b, c + .005])))
}
plate(car, "PlateRear", { at: [0, .702, tail(0, .702) + .004], end: 1 })
plate(car, "PlateFront", { at: [0, .470, -2.303], end: -1 })

/* ---------- para-choques ---------- */
const BLADE = [[-.040, .392], [-.010, .394], [.008, .404], [.018, .424], [.023, .452], [.0235, .478], [.019, .508], [.009, .531], [-.008, .543], [-.046, .547], [-.046, .540], [-.010, .535], [.002, .525], [.011, .505], [.015, .478], [.0145, .452], [.010, .428], [.002, .411], [-.011, .402], [-.040, .400]]
const fender = (line, end, tag, rise = 0) => {
  const half = flow(line, .028), whole = [...rev(half).slice(0, -1).map(([x, z]) => [-x, z]), ...half]
  const rows = whole.map(([x, z], i) => {
    const a = whole[Math.max(i - 1, 0)], b = whole[Math.min(i + 1, whole.length - 1)], d = Math.hypot(b[0] - a[0], b[1] - a[1]), out = [-(b[1] - a[1]) / d * end, (b[0] - a[0]) / d * end]
    // As pontas fecham, para não aparecer o oco da lâmina.
    return BLADE.map(([o, y]) => [x + out[0] * o, y + rise, z + out[1] * o])
  })
  sweep(car.mesh("plasticoEscuro" + tag), rows, { round: true })
}
fender([[0, -2.276], [.22, -2.270], [.42, -2.250], [.58, -2.212], [.70, -2.156], [.785, -2.080], [.832, -1.985], [.846, -1.890]], -1, "_Guard")
fender([[0, 2.070], [.28, 2.066], [.48, 2.050], [.62, 2.014], [.73, 1.950], [.805, 1.860], [.838, 1.760], [.846, 1.690]], 1, "_PlateRG", -.012)
car.pair("preto_Guard", () => tube([[.40, .47, -2.02], [.40, .47, -2.235]], .018, 8))
car.pair("preto_PlateRG", () => tube([[.40, .455, 1.88], [.40, .455, 2.045]], .018, 8))

/* ---------- miudezas ---------- */
mirror(car, { at: [.985, 1.420, -1.715], size: [.074, .112, .036], root: [.822, 1.262, -1.700], material: "plasticoEscuro", square: 4, arm: "plasticoEscuro", thick: [.011, .009] })
const onGlass = points => hull.drape(SCREEN, points.map(([x, y]) => [x, y, front(Math.abs(x), y)]))
wiper(car, hull, onGlass, { from: [.690, 1.345], to: [.300, 1.330], pivot: [.245, 1.262] })
wiper(car, hull, onGlass, { from: [.090, 1.338], to: [-.330, 1.330], pivot: [-.400, 1.262] })
// Por baixo: longarinas, eixo da frente, câmbio, motor e o abafador atravessado. Sem eles
// a beirada alta da lata deixa ver o outro lado da rua.
for (const s of [1, -1]) car.put("preto", roundedBox([.10, .07, 2.9], .012).place(([a, b, c]) => [s * .33 + a, .372 + b, -.25 + c]))
car.put("preto", roundedBox([1.30, .030, 1.44], .010).place(([a, b, c]) => [a, .392 + b, -.02 + c]))
for (const [y, z] of [[.300, -1.215], [.385, -1.185]]) car.put("preto", tube([[-.56, y, z], [.56, y, z]], .030, 12))
car.put("preto", tube([[-.60, HUB, r], [.60, HUB, r]], .034, 12))
car.put("preto", roundedBox([.30, .20, .66], .05).place(([a, b, c]) => [a, .355 + b, 1.02 + c]))
car.put("preto", roundedBox([.74, .16, .42], .04).place(([a, b, c]) => [a, .350 + b, 1.55 + c]))
car.put("aluminio", tube([[-.40, .320, 1.855], [.40, .320, 1.855]], .050, 16))
// Um cano fino, embaixo da ponta esquerda do para-choque.
const PIPE = [-.440, .300, 2.060]
car.put("cromado_Pipe", tube([[-.385, .318, 1.86], [-.425, .312, 1.93], PIPE], .0165, 16))
car.put("cromado_Pipe", lathe([[.0165, 0], [.0160, .003], [.0135, .003], [.0128, 0], [.0120, -.030]], 18).place(([a, b, c]) => add(PIPE, [a, b, c])))
car.points.Pipe = PIPE

/* ---------- rodas ---------- */
wheels(car, (put, size) => {
  const width = .185, bead = .184, w = seat(width)
  tyre(put, { r: size, rim: bead, width })
  brake(put, { rim: bead })
  put("aroLiga", barrel(bead, w - .002))
  // Aço pintado: dezesseis rasgos rente ao aro, cinco parafusos e a calotinha.
  const holes = range(16, i => {
    const a = (i + .5) / 16 * Math.PI * 2
    return corners([[.131, -.0125, .006], [.146, -.0140, .006], [.146, .0140, .006], [.131, .0125, .006]], .006, 2).map(([p, q]) => { const t = q / p; return [Math.cos(a + t) * p, Math.sin(a + t) * p] })
  })
  const rise = (x, y) => { const d = Math.hypot(x, y); return w - .046 + .030 * smooth((d - .148) / .020) + .024 * smooth((.126 - d) / .026) - .010 * smooth((.092 - d) / .010) }
  put("aroLiga", stamped({ outline: ring(.178, 76), holes, seeds: [.170, .163, .156, .149, .127, .120, .113, .106, .099, .092, .086].flatMap(d => ring(d, Math.round(d * 350))), rise, depth: .012, step: .022, turn: 14 }))
  put("friso", lathe([[.083, w - .030], [.084, w - .018], [.080, w - .006], [.070, w + .004], [.052, w + .009], [.030, w + .012], [0, w + .013]], 44))
})

/* ---------- escuro por trás ---------- */
// Cada caixa segue a boca da lata, e não o eixo: a da frente é centrada na boca, e a de trás
// é mais larga, porque a boca de trás é comprida e de teto reto.
const wells = [{ z: FA[0], y: FA[1], r: FA[2] + .016, deep: .462, low: .395 }, { z: r + .005, y: .300, r: .470, deep: .50, low: .395 }]
lining(car, hull, { from: -2.08, to: 1.90, floor: .400, inset: .032, wells, open: [{ from: noseView, outline: onNose(lampHole(1), 1) }] })
for (const w of wells) well(car, hull, w)

car.tell({
  wide: WIDE, rim: .184, tyre: .185, hood: [-.28, 1.42, -2.16], exit: [-.885, .24, .50], covered: ["_Guard", "_PlateF", "_PlateRG"],
  surface: { defogger: [9, 10, .45, .04], seats: [-.84, .10, .40, 1.30], far_window: [1.30, 1.68, -1.84, 1.66], far_post: [-.855, .80], sheet: [-2.34, 4.50] },
  optics: { split: 9, bulb: [LAMP.x, LAMP.y, .050], blinker_bulb: [.558, 1.065] },
})

// Linhas que o interior e as peças da oficina também seguem.
module.exports = { hull, car, front, tail, roof, flank, shieldPath, panes, onSide, onNose, onTail, onScreen, shrink, SIDES, CAB, CORNER, LAMP, TAIL, LOW, MOUTHS: [arc(FA[0], FA[1], FA[2], 3.3, 176.7, 70), ARCHR], chain, rev, loop, box, flipped, lines: { brow, eave, hook, seam, shutFore, noseView, tailView, HATCH, SCREEN } }
if (require.main === module) car.save(process.argv[2] ?? path.resolve(__dirname, "../../../generated/lab"))
