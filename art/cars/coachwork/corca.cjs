// Rolê Corça Maxi: hatch de cinco portas do fim dos anos 2000. Medidas e fotos de
// referência no README. Metros, +X à direita, +Y para cima, frente em -Z.

const path = require("node:path")
const { clamp, smooth, lerp, add, scale, unit, range, span, roundedBox, lathe, tube } = require("../hatch-v3/shapes.cjs")
const { Skin, Mesh, curve, folded, rounded, welded, view, around, dense, flow, corners, rails, arc, flipped } = require("./skin.cjs")
const { inside, apart } = require("./weave.cjs")
const { Car, sheet, lining, well, wheels, stamped, emblem, ring, seat, tyre, brake, barrel, nested, bowl, wiper, plate, mirror } = require("./details.cjs")

const WHEELS = sheet("hatch")
const AXLES = [WHEELS.front, WHEELS.rear], HUB = WHEELS.front.r
const ARCH = .342

/* ---------- volume ---------- */
const belt = curve([[-.98, .928], [-.75, .932], [.21, .972], [.31, .984], [1.1, 1.012], [1.4, 1.030], [1.75, 1.04]])
const crease = curve([[-1.95, .70], [-1.6, .765], [-1.2, .815], [-.8, .842], [.4, .868], [1.2, .900], [1.75, .90]])
const plan = curve([[-1.99, .795], [-1.6, .800], [-1.2, .806], [-.8, .806], [0, .812], [.9, .814], [1.25, .813], [1.6, .806], [1.85, .797]])
const tuck = curve([[.15, .095], [.2, .070], [.25, .050], [.3, .032], [.42, .010], [.55, 0], [.9, 0]])
const lean = folded([[-.4, 0], [0, 0], [.4, .160]], .045)
// Para-lama saltado em volta das quatro rodas, com a beirada marcada.
const flare = (y, z) => AXLES.reduce((sum, w) => {
  const d = Math.hypot(z - w.z, y - HUB)
  return sum + .017 * smooth((.408 - d) / .026) * smooth((y - .22) / .10)
}, 0)
// A porta tem um degrau macio embaixo do friso e outro perto da soleira.
const doorBand = z => smooth((z + .80) / .10) * smooth((.86 - z) / .12)
const RUB = z => lerp(.604, .630, (z + .78) / 1.6)
const swage = (y, z) => {
  const low = lerp(.420, .478, (z + .75) / 1.62), high = RUB(z) + .030
  return doorBand(z) * (.0055 * smooth((low - y) / .012) * smooth((y - low + .10) / .1) + .006 * smooth((high - y) / .012) * smooth((y - high + .13) / .09))
}
const flank = (y, z) => plan(z) - tuck(y) - lean(y - crease(z)) + flare(y, z) - swage(y, z)

const spine = curve([[-1.99, .56], [-1.955, .620], [-1.925, .690], [-1.895, .735], [-1.85, .768], [-1.74, .812], [-1.58, .860], [-1.43, .893], [-1.24, .930], [-1.06, .962], [-.93, 1.0], [-.8, 1.03]])
const droop = curve([[-1.97, .02], [-1.7, .046], [-1.3, .058], [-.9, .070]])
const ribAt = z => lerp(.40, .625, (z + 1.88) / .92)
const hood = (x, z) => spine(z) - droop(z) * (x / .72) ** 2.4 + .009 * smooth((ribAt(z) - x) / .05) * smooth((-z - .86) / .12)
const top = (x, z) => lerp(hood(x, z), belt(z), smooth((z + .93) / .13))

const bow = curve([[0, 0], [.2, .005], [.4, .025], [.5, .047], [.6, .086], [.68, .147], [.725, .222], [.76, .34], [.79, .52], [.82, .80]])
const face = curve([[.15, -1.80], [.2, -1.89], [.235, -1.940], [.27, -1.966], [.34, -1.978], [.45, -1.986], [.52, -1.990], [.555, -1.996], [.580, -1.992], [.600, -1.975], [.612, -1.957], [.66, -1.930], [.705, -1.914], [.74, -1.886], [.77, -1.846], [.80, -1.78], [.86, -1.60], [1.1, -1.05]])
const stern = curve([[0, 0], [.2, .004], [.4, .020], [.5, .036], [.6, .063], [.683, .117], [.74, .20], [.79, .40], [.83, .62]])
const back = curve([[.15, 1.64], [.2, 1.68], [.25, 1.715], [.30, 1.752], [.36, 1.780], [.45, 1.793], [.53, 1.797], [.57, 1.797], [.597, 1.788], [.615, 1.772], [.64, 1.766], [.72, 1.766], [.80, 1.764], [.86, 1.754], [.916, 1.738], [1.0, 1.694], [1.1, 1.630], [1.2, 1.554], [1.3, 1.460], [1.36, 1.394], [1.42, 1.318], [1.5, 1.20]])

