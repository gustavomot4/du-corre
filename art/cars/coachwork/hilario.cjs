// Toca Hilário 3.0: a picape média de 2012, cabine dupla e diesel turbo. Frente de grade
// cromada com três barras, boca de ar no capô, para-lamas saltados, estribo de alumínio e
// caçamba de aço com tampa. Medidas e fotos de referência no README. Metros, +X à direita,
// +Y para cima, frente em -Z.

const path = require("node:path")
const { clamp, smooth, lerp, add, sub, scale, cross, dot, unit, range, span, Soup, roundedBox, lathe, tube, bend } = require("../hatch-v3/shapes.cjs")
const { Skin, Mesh, curve, folded, rounded, welded, view, around, dense, flow, glide, corners, rails, arc, flipped, sweep } = require("./skin.cjs")
const { Car, sheet, lining, well, wheels, stamped, emblem, ring, seat, tyre, brake, barrel, nested, bowl, wiper, plate, mirror } = require("./details.cjs")
const { BURROW, badge } = require("./toca.cjs")

const WHEELS = sheet("hilario")
const AXLES = [WHEELS.front, WHEELS.rear], HUB = WHEELS.front.r
const [f, r] = [WHEELS.front.z, WHEELS.rear.z]
// A boca da caixa de roda é mais alta que o cubo: sobra curso em cima do pneu.
const ARCH = .487, EYE = { [f]: .446, [r]: .446 }
const SILL = .487, FOOT = .418

/* ---------- volume ---------- */
// Meia largura por altura, medida na porta: soleira, rebaixo embaixo do vinco, ombro e a
// parte de cima, que deita para dentro.
const section = curve([[.30, .795], [.42, .838], [.49, .850], [.62, .858], [.738, .8605], [.752, .8630], [.785, .8695], [.80, .8705], [.95, .872], [1.08, .868], [1.18, .8570], [1.222, .8495], [1.236, .8450], [1.250, .8400], [1.275, .832], [1.30, .822], [1.40, .783], [1.55, .723], [1.70, .660], [1.80, .612], [1.86, .580], [2.0, .50]])
const taper = curve([[-2.60, .070], [-2.45, .052], [-2.2, .022], [-2.0, .008], [-1.8, 0], [2.2, 0], [2.6, .012]])
// Capô: linha do meio, altura e lugar da fresta com o para-lama.
const spine = curve([[-2.60, 1.080], [-2.36, 1.140], [-2.27, 1.166], [-2.17, 1.196], [-2.02, 1.225], [-1.77, 1.262], [-1.52, 1.297], [-1.27, 1.326], [-1.10, 1.337], [-.90, 1.342]])
const rim = curve([[-2.60, 1.04], [-2.30, 1.098], [-2.10, 1.146], [-1.97, 1.172], [-1.77, 1.215], [-1.52, 1.250], [-1.27, 1.280], [-1.05, 1.287], [-.80, 1.290]])
const seam = curve([[-2.40, .720], [-2.15, .748], [-1.95, .768], [-1.70, .776], [-1.50, .775], [-1.27, .765], [-1.05, .745], [-.80, .730]])
// Em volta das rodas a lata estufa um dedo além do para-lama de plástico.
const swell = (y, z) => {
  let out = 0
  for (const [at, far] of [[f, .742], [r, .695]]) out += .0075 * smooth((far + .030 - Math.hypot(z - at, y - EYE[at])) / .060)
  return out * smooth((1.235 - y) / .08)
}
const flank = (y, z) => {
  const wide = section(y) - taper(z) + swell(y, z)
  if (z > -.80) return wide
  // Na frente o para-lama fecha em curva até o capô.
  const s = 1.02, front = section(Math.min(y, s)) - taper(z) + swell(y, z) - (section(s) - taper(z) - seam(z)) * clamp((y - s) / (rim(z) - s), 0, 1.5) ** 2.4
  return lerp(front, wide, smooth((z + 1.04) / .22))
}
// Boca de ar do turbo, no meio do capô: sobe de uma vez na frente e morre atrás.
const SCOOP = { z: -1.655, high: .058, half: .242 }
const hump = (x, z) => {
  const t = clamp((z - SCOOP.z) / .46), half = lerp(SCOOP.half, .150, t)
  return SCOOP.high * smooth((z - SCOOP.z + .004) / .020) * (1 - smooth((t - .06) / .94)) * smooth((half - x + .018) / .036)
}
const crown = z => lerp(.300, .600, clamp((z + 2.25) / 1.15))
const hood = (x, z) => {
  const top = spine(z), fall = top - rim(z)
  // O miolo é mais alto: a dobra nasce na coluna e morre no canto da grade.
  return top - (fall - .012) * (x / seam(z)) ** 2.2 - .012 * smooth((x - crown(z) + .035) / .070) + hump(x, z)
}
const RAIL = 1.320
const lowTop = (x, z) => z < -.95 ? hood(x, z) : lerp(hood(x, z), RAIL, smooth((z + .95) / .12))
// Frente em dois andares: grade e faróis deitados e, embaixo deles, o para-choque saltado.
const face = curve([[.30, -2.30], [.60, -2.40], [.80, -2.438], [.88, -2.430], [1.02, -2.368], [1.11, -2.325], [1.16, -2.292], [1.25, -2.20], [1.4, -2.0]])
const chin = curve([[.30, -2.38], [.40, -2.444], [.44, -2.465], [.52, -2.490], [.62, -2.505], [.74, -2.522], [.80, -2.514], [.87, -2.482], [.95, -2.42], [1.2, -2.15]])
const bow = curve([[0, 0], [.30, .015], [.49, .060], [.60, .110], [.70, .190], [.78, .320], [.84, .480], [.88, .640], [.95, 1.1]])
const fade = x => .030 * smooth((x - .50) / .28)
const ledge = curve([[0, .866], [.34, .868], [.40, .884], [.46, .902], [.60, .910], [.72, .922], [.80, .930], [.9, .935]])
// Traseira: a tampa em pé, com os cantos redondos onde vão as lanternas.
const back = curve([[.40, 2.500], [.60, 2.530], [.76, 2.558], [.83, 2.570], [1.0, 2.578], [1.17, 2.5745], [1.215, 2.5665], [1.30, 2.557], [1.345, 2.545], [1.5, 2.50]])
const stern = curve([[0, 0], [.45, .010], [.62, .024], [.70, .042], [.76, .074], [.80, .116], [.84, .190], [.88, .330]])
// Cabine: teto quase reto e parede de trás em pé.
const ridge = curve([[-.70, 1.64], [-.50, 1.772], [-.42, 1.799], [-.32, 1.816], [-.17, 1.831], [.08, 1.847], [.33, 1.853], [.63, 1.854], [.83, 1.849], [.93, 1.838], [1.1, 1.80]])
const roof = (x, z) => ridge(z) - .028 * (x / .55) ** 2.4
const wall = y => lerp(1.037, .950, (y - 1.32) / .50)
const screen = (x, y) => -1.125 + (y - 1.33) * 1.405 + .13 * (x / .70) ** 2.2

const skin = new Skin((x, y, z) => {
  const nose = welded(face(y) + bow(x) - z, rounded(chin(y) + bow(x) + fade(x) - z, y - ledge(x), .016), .006)
  const low = rounded(y - lowTop(x, z), Math.max(nose, z - back(y) + stern(x)), lerp(.030, .010, smooth((z + 1.6) / .3)))
  const cabin = rounded(y - roof(x, z), Math.max(screen(x, Math.max(y, 1.22)) - z, z - wall(y) + .020 * (x / .6) ** 2), .040)
  const up = smooth((y - 1.335) / .07), ends = lerp(.022, .050, smooth((-1.85 - z) / .25)) + .020 * smooth((z - 2.36) / .1) - .012 * smooth((z - 1.05) / .03) * (1 - smooth((z - 2.36) / .1))
  return rounded(rounded(x - flank(y, z), welded(low, cabin, .012), lerp(ends, .052, up)), .402 - y, .014)
})

const car = new Car("hilario", WHEELS)

