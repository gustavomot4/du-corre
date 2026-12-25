// Rolê Seta: hatch popular de duas portas do começo dos anos 2000. Medidas e
// fotos de referência no README. Metros, +X à direita, +Y para cima, frente em -Z.

const path = require("node:path")
const { clamp, smooth, lerp, add, sub, scale, unit, range, span, Soup, roundedBox, lathe, tube } = require("../hatch-v3/shapes.cjs")
const { Skin, Mesh, curve, folded, rounded, welded, around, dense, flow, corners, rails, arc, flipped } = require("./skin.cjs")
const { inside, apart } = require("./weave.cjs")
const { Car, sheet, lining, well, wheels, stamped, emblem, ring, seat, tyre, brake, barrel, nested, bowl, wiper, plate, mirror } = require("./details.cjs")

const WHEELS = sheet("seta")
const AXLES = [WHEELS.front, WHEELS.rear], HUB = WHEELS.front.r
const ARCH = .335

/* ---------- volume ---------- */
// Base dos vidros e o vinco macio que sobe do farol até a lanterna.
const belt = curve([[-.86, .90], [-.7, .892], [.29, .946], [.4, .957], [1.2, 1.045], [1.55, 1.07]])
const crease = curve([[-1.95, .665], [-1.6, .70], [-.82, .745], [.4, .832], [1.43, .892], [1.8, .91]])
const plan = curve([[-1.96, .786], [-1.6, .793], [-1.2, .799], [-.8, .797], [0, .803], [.8, .803], [1.22, .802], [1.6, .793], [1.85, .78]])
const tuck = curve([[.15, .085], [.2, .06], [.24, .044], [.3, .026], [.42, .008], [.55, 0], [.9, 0]])
const lean = folded([[-.4, 0], [0, 0], [.4, .148]], .035)
const flare = (y, z) => AXLES.reduce((sum, w) => {
  const d = Math.hypot(z - w.z, y - HUB)
  return sum + .013 * smooth((.422 - d) / .032) * smooth((y - .24) / .12)
}, 0)
// Vinco baixo da porta: sobe de leve para trás e some nas pontas.
const swage = (y, z) => {
  const line = lerp(.363, .426, (z + .68) / 1.43)
  return .006 * smooth((line - y) / .01) * smooth((y - line + .11) / .1) * smooth((z + .74) / .1) * smooth((.80 - z) / .12)
}
const flank = (y, z) => plan(z) - tuck(y) - lean(y - crease(z)) + flare(y, z) - swage(y, z)

const spine = curve([[-1.96, .665], [-1.90, .694], [-1.8, .726], [-1.65, .770], [-1.33, .855], [-.964, .94], [-.82, .978], [-.7, 1]])
const droop = curve([[-1.95, .03], [-1.65, .034], [-1.2, .058], [-.8, .088]])
const hood = (x, z) => spine(z) - droop(z) * (x / .72) ** 2.4 + .007 * smooth((lerp(.30, .56, (z + 1.88) / 1.03) - x) / .05) * smooth((-z - .8) / .1)
const top = (x, z) => lerp(hood(x, z), belt(z), smooth((z + .80) / .12))

const bow = curve([[0, 0], [.15, .004], [.3, .02], [.45, .055], [.6, .12], [.68, .185], [.74, .265], [.775, .36], [.8, .5], [.83, .7]])
const face = curve([[.15, -1.78], [.2, -1.86], [.25, -1.895], [.34, -1.922], [.45, -1.945], [.55, -1.95], [.59, -1.944], [.612, -1.93], [.66, -1.918], [.70, -1.895], [.76, -1.85], [.85, -1.75], [1.1, -1.4]])
const stern = curve([[0, 0], [.3, .012], [.5, .04], [.62, .075], [.7, .12], [.76, .18], [.8, .26], [.83, .4]])
const back = curve([[.15, 1.62], [.2, 1.69], [.26, 1.74], [.31, 1.765], [.42, 1.785], [.52, 1.797], [.6, 1.795], [.628, 1.786], [.652, 1.765], [.675, 1.756], [.72, 1.75], [.8, 1.715], [.9, 1.645], [1.02, 1.545], [1.2, 1.345], [1.39, 1.105], [1.5, .96]])