const sill = curve([[-1.0, .690], [-.8, .706], [-.6, .728], [-.3, .744], [0, .748], [1, .746], [1.3, .735], [1.6, .708], [1.75, .69]])
const rail = curve([[-.7, .565], [-.35, .582], [0, .600], [.9, .600], [1.25, .585], [1.45, .565]])
const cabinSide = (y, z) => {
  const f = (y - .92) / .41
  return lerp(sill(z), rail(z), f) + .015 * Math.sin(Math.PI * clamp(f))
}
const ridge = curve([[-.8, 1.10], [-.5, 1.297], [-.36, 1.358], [-.18, 1.401], [-.02, 1.418], [.29, 1.431], [.60, 1.430], [.914, 1.418], [1.227, 1.400], [1.40, 1.385]])
const roof = (x, z) => ridge(z) - .026 * (x / .58) ** 2.6
const screen = (x, y) => -1.045 + (y - .97) * 1.70 + lerp(.105, .085, clamp((y - .97) / .38)) * (x / .66) ** 2.2 - .020 * Math.sin(Math.PI * clamp((y - .97) / .39))

// O para-choque da frente recua entre a régua e o lábio de baixo; o de trás, na placa.
const RULE = { high: .530, low: .264 }
const dish = corners([[-.300, .548], [.300, .548], [.272, .388], [-.272, .388]], .02)
const into = (outline, x, y, soft) => {
  const far = apart([x, y], outline)
  return smooth(.5 + (inside([outline], [x, y]) ? far : -far) / soft)
}
const noseDent = y => .010 * smooth((RULE.high - y) / .014 + .5) * smooth((y - RULE.low) / .014 + .5)
const tailDent = (x, y) => y < .37 || y > .57 ? 0 : .016 * into(dish, x, y, .016)
// Linha que separa a faixa de cima do para-choque de trás.
const STEP = .545
const lip = (x, y) => .007 * smooth((STEP - y) / .014) * smooth((y - STEP + .16) / .14)

const body = (x, y, z) => {
  const stand = rounded(x - flank(y, z), y - top(x, z), .055)
  const ends = Math.max(z < -1 ? face(y) + bow(x) + noseDent(y) - z : -1, z > 1 ? z - back(y) + stern(x) + tailDent(x, y) + lip(x, y) : -1)
  return rounded(rounded(stand, ends, .032), .2 - y, .02)
}
const cabin = (x, y, z) => {
  const across = rounded(x - cabinSide(y, z), y - roof(x, z), .055)
  const ends = Math.max(screen(x, y) - z, z - back(y) + stern(x))
  return rounded(rounded(across, ends, .035), .78 - y, .02)
}
const skin = new Skin((x, y, z) => welded(body(x, y, z), cabin(x, y, z), .035))

const car = new Car("corca", WHEELS)

/* ---------- linhas de corte ---------- */
const nose = around({ end: -1, straight: .42, pivot: -1.45, turn: .38 })
const tail = around({ end: 1, straight: .45, pivot: 1.28, turn: .38 })
const BONNET = view([0, -.8, .62]), CORNER = view([-.62, -.40, -.70])
const side = (points, step) => skin.trace("side", points, step)
const above = (points, step) => skin.trace("top", points, step)
const ahead = points => points.map(([x, y]) => [x, y, face(y) + bow(Math.abs(x))])
const behind = points => points.map(([x, y]) => [x, y, back(y) - stern(Math.abs(x))])
const onNose = (points, step = .012) => skin.drape(nose, ahead(dense(points, step)))
const onTail = (points, step = .012) => skin.drape(tail, behind(dense(points, step)))
const rev = points => [...points].reverse()
// Emenda linhas que se tocam sem repetir o ponto comum.
const chain = (...all) => all.flat().filter((p, i, list) => !i || Math.hypot(...p.map((v, k) => v - list[i - 1][k])) > 2e-4)
// Do meio para o lado e o espelho, numa volta só.
const loop = points => [...points, ...rev(flipped(points))].filter((p, i, all) => {
  const q = all[(i + 1) % all.length]
  return Math.hypot(p[0] - q[0], p[1] - q[1], p[2] - q[2]) > 1e-5
})

// Farol: ponta fina ao lado da grade, costas redondas e canto vivo no para-lama.
const LAMP = { tip: [.418, .616], end: [.722, .770], heel: [.745, .622] }
const lampTop = onNose(flow([LAMP.tip, [.448, .672], [.490, .722], [.545, .757], [.610, .775], [.670, .777], LAMP.end]))
const lampOuter = onNose([LAMP.end, [.736, .70], LAMP.heel])
const lampFoot = onNose([LAMP.tip, [.58, .617], LAMP.heel])
const lipFront = onNose(flow([[0, .597], [.25, .598], [.36, .604], LAMP.tip]))
const corner = lampTop[lampTop.length - 1], heel = [.676, -.945]
const hoodSeam = above(flow([[corner[0], corner[2]], [.706, -1.44], [.706, -1.25], [.696, -1.08], heel]))
const hoodRear = above(flow([heel, [.55, -.985], [.30, -1.040], [0, -1.060]]))

// Canaleta do teto. As portas param antes dela.
const DRIP = .520
const brim = curve(span(30, -.5, 1.2).map(z => [z, above([[.566, z], [.566, z + 1e-4]], 1)[0][1]]))
const under = (points, less = 0) => points.map(([z, y]) => [z, z > -.5 ? Math.min(y, brim(z) - less) : y])