/* ---------- linhas de corte ---------- */
const nose = around({ end: -1, straight: .46, pivot: -1.90, turn: .32 }), noseHigh = around({ end: -1, straight: .46, pivot: -1.90, turn: .32, dive: .35 })
const tail = around({ end: 1, straight: .60, pivot: 2.28, turn: .18 })
const foreside = view([-1, -.62, .52]), hindside = view([-1, -.42, -.35]), bonnet = view([0, -1, .45])
// A parede de trás da cabine, vista por cima da tampa da caçamba.
const cab = view([0, -.30, -1]), cabCorner = view([-1, -.35, -.9])
const side = (path, step) => skin.trace("side", path, step)
const above = (path, step) => skin.trace("top", path, step)
const aheadOf = (x, y) => y > ledge(Math.abs(x)) ? face(y) + bow(Math.abs(x)) : chin(y) + bow(Math.abs(x)) + fade(Math.abs(x))
const behindOf = (x, y) => back(y) - stern(Math.abs(x))
const wrapped = (look, path, step = .012) => dense(path, step).map(q => skin.at(look, q))
const spot = (look, z, y) => look.flat(side([[z, y], [z + 1e-4, y]], 1)[0])[0]
const rev = path => [...path].reverse(), last = path => path[path.length - 1]
const tidied = path => path.filter((p, i, all) => { const q = all[(i + 1) % all.length]; return Math.hypot(...p.map((v, k) => v - q[k])) > 1e-4 })
const loop = path => tidied([...path, ...rev(flipped(path))])
const chain = (...parts) => parts.flatMap((p, i) => i ? p.slice(1) : p)
const turn = (w, y) => Math.asin((y - EYE[w.z]) / ARCH) * 180 / Math.PI
const reach = (w, y) => Math.sqrt(ARCH ** 2 - (y - EYE[w.z]) ** 2)
const mouthOf = (w, from, to, n = 48) => side(arc(w.z, EYE[w.z], ARCH, from, to, n), 1)
const [F, R] = AXLES
const centre = (a, b, look, n) => { const eye = view(look), [u, v] = [a, b].map(eye.flat); return span(n, 0, 1).map(t => skin.at(eye, [0, lerp(u[1], v[1], t)])).map(p => [0, p[1], p[2]]) }
// Um ponto na frente ou atrás, na folha que dá a volta: por [x, y] ou, já na lateral, por [z, y].
const noseIn = (x, y) => [nose.flat([x, y, aheadOf(x, y)])[0], y], noseOn = (z, y) => [spot(nose, z, y), y]
const tailIn = (x, y) => [tail.flat([x, y, behindOf(x, y)])[0], y], tailOn = (z, y) => [spot(tail, z, y), y]
// Contorno recuado `k` metros para dentro, ou para fora com `k` negativo.
const inset = (path, k) => {
  const n = path.length, way = Math.sign(path.reduce((a, p, i) => { const q = path[(i + 1) % n]; return a + p[0] * q[1] - p[1] * q[0] }, 0))
  const off = (a, b) => { const d = Math.hypot(b[0] - a[0], b[1] - a[1]) || 1; return [-(b[1] - a[1]) / d * way, (b[0] - a[0]) / d * way] }
  const moved = path.map((p, i) => {
    const one = off(path[(i + n - 1) % n], p), two = off(p, path[(i + 1) % n]), sum = [one[0] + two[0], one[1] + two[1]], long = Math.hypot(...sum) || 1, m = sum.map(v => v / long)
    const far = k / Math.max(.45, m[0] * one[0] + m[1] * one[1])
    return [p[0] + m[0] * far, p[1] + m[1] * far]
  })
  // No canto fechado o recuo encosta na outra beirada: esses pontos saem.
  const near = p => Math.min(...path.map((a, i) => { const b = path[(i + 1) % n], d = [b[0] - a[0], b[1] - a[1]], t = clamp(((p[0] - a[0]) * d[0] + (p[1] - a[1]) * d[1]) / (d[0] ** 2 + d[1] ** 2 || 1)); return Math.hypot(p[0] - a[0] - d[0] * t, p[1] - a[1] - d[1] * t) }))
  return moved.filter(p => near(p) > Math.abs(k) * .97)
}

// Farol: trapézio grande que vira a quina, com a ponta no alto do para-lama.
const LAMP = { inner: [[.474, 1.112], [.492, .917]] }
const eyeTop = glide([noseIn(...LAMP.inner[0]), noseIn(.54, 1.130), noseIn(.62, 1.143), noseIn(.70, 1.148), noseIn(.760, 1.146), noseIn(.786, 1.141)], .010)
const eyeBack = glide([noseIn(.786, 1.141), noseIn(.794, 1.118), noseIn(.787, 1.055), noseIn(.770, .985), noseIn(.748, .940)], .010)
const eyeFoot = glide([noseIn(.748, .940), noseIn(.68, .929), noseIn(.60, .921), noseIn(.54, .917), noseIn(...LAMP.inner[1])], .010)
const eyeSide = dense([noseIn(...LAMP.inner[1]), noseIn(...LAMP.inner[0])], .012)
// Grade: moldura cromada larga em cima e fina embaixo.
const GRILLE = glide([[0, 1.1190], [.16, 1.1185], [.32, 1.1160], [.452, 1.1095]], .012)
const grilleSide = flow([[.452, 1.1095], [.449, 1.072], [.428, .995], [.404, .925], [.388, .893], [.360, .878], [.318, .8735]], .010)
const grilleFoot = flow([[.318, .8735], [.16, .8725], [0, .8725]], .012)
const onNose = (path, step = .012) => wrapped(nose, dense(path, step).map(([x, y]) => noseIn(x, y)), 1)

// Capô: a beirada da frente encosta na moldura e no alto do farol.
const sSeam = noseIn(.752, 1.146)[0], seamAt = eyeTop.findIndex(([s]) => s >= sSeam)
const lip = chain(onNose(GRILLE), wrapped(nose, [noseIn(.452, 1.1095), eyeTop[0]]), wrapped(nose, eyeTop.slice(0, seamAt + 1), .1))
const hoodCorner = last(lip)
const hoodSide = above(flow([[hoodCorner[0], hoodCorner[2]], [.768, -1.93], [.776, -1.72], [.775, -1.50], [.765, -1.27], [.745, -1.052]]))
const onScreen = path => skin.drape("screen", dense(path, .012).map(([x, y]) => [x, y, screen(Math.abs(x), y)]))
const glassSide = onScreen(flow([[.713, 1.346], [.700, 1.385], [.655, 1.515], [.605, 1.655], [.572, 1.735]]))
const glassTop = onScreen(flow([[.572, 1.735], [.45, 1.748], [.25, 1.757], [0, 1.760]]))
const glassFoot = onScreen(flow([[0, 1.358], [.30, 1.357], [.55, 1.352], [.713, 1.346]]))
const hinge = glassSide[0]
const hoodRear = above(flow([[.745, -1.052], [.66, -1.085], [.45, -1.128], [.20, -1.150], [0, -1.154]]))
const cowl = [last(hoodSide), ...skin.drape(foreside, [scale(add(last(hoodSide), hinge), .5)]), hinge]

// Portas, com a moldura dos vidros.
const shut = side(flow([[-.942, 1.288], [-.972, 1.235], [-.998, 1.150], [-1.008, 1.040], [-1.010, .930], [-1.004, .740], [-.990, .590], [-.962, .512], [-.930, SILL]]))
const jamb = [[.043, SILL], [.043, .80], [.044, 1.10], [.047, 1.300], [.074, 1.52], [.105, 1.768]]
const post = side(flow(jamb))
const doorFoot = side([[-.930, SILL], [.043, SILL]]), rearFoot = side([[.043, SILL], [.760, SILL]])
const doorTop = side(flow([[.105, 1.768], [-.06, 1.765], [-.20, 1.755], [-.34, 1.731], [-.50, 1.668], [-.65, 1.560], [-.80, 1.428], [-.90, 1.332], [-.942, 1.288]]))
const rearShut = side(flow([[.760, SILL], [.832, .508], [.880, .556], [.908, .640], [.918, .760], [.919, 1.040], [.912, 1.280], [.896, 1.500], [.880, 1.660], [.862, 1.728], [.826, 1.760], [.775, 1.768]]))
const rearTop = side(flow([[.775, 1.768], [.105, 1.768]]))
const opening = path => side(dense(path, .1), 1)
const FRONTPANE = dense(corners([[-.908, 1.2905, .014], [-.024, 1.3080, .016], [.058, 1.7330, .022], [-.16, 1.7220, .30], [-.33, 1.6930, .20], [-.47, 1.6340, .25], [-.62, 1.5260, .30], [-.78, 1.3900, .30]], .02, 6), .014, true)
const REARPANE = dense(corners([[.118, 1.3120, .016], [.770, 1.3160, .070], [.838, 1.4100, .070], [.802, 1.7330, .040], [.168, 1.7330, .022]], .02, 8), .014, true)
const doorHole = opening(FRONTPANE), rearHole = opening(REARPANE)
const SPLIT = -.800
const clip = (path, keep) => path.flatMap((p, i) => {
  const q = path[(i + 1) % path.length], a = keep(p), b = keep(q)
  return [...a >= 0 ? [p] : [], ...(a >= 0) !== (b >= 0) ? [[0, 1].map(k => lerp(p[k], q[k], a / (a - b)))] : []]
})
const INSIDE = inset(FRONTPANE, .013)
const doorGlass = opening(dense(clip(INSIDE, ([z]) => z - SPLIT - .012), .014, true)), rearGlass = opening(inset(REARPANE, .013))
const sail = opening(dense(clip(INSIDE, ([z]) => SPLIT - .002 - z), .010, true))