const sill = curve([[-.95, .69], [-.8, .705], [-.6, .738], [-.3, .748], [1, .748], [1.3, .732], [1.6, .69]])
const rail = curve([[-.6, .55], [-.25, .577], [.1, .592], [.9, .59], [1.25, .565]])
const cabinSide = (y, z) => {
  const f = (y - .92) / .41
  return lerp(sill(z), rail(z), f) + .014 * Math.sin(Math.PI * clamp(f))
}
const ridge = curve([[-.6, 1.2], [-.32, 1.31], [-.25, 1.328], [-.012, 1.392], [.345, 1.425], [.702, 1.421], [1.083, 1.39], [1.3, 1.36]])
const roof = (x, z) => ridge(z) - .036 * (x / .58) ** 2.4
const screen = (x, y) => -.845 + (y - .975) * 1.642 + lerp(.115, .058, clamp((y - .97) / .35)) * (x / .67) ** 2.2 - .018 * Math.sin(Math.PI * clamp((y - .97) / .36))

// Rebaixos dos para-choques e a dobra em sorriso da tampa.
const smile = corners([[-.70, .515, .03], [.70, .515, .03], [.60, .37, .1], [.42, .308, .1], [-.42, .308, .1], [-.60, .37, .1]])
const dish = corners([[-.315, .585], [.315, .585], [.30, .385], [-.30, .385]], .03)
const slot = corners([[.36, .505], [.665, .515], [.60, .425], [.36, .415]], .025)
const into = (ring, x, y, soft) => {
  const far = apart([x, y], ring)
  return smooth(.5 + (inside([ring], [x, y]) ? far : -far) / soft)
}
const noseDent = (x, y) => y < .29 || y > .53 ? 0 : .011 * into(smile, x, y, .018)
const tailDent = (x, y) => y < .36 || y > .6 ? 0 : .013 * into(dish, x, y, .018) + .010 * into(slot, x, y, .018)
const fold = (x, y) => {
  const line = .905 - .028 * smooth(1 - x / .52)
  return .012 * smooth((line + .004 - y) / .012) * smooth((y - line + .075) / .07) * smooth((.52 - x) / .14)
}

const body = (x, y, z) => {
  const stand = rounded(x - flank(y, z), y - top(x, z), .045)
  const ends = Math.max(z < -1 ? face(y) + bow(x) + noseDent(x, y) - z : -1, z > 1 ? z - back(y) + stern(x) + tailDent(x, y) - fold(x, y) : -1)
  return rounded(rounded(stand, ends, .035), .2 - y, .02)
}
const cabin = (x, y, z) => {
  const across = rounded(x - cabinSide(y, z), y - roof(x, z), .06)
  const ends = Math.max(screen(x, y) - z, z - back(y) + stern(x) - fold(x, y))
  return rounded(rounded(across, ends, .04), .78 - y, .02)
}
const skin = new Skin((x, y, z) => welded(body(x, y, z), cabin(x, y, z), .03))

const car = new Car("seta", WHEELS)

/* ---------- linhas de corte ---------- */
const nose = around({ end: -1, straight: .42, pivot: -1.45, turn: .38 })
const tail = around({ end: 1, straight: .45, pivot: 1.28, turn: .38 })
const side = (path, step) => skin.trace("side", path, step)
const above = (path, step) => skin.trace("top", path, step)
const ahead = path => path.map(([x, y]) => [x, y, face(y) + bow(Math.abs(x))])
const behind = path => path.map(([x, y]) => [x, y, back(y) - stern(Math.abs(x))])
const onNose = (path, step = .012) => skin.drape(nose, ahead(dense(path, step)))
const onTail = (path, step = .012) => skin.drape(tail, behind(dense(path, step)))
const back2 = path => [...path].reverse()
// Do meio para o lado e o espelho, numa volta só.
const loop = path => [...path, ...back2(flipped(path))].filter((p, i, all) => {
  const q = all[(i + 1) % all.length]
  return Math.hypot(p[0] - q[0], p[1] - q[1], p[2] - q[2]) > 1e-5
})