const FOOT = .318
const shut = side(flow([[-.768, .934], [-.800, .86], [-.820, .74], [-.824, .60], [-.812, .44], [-.797, FOOT]]))
// Sobe até encostar na canaleta e para ali, sem correr por ela.
const climb = points => {
  const line = flow(points, .012), i = line.findIndex(([z, y]) => y > brim(z))
  const [a, b] = [line[i - 1], line[i]], over = ([z, y]) => y - brim(z), t = -over(a) / (over(b) - over(a))
  return [...line.slice(0, i), [lerp(a[0], b[0], t), lerp(a[1], b[1], t)]]
}
const seamFlat = climb([[.248, FOOT], [.236, .47], [.222, .66], [.226, .88], [.246, 1.05], [.284, 1.25], [.312, 1.42]])
const rearFlat = climb([[.842, FOOT], [.846, .40], [.880, .505], [.950, .592], [1.06, .672], [1.130, .745], [1.155, .84], [1.140, .94], [1.098, 1.06], [1.036, 1.20], [.968, 1.32], [.915, 1.42]])
const meet = seamFlat[seamFlat.length - 1], far = rearFlat[rearFlat.length - 1]
const pillar = side(seamFlat)
const footFront = side([[-.797, FOOT], [.248, FOOT]])
const roofFront = side(under(flow([meet, [.13, 1.42], [-.05, 1.40], [-.17, 1.368], [-.33, 1.300], [-.55, 1.150], [-.70, 1.022], [-.768, .934]])))
const footRear = side([[.248, FOOT], [.842, FOOT]])
const shutRear = side(rearFlat)
const roofRearDoor = side(under(dense([far, meet], .02).map(([z]) => [z, 2])))

const archFront = side(arc(WHEELS.front.z, HUB, ARCH, -10.5, 128, 60))
const archRear = side(arc(WHEELS.rear.z, HUB, ARCH, 48, 190.5, 60))
const flat = p => [p[2], p[1]], last = list => list[list.length - 1]
const chinSeam = side(flow([flat(last(archFront)), [-1.492, .592], [-1.545, .612], [-1.61, .620], flat(last(lampFoot))]))
const sillFront = side([[-.797, FOOT], [-.797, .230], flat(archFront[0])])
const sillRear = side([[-.797, FOOT], [-.797, .230], flat(last(archRear))])

/* ---------- vidros da frente e de trás ---------- */
const onScreen = points => skin.drape("screen", dense(points, .012).map(([x, y]) => [x, y, screen(Math.abs(x), y)]))
const glassSide = onScreen(flow([[.652, 1.002], [.630, 1.09], [.597, 1.20], [.560, 1.29], [.538, 1.334]]))
const glassTop = onScreen(flow([[.538, 1.334], [.46, 1.347], [.2, 1.360], [0, 1.363]]))
const glassFoot = onScreen(flow([[0, .998], [.35, .998], [.652, 1.002]]))
const hinge = glassSide[0]
const cowlEnd = above([heel, [hinge[0] + .002, hinge[2]]])
// Emenda da coluna com o para-lama, do canto da porta ao pé do para-brisa.
const root = skin.drape("shoulder", dense([shut[0], hinge], .012))

const LID = 1.243
const drip = above([[DRIP, glassTop[0][2] + .012], [.516, .2], [.506, .8], [.497, LID]], .02)
const onLid = points => skin.drape("hatch", behind(points))
// A tampa encosta na lanterna, que sobe pela coluna até o teto.
const lidEdge = onLid(flow([[.500, 1.372], [.514, 1.31], [.536, 1.20], [.560, 1.08], [.580, .96], [.586, .915]]))
const lidShoulder = skin.drape("top", dense([last(drip), lidEdge[0]], .012))
const lidLow = onTail([[.586, .915], [.586, .622]])
const lidFoot = onTail([[0, .620], [.586, .622]])
const roofRear = above([[.497, LID], [.3, LID + .008], [0, LID + .012]])

const lampTopRear = skin.drape(CORNER, flow([[.500, 1.372, 1.33], [.530, 1.372, 1.292], [.556, 1.352, 1.274]]))
const lampSide = skin.drape(CORNER, flow([[.556, 1.352, 1.274], [.594, 1.27, 1.315], [.630, 1.17, 1.385], [.664, 1.06, 1.49], [.676, .985, 1.585], [.662, .940, 1.655], [.625, .918, 1.692], [.586, .915, 1.71]]))
const lampInner = skin.drape(CORNER, lidEdge)

// Para-choque de trás: sobe ao lado da tampa e segue até a caixa de roda.
const RISE = .702
const notch = onTail([[.586, .622], [.586, RISE]]), rise = onTail([[.586, RISE], [.586, .915]])
const shelf = onTail([[.586, RISE], [.70, RISE], [.752, RISE - .001]])
const skirt = side(flow([flat(last(shelf)), [1.512, .693], [1.490, .672], [1.480, .630], flat(archRear[0])]))