// Cabine, vão e caçamba.
const ROOFEND = .922, GAP = [1.040, 1.060], RIM = RAIL - .005
const DRIP = z => lerp(.566, .548, smooth((z + .5) / 1.3))
const roofLine = above(span(36, glassTop[0][2] + .006, ROOFEND).map(z => [DRIP(z), z]), .05)
const roofRear = above(flow([[DRIP(ROOFEND), ROOFEND], [.40, ROOFEND + .010], [0, ROOFEND + .014]]))
const cabEdge = [last(roofLine), ...skin.drape(cabCorner, dense(flow([[section(1.775) - .036, 1.775, wall(1.775) - .034], [section(1.56) - .022, 1.56, wall(1.56) - .026], [section(1.345) - .016, 1.345, wall(1.345) - .020]], .03), .016)), ...side([[GAP[0], RIM], [GAP[0], RIM - .001]], 1).slice(0, 1)]
const onCab = path => skin.drape(cab, dense(path, .014).map(([x, y]) => [x, y, wall(y) - .020 * (x / .6) ** 2]))
const cabBack = cabEdge[cabEdge.length - 2], cabFoot = onCab([[cabBack[0], cabBack[1]], [.5, 1.342], [0, 1.342]])
const gapLine = side([[GAP[0], RIM], [GAP[0], FOOT]])
const bedFront = side([[GAP[1], RIM], [GAP[1], .640]])
const TAILLAMP = { low: .832, high: 1.222, inner: .677, edge: 2.466 }
const BEDLOW = .508
const railLine = side([[GAP[1], RIM], [2.40, RIM]])
const acrossTail = (y, from, to) => wrapped(tail, [from, to].map(p => p.length ? tailOn(p[0], y) : tailIn(p, y)))
const railEnd = acrossTail(RIM, [2.40], TAILLAMP.inner)
const onTail = (path, step = .014) => wrapped(tail, path.map(([x, y]) => tailIn(x, y)), step)
const lampBrow = acrossTail(TAILLAMP.high, TAILLAMP.inner, [TAILLAMP.edge]), lampFoot = acrossTail(TAILLAMP.low, [TAILLAMP.edge], TAILLAMP.inner)
const lampSide = side([[TAILLAMP.edge, TAILLAMP.high], [TAILLAMP.edge, TAILLAMP.low]])
const GATELOW = .800, GATESIDE = .6765

/* ---------- vincos ---------- */
const shoulder = (from, to, rows = [1.16, 1.20, 1.222, 1.236, 1.250, 1.272]) => rows.flatMap(y => side(span(Math.ceil((to - from) / .04), from, to).map(z => [z, y]), 1))
const swage = (from, to) => [.720, .738, .752, .770, .785, .800, .835].flatMap(y => side(span(Math.ceil((to - from) / .04), from, to).map(z => [z, y]), 1))
const bulge = (w, far, from = 2, to = 178) => side(rails(arc(w.z, EYE[w.z], far, from, to, 60), [-.030, -.015, 0, .015, .030], .03).filter(([z]) => z > -2.02 && z < 2.3), 1)
const nearSeam = [0, .15, .30, .45, .60, .75, .90].flatMap(t => side(span(44, -1.93, -1.06).map(z => [z, lerp(1.02, rim(z) - .002, t)]), 1))
const foldSeeds = skin.trace("top", rails(span(46, -2.16, -1.18).map(z => [crown(z), z]), [-.040, -.020, 0, .020, .040], .02), 1)

/* ---------- chapa ---------- */
const PAINT = { gap: .0050, bevel: .0025, depth: .016, turn: 10, fine: .010 }
const paint = car.mesh("pintura")
const twin = (name, draw) => car.pair(name, draw)
// A boca do capô se recorta na parede da frente da corcova.
const ahead = view([0, -.35, 1])
const scoopRing = (grow, n = .012) => skin.drape(ahead, dense(corners([[-.208 - grow, .016 - grow], [.208 + grow, .016 - grow], [.196 + grow, .0475 + grow], [-.196 - grow, .0475 + grow]], .009 + grow, 4), n, true).map(([x, h]) => [x, spine(SCOOP.z) + h - .012 * smooth((Math.abs(x) - crown(SCOOP.z) + .035) / .070), SCOOP.z + .006]))
const scoopHole = scoopRing(0)
const humpSeeds = [...span(5, SCOOP.z - .006, SCOOP.z + .022).flatMap(z => above(span(50, -.27, .27).map(x => [x, z]), 1)),
  ...[-1, 1].flatMap(s => [-.022, -.010, 0, .010, .022].flatMap(d => above(span(30, SCOOP.z + .03, -1.25).map(z => [s * (lerp(SCOOP.half, .150, clamp((z - SCOOP.z) / .46)) + d), z]), 1)))]
skin.panel(paint, { ...PAINT, from: bonnet, outline: loop(chain(lip, hoodSide, hoodRear)), holes: [scoopHole], seeds: [...foldSeeds, ...flipped(foldSeeds), ...humpSeeds], step: .06, most: 12000 })

const CHIN = .800
const chinSeam = side(flow([[skin.at(nose, eyeFoot[0])[2], eyeFoot[0][1]], [-2.03, .892], [-1.94, .846], [f - reach(F, CHIN), CHIN]]))
chinSeam[0] = skin.at(nose, eyeFoot[0])
const fender = tidied(chain(rev(hoodSide), wrapped(nose, chain(eyeTop.slice(seamAt), eyeBack), .1), chinSeam, rev(mouthOf(F, turn(F, SILL), 180 - turn(F, CHIN))), side([[f + reach(F, SILL), SILL], [-.930, SILL]]), rev(shut), [hinge], rev(cowl)))
twin("pintura", mesh => skin.panel(mesh, { ...PAINT, from: foreside, outline: fender, seeds: [...nearSeam, ...bulge(F, .742)], step: .045, most: 9000 }))

// Para-choque da frente, do farol ao chão, com a boca de baixo e os poços dos faróis de neblina.
const LOWEST = .428
const frontLow = side([[f - reach(F, LOWEST), LOWEST], [f - reach(F, LOWEST) - .001, LOWEST]], 1)[0]
const chinHalf = chain(rev(onNose(grilleFoot)), rev(onNose(grilleSide)), wrapped(nose, [noseIn(.452, 1.1095), eyeTop[0]]), rev(wrapped(nose, eyeSide, .1)), rev(wrapped(nose, eyeFoot, .1)), chinSeam,
  mouthOf(F, 180 - turn(F, CHIN), 180 - turn(F, LOWEST), 24), wrapped(nose, [nose.flat(frontLow), [0, LOWEST]]))
const INTAKE = corners([[-.452, .692], [.452, .692], [.428, .552], [-.428, .552]], .022, 6)
const intake = onNose([...INTAKE, INTAKE[0]]).slice(0, -1)
const FOGWELL = corners([[.512, .636, .020], [.742, .668, .030], [.772, .634, .03], [.764, .548, .026], [.560, .540, .03]], .02, 6)
const fogWell = onNose([...FOGWELL, FOGWELL[0]]).slice(0, -1)
const cheeks = [.845, .860, .872, .884, .897, .910].flatMap(y => wrapped(nose, [[.02, y], noseIn(.80, y)], .034))
skin.panel(paint, { ...PAINT, from: noseHigh, outline: loop(chinHalf), holes: [intake, fogWell, flipped(fogWell)], seeds: [...cheeks, ...flipped(cheeks)], step: .05, most: 16000 })

// Portas.
const HANDLES = [[-.135, 1.128], [.770, 1.140]]
const cup = HANDLES.map(([z, y]) => side(ring(1, 36).map(([a, b]) => [z + .012 + a * .060, y + b * .052]), 1))
const frontDoor = chain(rev(shut), rev(doorTop), rev(post), rev(doorFoot)).slice(0, -1)
const rearDoor = chain(rearFoot, rearShut, rearTop, rev(post)).slice(0, -1)
twin("pintura", mesh => skin.panel(mesh, { ...PAINT, from: "roofside", outline: frontDoor, holes: [doorHole, cup[0]], seeds: [...shoulder(-.95, .03), ...swage(-.98, .03), ...bulge(F, .742, 2, 60).filter(p => p[2] > -.99)], step: .05, most: 9000 }))
twin("pintura", mesh => skin.panel(mesh, { ...PAINT, from: "roofside", outline: rearDoor, holes: [rearHole, cup[1]], seeds: [...shoulder(.06, .89), ...swage(.06, .90)], step: .05, most: 9000 }))

// Cabine: colunas, beirada do teto e soleira, numa peça só. A caçamba vem solta atrás dela.
const quarter = tidied(chain(glassSide, [last(glassSide), roofLine[0]], roofLine, cabEdge, gapLine, side([[GAP[0], FOOT], [f + reach(F, FOOT), FOOT]]), mouthOf(F, turn(F, FOOT), turn(F, SILL), 8), side([[f + reach(F, SILL), SILL], [-.930, SILL]]), doorFoot, rearFoot, rearShut, rearTop, doorTop, [last(doorTop), hinge]))
twin("pintura", mesh => skin.panel(mesh, { ...PAINT, from: hindside, outline: quarter, step: .05, seeds: [...shoulder(.93, 1.03), ...swage(.93, 1.03), ...[.435, .455, .470].flatMap(y => side(span(40, -1.0, 1.02).map(z => [z, y]), 1))], most: 12000 }))
const roofFront = above(flow([[0, last(glassTop)[2] + .010], [.3, glassTop[Math.floor(glassTop.length * .5)][2] + .012], [DRIP(-.5) - .014, glassTop[0][2] + .012]]))
skin.panel(paint, { ...PAINT, from: "top", outline: loop(chain(roofFront, above(span(36, glassTop[0][2] + .012, ROOFEND - .002).map(z => [DRIP(z) - .014, z]), .05), above([[DRIP(ROOFEND) - .014, ROOFEND - .002], [.40, ROOFEND + .008], [0, ROOFEND + .012]], .02))), step: .08 })
const CABPANE = corners([[-.662, 1.424, .045], [.662, 1.424, .045], [.556, 1.742, .040], [-.556, 1.742, .040]], .04, 8)
const cabHole = onCab([...CABPANE, CABPANE[0]]).slice(0, -1), cabPane = onCab((q => [...q, q[0]])(inset(CABPANE, .018))).slice(0, -1)
skin.panel(paint, { ...PAINT, from: cab, outline: loop(chain(rev(roofRear), cabEdge.slice(0, -1), cabFoot)), holes: [cabHole], step: .06 })