const LAMP = { a: [.372, .628], b: [.452, .703], c: [.655, .747], d: [.722, .757], e: [.764, .634] }
const lampTop = onNose([LAMP.b, LAMP.c]), lampBrow = onNose([LAMP.c, LAMP.d])
const lampInner = onNose([LAMP.b, LAMP.a]), lampFoot = onNose([LAMP.a, [.56, .624], LAMP.e])
const lampOuter = onNose([LAMP.d, [.752, .70], LAMP.e])
const hoodLip = onNose([[0, .713], [.25, .710], LAMP.b])
const corner = lampBrow[0], heel = [.655, -.80]
const hoodSeam = above(flow([[corner[0], corner[2]], [.642, -1.45], [.658, -1.2], [.660, -1.0], heel]))
const hoodRear = above(flow([heel, [.5, -.842], [.25, -.878], [0, -.888]]))

// A porta termina antes da canaleta do teto, que fica em x = .492.
const brim = curve(span(24, -.3, 1.0).map(z => [z, above([[.541, z], [.541, z + 1e-4]], 1)[0][1]]))
const under = (path, less = 0) => path.map(([z, y]) => [z, z > -.3 ? Math.min(y, brim(z) - less) : y])

const shut = side(flow([[-.755, .966], [-.782, .92], [-.806, .82], [-.812, .72], [-.80, .6], [-.775, .44], [-.752, .335], [-.742, .306]]))
const doorFoot = side(flow([[-.742, .306], [-.4, .304], [.1, .309], [.28, .315], [.352, .342], [.398, .42], [.43, .515], [.455, .68], [.464, .87], [.452, 1.0]]))
const doorRear = side(under(flow([[.452, 1.0], [.43, 1.2], [.412, 1.31], [.388, 1.358], [.32, 1.381], [.2, 1.385], [.06, 1.380], [-.07, 1.356], [-.19, 1.308], [-.325, 1.226], [-.53, 1.088], [-.685, .998], [-.755, .966]])))
const archFront = side(arc(WHEELS.front.z, HUB, ARCH, -9.6, 137, 60))
const archRear = side(arc(WHEELS.rear.z, HUB, ARCH, 43, 189.6, 60))
const chinSeam = side(flow([[archFront[archFront.length - 1][2], archFront[archFront.length - 1][1]], [-1.478, .56], [-1.492, .60], [-1.53, .621], [lampFoot[lampFoot.length - 1][2], lampFoot[lampFoot.length - 1][1]]]))
const sillFront = side([[-.742, .306], [-.742, .226], [archFront[0][2], archFront[0][1]]])
const sill2 = side([[-.742, .306], [-.742, .226], [archRear[archRear.length - 1][2], archRear[archRear.length - 1][1]]])

const glassSide = onScreen(flow([[.636, .985], [.616, 1.07], [.583, 1.17], [.540, 1.255], [.512, 1.288]]))
function onScreen(path) { return skin.drape("screen", dense(path, .012).map(([x, y]) => [x, y, screen(Math.abs(x), y)])) }
const glassTop = onScreen(flow([[.512, 1.288], [.44, 1.304], [.2, 1.319], [0, 1.322]]))
const glassFoot = onScreen([[0, .985], [.636, .985]])
const hinge = glassSide[0]
const cowlEnd = above([heel, [hinge[0] + .002, hinge[2]]])
const DRIP = .492
const roofFront = above([[DRIP, glassTop[0][2] + .004], [DRIP, 1.055]])