/* ---------- vincos ---------- */
const flares = AXLES.map(w => skin.trace("side", rails(arc(w.z, HUB, .395, 14, 166, 64), [-.014, -.007, 0, .007, .014]), 1))
const swages = [skin.trace("side", rails([[-.74, .421], [.82, .476]], [-.010, -.004, .002, .008]), 1), skin.trace("side", rails([[-.74, RUB(-.74) + .03], [.82, RUB(.82) + .03]], [-.010, -.004, .002, .008]), 1)].flat()
const beltLine = skin.trace("side", rails(range(40, i => [lerp(-.8, 1.5, i / 39), crease(lerp(-.8, 1.5, i / 39))]), [-.04, 0, .04], .03), 1)
const dipLine = [[RULE.high, .775], [RULE.low, .725]].flatMap(([y, x]) => onNose(rails([[-x, y], [x, y]], [-.008, -.0035, .0015, .007], .014), 1))
const ledge = onNose(rails([[-.74, .565], [.74, .565]], [-.012, 0, .012, .022, .032], .025), 1)
const dishLine = onTail(rails(dish, [-.008, -.003, .002, .007], .014, true), 1)
const lipLine = onTail(rails([[-.76, STEP], [.76, STEP]], [-.004, .001, .007, .013, .018], .014), 1)
const ribs = [1, -1].flatMap(s => rails(range(24, i => { const z = lerp(-1.84, -1.02, i / 23); return [ribAt(z) * s, z] }), [-.026, -.012, 0, .012, .026], .03)).map(([x, z]) => skin.drape(BONNET, [[x, spine(z), z]])[0])

/* ---------- chapa ---------- */
const PAINT = { gap: .0045, bevel: .0028, depth: .014 }
const paint = car.mesh("pintura")

// Capô: leva a grade com ele e desce até o para-choque.
const mouth = skin.drape(BONNET, ahead(dense(corners([[-.392, .737, .012], [.392, .737, .012], [.350, .634, .045], [.20, .622, .1], [-.20, .622, .1], [-.350, .634, .045]]), .012)))
skin.panel(paint, { ...PAINT, from: BONNET, outline: loop(chain(lipFront, lampTop, hoodSeam, hoodRear)), holes: [mouth], step: .06, seeds: ribs, most: 9000 })
const fender = chain(lampOuter, rev(chinSeam), rev(archFront), rev(sillFront), rev(shut), root, rev(cowlEnd), rev(hoodSeam)).slice(0, -1)
car.pair("pintura", mesh => skin.panel(mesh, { ...PAINT, from: "shoulder", outline: fender, seeds: flares[0] }))

// Portas: moldura do vidro e copo da maçaneta são recortes.
const opened = (points, less = .026) => side(under(dense(corners(points, .02), .014), less))
const windowFront = opened([[-.742, .922, .012], [.206, .966, .012], [.262, 1.385, .012], [.13, 1.385, .1], [-.11, 1.356, .1], [-.31, 1.288, .1], [-.56, 1.124, .1]])
const paneFront = opened([[-.545, .952, .01], [.178, .988, .02], [.232, 1.352, .035], [.12, 1.356, .08], [-.10, 1.328, .08], [-.29, 1.264, .08], [-.50, 1.124, .03]], .052)
const windowRear = opened([[.302, .974, .012], [1.066, 1.008, .03], [1.016, 1.16, .2], [.950, 1.285, .1], [.892, 1.385, .04], [.352, 1.385, .012]])
const paneRear = opened([[.336, 1.000, .015], [1.028, 1.030, .02], [.982, 1.155, .15], [.920, 1.275, .08], [.872, 1.352, .03], [.384, 1.352, .035]], .052)
const sail = side(dense(corners([[-.716, .934, .01], [-.558, .942, .008], [-.514, 1.112, .012]], .01), .014))
const grip = (z, y) => side(ring(1, 44).map(([a, b]) => [z + a * .076, y + b * .044]), 1)
const CUPS = [[.066, .818], [.950, .842]], cups = CUPS.map(([z, y]) => grip(z, y))
const doors = [
  { outline: chain(shut, footFront, pillar, roofFront).slice(0, -1), holes: [windowFront, cups[0]] },
  { outline: chain(rev(pillar), footRear, shutRear, roofRearDoor).slice(0, -1), holes: [windowRear, cups[1]] },
]
for (const own of doors) car.pair("pintura", mesh => skin.panel(mesh, { ...PAINT, from: "roofside", ...own, most: 9000, seeds: [...swages, ...beltLine, ...flares[1]] }))

// Lateral inteira: coluna da frente, beirada do teto, traseira e soleira.
const quarter = side(dense(corners([[1.142, 1.012, .02], [1.392, 1.026, .03], [1.340, 1.125, .1], [1.232, 1.240, .1], [1.115, 1.335, .05], [.998, 1.345, .025]]), .014))
const paneQuarter = side(dense(corners([[1.166, 1.032, .015], [1.362, 1.043, .02], [1.318, 1.122, .08], [1.216, 1.228, .08], [1.106, 1.316, .04], [1.022, 1.324, .02]]), .014))
const flap = side(ring(.074, 40, [1.316, .862]))
const frame = chain(glassSide, drip, lidShoulder, lampTopRear, lampSide, rev(rise), shelf, skirt, archRear, rev(sillRear), footFront, footRear, shutRear, roofRearDoor, roofFront, root).slice(0, -1)
const shell = holes => skin.panel(new Mesh(), { ...PAINT, from: "roofside", outline: frame, holes, most: 9000, seeds: [...flares[1], ...beltLine] })
car.put("pintura", shell([quarter, flap])).put("pintura", shell([quarter]).mirrored())
skin.panel(paint, { ...PAINT, from: "side", outline: flap, gap: .004 })