// Lateral da caçamba, do vão até a lanterna, com o canto redondo de trás.
const cap = side(corners([[1.118, 1.062], [1.262, 1.072], [1.262, 1.192], [1.118, 1.192]], .022, 6))
const bedside = tidied(chain(railLine, railEnd, onTail([[TAILLAMP.inner, RIM], [TAILLAMP.inner, TAILLAMP.high]]), lampBrow, lampSide, lampFoot, onTail([[TAILLAMP.inner, TAILLAMP.low], [TAILLAMP.inner, .560]]), acrossTail(.560, TAILLAMP.inner, [2.40]),
  side(flow([[2.40, .560], [2.26, .535], [r + reach(R, BEDLOW), BEDLOW]])), mouthOf(R, turn(R, BEDLOW), 180 - turn(R, .640)), [side([[r - reach(R, .640), .640], [r - reach(R, .640) + .001, .640]], 1)[0], last(bedFront)], rev(bedFront)))
const flat = holes => skin.panel(new Mesh(), { ...PAINT, from: hindside, outline: bedside, holes, step: .05, seeds: [...shoulder(1.09, 2.36), ...bulge(R, .695)], most: 12000 })
car.put("pintura", flat([cap])).put("pintura", flat([]).mirrored())
car.put("pintura", skin.panel(new Mesh(), { ...PAINT, from: "side", outline: cap, gap: .004 }))
// Tampa da caçamba, com o furo da maçaneta.
const PULL = [1.083, .118, .052]
const pullHole = onTail((q => [...q, q[0]])(corners([[-PULL[1], PULL[0] - PULL[2]], [PULL[1], PULL[0] - PULL[2]], [PULL[1] - .012, PULL[0] + PULL[2]], [-PULL[1] + .012, PULL[0] + PULL[2]]], .016, 5))).slice(0, -1)
const gateRows = [1.160, 1.175, 1.190, 1.205, 1.220].flatMap(y => onTail([[-.66, y], [.66, y]], .05))
skin.panel(paint, { ...PAINT, from: tail, outline: loop(chain(onTail([[0, RIM], [GATESIDE, RIM]]), onTail([[GATESIDE, RIM], [GATESIDE, GATELOW]]), onTail([[GATESIDE, GATELOW], [0, GATELOW]]))), holes: [pullHole], seeds: gateRows, step: .07 })
skin.panel(car.mesh("plasticoEscuro"), { ...PAINT, from: tail, outline: loop(onTail([[0, GATELOW], [GATESIDE, GATELOW], [GATESIDE, .560], [0, .560]])), step: .08 })

/* ---------- para-lamas saltados ---------- */
// Cada um é uma peça por cima da lata: larga em cima, justa na porta e com a beirada viva.
// A beirada de fora vai em [dz, y], a partir do cubo.
const BAND = {
  [f]: [[.533, .408], [.533, .56], [.524, .74], [.462, .895], [.335, 1.010], [.170, 1.070], [0, 1.086], [-.170, 1.058], [-.330, .976], [-.446, .842], [-.518, .690], [-.560, .550], [-.592, .408]],
  [r]: [[.628, .470], [.604, .600], [.552, .742], [.462, .900], [.340, 1.020], [.170, 1.094], [0, 1.114], [-.170, 1.094], [-.330, 1.022], [-.448, .918], [-.530, .776], [-.572, .600], [-.586, .408]],
}
const polar = (at, [dz, y]) => { const a = Math.atan2(y - EYE[at], dz) * 180 / Math.PI; return [a < -90 ? a + 360 : a, Math.hypot(dz, y - EYE[at])] }
const edgeOf = Object.fromEntries(AXLES.map(w => [w.z, curve(flow(BAND[w.z], .03).map(p => polar(w.z, p)).sort((a, b) => a[0] - b[0]).filter(([a], i, all) => !i || a - all[i - 1][0] > .05))]))
const lift = (y, z) => {
  const at = z < 0 ? f : r, [a, far] = polar(at, [z - at, y]), t = clamp((far - ARCH) / (edgeOf[at](a) - ARCH), -.2, 1.2)
  return .046 - .024 * smooth(t) + .004 * smooth((.10 - t) / .10)
}
const fender2 = new Skin((x, y, z) => skin.f(x, y, z) - lift(y, z))
for (const [w, feet] of [[F, [.408, .408]], [R, [.470, .408]]]) {
  const on = path => fender2.trace("side", path, 1), angle = y => Math.asin((y - EYE[w.z]) / ARCH) * 180 / Math.PI
  const inner = on(arc(w.z, EYE[w.z], ARCH, angle(feet[0]), 180 - angle(feet[1]), 90)), outer = on(flow(BAND[w.z], .014).map(([dz, y]) => [w.z + dz, y]))
  const rows = [.10, .30, .50, .70, .90].flatMap(t => on(span(64, 0, 180).map(a => { const far = lerp(ARCH, edgeOf[w.z](a), t), q = a * Math.PI / 180; return [w.z + far * Math.cos(q), EYE[w.z] + far * Math.sin(q)] })))
  twin("pintura", mesh => fender2.panel(mesh, { from: w === F ? view([-1, -.12, .30]) : view([-1, -.12, -.06]), outline: tidied([...inner, ...rev(outer)]), gap: 0, bevel: .005, depth: .036, seeds: rows, step: .050, turn: 10, fine: .010, most: 6000 }))
}

/* ---------- vidros ---------- */
const PANE = { gap: 0, bevel: 0, wall: false }, RUBBER = { gap: .002, bevel: .002, depth: .012, turn: 14, fine: .012 }
const shield = loop(chain(rev(glassTop), rev(glassSide), rev(glassFoot)))
const shieldPane = loop(onScreen(flow([[0, 1.737], [.25, 1.734], [.45, 1.725], [.548, 1.713], [.580, 1.650], [.630, 1.512], [.674, 1.392], [.682, 1.368], [.55, 1.374], [.30, 1.379], [0, 1.380]])))
skin.panel(car.mesh("trim"), { ...RUBBER, from: "screen", outline: shield, holes: [shieldPane] })
skin.panel(car.mesh("vidroEscuro"), { ...PANE, from: "screen", outline: shieldPane, sink: .005 })
skin.panel(car.mesh("trim"), { ...RUBBER, from: cab, outline: cabHole, holes: [cabPane] })
skin.panel(car.mesh("vidroEscuro"), { ...PANE, from: cab, outline: cabPane, sink: .005 })
twin("trim", mesh => skin.panel(mesh, { ...RUBBER, from: "roofside", outline: doorHole, holes: [doorGlass, sail], sink: .003 }))
twin("trim", mesh => skin.panel(mesh, { ...RUBBER, from: "roofside", outline: rearHole, holes: [rearGlass], sink: .003 }))
twin("preto", mesh => skin.panel(mesh, { from: "side", outline: sail, gap: 0, bevel: .001, turn: 20, fine: .014, sink: -.002, depth: .010 }))
for (const pane of [doorGlass, rearGlass]) twin("vidroEscuro", mesh => skin.panel(mesh, { ...PANE, from: "side", outline: pane, sink: .008 }))
// Grade preta de água entre o capô e o para-brisa.
skin.panel(car.mesh("preto"), { from: "top", outline: loop(chain(rev(hoodRear), cowl.slice(1), rev(glassFoot))), gap: .003, bevel: .001, turn: 20, fine: .014, depth: .01, sink: .005 })

/* ---------- boca de ar do capô ---------- */
skin.panel(car.mesh("preto"), { from: ahead, outline: scoopHole, gap: .001, bevel: 0, sink: .060, depth: -.058, turn: 24, fine: .02 })
for (const h of [.0235, .0325, .0415]) car.put("plasticoEscuro", roundedBox([.404, .0042, .026], .0015, 1).place(([x, y, z]) => [x, spine(SCOOP.z) + h + y + z * .10, SCOOP.z + .020 + z]))
for (const x of [-.100, 0, .100]) car.put("plasticoEscuro", roundedBox([.006, .034, .020], .0015, 1).place(([a, y, z]) => [x + a, spine(SCOOP.z) + .032 + y, SCOOP.z + .026 + z]))