const hatchSide = skin.drape("hatch", behind(flow([[.506, 1.392], [.545, 1.33], [.603, 1.2], [.645, 1.08], [.664, 1.0]])))
const LENS = [[.664, 1.0, 1.55], [.635, .955, 1.60], [.602, .90, 1.655], [.578, .84, 1.70], [.568, .78, 1.73], [.567, .726, 1.745]]
const lensInner = skin.drape(tail, flow(LENS))
const lensOuter = skin.drape(tail, flow([[.567, .726, 1.745], [.63, .729, 1.725], [.70, .745, 1.68], [.745, .79, 1.62], [.757, .85, 1.58], [.735, .925, 1.555], [.700, .975, 1.55], [.664, 1.0, 1.55]]))
const hatchTail = onTail([[.567, .726], [.567, .674]])
const step = onTail([[0, .672], [.567, .674], [.70, .672], [.752, .668]])
const skirt = side(flow([[step[step.length - 1][2], .668], [1.555, .657], [1.505, .64], [1.482, .59], [archRear[0][2], archRear[0][1]]]))
const roofRear = above([[DRIP, 1.055], [.3, 1.077], [0, 1.083]])
const shoulderEnd = skin.drape("hatch", [roofRear[0], hatchSide[0]])

// Por onde a malha tem de passar para os vincos saírem retos.
const flares = AXLES.map(w => skin.trace("side", rails(arc(w.z, HUB, .406, 12, 168, 60), [-.016, -.009, -.003, .003, .009, .016]), 1))
const swageLine = skin.trace("side", rails([[-.70, .361], [.78, .428]], [-.010, -.005, 0, .003]), 1)
const beltLine = skin.trace("side", rails(range(40, i => [lerp(-.8, 1.5, i / 39), crease(lerp(-.8, 1.5, i / 39))]), [-.035, 0, .035], .03), 1)
const smileLine = onNose(rails(smile, [-.009, -.003, .003, .009], .014, true), 1)
const tailLines = onTail([...rails(dish, [-.009, -.003, .003, .009], .014, true), ...rails(slot, [-.009, -.003, .003, .009], .014, true), ...rails(flipped(slot.map(p => [...p, 0])), [-.009, -.003, .003, .009], .014, true)], 1)
const foldLine = skin.drape("hatch", behind(rails(range(41, i => [lerp(-.5, .5, i / 40), .905 - .028 * smooth(1 - Math.abs(lerp(-.5, .5, i / 40)) / .52)]), [-.008, -.002, .004])))
const lipLine = onTail(rails([[-.785, .64], [.785, .64]], [-.022, -.010, 0, .010, .018], .025), 1)

/* ---------- chapa ---------- */
const PAINT = { gap: .0045, bevel: .0028, depth: .014 }
const paint = car.mesh("pintura")

skin.panel(paint, { ...PAINT, from: "hoodFront", outline: loop([...back2(hoodLip).reverse(), ...lampTop, ...hoodSeam, ...hoodRear]), step: .06 })
// Para-lama: começa no farol, passa por cima da roda e termina na porta.
const fender = [...lampBrow, ...lampOuter, ...back2(chinSeam), ...back2(archFront), ...back2(sillFront), ...back2(shut), ...back2(cowlEnd), ...back2(hoodSeam)]
car.pair("pintura", mesh => skin.panel(mesh, { ...PAINT, from: "shoulder", outline: fender, seeds: flares[0] }))

// Portas: moldura do vidro e copo da maçaneta são recortes.
const windowOpening = side(under(dense(corners([[-.722, .874, .012], [.322, .932, .03], [.352, 1.325, .05], [.24, 1.359, .1], [.06, 1.354, .1], [-.065, 1.326, .1], [-.30, 1.210, .1], [-.512, 1.064, .1]], .02), .014), .024))
const windowGlass = side(under(dense(corners([[-.525, .912, .01], [.288, .955, .02], [.314, 1.31, .04], [.23, 1.336, .06], [.06, 1.330, .08], [-.055, 1.302, .08], [-.285, 1.187, .08], [-.482, 1.050, .03]], .02), .014), .048))
const sail = side(dense(corners([[-.700, .884, .01], [-.537, .900, .008], [-.498, 1.052, .012]], .01), .014))
const cup = side(arc(.274, .798, 1, 0, 360, 36).slice(1).map(([z, y]) => [.274 + (z - .274) * .076, .798 + (y - .798) * .042]))
const door = [...shut, ...doorFoot.slice(1), ...doorRear.slice(1)]
car.pair("pintura", mesh => skin.panel(mesh, { ...PAINT, from: "roofside", outline: door, holes: [windowOpening, cup], seeds: [...swageLine, ...beltLine] }))