const seamTop = last(glassTop)[2]
skin.panel(paint, { ...PAINT, from: "top", outline: loop(chain(above([[0, seamTop + .006], [.3, seamTop + .012], [DRIP - .012, glassTop[0][2] + .012]]), above([[DRIP - .012, glassTop[0][2] + .012], [.504, .2], [.494, .8], [.485, LID - .002]], .02), rev(roofRear).slice(0, 0), above([[.485, LID - .002], [.3, LID + .006], [0, LID + .010]]))), step: .07 })

// Tampa em três: a aba do teto, o vidro de lanterna a lanterna e a chapa.
const GLASS = { top: 1.346, foot: .922 }
const cutAt = (points, y) => {
  const i = points.findIndex((p, k) => k + 1 < points.length && p[1] >= y && points[k + 1][1] < y)
  const [p, q] = [points[i], points[i + 1]], t = (p[1] - y) / (p[1] - q[1])
  return { at: p.map((v, k) => lerp(v, q[k], t)), before: points.slice(0, i + 1), after: points.slice(i + 1) }
}
const upper = cutAt(lidEdge, GLASS.top), lower = cutAt(upper.after, GLASS.foot)
const glassHead = onLid(dense([[0, GLASS.top + .012], [.3, GLASS.top + .009], [upper.at[0], GLASS.top]], .014).slice(0, -1))
const glassHem = onLid(dense([[0, GLASS.foot - .006], [.3, GLASS.foot - .004], [lower.at[0], GLASS.foot]], .014).slice(0, -1))
skin.panel(paint, { ...PAINT, from: "hatch", outline: loop(chain(rev(roofRear), lidShoulder, upper.before, [upper.at], rev(glassHead))), step: .05 })
const HANDLE = [0, .735]
const scoop = onTail(corners([[-.058, .705, .012], [.058, .705, .012], [.060, .742, .05], [.030, .790, .03], [-.030, .790, .03], [-.060, .742, .05]]).map(p => p), .008)
skin.panel(paint, { ...PAINT, from: "hatch", outline: loop(chain(glassHem, [lower.at], lower.after, lidLow, rev(lidFoot))), holes: [scoop], step: .05 })
const rearRing = loop(chain(glassHead, [upper.at], lower.before, [lower.at], rev(glassHem)))
const lidPane = onLid(dense(corners([[-.462, 1.318], [.462, 1.318], [.528, .985], [.50, .962, .03], [-.50, .962, .03], [-.528, .985]], .03), .014))

/* ---------- para-choques ---------- */
const chin = onNose([[0, .232], [.45, .232], [.70, .236]])
const cos = a => Math.cos(a * Math.PI / 180)
const chinSide = side([[last(chin)[2], .236], [WHEELS.front.z - ARCH * cos(9.4), .236]])
const archTip = side(arc(WHEELS.front.z, HUB, ARCH, 189.4, 128, 26))
const intake = onNose(corners([[-.448, .424, .01], [.448, .424, .01], [.420, .305, .02], [-.420, .305, .02]]))
const pocket = onNose(corners([[.488, .420, .010], [.728, .426, .012], [.700, .350, .06], [.640, .306, .04], [.480, .302, .012]]))
const topFront = chain(lipFront, lampFoot, rev(chinSeam))
skin.panel(paint, { ...PAINT, from: nose, outline: loop(chain(topFront, rev(archTip), rev(chinSide), rev(chin))), holes: [intake, pocket, flipped(pocket)], most: 11000, seeds: [...dipLine, ...ledge] })
// Nicho do farol de milha: fundo pintado, com um corte preto que afina para fora.
const FOG = [.556, .363]
car.pair("pintura", mesh => skin.panel(mesh, { from: nose, outline: pocket, holes: [onNose(ring(.042, 30, FOG))], gap: .001, bevel: 0, sink: .018, depth: -.017, step: .04 }))
const slit = onNose(corners([[.684, .416, .004], [.722, .420, .004], [.696, .352, .03], [.660, .322, .004], [.676, .366, .03]]))
car.pair("preto", mesh => skin.panel(mesh, { from: nose, outline: slit, gap: 0, bevel: 0, sink: .0165, depth: 0, wall: false, step: .02 }))

const tub = onTail([[0, .318], [.5, .318], [.70, .322]])
const archHeel = side(arc(WHEELS.rear.z, HUB, ARCH, 48, 5.2, 28))
const tubSide = side([[last(tub)[2], .322], [last(archHeel)[2], .322]])
const reflector = onTail(corners([[.598, .604, .006], [.742, .606, .006], [.728, .562, .010], [.610, .558, .006]]))
skin.panel(paint, { ...PAINT, from: tail, outline: loop(chain(lidFoot, notch, shelf, skirt, archHeel, rev(tubSide), rev(tub))), holes: [reflector, flipped(reflector)], most: 10000, seeds: [...dishLine, ...lipLine] })
car.pair("refletor", mesh => skin.panel(mesh, { from: tail, outline: reflector, gap: .002, bevel: .0015, depth: .012, sink: .001, step: .03 }))
// Saia preta que fecha por baixo.
car.put("preto", roundedBox([1.28, .10, .03], .012).place(([x, y, z]) => [x, .286 + y, 1.700 + z - .10 * (x / .64) ** 2]))