/* ---------- grade ---------- */
// Moldura cromada em volta e três barras grossas, deitadas como a frente.
const MOUTH = [[0, 1.064], [.20, 1.0635], [.386, 1.0600], [.3985, 1.050], [.3940, 1.010], [.3800, .958], [.3620, .914], [.350, .9030], [.325, .8985], [0, .8975]]
const mouthHalf = flow(MOUTH, .012)
const halfAt = curve([[.895, .344], [.914, .360], [.958, .378], [1.010, .392], [1.050, .396], [1.07, .397]])
const ringOf = half => tidied([...half, ...rev(half).map(([x, y]) => [-x, y])].map(([x, y]) => [x, y, 0])).map(([x, y]) => [x, y])
const mouth = wrapped(nose, ringOf(mouthHalf).map(([x, y]) => noseIn(x, y)), .1).slice(0, -1)
const surround = loop(chain(onNose(GRILLE), onNose(grilleSide), onNose(grilleFoot)))
skin.panel(car.mesh("friso"), { from: nose, outline: surround, holes: [mouth], gap: .003, bevel: .006, depth: .040, sink: -.008, step: .035, turn: 8 })
skin.panel(car.mesh("preto"), { from: nose, outline: mouth, gap: -.004, bevel: 0, sink: .060, depth: -.066, step: .06, turn: 24, fine: .02 })
for (const y of [.9325, .9815, 1.0305]) {
  const half = halfAt(y) + .006, line = wrapped(nose, [noseIn(-half, y), noseIn(half, y)], .030)
  skin.moulding(car.mesh("friso"), line, [[-.040, -.0100], [-.008, -.0110], [-.0030, -.0085], [-.0050, .0040], [-.013, .0115], [-.040, .0120]], { caps: false })
}
badge(car, [0, 1.006, face(1.006) - .012], -1, .063, .435)

/* ---------- para-choque da frente ---------- */
skin.panel(car.mesh("preto"), { from: nose, outline: intake, gap: .001, bevel: 0, sink: .075, depth: -.073, step: .07, turn: 24, fine: .02 })
for (const y of span(5, .570, .676)) { const half = lerp(.428, .452, (y - .552) / .14) + .004; car.put("plasticoEscuro", tube(wrapped(nose, [noseIn(-half, y), noseIn(half, y)], .05).map(p => add(p, [0, 0, .022])), .0042, 6)) }
for (const x of span(14, -.40, .40)) car.put("plasticoEscuro", tube(wrapped(nose, [noseIn(x, .550), noseIn(x, .694)], .05).map(p => add(p, [0, 0, .026])), .0026, 5))
skin.panel(car.mesh("plasticoEscuro"), { from: noseHigh, outline: loop(chain(wrapped(nose, [[0, LOWEST], nose.flat(frontLow)]), wrapped(nose, [nose.flat(frontLow), [nose.flat(frontLow)[0], .412]]), wrapped(nose, [[nose.flat(frontLow)[0], .412], [0, .412]]))), gap: .003, bevel: .001, depth: .012, sink: .003, step: .06, turn: 20, fine: .014 })
// Poço preto do farol de neblina, com a lâmpada redonda do lado de fora.
twin("plasticoEscuro", mesh => skin.panel(mesh, { from: nose, outline: fogWell, gap: .001, bevel: .001, sink: .034, depth: -.032, step: .05, turn: 20, fine: .016 }))
{
  const at = skin.at(nose, noseIn(.700, .606)), way = unit([.34, 0, -1])
  const place = s => ([x, y, z]) => [s * (at[0] + x * -way[2] + z * way[0]), at[1] + y, at[2] + x * way[0] + z * way[2] + .016]
  for (const s of [1, -1]) {
    car.put("friso_Fog", lathe([[.050, -.030], [.050, .004], [.0465, .0075], [.0425, .004], [.0415, -.004]], 40).place(place(s)))
    car.put("cromado_Fog", lathe([[.0420, -.004], [.034, -.016], [.018, -.026], [0, -.028]], 32).place(place(s)))
    car.put("lampada_Fog", lathe([[.0085, -.026], [.0085, -.012], [0, -.009]], 16).place(place(s)))
    car.put("lens_Fog", lathe([[.0425, .0020], [.030, .0050], [0, .0068]], 32).place(place(s)))
  }
}

/* ---------- faróis ---------- */
const eyeLine = chain(eyeTop, eyeBack, eyeFoot, eyeSide).slice(0, -1)
const head = wrapped(nose, eyeLine, .1), headIn = wrapped(nose, inset(eyeLine, .0070), .1)
twin("cromado", mesh => skin.panel(mesh, { from: nose, outline: head, gap: .004, bevel: 0, sink: .105, depth: -.102, step: .06 }))
twin("serigrafia", mesh => skin.panel(mesh, { from: nose, outline: head, holes: [headIn], gap: .0025, bevel: .002, depth: .020, sink: .002, step: .03 }))
twin("lens", mesh => skin.panel(mesh, { from: nose, outline: headIn, gap: 0, bevel: .002, depth: .010, sink: .001, step: .04 }))
const halo = ({ at, way, size: [a, b], square = 2 }) => {
  const z = unit(way), x = unit([-z[2], 0, z[0]]).map(v => -v), y = cross(z, x), n = 40, rows = [[1.00, -.006], [1.09, -.006], [1.09, .002], [1.04, .005], [.985, 0]]
  for (const s of [1, -1]) {
    const soup = new Soup()
    soup.grid(rows.map(([k, w]) => range(n, i => { const t = i / n * Math.PI * 2, c = Math.cos(t), q = Math.sin(t), p = add(at, add(add(scale(x, Math.sign(c) * Math.abs(c) ** (2 / square) * a * k), scale(y, Math.sign(q) * Math.abs(q) ** (2 / square) * b * k)), scale(z, w))); return [p[0] * s, p[1], p[2]] })), true)
    car.put("friso", soup)
  }
}
for (const eye of [
  { at: [.628, 1.036, -2.10], way: [.30, .02, -1], size: [.068, .076], deep: .060, square: 3.2, bulb: .18 },
  { at: [.532, 1.030, -2.16], way: [.18, .02, -1], size: [.023, .066], deep: .034, square: 4, bulb: .34 },
]) { const set = nested(skin, nose, eye, .012); bowl(car, 1, set); bowl(car, -1, set); halo(set) }
// Pisca âmbar em pé, na ponta de fora.
twin("pisca", mesh => skin.panel(mesh, { from: nose, outline: wrapped(nose, dense(corners([noseIn(.742, 1.128), noseIn(.779, 1.124), noseIn(.768, 1.040), noseIn(.752, .985), noseIn(.738, .990)].map(([s, y]) => [s, y, .010]), .010, 4), .010, true), 1), gap: 0, bevel: .003, sink: .014, depth: .022, step: .02 }))

/* ---------- lanternas ---------- */
// Três andares: freio em cima, a faixa clara da ré e do pisca e, embaixo, a luz de posição.
const [WHITE, RED, HALFWAY] = [1.088, .986, .752]
const cell = (name, path) => twin(name, mesh => skin.panel(mesh, { from: tail, outline: path, gap: .0035, bevel: .003, depth: .018, sink: -.004, step: .03 }))
const M = .0035, level = (low, high) => tidied(chain(onTail([[TAILLAMP.inner + M, high], [TAILLAMP.inner + M, low]]), acrossTail(low, TAILLAMP.inner + M, [TAILLAMP.edge + M]), side([[TAILLAMP.edge + M, low], [TAILLAMP.edge + M, high]]), acrossTail(high, [TAILLAMP.edge + M], TAILLAMP.inner + M)))
cell("brake", level(WHITE, TAILLAMP.high - M))
cell("lanterna", level(TAILLAMP.low + M, RED))
cell("lanternaBranca", tidied(onTail([[TAILLAMP.inner + M, WHITE], [TAILLAMP.inner + M, RED], [HALFWAY, RED], [HALFWAY, WHITE], [TAILLAMP.inner + M, WHITE]])))
cell("pisca", tidied(chain(onTail([[HALFWAY, WHITE], [HALFWAY, RED]]), acrossTail(RED, HALFWAY, [TAILLAMP.edge + M]), side([[TAILLAMP.edge + M, RED], [TAILLAMP.edge + M, WHITE]]), acrossTail(WHITE, [TAILLAMP.edge + M], HALFWAY))))
// Terceira luz de freio, no alto da tampa.
skin.panel(car.mesh("serigrafia"), { from: tail, outline: onTail((q => [...q, q[0]])(corners([[-.150, 1.240], [.150, 1.240], [.150, 1.290], [-.150, 1.290]], .010, 5))).slice(0, -1), gap: 0, bevel: .002, sink: -.003, depth: .010, step: .04 })
skin.panel(car.mesh("brake_Brake"), { from: tail, outline: onTail((q => [...q, q[0]])(corners([[-.138, 1.250], [.138, 1.250], [.138, 1.280], [-.138, 1.280]], .006, 5))).slice(0, -1), gap: 0, bevel: .002, sink: -.006, depth: .008, step: .04 })