// Lateral inteira: coluna da frente, beirada do teto, coluna de trás e soleira.
const quarterOpening = side(dense(corners([[.472, .950, .02], [1.18, 1.026, .03], [1.222, 1.055, .02], [1.15, 1.155, .06], [1.035, 1.24, .1], [.845, 1.33, .1], [.655, 1.366, .08], [.437, 1.369, .03], [.449, 1.2, .05]], .02), .014))
const quarterGlass = side(dense(corners([[.515, .985, .015], [1.135, 1.052, .02], [1.09, 1.135, .05], [1.015, 1.195, .06], [.84, 1.282, .1], [.655, 1.328, .08], [.500, 1.333, .02]], .02), .014))
const flap = side(ring(.084, 40, [1.392, .915]))
const frame = [...glassSide, ...roofFront, ...shoulderEnd.slice(1, -1), ...hatchSide, ...back2(lensOuter).slice(1), ...hatchTail.slice(1), ...step.slice(step.findIndex(p => p[0] > .567)), ...skirt.slice(1), ...archRear.slice(1), ...back2(sill2).slice(1), ...doorFoot.slice(1), ...doorRear.slice(1)]
const shell = holes => skin.panel(new Mesh(), { ...PAINT, from: "roofside", outline: frame, holes, most: 9000, seeds: [...flares[1], ...swageLine, ...beltLine] })
car.put("pintura", shell([quarterOpening, flap])).put("pintura", shell([quarterOpening]).mirrored())
skin.panel(paint, { ...PAINT, from: "side", outline: flap, gap: .004 })

const roofEdge = glassTop[glassTop.length - 1][2]
skin.panel(paint, { ...PAINT, from: "top", outline: loop([...above([[0, roofEdge + .006], [.3, roofEdge + .010], [DRIP - .012, glassTop[0][2] + .004]]), ...above([[DRIP - .012, glassTop[0][2] + .02], [DRIP - .012, 1.05]]), ...roofRear.slice(1)]), step: .07 })

// Tampa: o vidro vai quase até a beirada.
const lidGlass = skin.drape("hatch", behind(dense(corners([[-.535, 1.322], [.535, 1.322], [.636, 1.045], [.60, 1.008, .04], [-.60, 1.008, .04], [-.636, 1.045]], .03), .014)))
const lidInner = skin.drape("hatch", behind(dense(corners([[-.49, 1.292], [.49, 1.292], [.585, 1.055], [.55, 1.036, .04], [-.55, 1.036, .04], [-.585, 1.055]], .03), .014)))
const lid = loop([...back2(roofRear), ...hatchSide.slice(1), ...lensInner.slice(1), ...hatchTail.slice(1), ...back2(step.slice(0, step.findIndex(p => p[0] > .56)))])
skin.panel(paint, { ...PAINT, from: "hatch", outline: lid, holes: [lidGlass], seeds: foldLine })

/* ---------- para-choques ---------- */
const chin = onNose([[0, .222], [.45, .222], [.70, .226]])
const chinSide = side([[chin[chin.length - 1][2], .226], [-1.6, .226], [archFrontEnd(), .226]])
function archFrontEnd() { return WHEELS.front.z - ARCH * Math.cos(9.4 * Math.PI / 180) }
const archTip = side(arc(WHEELS.front.z, HUB, ARCH, 189.4, 137, 24))
const mouth = onNose(corners([[-.315, .690, .008], [.315, .690, .008], [.25, .648, .06], [.13, .618, .08], [-.13, .618, .08], [-.25, .648, .06]]))
const intake = onNose(corners([[-.405, .462, .01], [.405, .462, .01], [.33, .352, .05], [-.33, .352, .05]]))
const bumper = loop([...hoodLip, ...lampInner.slice(1), ...lampFoot.slice(1), ...back2(chinSeam).slice(1), ...back2(archTip).slice(1), ...back2(chinSide).slice(1), ...back2(chin).slice(1)])
skin.panel(paint, { ...PAINT, from: nose, outline: bumper, holes: [mouth, intake], most: 9000, seeds: smileLine })