/* ---------- vidros ---------- */
const PANE = { gap: 0, bevel: 0, wall: false }
const RIM = { gap: .002, bevel: .001, depth: .010 }
const shield = loop(chain(rev(glassTop), rev(glassSide), rev(glassFoot)))
const shieldPane = onScreen(corners([[-.500, 1.312], [.500, 1.312], [.572, 1.19], [.612, 1.034], [-.612, 1.034], [-.572, 1.19]], .03))
skin.panel(car.mesh("serigrafia"), { ...RIM, from: "screen", outline: shield, holes: [shieldPane], sink: .004 })
skin.panel(car.mesh("vidroEscuro"), { ...PANE, from: "screen", outline: shieldPane, sink: .0045 })
skin.panel(car.mesh("serigrafia"), { ...RIM, from: "hatch", outline: rearRing, holes: [lidPane], gap: .003, sink: .001 })
skin.panel(car.mesh("vidroEscuro"), { ...PANE, from: "hatch", outline: lidPane, sink: .0015 })
car.pair("serigrafia", mesh => skin.panel(mesh, { ...RIM, from: "side", outline: quarter, holes: [paneQuarter], sink: .003 }))
car.pair("trim", mesh => skin.panel(mesh, { ...RIM, from: "side", outline: windowFront, holes: [paneFront, sail], depth: .012, sink: .003 }))
car.pair("trim", mesh => skin.panel(mesh, { ...RIM, from: "side", outline: windowRear, holes: [paneRear], depth: .012, sink: .003 }))
for (const [pane, sink] of [[paneFront, .006], [paneRear, .006], [paneQuarter, .0035]]) car.pair("vidroEscuro", mesh => skin.panel(mesh, { ...PANE, from: "side", outline: pane, sink }))
car.pair("preto", mesh => skin.panel(mesh, { from: "side", outline: sail, gap: .001, bevel: .001, depth: .006, sink: 0 }))
// Coluna entre as portas em preto, do vidro até a fresta.
const seamAt = curve(seamFlat.map(([z, y]) => [y, z]))
const HIGH = brim(.30) - .024, LOW = .984
const post = (glass, end) => side(dense([
  ...range(15, i => { const y = lerp(LOW, HIGH, i / 14); return [seamAt(y) + end * .0042, y] }),
  ...range(15, i => { const y = lerp(HIGH, LOW, i / 14); return [glass(y), y] }),
].concat([[seamAt(LOW) + end * .0042, LOW]]), .014).slice(0, -1))
const sash = [post(y => lerp(.2015, .2555, (y - .966) / .419), -1), post(y => lerp(.3065, .3565, (y - .974) / .411), 1)]
for (const outline of sash) car.pair("trim", mesh => skin.panel(mesh, { from: "side", outline, gap: 0, bevel: .0004, depth: .0016, sink: -.0009, step: .04 }))

const grate = loop(chain(rev(hoodRear), cowlEnd, rev(glassFoot)))
skin.panel(car.mesh("preto"), { from: "top", outline: grate, gap: .003, bevel: .001, depth: .01, sink: .006 })

/* ---------- faróis e lanternas ---------- */
const lamp = chain(lampTop, lampOuter, rev(lampFoot)).slice(0, -1)
car.pair("cromado", mesh => skin.panel(mesh, { from: nose, outline: lamp, gap: .008, bevel: 0, sink: .104, depth: -.101, step: .05 }))
car.pair("lens", mesh => skin.panel(mesh, { from: nose, outline: lamp, gap: .005, bevel: .002, depth: .006, sink: .001 }))
const lampMiddle = scale(lamp.reduce(add), 1 / lamp.length)
const seal = (points, middle) => mesh => skin.moulding(mesh, points, [[-.006, .003], [.0008, .003], [.0008, .0080], [-.006, .0080]], { closed: true, up: p => add(middle, scale(p, -1)) })
car.pair("preto", seal(lamp, lampMiddle))
// Farol alto e baixo num refletor largo, e a lâmpada laranja da seta no canto.
const eyes = [
  nested(skin, nose, { at: [.576, .690, -1.812], way: [.22, .10, -1], size: [.074, .058], deep: .055, square: 2.6 }),
  nested(skin, nose, { at: [.694, .690, -1.672], way: [.75, .10, -1], size: [.036, .054], deep: .040, square: 3, bulb: .62, lit: "pisca" }),
]
for (const s of [1, -1]) for (const eye of eyes) bowl(car, s, eye)

for (const s of [1, -1]) {
  const at = [...FOG, face(FOG[1]) + bow(FOG[0]) + .012], place = ([x, y, z]) => [s * (at[0] + x), at[1] + y, at[2] - z]
  car.put("preto", lathe([[.036, -.03], [.045, -.030], [.045, .004], [.040, .006], [.036, .002]], 36).place(place))
  bowl(car, s, { at: [at[0], at[1], at[2] - .001], way: [0, 0, -1], size: [.036, .036], deep: .024, bulb: .2 })
  car.put("lens", lathe([[.037, .001], [.030, .006], [0, .009]], 32).place(place))
}