/* ---------- caçamba ---------- */
// Chapa por uma conta de dois números, virada para `towards`.
function surface(mesh, at, us, vs, towards) {
  const e = 1e-4
  const rows = us.map(u => vs.map(v => {
    const p = at(u, v), n = unit(cross(sub(at(u + e, v), at(u - e, v)), sub(at(u, v + e), at(u, v - e)))), way = typeof towards === "function" ? towards(p) : towards
    return mesh.point(p, dot(n, way) < 0 ? scale(n, -1) : n)
  }))
  for (let i = 0; i + 1 < rows.length; i++) mesh.strip(rows[i], rows[i + 1], false)
}
const tray = car.mesh("cacamba")
const BED = { floor: .870, half: .755, front: 1.112, hump: .600, deep: .555 }
const TOP = RIM
// Onde a caçamba acaba por dentro: encostada na tampa.
const gate = y => back(y) - .095
const overWheel = z => Math.abs(z - r) < BED.hump ? Math.max(BED.floor - .01, EYE[r] + Math.sqrt(BED.hump ** 2 - (z - r) ** 2) - .012) : BED.floor - .01
// Nervura de prensa: um dente largo a cada `pitch` metros.
const rib = (u, pitch, high) => high * smooth(.5 + (Math.abs(((u / pitch) % 1 + 1) % 1 - .5) - .25) * 9)
const teeth = (from, to, pitch) => {
  const out = [from]
  for (let k = Math.floor(from / pitch) - 1; k <= Math.ceil(to / pitch) + 1; k++) for (const d of [.18, .215, .25, .285, .32, .68, .715, .75, .785, .82]) { const u = (k + d) * pitch; if (u > from + 1e-4 && u < to - 1e-4) out.push(u) }
  return [...out, to]
}
const bedTop = TOP + .004, WIDE = Math.sqrt(BED.hump ** 2 - (BED.floor - EYE[r]) ** 2) - .012
const floor = (x0, x1, z0, z1) => surface(tray, (x, z) => [x, BED.floor + rib(x, .120, .009), z], teeth(x0, x1, .120), span(8, z0, z1), [0, 1, 0])
floor(-BED.deep - .01, BED.deep + .01, BED.front - .03, gate(BED.floor))
for (const s of [-1, 1]) for (const [a, b] of [[BED.front - .03, r - WIDE], [r + WIDE, gate(BED.floor)]]) floor(...[s * BED.deep, s * (BED.half + .01)].sort((p, q) => p - q), a, b)
for (const s of [-1, 1]) surface(tray, (z, t) => {
  const y = lerp(overWheel(z), bedTop, t)
  return [s * (BED.half - rib(z, .105, .008) * smooth(t * 12) * smooth((1 - t) * 9)), y, Math.min(z, gate(y) + .004)]
}, teeth(BED.front - .03, gate(TOP) + .004, .105), [0, .04, .08, .5, .88, .94, 1], [-s, 0, 0])
surface(tray, (x, t) => [x, lerp(BED.floor - .01, bedTop, t), BED.front + rib(x, .105, .008) * smooth(t * 12) * smooth((1 - t) * 9)], teeth(-BED.half - .01, BED.half + .01, .105), [0, .04, .08, .5, .88, .94, 1], [0, 0, 1])
surface(tray, (x, t) => {
  const y = lerp(BED.floor - .01, bedTop, t), box = smooth((.64 - Math.abs(x)) / .02) * smooth((t - .14) / .06) * smooth((.84 - t) / .06)
  return [x, y, gate(y) - .012 * box]
}, [...span(3, -.765, -.66), ...span(5, -.65, -.61), 0, ...span(5, .61, .65), ...span(3, .66, .765)], [0, ...span(5, .12, .22), ...span(5, .76, .86), 1], [0, 0, -1])
for (const s of [-1, 1]) {
  const R2 = BED.hump, soft = .050, long = BED.half - BED.deep - soft, bendLong = soft * Math.PI / 2, all = long + bendLong + R2 * .60
  surface(tray, (a, t) => {
    // De fora para dentro no alto, vira a quina e desce pela face.
    const d = t * all
    const [x, radius] = d < long ? [BED.half - d, R2] : d < long + bendLong ? [BED.deep + soft - soft * Math.sin((d - long) / soft), R2 - soft + soft * Math.cos((d - long) / soft)] : [BED.deep, R2 - soft - (d - long - bendLong)]
    return [s * x, EYE[r] + radius * Math.sin(a), r + radius * Math.cos(a)]
  }, span(28, .60, Math.PI - .60), [0, .5 * long / all, ...span(5, long / all, (long + bendLong) / all), 1], p => [-s, p[1] - EYE[r], (p[2] - r) * .6])
  // Ganchos de amarrar a carga.
  for (const z of [1.30, 2.34]) car.put("aluminio", tube(bend([[s * (BED.half - .004), 1.215, z - .032], [s * (BED.half - .034), 1.205, z - .032], [s * (BED.half - .034), 1.205, z + .032], [s * (BED.half - .004), 1.215, z + .032]], .014, 4), .0055, 8))
}
// Capa preta na beirada, dos lados, na frente e na tampa.
// Ela dá a volta no canto de trás e se parte onde a tampa abre.
{
  const bar = (mesh, path, from, to, caps) => sweep(mesh, path.map(p => {
    const [nx, , nz] = skin.normal([p[0], RIM - .02, p[2]]), n = unit([nx, 0, nz]), inner = [Math.min(p[0], BED.half - .012), Math.min(p[2], gate(RIM) - .006)]
    const at = (k, h) => { const [x, z] = k > .03 ? inner : [p[0] - n[0] * k, p[2] - n[2] * k]; return [x, RIM + h, z] }
    return [at(-.002, -.010), at(-.003, .006), at(.010, .016), at(.300, .017), at(.300, .009), at(.300, -.016)]
  }), { caps })
  const round = tidied([...side(span(20, GAP[1] + .002, 2.36).map(z => [z, RIM - .004]), 1), ...wrapped(tail, [tailOn(2.37, RIM - .004), tailIn(GATESIDE + .002, RIM - .004)], .014)])
  twin("preto", mesh => bar(mesh, round))
  sweep(car.mesh("preto"), span(20, -GATESIDE + .002, GATESIDE - .002).map(x => { const z = back(TOP) - stern(Math.abs(x)), y = TOP; return [[.002, -.010], [.003, .006], [-.010, .016], [-.090, .017], [-.100, .010], [-.100, -.016]].map(([d, h]) => [x, y + h, z + d]) }))
}
sweep(car.mesh("preto"), span(8, -.765, .765).map(x => [[GAP[1] - .002, -.010], [GAP[1] - .002, .008], [GAP[1] + .010, .015], [BED.front - .006, .015], [BED.front + .012, .008], [BED.front + .012, -.016]].map(([z, h]) => [x, RIM + h, z])))
// Parede da frente da caçamba, do lado da cabine, que aparece pela fresta.
{ const soup = new Soup(), z = GAP[1] + .004; soup.grid([[[-.80, RIM, z], [.80, RIM, z]], [[-.80, .60, z], [.80, .60, z]]]); car.put("preto", soup) }

/* ---------- para-choque de trás ---------- */
// Barra cromada com o degrau de borracha em cima e, no meio, o rebaixo da placa.
const HEEL = { low: .420, high: .742, front: 2.452 }
const heelLine = folded([[.38, 2.600], [.420, 2.655], [.478, 2.696], [.545, 2.706], [.690, 2.710], [.742, 2.704]], .012)
const heelBow = curve([[0, 0], [.40, .006], [.60, .024], [.72, .052], [.80, .100], [.86, .170], [.92, .30]])
const heelSide = folded([[.38, .786], [.420, .808], [.478, .832], [.742, .838]], .012)
const heel = new Skin((x, y, z) => rounded(rounded(x - heelSide(y), z - heelLine(y) + heelBow(x), .050), Math.max(y - HEEL.high, HEEL.low - y), .016))
const heelFlat = around({ end: 1, straight: .60, pivot: 2.42, turn: .18 }), heelHigh = around({ end: 1, straight: .60, pivot: 2.42, turn: .18, dive: .5 })
const heelAt = (x, y) => heelLine(y) - heelBow(Math.abs(x))
const onHeel = (path, step = .014) => dense(path, step).map(([x, y]) => heel.at(heelFlat, [heelFlat.flat([x, y, heelAt(x, y)])[0], y]))
const heelSideAt = (z, y) => heel.trace("side", [[z, y], [z + 1e-4, y]], 1)[0]
const heelAround = (y, from = 0) => { const s = heelFlat.flat(heelSideAt(HEEL.front + .004, y))[0]; return dense([[heelFlat.flat([from, y, heelAt(from, y)])[0], y], [s, y]], .014).map(q => heel.at(heelFlat, q)) }
const heelEnd = (from, to) => heel.trace("side", [[HEEL.front + .004, from], [HEEL.front + .004, to]], .014)
const LIP = .728
const heelTop = heel.trace("top", [[.818, HEEL.front + .004], [.814, 2.52], [.784, 2.580], [.734, 2.628], [.640, 2.660], [.40, 2.680], [0, 2.686]], .016)
const POCKET = corners([[-.325, .7020, .014], [.325, .7020, .014], [.288, .506, .024], [-.288, .506, .024]], .02, 5), pocket = onHeel([...POCKET, POCKET[0]]).slice(0, -1)
heel.panel(car.mesh("friso"), { from: heelFlat, outline: loop(chain(heelAround(LIP), heelEnd(LIP, .432), rev(heelAround(.432)))), holes: [pocket], gap: .002, bevel: .003, depth: .020, step: .05, turn: 8, most: 7000 })
heel.panel(car.mesh("plasticoEscuro"), { from: heelHigh, outline: loop(chain(heelAround(LIP), rev(heelTop).slice(0, 0), [heelTop[0]], heelTop.slice(1))), gap: .002, bevel: .003, depth: .020, step: .06, turn: 14, fine: .012 })
heel.panel(car.mesh("plasticoEscuro"), { from: heelFlat, outline: pocket, gap: .001, bevel: .001, sink: .030, depth: -.028, step: .08, turn: 20, fine: .02 })
// Ranhuras no piso do degrau.
for (const z of [2.610, 2.632, 2.654]) car.put("preto", tube(heel.trace("top", [[-.60, z], [.60, z]], .06), .0035, 6))