const tub = onTail([[0, .305], [.5, .305], [.70, .309]])
const archHeel = side(arc(WHEELS.rear.z, HUB, ARCH, 43, 4.8, 24))
const tubSide = side([[tub[tub.length - 1][2], .309], [archHeel[archHeel.length - 1][2], .309]])
skin.panel(paint, { ...PAINT, from: tail, outline: loop([...step, ...skirt.slice(1), ...archHeel.slice(1), ...back2(tubSide).slice(1), ...back2(tub).slice(1)]), most: 9000, seeds: [...tailLines, ...lipLine] })

/* ---------- vidros ---------- */
const PANE = { gap: 0, bevel: 0, wall: false }
const glazing = (from, opening, pane, name, pair) => {
  const rim = mesh => skin.panel(mesh, { from, outline: opening, holes: [pane], gap: .002, bevel: .001, depth: .01, sink: .004 })
  const glass = mesh => skin.panel(mesh, { from, outline: pane, ...PANE, sink: .0045 })
  if (pair) { car.pair(name, rim); car.pair("vidroEscuro", glass) } else { rim(car.mesh(name)); glass(car.mesh("vidroEscuro")) }
}
const shield = loop([...back2(glassTop), ...back2(glassSide).slice(1), ...back2(glassFoot).slice(1)])
const shieldPane = onScreen(corners([[-.482, 1.268], [.482, 1.268], [.553, 1.17], [.600, 1.020], [-.600, 1.020], [-.553, 1.17]], .03))
glazing("screen", shield, shieldPane, "serigrafia")
glazing("hatch", lidGlass, lidInner, "serigrafia")
glazing("side", quarterOpening, quarterGlass, "serigrafia", true)
car.pair("trim", mesh => skin.panel(mesh, { from: "side", outline: windowOpening, holes: [windowGlass, sail], gap: .002, bevel: .001, depth: .012, sink: .003 }))
car.pair("vidroEscuro", mesh => skin.panel(mesh, { from: "side", outline: windowGlass, ...PANE, sink: .006 }))
car.pair("preto", mesh => skin.panel(mesh, { from: "side", outline: sail, gap: .001, bevel: .001, depth: .006, sink: 0 }))

// Churrasqueira do para-brisa.
const grate = loop([...back2(hoodRear), ...cowlEnd.slice(1), ...back2(glassFoot).slice(1)])
skin.panel(car.mesh("preto"), { from: "top", outline: grate, gap: .003, bevel: .001, depth: .01, sink: .006 })

/* ---------- faróis e lanternas ---------- */
const lamp = [...lampTop, ...lampBrow.slice(1), ...lampOuter.slice(1), ...back2(lampFoot).slice(1), ...back2(lampInner).slice(1, -1)]
car.pair("cromado", mesh => skin.panel(mesh, { from: nose, outline: lamp, gap: .008, bevel: 0, sink: .104, depth: -.101, step: .05 }))
car.pair("lens", mesh => skin.panel(mesh, { from: nose, outline: lamp, gap: .005, bevel: .002, depth: .006, sink: .001 }))
// Borracha em volta da lente: sem ela, o farol some numa lataria prata.
const lampMiddle = scale(lamp.reduce(add), 1 / lamp.length)
car.pair("preto", mesh => skin.moulding(mesh, lamp, [[-.006, .003], [.0008, .003], [.0008, .0088], [-.006, .0088]], { closed: true, up: p => add(lampMiddle, scale(p, -1)) }))
const amber = onNose([[.668, .738], [.714, .744], [.742, .70], [.752, .640], [.678, .634], [.668, .738]]).slice(0, -1)
car.pair("pisca", mesh => skin.panel(mesh, { from: nose, outline: amber, gap: .002, bevel: 0, depth: .03, sink: .012 }))
const eye = nested(skin, nose, { at: [.528, .672, -1.772], way: [.25, .06, -1], size: [.068, .039], deep: .05, square: 3 })
for (const s of [1, -1]) bowl(car, s, eye)