// Lanterna alta na coluna: fumê em cima, vermelha no meio e clara embaixo.
const lens = chain(lampTopRear, lampSide, rev(lampInner)).slice(0, -1)
const crossing = (points, y) => cutAt(points[0][1] > last(points)[1] ? points : rev(points), y).at
const outerLine = chain(lampTopRear, lampSide), innerLine = lampInner
const band = (high, low) => {
  const between = points => points.filter(p => p[1] < high - .001 && p[1] > low + .001)
  const ends = points => [high < 1.36 ? [crossing(points, high)] : [], low > .92 ? [crossing(points, low)] : []]
  const [a0, a1] = ends(innerLine), [b0, b1] = ends(outerLine)
  const one = [...a0, ...between(innerLine), ...a1], two = [...b0, ...between(outerLine), ...b1]
  const line = (a, b) => skin.drape(CORNER, dense([a, b], .012)).slice(1, -1)
  return chain(one, line(last(one), last(two)), rev(two), line(two[0], one[0]))
}
// Fundo preto inteiro; as lentes ficam um pouco menores, e ele faz a moldura.
car.pair("serigrafia", mesh => skin.panel(mesh, { from: CORNER, outline: lens, gap: .003, bevel: .0014, depth: .012, sink: .0028, step: .03 }))
for (const [name, high, low] of [["pisca", 1.40, 1.292], ["lanterna", 1.292, 1.196], ["brake", 1.196, 1.098], ["lanternaBranca", 1.098, .90]]) {
  car.pair(name, mesh => skin.panel(mesh, { from: CORNER, outline: band(high, low), gap: .012, bevel: .0014, depth: .004, sink: .0008, step: .03 }))
}

/* ---------- grade, tomada de ar e emblema ---------- */
skin.panel(car.mesh("preto"), { from: BONNET, outline: mouth, gap: .001, bevel: 0, sink: .040, depth: -.039 })
skin.panel(car.mesh("preto"), { from: nose, outline: intake, gap: .001, bevel: 0, sink: .050, depth: -.048 })
const rib = (points, r, sink, material = "preto") => car.put(material, tube(skin.drape(BONNET, ahead(dense(points, .03))).map(p => add(p, scale(skin.normal(p), -sink))), r, 8))
// Barra clara que atravessa a grade e abraça o emblema.
const barTop = skin.drape(BONNET, ahead(dense(corners([[-.378, .724, .006], [.378, .724, .006], [.372, .692, .006], [-.372, .692, .006]]), .012)))
skin.panel(car.mesh("friso"), { from: BONNET, outline: barTop, gap: .001, bevel: .003, depth: .012, sink: .004, step: .05 })
for (const [y, half] of [[.676, .366], [.660, .360], [.644, .350]]) rib([[-half, y], [half, y]], .0052, .010)
// Colmeia da entrada de baixo.
const mesh = (a, b) => car.put("preto", tube(skin.drape(nose, ahead([a, b])).map(p => add(p, scale(skin.normal(p), -.020))), .0032, 5))
for (let i = -13; i <= 13; i++) for (const lean2 of [1, -1]) {
  const x = i * .034, low = [x - .030 * lean2, .310], high = [x + .030 * lean2, .420]
  if (Math.abs(low[0]) < .425 && Math.abs(high[0]) < .445) mesh(low, high)
}
// Emblema da Rolê: um aro com a seta dentro.
const ARROW = [[0, .62], [.52, -.5], [0, -.2], [-.52, -.5]]
const badge = (at, tilt, end, r) => {
  const c = Math.cos(tilt), s = Math.sin(tilt), { metal, dark } = emblem(ARROW, r)
  const place = ([x, y, z]) => [at[0] + x * end, at[1] + y * c + z * s, at[2] + end * (z * c - y * s)]
  car.put("friso", metal.place(place)); car.put("serigrafia", dark.place(place))
}
badge([0, .690, face(.690) - .006], .30, -1, .049)
badge([0, .846, back(.846) + .003], .16, 1, .036)