/* ---------- estribo ---------- */
// Plataforma de alumínio entre as rodas, com borracha onde pisa.
const STEP = { from: f + .509, to: r - .509, out: .936, in: .800, low: .318, high: .392 }
{
  const ring2 = z => [[STEP.in, .334], [.872, STEP.low], [.922, .326], [STEP.out, .344], [STEP.out + .001, .372], [.926, STEP.high - .002], [.912, STEP.high], [STEP.in, STEP.high - .004]].map(([x, y]) => [x, y, z])
  twin("aluminio", mesh => { sweep(mesh, span(10, STEP.from, STEP.to).map(ring2)) })
  twin("plasticoEscuro", mesh => { sweep(mesh, span(10, STEP.from + .05, STEP.to - .05).map(z => [[.806, STEP.high - .006], [.906, STEP.high - .002], [.906, STEP.high + .005], [.806, STEP.high + .002]].map(([x, y]) => [x, y, z]))) })
  for (const x of [.822, .842, .862, .882]) twin("preto", () => tube([[x, STEP.high + .0045, STEP.from + .06], [x, STEP.high + .0045, STEP.to - .06]], .0042, 5))
  for (const [a, b] of [[STEP.from - .012, STEP.from + .020], [STEP.to - .020, STEP.to + .012]]) twin("plasticoEscuro", mesh => { sweep(mesh, [a, lerp(a, b, .3), lerp(a, b, .7), b].map((z, i) => ring2(z).map(([x, y]) => { const k = i % 3 ? 1.05 : .96; return [lerp(.87, x, k), lerp(.356, y, k + .04), z] }))) })
  for (const z of [-.72, .05, .76]) twin("preto", () => roundedBox([.34, .026, .050], .006, 1).place(([x, y, w]) => [.690 + x, .350 + y, z + w]))
}

/* ---------- letreiros ---------- */
// Cada letra: largura e as peças dela, com o furo depois do contorno. Altura 1.
const box = (a, b, c, d) => [[a, b], [c, b], [c, d], [a, d]]
const GLYPHS = {
  H: [1.06, [[[0, 0], [.26, 0], [.26, .39], [.80, .39], [.80, 0], [1.06, 0], [1.06, 1], [.80, 1], [.80, .62], [.26, .62], [.26, 1], [0, 1]]]],
  I: [.26, [box(0, 0, .26, 1)]],
  L: [.86, [[[0, 0], [.86, 0], [.86, .24], [.26, .24], [.26, 1], [0, 1]]]],
  A: [1.16, [[[0, 0], [.27, 0], [.35, .18], [.81, .18], [.89, 0], [1.16, 0], [.73, 1], [.43, 1]], [[.44, .38], [.58, .74], [.72, .38]]], [[[.50, 1.10], [.66, 1.10], [.86, 1.34], [.62, 1.34]]]],
  R: [1.04, [[[0, 0], [.26, 0], [.26, .30], [.50, .30], [.74, 0], [1.04, 0], [.79, .32], [1.0, .47], [1.0, .84], [.82, 1], [0, 1]], [[.26, .52], [.26, .78], [.74, .78], [.74, .52]]]],
  O: [1.14, [corners(box(0, 0, 1.14, 1), .30, 4), corners(box(.26, .24, .88, .76), .14, 3)]],
  T: [1.0, [[[.37, 0], [.63, 0], [.63, .76], [1.0, .76], [1.0, 1], [0, 1], [0, .76], [.37, .76]]]],
  C: [1.06, [[[.28, 0], [1.02, 0], [1.02, .25], [.38, .25], [.27, .36], [.27, .64], [.38, .75], [1.02, .75], [1.02, 1], [.28, 1], [0, .74], [0, .26]]]],
  3: [1.0, [[[.14, 0], [.84, 0], [1.0, .14], [1.0, .42], [.90, .51], [1.0, .60], [1.0, .86], [.84, 1], [.06, 1], [.06, .77], [.73, .77], [.73, .61], [.28, .61], [.28, .41], [.73, .41], [.73, .23], [0, .23], [0, .12]]]],
  4: [1.06, [[[.60, 0], [.86, 0], [.86, .20], [1.06, .20], [1.06, .42], [.86, .42], [.86, 1], [.56, 1], [0, .44], [0, .20], [.60, .20]], [[.60, .42], [.30, .42], [.60, .72]]]],
  X: [1.10, [[[0, 0], [.32, 0], [.55, .30], [.78, 0], [1.10, 0], [.72, .50], [1.10, 1], [.78, 1], [.55, .70], [.32, 1], [0, 1], [.38, .50]]]],
  ".": [.26, [box(0, 0, .26, .26)]], " ": [.35],
}
GLYPHS[0] = GLYPHS.O
const long = (text, size) => [...text].reduce((sum, key) => sum + (GLYPHS[key][0] + .20) * size, -.20 * size)
// `lay(u, v)` leva o desenho para a chapa e devolve [ponto, normal]. Cada letra leva uma
// saia preta de dois milímetros, para não sumir na pintura clara.
const write = (text, size, lay, coats = [["trim", .0026, .005, .0018], ["friso", .0048, .004, .0007]]) => {
  let x = 0
  for (const key of text) {
    const [wide, ...shapes] = GLYPHS[key], start = x
    for (const shape of shapes) for (const [material, rise, depth, bevel] of coats) {
      const [outline, ...holes] = shape.map(path => dense([...path, path[0]], .25).slice(0, -1).map(([a, b]) => [a * size, b * size]))
      const sheet = stamped({ outline, holes, rise: () => rise, depth, step: .02, bevel }), moved = { positions: [], normals: [], indices: sheet.indices }
      for (let i = 0; i < sheet.positions.length; i += 3) {
        const [u, v, w] = sheet.positions.slice(i, i + 3), [nu, nv, nw] = sheet.normals.slice(i, i + 3)
        const [p, n, right] = lay(start + u, v), up = cross(n, right)
        moved.positions.push(...add(p, scale(n, w))); moved.normals.push(...unit(add(add(scale(right, nu), scale(up, nv)), scale(n, nw))))
      }
      car.put(material, moved)
    }
    x += (wide + .20) * size
  }
}
// Na tampa quem lê está atrás do carro: a esquerda dele é o X negativo.
const onGate = (from, y) => (u, v) => { const p = skin.at(tail, tailIn(from + u, y + v)); return [p, skin.normal(p), [1, 0, 0]] }
write("HILARIO", .034, onGate(-.620, .872))
write("3.0", .034, onGate(.620 - long("3.0", .034), .872))
// Na porta da frente, do lado direito, a palavra corre para a frente do carro.
const onDoor = (s, from, y) => (u, v) => { const [q] = side([[from + (s > 0 ? -u : u), y + v], [from + (s > 0 ? -u : u) + 1e-4, y + v]], 1), n = skin.normal(q); return [[q[0] * s, q[1], q[2]], [n[0] * s, n[1], n[2]], [0, 0, -s]] }
for (const s of [1, -1]) write("HILARIO", .030, onDoor(s, s > 0 ? -.700 : -.700 - long("HILARIO", .030), .905))
// "4X4" adesivado na lateral da caçamba.
for (const s of [1, -1]) write("4X4", .072, onDoor(s, s > 0 ? 2.385 : 2.385 - long("4X4", .072), 1.060), [["faixa", .0008, .0010, .0002]])
badge(car, [0, .952, back(.952) + .001], 1, .052)