// Lanterna em gota: vermelho em cima, âmbar no meio, ré embaixo.
const lensBack = back2(lensOuter)
const crossing = (path, y) => {
  const i = path.findIndex((p, k) => k + 1 < path.length && p[1] >= y && path[k + 1][1] < y)
  if (i < 0) return null
  const [p, q] = [path[i], path[i + 1]], t = (p[1] - y) / (p[1] - q[1])
  return p.map((v, k) => lerp(v, q[k], t))
}
const band = (high, low) => {
  const cut = path => [crossing(path, high), ...path.filter(p => p[1] < high && p[1] > low), crossing(path, low)].filter(Boolean)
  const one = cut(lensInner), two = cut(lensBack)
  const line = (a, b) => skin.drape(tail, dense([a, b], .012)).slice(1, -1)
  const [last, end] = [one[one.length - 1], two[two.length - 1]]
  const foot = low < .727 ? [] : line(last, end)
  return [...one, ...foot, ...back2(two), ...high > .99 ? [] : line(two[0], one[0])]
}
for (const [name, high, low] of [["lanterna", 1.1, .925], ["brake", .925, .862], ["pisca", .862, .80], ["lanternaBranca", .80, .7]]) {
  car.pair(name, mesh => skin.panel(mesh, { from: tail, outline: band(high, low), gap: .003, bevel: .0016, depth: .012, sink: .002, step: .03 }))
}

/* ---------- grade, tomada de ar e emblema ---------- */
const recess = (outline, sink) => skin.panel(car.mesh("preto"), { from: nose, outline, gap: .001, bevel: 0, sink, depth: -sink * .96 })
recess(mouth, .05); recess(intake, .055)
const rib = (path, r, sink, material = "preto") => car.put(material, tube(onNose(path, .03).map(p => add(p, scale(skin.normal(p), -sink))), r, 8))
rib([[-.292, .672], [.292, .672]], .0065, .006, "pintura")
rib([[-.215, .645], [.215, .645]], .004, .016)
for (const y of [.434, .398]) rib([[-.385, y], [.385, y]], .0055, .014)
for (const x of [-.25, 0, .25]) rib([[x, .462], [x, .354]], .005, .022)
// Emblema da Rolê: um aro com a seta dentro.
const ARROW = [[0, .62], [.52, -.5], [0, -.2], [-.52, -.5]]
const badge = (at, tilt, end, r) => {
  const c = Math.cos(tilt), s = Math.sin(tilt), { metal, dark } = emblem(ARROW, r)
  const place = ([x, y, z]) => [at[0] + x * end, at[1] + y * c + z * s, at[2] + end * (z * c - y * s)]
  car.put("friso", metal.place(place)); car.put("serigrafia", dark.place(place))
}
badge([0, .668, face(.668) - .001], .25, -1, .043)
badge([0, .842, back(.842) + .013], .40, 1, .034)
car.put("preto", lathe([[.017, -.004], [.017, .003], [.013, .004], [0, .004]], 20).place(([x, y, z]) => [x, .782 + y, back(.782) + z + .001]))

/* ---------- miudezas ---------- */
car.pair("preto", mesh => skin.panel(mesh, { from: "side", outline: cup, gap: .001, bevel: 0, sink: .02, depth: -.019, step: .03 }))
car.pair("preto", () => {
  const p = skin.trace("side", [[.274, .805], [.275, .805]], 1)[0]
  return roundedBox([.012, .034, .126], .006).place(([x, y, z]) => [p[0] - .005 + x - 8 * z * z * .1, p[1] + y, p[2] + z])
})
car.pair("preto", mesh => skin.moulding(mesh, roofFront, [[-.004, -.008], [.004, -.007], [.005, 0], [.004, .007], [-.004, .008]], { up: [1, 0, 0] }))
mirror(car, { at: [.822, .992, -.578], size: [.088, .062, .052], root: [.705, .932, -.60] })
const lay = path => path.map(([x, z]) => skin.trace("top", [[x, z], [x, z + 1e-4]], 1)[0])
wiper(car, skin, lay, { from: [-.57, -.722], to: [-.06, -.795], pivot: [-.03, -.852] })
wiper(car, skin, lay, { from: [.0, -.795], to: [.46, -.752], pivot: [.42, -.815] })
wiper(car, skin, path => skin.drape("hatch", behind(path)), { from: [-.36, 1.062], to: [.0, 1.062], pivot: [.0, 1.022] })
const mast = skin.trace("top", [[0, .93], [0, .931]], 1)[0]
car.put("preto", tube([add(mast, [0, -.005, 0]), add(mast, [0, .02, .012])], t => lerp(.016, .007, t), 12))
car.put("preto", tube([add(mast, [0, .015, .01]), add(mast, [0, .33, .20])], t => lerp(.004, .003, t), 6))
plate(car, "PlateFront", { at: [0, .533, face(.533)], end: -1 })
plate(car, "PlateRear", { at: [0, .485, back(.485) - .013], end: 1 })
car.put("cromado_Pipe", tube([[-.44, .262, 1.42], [-.44, .258, 1.60], [-.44, .252, 1.755]], .021, 16))
car.points.Pipe = [-.44, .252, 1.755]