/* ---------- miudezas ---------- */
// Trinco da tampa: meia-lua preta com a fechadura.
skin.panel(car.mesh("preto"), { from: "rear", outline: scoop, gap: .001, bevel: 0, sink: .020, depth: -.019, step: .02 })
car.put("friso", lathe([[.009, -.004], [.009, .003], [.007, .005], [0, .004]], 18).place(([x, y, z]) => [HANDLE[0] + x, HANDLE[1] + .026 + y, back(.76) - .014 + z]))
cups.forEach((cup, i) => {
  const [z, y] = CUPS[i]
  car.pair("preto", own => skin.panel(own, { from: "side", outline: cup, gap: .001, bevel: 0, sink: .018, depth: -.017, step: .03 }))
  car.pair("preto", own => skin.moulding(own, cup, [[-.004, -.003], [.003, -.002], [.004, .003], [-.004, .005]], { closed: true, up: p => [0, y - p[1], z - p[2]] }))
  car.pair("preto", () => {
    const p = skin.trace("side", [[z, y + .010], [z + .001, y + .010]], 1)[0]
    return roundedBox([.013, .036, .118], .006).place(([a, b, c]) => [p[0] - .002 + a - 8 * c * c * .1, p[1] + b, p[2] + c])
  })
})
// Friso de borracha, um pedaço em cada porta. A viatura tira, por causa da faixa.
const STRIP = [[-.003, -.017], [.006, -.016], [.0085, -.012], [.0085, .012], [.006, .016], [-.003, .017]]
for (const [a, b] of [[-.786, .214], [.236, .842]]) car.pair("preto_Strip", own => skin.moulding(own, side([[a, RUB(a)], [b, RUB(b)]], .04), STRIP))
car.pair("preto", own => skin.moulding(own, drip, [[-.004, -.007], [.004, -.006], [.005, 0], [.004, .006], [-.004, .007]], { up: [1, 0, 0] }))
mirror(car, { at: [.892, .998, -.560], size: [.096, .064, .056], root: [.735, .955, -.60] })
const lay = points => points.map(([x, z]) => skin.trace("top", [[x, z], [x, z + 1e-4]], 1)[0])
wiper(car, skin, lay, { from: [-.58, -.875], to: [-.06, -.965], pivot: [-.02, -1.012] })
wiper(car, skin, lay, { from: [.0, -.962], to: [.50, -.905], pivot: [.44, -.965] })
wiper(car, skin, points => skin.drape("hatch", behind(points)), { from: [-.37, .990], to: [-.02, .972], pivot: [.01, .945] })
const mast = lay([[0, -.16]])[0]
car.put("preto", tube([add(mast, [0, -.005, 0]), add(mast, [0, .022, .018])], t => lerp(.017, .007, t), 12))
car.put("preto", tube([add(mast, [0, .016, .013]), add(mast, [0, .245, .30])], t => lerp(.004, .003, t), 6))
plate(car, "PlateFront", { at: [0, .453, face(.453) + .002], end: -1 })
plate(car, "PlateRear", { at: [0, .468, back(.468) - .018], end: 1 })
car.put("cromado_Pipe", tube([[-.42, .285, 1.42], [-.42, .280, 1.60], [-.42, .270, 1.775]], .022, 16))
car.points.Pipe = [-.42, .270, 1.775]

/* ---------- rodas ---------- */
wheels(car, (put, r) => {
  const width = .175, rim = .184, w = seat(width)
  tyre(put, { r, rim, width })
  brake(put, { rim })
  put("aroLiga", barrel(rim, w - .002))
  // Liga leve de cinco raios largos.
  const windows = range(5, i => {
    const a = (i + .5) / 5 * Math.PI * 2, at = (d, t) => [d * Math.cos(a + t), d * Math.sin(a + t)]
    const outline = [at(.082, -.30), at(.098, -.36), at(.160, -.44), at(.164, -.30), at(.166, 0), at(.164, .30), at(.160, .44), at(.098, .36), at(.082, .30), at(.076, 0)]
    return dense(corners(outline, .012, 4), .007, true)
  })
  const nuts = range(4, i => ring(.0125, 14, [.050 * Math.cos((i + .5) * Math.PI / 2), .050 * Math.sin((i + .5) * Math.PI / 2)]))
  const rise = (x, y) => {
    const d = Math.hypot(x, y)
    return w - .016 + .010 * smooth((d - .150) / .020) + .010 * smooth((.150 - d) / .08) - .006 * smooth((.072 - d) / .008) + .006 * smooth((.028 - d) / .004)
  }
  put("aroLiga", stamped({ outline: ring(.182, 72), holes: [...windows, ...nuts], seeds: [.176, .170, .072, .067, .030, .025].flatMap(d => ring(d, Math.round(d * 400))), rise, depth: .020, step: .022, turn: 14 }))
  put("bolt", range(4, i => lathe([[.009, -.006], [.009, .004], [.006, .006], [0, .006]], 6).place(([x, y, z]) => [.050 * Math.cos((i + .5) * Math.PI / 2) + x, .050 * Math.sin((i + .5) * Math.PI / 2) + y, w - .014 + z])).reduce((a, b) => a.join(b)))
})

/* ---------- escuro por trás ---------- */
const wells = AXLES.map(w => ({ z: w.z, y: HUB, r: ARCH, deep: .48, low: .235 }))
lining(car, skin, { from: -1.92, to: 1.74, floor: .240, inset: .03, wells, open: [{ from: nose, outline: lamp }] })
for (const w of wells) well(car, skin, w)

car.tell({
  wide: .825, rim: .184, tyre: .175, hood: [-.29, 1.262, -.88], exit: [-.835, .15, .70],
  surface: { defogger: [1.245, 1.60, .45, .034], seats: [.33, 1.10, .35, 1.14], far_window: [.95, 1.35, -.72, 1.36], far_post: [.21, .305], sheet: [-2.02, 3.84] },
  optics: { split: 9, bulb: [.576, .690, .058], blinker_bulb: [9, 9] },
})

// Linhas que o interior e as peças da oficina também seguem.
module.exports = {
  skin, car, ARROW, belt, screen, spine, stern, onScreen, onLid, side, loop, chain, behind,
  lines: { glassSide, glassTop, glassFoot, roofFront: drip, roofRear, lidShoulder, lidEdge, lampTopRear, shieldPane, lidPane, paneFront, paneRear, paneQuarter, sail },
}
if (require.main === module) car.save(process.argv[2] ?? path.resolve(__dirname, "../../../generated/lab"))