/* ---------- miudezas ---------- */
// Calha preta do teto, entre a cabine e a folha de cima.
twin("trim", mesh => skin.moulding(mesh, above(span(36, glassTop[0][2] + .014, ROOFEND - .006).map(z => [DRIP(z) - .007, z]), .05), [[-.004, -.010], [.0015, -.009], [.003, 0], [.0015, .009], [-.004, .010]], { up: [1, .2, 0] }))
// Maçanetas cromadas, atravessadas na concha.
cup.forEach((oval, i) => {
  const [z, y] = HANDLES[i]
  twin("pintura", mesh => skin.panel(mesh, { from: "side", outline: oval, gap: .001, bevel: 0, sink: .024, depth: -.023, step: .03 }))
  twin("friso", () => {
    const rows = span(20, -.100, .112).map(t => {
      const k = Math.min(1, Math.min(t + .100, .112 - t) / .030), p = side([[z + t, y], [z + t + 1e-4, y]], 1)[0], h = .0150 * Math.sqrt(Math.max(.10, 1 - (1 - k) ** 2)), out = .006 + .019 * smooth(k)
      return range(12, j => { const a = j / 12 * Math.PI * 2; return [p[0] + out + .0080 * Math.cos(a) * (.5 + .5 * k), p[1] + h * Math.sin(a), p[2]] })
    })
    const soup = new Soup(); soup.grid(rows, true); soup.fan([...rows[0]].reverse()); soup.fan(last(rows)); return soup
  })
})
skin.panel(car.mesh("friso"), { from: tail, outline: pullHole, gap: .001, bevel: .003, depth: .012, sink: -.004, step: .03, holes: [onTail((q => [...q, q[0]])(corners([[-.088, PULL[0] - .032], [.088, PULL[0] - .032], [.082, PULL[0] + .022], [-.082, PULL[0] + .022]], .014, 5))).slice(0, -1)] })
skin.panel(car.mesh("preto"), { from: tail, outline: onTail((q => [...q, q[0]])(corners([[-.090, PULL[0] - .034], [.090, PULL[0] - .034], [.084, PULL[0] + .024], [-.084, PULL[0] + .024]], .014, 5))).slice(0, -1), gap: .001, bevel: 0, sink: .022, depth: -.020, step: .04 })
car.put("friso", roundedBox([.150, .030, .012], .005).place(([x, y, z]) => [x, PULL[0] + .008 + y, back(PULL[0]) - .004 + z]))
car.put("preto", lathe([[.0085, 0], [.0085, .0015], [0, .0020]], 16).place(([x, y, z]) => [.048 + x, PULL[0] - .020 + y, back(PULL[0]) - .006 + z]))
// Retrovisor cromado, com o pisca na frente.
const GLASS = { at: [1.008, 1.372, -.752], size: [.114, .096, .082], root: [.800, 1.262, -.830] }
mirror(car, { ...GLASS, material: "friso", square: 3.4, thick: [.040, .034] })
twin("pisca", () => roundedBox([.110, .020, .012], .005).place(([x, y, z]) => [GLASS.at[0] + .020 + x, GLASS.at[1] - .030 + y, GLASS.at[2] - GLASS.size[2] * .985 + .55 * Math.max(0, x) ** 1.5 + z]))
const onPane = path => path.map(([x, z]) => above([[x, z], [x, z + 1e-4]], 1)[0])
wiper(car, skin, onPane, { from: [-.62, -.960], to: [-.06, -1.055], pivot: [-.12, -1.125] })
wiper(car, skin, onPane, { from: [.02, -1.055], to: [.58, -.972], pivot: [.52, -1.070] })
plate(car, "PlateFront", { at: [0, .628, chin(.628) - .010], end: -1, tilt: -.06 })
plate(car, "PlateRear", { at: [0, .604, heelLine(.604) - .020], end: 1, tilt: 0 })
for (const s of [-1, 1]) car.put("friso", roundedBox([.050, .014, .018], .005).place(p => add(p, [s * .110, .689, heelLine(.689) - .018])))

/* ---------- por baixo ---------- */
// Chassi de longarina, eixo de trás com diferencial, feixe de molas, tanque e engate. Tudo
// preto: o kit só procura lugar para a ponteira do escape debaixo do que não é.
for (const s of [-1, 1]) {
  sweep(car.mesh("preto"), [[-2.20, .470, .44], [-1.95, .450, .44], [-.9, .400, .47], [.9, .400, .47], [1.25, .520, .50], [1.85, .520, .50], [2.20, .450, .50], [2.52, .450, .50]].map(([z, y, x]) => [[-.035, -.060], [.035, -.060], [.035, .060], [-.035, .060]].map(([a, b]) => [s * x + a, y + b, z])))
  car.put("preto", tube([[s * .60, .470, .98], [s * .60, .345, 1.30], [s * .60, .318, r], [s * .60, .345, 1.82], [s * .60, .480, 2.16]], .019, 6))
  car.put("preto", tube([[s * .52, .33, r + .05], [s * .46, .62, r + .24]], .024, 10))
  // Para-barro atrás de cada roda.
  for (const [z, low] of [[f + .512, .215], [r + .530, .225]]) car.put("preto", roundedBox([.270, .250, .008], .003, 1).place(([x, y, w]) => [s * .770 + x, low + .125 + y, z + .10 * (.125 - y) * .3 + w]))
}
car.put("preto", tube([[-.68, HUB, r], [.68, HUB, r]], .046, 14))
car.put("preto", lathe([[0, -.135], [.085, -.120], [.140, -.045], [.150, 0], [.140, .045], [.095, .110], [0, .125]], 24).place(([x, y, z]) => [x + .06, HUB + y * .92, r + z]))
car.put("preto", tube([[.06, HUB + .03, r - .12], [.02, .45, .10]], .036, 12))
car.put("preto", roundedBox([.40, .17, .86], .03).place(([x, y, z]) => [-.26 + x, .395 + y, .60 + z]))
car.put("preto", tube(bend([[.30, .38, -.6], [.30, .36, .9], [.34, .50, 1.35], [.34, .50, 1.8], [.56, .41, 2.14], [.56, .395, 2.34]], .10), .027, 12))
car.put("cromado_Pipe", tube([[.56, .397, 2.30], [.56, .392, 2.42], [.56, .384, 2.520]], .030, 20))
car.put("preto_Pipe", lathe([[.0288, 0], [0, 0]], 20).place(([x, y, z]) => [.56 + x, .385 + y, 2.514 + z]))
car.points.Pipe = [.56, .384, 2.522]

/* ---------- rodas ---------- */
wheels(car, (put, size) => {
  const width = .265, bead = .220, w = seat(width)
  tyre(put, { r: size, rim: bead, width })
  put("cubo", lathe([[bead - .012, -.045], [0, -.045]], 32))
  put("freio", lathe([[.158, -.020], [.158, 0], [.090, 0], [.084, .008], [0, .008]], 40))
  put("caliper", roundedBox([.060, .165, .050], .014).place(([x, y, z]) => [x - .138 + .9 * y * y, y, z + .004]))
  put("aroLiga", barrel(bead, w - .002))
  // Seis raios duplos: uma janela larga entre um par e outro e uma fenda no meio de cada par.
  const gaps = range(12, i => {
    const a = i / 12 * Math.PI * 2, swing = ([p, q]) => [Math.cos(a) * p - Math.sin(a) * q, Math.sin(a) * p + Math.cos(a) * q]
    return (i % 2 ? corners([[.098, -.0060, .004], [.190, -.0165, .008], [.196, 0, .05], [.190, .0165, .008], [.098, .0060, .004]], .006, 4) : corners([[.090, -.0160, .010], [.184, -.0500, .014], [.201, -.036, .012], [.204, 0, .10], [.201, .036, .012], [.184, .0500, .014], [.090, .0160, .010]], .010, 4)).map(swing)
  })
  const rise = (x, y) => {
    const d = Math.hypot(x, y)
    return w - .006 - .020 * smooth((.214 - d) / .130) + .014 * smooth((.092 - d) / .020) - .014 * smooth((.040 - d) / .008)
  }
  put("aroLiga", stamped({ outline: ring(.218, 96), holes: gaps, seeds: [.212, .207, .086, .078, .070, .064, .042, .036, .030].flatMap(d => ring(d, Math.round(d * 300))), rise, depth: .030, step: .034, turn: 16, bevel: .0025 }))
  for (const p of ring(.0620, 6)) {
    put("preto", lathe([[.0130, w - .0105], [0, w - .0105]], 16).place(q => add(q, [p[0], p[1], 0])))
    put("bolt", lathe([[.0100, w - .014], [.0100, w + .002], [.007, w + .007], [0, w + .008]], 6).place(q => add(q, [p[0], p[1], 0])))
  }
  // Calota do meio, alta, com a figura da marca em relevo.
  put("aroLiga", lathe([[.043, w - .030], [.042, w + .004], [.037, w + .010], [0, w + .012]], 36))
  const { metal, dark } = emblem(BURROW, .033)
  put("friso", metal.place(([x, y, z]) => [x, y, z + w + .009])); put("serigrafia", dark.place(([x, y, z]) => [x, y, z + w + .009]))
})

/* ---------- escuro por trás ---------- */
const wells = AXLES.map(w => ({ z: w.z, y: EYE[w.z], r: ARCH + .005, deep: w === F ? .47 : .580, low: .405 }))
// Onde é caçamba não há teto: o forro para na altura do assoalho.
lining(car, skin, { from: -2.20, to: 2.46, floor: .432, inset: .034, wells, open: [{ from: nose, outline: head }, { from: nose, outline: mouth }, { from: nose, outline: intake }, { from: nose, outline: fogWell }], gone: ([x, y, z]) => (z > 1.00 && y > .845 && (y > 1.20 || x < .74)) || (z < -1.4 && y > 1.10 && x < .34) })
for (const w of wells) well(car, fender2, w)

car.tell({
  wide: .880, rim: .220, tyre: .265, hood: [-.34, 1.620, -.96], exit: [.90, .25, 1.00], covered: ["_PlateF", "_Fog"], cab: 1.05,
  surface: { defogger: [9, 10, .50, .040], seats: [.06, .84, .37, 1.560], far_window: [1.31, 1.73, -.80, .82], far_post: [.08, .74], sheet: [-2.53, 5.24] },
  optics: { split: 9, bulb: [.628, 1.036, .066], blinker_bulb: [9, 9] },
})

// Linhas que o interior e as peças da oficina também seguem.
module.exports = {
  skin, fender2, heel, car, section, screen, roof, ridge, onScreen, onCab, side, above, loop, chain, back, stern, heelLine, heelBow, wall, BED, TOP, STEP, EYE, ARCH, HEEL,
  lines: { glassSide, glassTop, glassFoot, roofLine, roofRear, cabEdge, cabFoot, cabLook: cab, shieldPane, cabPane, doorGlass, rearGlass, sail, doorTop, rearTop },
}
if (require.main === module) car.save(process.argv[2] ?? path.resolve(__dirname, "../../../generated/lab"))