/* ---------- rodas ---------- */
wheels(car, (put, r) => {
  const width = .165, rim = .171, w = seat(width)
  tyre(put, { r, rim, width })
  brake(put, { rim })
  put("aroAco", barrel(rim, w - .008))
  // Calota: oito janelas quadradas na beirada, como as do carro de verdade.
  const windows = range(8, i => {
    const a = (i + .5) / 8 * Math.PI * 2, u = [Math.cos(a), Math.sin(a)], v = [-u[1], u[0]]
    return dense(corners([[.116, -.017], [.150, -.023], [.150, .023], [.116, .017]], .006, 3), .008, true).map(([p, q]) => [u[0] * p + v[0] * q, u[1] * p + v[1] * q])
  })
  const nuts = range(4, i => ring(.0125, 14, [.048 * Math.cos((i + .5) * Math.PI / 2), .048 * Math.sin((i + .5) * Math.PI / 2)]))
  const rise = (x, y) => {
    const d = Math.hypot(x, y)
    return w - .004 + .010 * smooth((.155 - d) / .05) - .006 * smooth((.078 - d) / .010) + .008 * smooth((.030 - d) / .006) - .004 * smooth((d - .160) / .008)
  }
  put("aroLiga", stamped({ outline: ring(.176, 72), holes: [...windows, ...nuts], seeds: [.164, .108, .079, .073, .067, .031, .024].flatMap(d => ring(d, Math.round(d * 400))), rise, depth: .012, step: .022, turn: 16 }))
  put("bolt", range(4, i => lathe([[.009, -.004], [.009, .006], [.006, .008], [0, .008]], 6).place(([x, y, z]) => [.048 * Math.cos((i + .5) * Math.PI / 2) + x, .048 * Math.sin((i + .5) * Math.PI / 2) + y, w - .008 + z])).reduce((a, b) => a.join(b)))
})

/* ---------- escuro por trás ---------- */
const wells = AXLES.map(w => ({ z: w.z, y: HUB, r: ARCH, deep: .48, low: .2 }))
lining(car, skin, { from: -1.90, to: 1.74, floor: .235, inset: .03, wells, open: [{ from: nose, outline: lamp }] })
for (const w of wells) well(car, skin, w)

car.tell({
  wide: .815, rim: .171, tyre: .165, hood: [-.29, 1.27, -.80], exit: [-.825, .15, .70],
  surface: { defogger: [1.245, 1.485, .47, .030], seats: [.33, 1.10, .35, 1.14], far_window: [.95, 1.33, -.70, 1.30], far_post: [.41, .735], sheet: [-2, 3.8] },
  optics: { split: 9, bulb: [.5185, .6695, .036], blinker_bulb: [9, 9] },
})

// Linhas que o interior e as peças da oficina também seguem.
module.exports = {
  skin, car, ARROW, belt, screen, spine, onScreen, side, loop, behind,
  lines: { glassSide, glassTop, glassFoot, roofFront, roofRear, shoulderEnd, hatchSide, shieldPane, lidInner, windowGlass, quarterGlass },
}
if (require.main === module) car.save(process.argv[2] ?? path.resolve(__dirname, "../../../generated/lab"))
