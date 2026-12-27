// Folga Fuzuê 1600: o besouro de duas portas de 1975. Um ovo com quatro para-lamas
// aparafusados, estribo, capô em gota e motor atrás. Medidas e fotos de referência no
// README. Metros, +X à direita, +Y para cima, frente em -Z.

const path = require("node:path")
const { clamp, smooth, lerp, add, sub, scale, unit, cross, range, span, Soup, roundedBox, lathe, tube, bend } = require("../hatch-v3/shapes.cjs")
const { Skin, Mesh, curve, lane, rounded, welded, view, dome, dense, flow, glide, corners, rails, arc, flipped, sweep } = require("./skin.cjs")
const { Car, sheet, lining, well, wheels, stamped, ring, seat, tyre, brake, barrel, bowl, wiper, plate, mirror } = require("./details.cjs")
const { badge } = require("./folga.cjs")

const WHEELS = sheet("fuzue")
const HUB = WHEELS.front.r, ARCH = .360, SILL = .296, FOOT = .264

/* ---------- casco ---------- */
// O meio do carro visto de lado: do avental da frente ao cofre, e do teto ao avental de trás.
const nose = lane([[-1.50, .240], [-1.66, .247], [-1.735, .272], [-1.775, .33], [-1.80, .40], [-1.816, .47], [-1.816, .54], [-1.806, .60], [-1.785, .660], [-1.75, .706], [-1.70, .752], [-1.6, .829], [-1.5, .889], [-1.4, .936], [-1.3, .972], [-1.2, .999], [-1.1, 1.018], [-1.0, 1.031], [-.8, 1.043], [-.6, 1.047], [-.4, 1.047], [-.1, 1.047]])
const spine = lane([[-.75, 1.255], [-.6, 1.305], [-.45, 1.354], [-.345, 1.386], [-.2, 1.424], [-.1, 1.445], [0, 1.459], [.1, 1.467], [.25, 1.470], [.4, 1.467], [.5, 1.460], [.6, 1.450], [.7, 1.436], [.8, 1.418], [.9, 1.393], [1.0, 1.360], [1.1, 1.316], [1.2, 1.264], [1.3, 1.205], [1.4, 1.139], [1.5, 1.064], [1.6, .976], [1.7, .872], [1.76, .795], [1.80, .727], [1.83, .650], [1.855, .560], [1.875, .480], [1.895, .400], [1.910, .320], [1.905, .265], [1.86, .240], [1.6, .235]])
const plan = curve([[-2, .13], [-1.8, .235], [-1.7, .330], [-1.6, .402], [-1.5, .455], [-1.4, .496], [-1.2, .551], [-1.0, .586], [-.8, .611], [-.6, .630], [-.3, .645], [0, .652], [.4, .655], [.6, .650], [.8, .641], [1.0, .620], [1.2, .592], [1.4, .562], [1.6, .515], [1.8, .400], [2, .13]])
const wide = curve([[-2, .30], [-1.6, .355], [-1.4, .455], [-1.2, .515], [-1.0, .557], [-.6, .617], [0, .650], [.4, .655], [.8, .641], [1.2, .577], [1.4, .527], [1.6, .449], [1.8, .32], [2, .30]])
const crown = curve([[-1.9, .10], [-.9, .10], [-.5, .15], [-.2, .185], [.9, .185], [1.15, .15], [1.4, .10], [2, .10]])
// Da soleira ao teto. Acima do friso a cabine fecha; embaixo dele a chapa salta um dedo.
const lean = curve([[.2, .034], [.3, .020], [.45, .008], [.6, .001], [.8, 0], [.90, .003], [.95, .012], [1.05, .036], [1.15, .064], [1.25, .096], [1.32, .124], [1.40, .166], [1.5, .24]])
const BELT = z => .888 - .055 * smooth((z - .95) / .35) - .060 * smooth((-.70 - z) / .75)
const flank = (y, z) => plan(z) - lean(y) + .006 * smooth((BELT(z) - y) / .014 + .5) * smooth((z + 1.02) / .24) * smooth((1.17 - z) / .20)
const corner = curve([[-1.0, .030], [-.6, .045], [0, .060], [1.0, .060], [1.35, .110], [2, .130]])
const slope = z => Math.sqrt(1 + ((plan(z + .02) - plan(z - .02)) / .04) ** 2)
const swing = (x, y, end) => 1.2 * x * x * (end < 0 ? smooth((.97 - y) / .50) : smooth((1.10 - y) / .36))
const drop = (x, z) => crown(z) * (x / wide(z)) ** 2.2
const screen = (x, y) => -.580 + (y - 1.045) * .675 + .035 * (x / .5) ** 2

// Vincos do capô: os dois gomos e a espinha do meio, medidos de cima em [x, z].
const FLUTE = [[.014, -1.70], [.014, -1.2], [.016, -.95], [.040, -.815], [.110, -.755], [.250, -.748], [.350, -.757], [.402, -.800], [.423, -.900], [.418, -1.05], [.392, -1.20], [.345, -1.39], [.275, -1.57], [.190, -1.705], [.115, -1.765], [.050, -1.775]]
const flute = (() => {
  const loop = flow(FLUTE, .02, true), cell = .006, table = new Map()
  const far = (x, z) => {
    let best = Infinity, within = false
    loop.forEach(([ax, az], i) => {
      const [bx, bz] = loop[(i + 1) % loop.length], ex = bx - ax, ez = bz - az, t = clamp(((x - ax) * ex + (z - az) * ez) / (ex * ex + ez * ez))
      best = Math.min(best, Math.hypot(x - ax - ex * t, z - az - ez * t))
      if ((az > z) !== (bz > z) && x < ex * (z - az) / ez + ax) within = !within
    })
    return within ? best : -best
  }
  const at = (i, j) => { const key = i * 4096 + j; if (!table.has(key)) table.set(key, far(i * cell, j * cell - 2)); return table.get(key) }
  return (x, z) => {
    if (z > -.7 || z < -1.82 || x > .46) return -1
    const u = x / cell, v = (z + 2) / cell, i = Math.floor(u), j = Math.floor(v), a = u - i, b = v - j
    return lerp(lerp(at(i, j), at(i + 1, j), a), lerp(at(i, j + 1), at(i + 1, j + 1), a), b)
  }
})()

const hull = new Skin((x, y, z) => {
  const bonnet = z < .1 ? rounded(nose(z - swing(x, y, -1), y + drop(x, z)), z + .3, .010) + (y > .55 ? .0045 * smooth((flute(x, z) + .002) / .022) : 0) : 1
  const cabin = z > -1.1 ? rounded(spine(z + swing(x, y, 1), y + drop(x, z)), (screen(x, y) - z) / 1.206, .030) : 1
  const top = z < -.9 ? bonnet : z > .1 ? cabin : welded(bonnet, cabin, .018)
  return rounded(rounded((x - flank(y, z)) / slope(z), top, corner(z)), .246 - y, .014)
})

/* ---------- para-lamas ---------- */
const OUT = .776
const front = lane([[-1.690, .150], [-1.702, .230], [-1.707, .300], [-1.706, .370], [-1.700, .450], [-1.697, .530], [-1.683, .620], [-1.645, .700], [-1.58, .757], [-1.5, .797], [-1.4, .827], [-1.3, .848], [-1.2, .858], [-1.1, .851], [-1.0, .829], [-.9, .785], [-.8, .708], [-.72, .600], [-.66, .470], [-.625, .345], [-.612, .280], [-.606, .200]])
const rear = lane([[.690, .200], [.695, .280], [.701, .360], [.720, .450], [.752, .550], [.803, .652], [.9, .758], [1.0, .815], [1.1, .846], [1.2, .856], [1.3, .849], [1.4, .826], [1.5, .787], [1.6, .731], [1.67, .672], [1.72, .605], [1.755, .535], [1.785, .455], [1.805, .380], [1.815, .305], [1.815, .230], [1.805, .150]])
const inward = x => .035 * (Math.max(0, .59 - x) / .1) ** 2
const side = y => OUT - .014 * smooth((.52 - y) / .25)
const wing = f => new Skin((x, y, z) => rounded(f(x, Math.min(y + Math.min(inward(x), .30), 2), z), .200 - y, .008))
const fore = wing((x, y, z) => {
  const line = front(z + .09 * smooth((.52 - x) / .27) * smooth((-1.35 - z) / .2) * lerp(.25, 1, smooth((y - .62) / .25)), y)
  return rounded(rounded(line, .235 - x, .05), x - side(y), lerp(.205, .100, smooth((z + 1.0) / .35) * smooth((.66 - y) / .3)))
})
const aft = wing((x, y, z) => {
  const line = rear(z - .08 * smooth((.50 - x) / .25) * smooth((z - 1.45) / .25), y)
  return rounded(rounded(line, .235 - x, .05), x - side(y), lerp(.200, .100, smooth((.95 - z) / .30) * smooth((.66 - y) / .3)))
})

const car = new Car("fuzue", WHEELS)
/* ---------- linhas de corte ---------- */
const [f, r] = [WHEELS.front.z, WHEELS.rear.z]
const paneF = dome([.36, .33, f]), paneR = dome([.36, .33, r]), egg = dome([0, .56, .35], "y"), bonnet = view([-.25, -1, .95]), boot = view([-.25, -.8, -1])
const rev = path => [...path].reverse()
const chain = (...parts) => parts.flatMap((p, i) => i ? p.slice(1) : p)
const loop = path => [...path, ...rev(flipped(path))].filter((p, i, all) => Math.hypot(...sub(p, all[(i + 1) % all.length])) > 1e-5)
const onSide = (path, step) => hull.trace("side", path, step)
const onTop = (path, step) => hull.trace("top", path, step)
const onFace = (path, step = .012) => hull.trace("front", path, step)
const onBack = (path, step = .012) => hull.trace("rear", path, step)

// Onde o para-lama encontra o casco: em cada fatia, anda pela chapa até entrar nele.
// `deep` positivo dá a linha escondida debaixo do para-lama.
const cut = (shell, walk, deep = 0) => {
  const inside = t => { const p = walk(t); return !p || shell.f(...p) < -deep }
  let low = 0, high = null
  for (let t = 0; t <= 1; t += .01) if (inside(t)) { high = t; break } else low = t
  if (high === null) throw Error("fender never meets the hull")
  for (let i = 0; i < 24; i++) { const m = (low + high) / 2; if (inside(m)) high = m; else low = m }
  return walk(low)
}
const across = z => t => { const a = lerp(90, -12, t) * Math.PI / 180, way = [Math.cos(a), Math.sin(a), 0]; return hull.hit(add([0, .60, z], scale(way, 2)), scale(way, -1), 2) }
const level = (y, z, end) => t => { const a = lerp(0, 100, t) * Math.PI / 180, way = [Math.sin(a), 0, end * Math.cos(a)]; return hull.hit(add([0, y, z], scale(way, 2.5)), scale(way, -1), 2.5) }
const along = (y, from, to) => t => hull.hit([2, y, lerp(from, to, t)], [-1, 0, 0], 2)
const seamF = deep => [
  ...span(22, FOOT, .60).map(y => cut(fore, along(y, -.30, -1.1), deep)),
  ...span(44, -.80, -1.52).map(z => cut(fore, across(z), deep)),
]
const seamFrontLow = deep => {
  const top = cut(fore, across(-1.52), deep)[1]
  return span(26, top - .012, FOOT).map(y => cut(fore, level(y, -.9, -1), deep))
}
const seamR = deep => [
  ...span(22, FOOT, .60).map(y => cut(aft, along(y, .40, 1.2), deep)),
  ...span(38, .88, 1.46).map(z => cut(aft, across(z), deep)),
]
const seamRearLow = deep => {
  const top = cut(aft, across(1.46), deep)[1]
  return span(28, top - .012, FOOT).map(y => cut(aft, level(y, .9, 1), deep))
}
const joinF = [...seamF(0), ...seamFrontLow(0)], joinR = [...seamR(0), ...seamRearLow(0)]
const underF = [...seamF(.016), ...seamFrontLow(.016)], underR = [...seamR(.016), ...seamRearLow(.016)]


// Volta de um para-lama numa altura, do rumo do ponto `a` ao do ponto `b`, por fora.
const around = (shell, z0, y, a, b, n = 22) => {
  const turn = p => Math.atan2(p[0] - .12, p[2] - z0), [from, to] = [turn(a), turn(b)]
  return span(n, 0, 1).map(t => {
    const q = lerp(from, to, t), way = [Math.sin(q), 0, Math.cos(q)], h = typeof y === "function" ? y(t) : y
    return shell.hit(add([.12, h, z0], scale(way, 2)), scale(way, -1), 2)
  })
}
// Fileiras de pontos na dobra de baixo do para-lama, onde a chapa vira para dentro.
const hems = (shell, z0, a, b) => [.272, .282, .294, .308, .325, .345, .370].flatMap(y => around(shell, z0, y, a, b, 40).slice(1, -1))
const START = Math.asin((FOOT - HUB) / ARCH) * 180 / Math.PI

/* ---------- capô, tampa, portas ---------- */
const HOODSIDE = [[0, -.607], [.20, -.608], [.40, -.613], [.51, -.622], [.566, -.640], [.590, -.676], [.592, -.76], [.584, -.88], [.566, -1.02], [.540, -1.15], [.513, -1.27], [.492, -1.35]]
const hoodRim = onTop(flow(HOODSIDE))
const hoodFlank = [...span(8, -1.375, -1.52).map(z => cut(fore, across(z), -.012)), ...span(8, .690, .625).map(y => cut(fore, level(y, -.9, -1), -.012))]
const tip = hoodFlank[hoodFlank.length - 1]
const hoodChin = onFace(flow([[tip[0], tip[1]], [.352, .575], [.315, .530], [.255, .497], [.17, .481], [.08, .475], [0, .474]]))
const hoodEdge = chain(hoodRim, [hoodRim[hoodRim.length - 1], ...hoodFlank], hoodChin)
const middle = (from, to, end) => { // linha do meio do carro, de uma altura a outra
  const n = 40
  return span(n, 0, 1).map(t => hull.at(view([0, -1, -end * .9]), [0, 0].map((_, i) => lerp(from[i], to[i], t)))).map(p => [0, p[1], p[2]])
}
const centre = (a, b, look, n) => { const eyeOf = view(look), [u, v] = [a, b].map(eyeOf.flat); return span(n, 0, 1).map(t => hull.at(eyeOf, [0, lerp(u[1], v[1], t)])).map(p => [0, p[1], p[2]]) }

const LIDTOP = [[0, 1.000], [.15, .994], [.28, .974], [.39, .940], [.462, .902], [.491, .866], [.486, .812], [.455, .745], [.416, .680], [.376, .615], [.330, .555], [.268, .506], [.18, .476], [.08, .465], [0, .463]]
const lidEdge = onBack(flow(LIDTOP))

const SHUT = -.598, POST = .358
const DRIP = [[-.556, .935], [-.508, 1.052], [-.46, 1.138], [-.405, 1.212], [-.34, 1.268], [-.26, 1.306], [-.15, 1.331], [0, 1.348], [.15, 1.355], [.358, 1.354], [.55, 1.340], [.75, 1.306], [.95, 1.244], [1.08, 1.184], [1.17, 1.122]]
const rail = onSide(flow(DRIP), .014)
const doorFront = onSide(flow([[SHUT, SILL], [SHUT - .002, .60], [SHUT, .860], [-.590, .900], [-.568, .945], [-.520, 1.050], [-.468, 1.132], [-.41, 1.202], [-.343, 1.257], [-.262, 1.294], [-.15, 1.319], [0, 1.336], [.15, 1.343], [.315, 1.343]]), .02)
const doorRear = onSide([[.315, 1.343], [.352, 1.336], [POST, 1.322], [POST, .60], [POST, SILL]], .014)
const doorFoot = onSide([[POST, SILL], [SHUT, SILL]], .02)
const door = chain(doorFront, doorRear, doorFoot).slice(0, -1)
const DOORPANE = [[-.502, .972], [-.488, .957], [-.42, .955], [.29, .955], [.322, .962], [.333, .99], [.334, 1.12], [.331, 1.275], [.320, 1.303], [.285, 1.313], [.15, 1.314], [0, 1.307], [-.12, 1.293], [-.23, 1.265], [-.32, 1.221], [-.395, 1.154], [-.455, 1.068]]
const ring2 = (path, k) => { // a mesma volta, `k` metros para dentro
  const line = glide(path, .012, true), n = line.length, area = line.reduce((s, p, i) => { const q = line[(i + 1) % n]; return s + p[0] * q[1] - p[1] * q[0] }, 0)
  return line.map((p, i) => {
    const a = line[(i + n - 2) % n], b = line[(i + 2) % n], d = Math.hypot(b[0] - a[0], b[1] - a[1]) || 1, w = Math.sign(area) * k / d
    return [p[0] - (b[1] - a[1]) * w, p[1] + (b[0] - a[0]) * w]
  })
}
const lay = path => path.map(([z, y]) => onSide([[z, y], [z + 1e-4, y]], 1)[0])
const doorHole = lay(ring2(DOORPANE, 0)), doorPane = lay(ring2(DOORPANE, .020))
const REARPANE = [[.392, .985], [.402, .960], [.435, .951], [.70, .950], [.97, .949], [1.035, .962], [1.070, 1.000], [1.069, 1.055], [1.040, 1.120], [.985, 1.178], [.90, 1.230], [.78, 1.272], [.64, 1.300], [.52, 1.312], [.435, 1.311], [.400, 1.298], [.391, 1.270], [.390, 1.12]]
const rearHole = lay(ring2(REARPANE, 0)), rearPane = lay(ring2(REARPANE, .020))
const CRESCENT = [[1.108, .985], [1.121, 1.035], [1.110, 1.095], [1.078, 1.150], [1.086, 1.163], [1.099, 1.162], [1.136, 1.105], [1.151, 1.035], [1.138, .975], [1.120, .970]]
const crescent = lay(ring2(CRESCENT, 0))

const SHIELD = [[0, 1.352], [.22, 1.346], [.36, 1.332], [.440, 1.306], [.476, 1.258], [.492, 1.18], [.510, 1.09], [.514, 1.052], [.497, 1.026], [.455, 1.022], [.34, 1.036], [.18, 1.051], [0, 1.057]]
const shieldHalf = onFace(glide(SHIELD))
const BACKLIGHT = [[0, 1.318], [.22, 1.308], [.36, 1.284], [.430, 1.256], [.459, 1.212], [.470, 1.14], [.476, 1.075], [.462, 1.047], [.425, 1.040], [.32, 1.062], [.17, 1.080], [0, 1.086]]
const backHalf = onBack(glide(BACKLIGHT))

/* ---------- chapa ---------- */
const PAINT = { gap: .0045, bevel: .0022, depth: .014 }, HID = { ...PAINT, gap: .001, bevel: .001, depth: .006 }
const twin = (name, draw) => car.pair(name, draw)
const between = (a, b, n = 10) => span(n, 0, 1).map(t => { const p = add(a, scale(sub(b, a), t)); return hull.at(egg, egg.flat(p)) })

// O casco inteiro é uma chapa só: colunas, teto, laterais, avental de trás e soleira.
const sillLine = onSide([[underR[0][2], FOOT], [underF[0][2], FOOT]], .03)
const upF = underF.slice(0, underF.findIndex(p => p[2] < -1.365))
const lastR = underR[underR.length - 1]
const apron = (() => {
  const to = Math.atan2(lastR[0], lastR[2] - .9)
  return span(14, 0, to).map(q => { const way = [Math.sin(q), 0, Math.cos(q)]; return hull.hit(add([0, FOOT, .9], scale(way, 2)), scale(way, -1), 2) })
})()
const pick = (path, i) => path[(i + path.length) % path.length]
const roofLine = centre(shieldHalf[0], backHalf[0], [0, -1, .02], 60)
const necks = [
  centre(pick(backHalf, -1), lidEdge[0], [0, -1, -1], 6), centre(pick(lidEdge, -1), apron[0], [0, 0, -1], 14), centre(hoodRim[0], pick(shieldHalf, -1), [0, -1, .4], 4),
]
const shell = chain(roofLine, backHalf, necks[0], lidEdge, necks[1], apron, [apron[apron.length - 1], ...rev(underR)], [underR[0], ...sillLine, underF[0]], upF, [upF[upF.length - 1], ...rev(hoodRim)], necks[2], rev(shieldHalf)).slice(0, -1)
const FOLD = [-.024, -.016, -.010, -.005, 0, .005, .010, .016]
const beltSeeds = FOLD.flatMap(k => onSide(span(110, -.60, 1.16).map(z => [z, BELT(z) + k]), 1))
const beltFore = FOLD.flatMap(k => onSide(span(24, -1.02, -.61).map(z => [z, BELT(z) + k]), 1))
twin("pintura", mesh => hull.panel(mesh, { ...PAINT, from: egg, halved: true, outline: shell, holes: [door, rearHole, crescent], seeds: [...beltSeeds.filter(p => p[2] > .38), ...beltFore], step: .05, most: 16000 }))
twin("pintura", mesh => hull.panel(mesh, { ...PAINT, from: "roofside", outline: door, holes: [doorHole], seeds: beltSeeds.filter(p => p[2] < .34 && p[2] > -.58), step: .05, most: 8000 }))

const hoodSpine = centre(pick(hoodEdge, -1), hoodRim[0], [0, -1, .95], 90)
const fluteSeeds = [-.004, .003, .010, .018].flatMap(k => onTop(flow(ring2(FLUTE, k), .014, true).filter(([x]) => x > .004)))
twin("pintura", mesh => hull.panel(mesh, { ...PAINT, from: bonnet, halved: true, outline: chain(hoodEdge, hoodSpine).slice(0, -1), seeds: fluteSeeds, step: .05, most: 12000 }))
const lidSpine = centre(pick(lidEdge, -1), lidEdge[0], [0, -.8, -1], 40)
twin("pintura", mesh => hull.panel(mesh, { ...PAINT, from: boot, halved: true, outline: chain(lidEdge, lidSpine).slice(0, -1), step: .05 }))
// Avental da frente, entre o capô e os para-lamas.
const low = underF.filter(p => p[2] < -1.45 && p[1] < tip[1] - .004), lastF = low[low.length - 1]
const bib = (() => {
  const to = Math.atan2(lastF[0], -(lastF[2] + .9))
  return span(14, 0, to).map(q => { const way = [Math.sin(q), 0, -Math.cos(q)]; return hull.hit(add([0, FOOT, -.9], scale(way, 2)), scale(way, -1), 2) })
})()
twin("pintura", mesh => hull.panel(mesh, { ...PAINT, from: view([-.5, 0, 1]), halved: true, outline: chain(rev(hoodChin), [tip, ...low], [lastF, ...rev(bib)], centre(bib[0], pick(hoodChin, -1), [0, 0, 1], 14)).slice(0, -1), step: .05 }))

// Para-lamas: a boca da roda, a beirada de baixo e o encontro com o casco.
const LAMP = { at: [.562, .640], r: .093 }
const lampSpot = fore.hit([LAMP.at[0], LAMP.at[1], -3], [0, 0, 1], 2)
const eyeHole = ring(LAMP.r + .003, 40).map(([x, y]) => fore.at(paneF, paneF.flat(add(lampSpot, [x, y, 0]))))
const archF = fore.trace("side", chain(arc(f, HUB, ARCH, START, 158, 90), flow([[f - ARCH * Math.cos(22 * Math.PI / 180), HUB + ARCH * Math.sin(22 * Math.PI / 180)], [-1.560, .385], [-1.592, .335], [-1.622, .296]])), .012)
const wingF = chain(archF, around(fore, f, t => lerp(archF[archF.length - 1][1], FOOT + .003, smooth(t * 1.6)), archF[archF.length - 1], joinF[joinF.length - 1]), [pick(joinF, -1), ...rev(joinF)], [joinF[0], ...around(fore, f, FOOT, joinF[0], archF[0], 10)]).slice(0, -1)
twin("pintura", mesh => fore.panel(mesh, { ...HID, from: paneF, outline: wingF, holes: [eyeHole], seeds: hems(fore, f, archF[archF.length - 1], pick(joinF, -1)), step: .045, turn: 6, depth: .010, most: 11000 }))
const archR = aft.trace("side", chain(rev(flow([[r + ARCH * Math.cos(20 * Math.PI / 180), HUB + ARCH * Math.sin(20 * Math.PI / 180)], [1.580, .390], [1.640, .335], [1.700, .298], [1.735, .284]])), arc(r, HUB, ARCH, 20, 180 - START, 90)), .012)
const wingR = chain(archR, around(aft, r, FOOT, archR[archR.length - 1], joinR[0], 10), [joinR[0], ...joinR], [pick(joinR, -1), ...around(aft, r, t => lerp(FOOT + .003, archR[0][1], smooth(t * 1.6 - .6)), pick(joinR, -1), archR[0])]).slice(0, -1)
twin("pintura", mesh => aft.panel(mesh, { ...HID, from: paneR, outline: wingR, seeds: hems(aft, r, pick(joinR, -1), archR[0]), step: .045, turn: 6, depth: .010, most: 11000 }))
// Cordão de borracha entre cada para-lama e o casco.
for (const join of [joinF, joinR]) twin("trim", () => tube(join.filter((_, i) => i % 2 === 0), .0048, 7))


/* ---------- vidros ---------- */
const PANE = { gap: 0, bevel: 0, wall: false }, RUBBER = { gap: .002, bevel: .002, depth: .012 }
const CHROME = [[-.002, -.0055], [.0045, -.0045], [.006, 0], [.0045, .0045], [-.002, .0055]]
// O contorno de frente, `k` metros para dentro.
const shrink = (path, k, lay) => lay(ring2([...path, ...rev(path).slice(1, -1).map(([x, y]) => [-x, y])], k)).slice(0)
const panes = {}
for (const [from, path, lay3, half] of [["screen", SHIELD, p => onFace(p, 1), shieldHalf], ["hatch", BACKLIGHT, p => onBack(p, 1), backHalf]]) {
  const outline = loop(half), pane = panes[from] = shrink(path, .024, lay3), bead = shrink(path, .012, lay3)
  hull.panel(car.mesh("trim"), { ...RUBBER, from, outline, holes: [pane] })
  hull.panel(car.mesh("vidroEscuro"), { ...PANE, from, outline: pane, sink: .006 })
  hull.moulding(car.mesh("friso"), bead, CHROME, { closed: true, up: [0, 1, .1] })
}
for (const [hole, pane, path] of [[doorHole, doorPane, DOORPANE], [rearHole, rearPane, REARPANE]]) {
  twin("trim", mesh => hull.panel(mesh, { ...RUBBER, from: "roofside", outline: hole, holes: [pane], sink: .002 }))
  twin("vidroEscuro", mesh => hull.panel(mesh, { ...PANE, from: "side", outline: pane, sink: .007 }))
  twin("friso", mesh => hull.moulding(mesh, lay(ring2(path, .009)), CHROME.map(([a, b]) => [a - .002, b * .8]), { closed: true, up: [0, 1, .2] }))
}
// Quebra-vento.
twin("friso", mesh => hull.moulding(mesh, onSide([[-.250, .975], [-.205, 1.258]], .03), [[-.010, -.007], [.001, -.006], [.002, 0], [.001, .006], [-.010, .007]], { up: [0, 0, 1] }))

/* ---------- frisos, calha e respiros ---------- */
const FILLET = [[-.002, -.006], [.003, -.005], [.0045, 0], [.003, .005], [-.002, .006]]
for (const [a, b] of [[-1.00, SHUT - .006], [SHUT + .006, POST - .005], [POST + .005, 1.000]]) twin("friso", mesh => hull.moulding(mesh, onSide(span(Math.ceil((b - a) / .03), a, b).map(z => [z, BELT(z) + .002])), FILLET))
twin("friso", mesh => hull.moulding(mesh, onTop(span(24, -1.70, -.70).map(z => [.0001, z])).filter((_, i) => i % 2 === 0), [[-.002, -.0045], [.003, -.0035], [.004, 0], [.003, .0035], [-.002, .0045]], { up: [1, 0, 0] }))
twin("pintura_Rail", mesh => hull.moulding(mesh, rail, [[-.004, -.009], [.006, -.0085], [.0085, -.004], [.0095, .002], [.007, .006], [-.004, .008]], { up: [0, 1, 0] }))
twin("preto", mesh => hull.panel(mesh, { from: "roofside", outline: crescent, gap: 0, bevel: 0, sink: .012, depth: -.011, step: .03 }))
twin("pintura_Rail", () => {
  const soup = new Soup()
  for (const [z, y, long] of [[1.121, .992, .024], [1.130, 1.012, .026], [1.134, 1.032, .027], [1.131, 1.052, .027], [1.126, 1.072, .027], [1.118, 1.092, .027], [1.108, 1.111, .026], [1.097, 1.129, .024], [1.092, 1.147, .018]]) {
    const [p] = onSide([[z, y], [z + 1e-4, y]], 1), n = hull.normal(p), q = add(p, scale(n, -.004))
    soup.join(roundedBox([.010, .006, long + .008], .002, 1).place(([a, b, c]) => add(q, [a, b, c])))
  }
  return soup
})
// Duas dúzias de aletas embaixo do vidro de trás.
const VENT = { low: x => 1.013 - .26 * x * x, high: x => 1.066 - .24 * x * x, half: .405 }
const ventHalf = [...span(20, 0, VENT.half).map(x => [x, VENT.high(x)]), ...span(20, VENT.half, 0).map(x => [x, VENT.low(x)])]
twin("preto", mesh => hull.panel(mesh, { from: "hatch", outline: loop(onBack(ventHalf, 1)), gap: 0, bevel: .001, sink: -.0012, depth: .004, step: .03 }))
car.put("pintura_Rail", (() => {
  const soup = new Soup()
  for (let i = -23; i <= 23; i++) {
    const x = i * .0172, [a, b] = [VENT.low(x) + .003, VENT.high(x) - .003].map(y => onBack([[Math.abs(x), y], [Math.abs(x), y + 1e-4]], 1)[0]).map(p => [x, p[1], p[2]])
    const out = scale(hull.normal(a), .004), row = p => [[-.0036, 0], [.0036, 0], [.0030, 1], [-.0030, 1]].map(([u, v]) => add(p, add([u, 0, 0], scale(out, v))))
    const [r1, r2] = [row(a), row(b)]
    soup.grid([r1, r2].map(q => [...q, q[0]])); soup.fan([...r1].reverse()); soup.fan(r2)
  }
  return soup
})())

/* ---------- faróis e piscas ---------- */
const tilt = .15, facing = [.03, Math.sin(tilt), -Math.cos(tilt)]
const stand = (at, way) => { const w = unit(way), u = unit(cross([0, 1, 0], w)), v = cross(w, u); return ([x, y, z]) => add(at, add(add(scale(u, x), scale(v, y)), scale(w, z))) }
const lampAt = add(lampSpot, scale(unit(facing), .024)), onLamp = stand(lampAt, facing)
twin("friso", () => lathe([[LAMP.r - .004, -.075], [LAMP.r + .006, -.060], [LAMP.r + .0085, -.012], [LAMP.r + .006, .002], [LAMP.r + .001, .008], [LAMP.r - .006, .008], [LAMP.r - .009, .002]], 56).place(onLamp))
twin("lens", () => lathe([[LAMP.r - .008, .002], [LAMP.r - .016, .010], [.060, .018], [.030, .023], [0, .0245]], 48).place(onLamp))
twin("cromado", () => { const s = lathe([[LAMP.r - .006, -.004], [LAMP.r - .006, -.058], [0, -.062]], 40).place(onLamp); return s })
for (const s of [1, -1]) bowl(car, s, { at: add(lampAt, scale(unit(facing), -.004)), way: facing, size: [LAMP.r - .012, LAMP.r - .012], deep: .050 })
// Pisca em cima do para-lama.
const nub = (() => { const [p] = fore.trace("top", [[.568, -1.345], [.568, -1.3451]], 1); return p })()
const bean = (long, wide, high) => {
  const soup = new Soup(), rows = span(8, 0, 1).map(t => range(28, i => {
    const a = i / 28 * Math.PI * 2, c = Math.cos(a), s2 = Math.sin(a), k = Math.cos(t * Math.PI / 2) ** .7
    return [wide * c * k * (s2 > 0 ? 1 - .45 * s2 ** 2 : 1), high * Math.sin(t * Math.PI / 2), long * s2 * k]
  }))
  soup.grid(rows.map(q => [...q].reverse()), true)
  return soup
}
const lying = soup => soup.place(([x, y, z]) => [nub[0] + x, nub[1] + y - .006, nub[2] + z])
twin("friso", () => lying(bean(.066, .028, .030)))
twin("pisca", () => bean(.032, .0245, .0285).place(([x, y, z]) => [nub[0] + x, nub[1] + y - .001, nub[2] - .038 + z]))

/* ---------- lanternas ---------- */
const POD = { x: .585, y: .606, a: .060, b: .094, face: 1.782 }
const drop2 = (k, n = 44) => range(n, i => { const q = i / n * Math.PI * 2, c = Math.cos(q), t = Math.sin(q); return [POD.x + POD.a * k * Math.sign(c) * Math.abs(c) ** .86 * (t > 0 ? 1 - .16 * t : 1), POD.y + POD.b * k * t] })
const lean2 = y => POD.face - .10 * (y - POD.y)
twin("pintura_Pod", () => { const soup = new Soup(); soup.grid([[1.13, -.150], [1.10, -.040], [1.06, -.012], [1.02, 0], [.98, 0]].map(([k, d]) => drop2(k).map(([x, y]) => [x, y, lean2(y) + d])), true); return soup })
twin("friso", () => { const soup = new Soup(); soup.grid([[1.01, -.006], [1.015, .003], [.98, .007], [.93, .005], [.92, -.004]].map(([k, d]) => drop2(k).map(([x, y]) => [x, y, lean2(y) + d])), true); return soup })
const glassy = (from, to) => { // faixa da lente entre duas alturas, de -1 a 1
  const mesh = new Mesh(), rows = span(8, from, to).map(t => {
    const w = Math.sqrt(Math.max(0, 1 - t * t)) ** .86 * (t > 0 ? 1 - .16 * t : 1) + 1e-4
    return span(16, -1, 1).map(s => { const d = Math.min(1, Math.hypot(s * w, t)); return [POD.x + POD.a * .94 * s * w, POD.y + POD.b * .94 * t, lean2(POD.y + POD.b * t) + .003 + .020 * Math.sqrt(1 - d ** 2.4 * .999)] })
  })
  const n = (i, j) => { const at = (a, b) => rows[clamp(a, 0, 8)][clamp(b, 0, 16)]; const v = unit(cross(sub(at(i, j + 1), at(i, j - 1)), sub(at(i + 1, j), at(i - 1, j)))); return v[2] < 0 ? scale(v, -1) : v }
  const ids = rows.map((row, i) => row.map((p, j) => mesh.point(p, n(i, j))))
  for (let i = 0; i < 8; i++) mesh.strip(ids[i], ids[i + 1], false)
  return mesh
}
for (const [name, a, b] of [["pisca", .42, .985], ["brake", .02, .41], ["lanterna", -.55, .01], ["lanternaBranca", -.985, -.56]]) twin(name, mesh => { mesh.join(glassy(a, b)) })

/* ---------- para-choques ---------- */
const BLADE = [[-.016, .340], [.002, .346], [.012, .366], [.015, .410], [.012, .452], [.002, .470], [-.030, .480], [-.034, .473], [-.008, .462], [0, .444], [.002, .410], [0, .374], [-.010, .356], [-.020, .350]]
const STRIP = [[.010, .388], [.0175, .391], [.019, .408], [.0175, .425], [.010, .428]]
const fender = (line, end, tag) => {
  const half = flow(line, .02), whole = [...half.slice(1).reverse().map(([x, z]) => [-x, z]), ...half]
  const rows = shape => whole.map(([x, z], i) => {
    const a = whole[Math.max(i - 1, 0)], b = whole[Math.min(i + 1, whole.length - 1)], d = Math.hypot(b[0] - a[0], b[1] - a[1]), out = [-(b[1] - a[1]) / d * end, (b[0] - a[0]) / d * end]
    return shape.map(([o, y]) => [x + out[0] * o, y, z + out[1] * o])
  })
  sweep(car.mesh("friso" + tag), rows(BLADE), { round: true }); sweep(car.mesh("preto" + tag), rows(STRIP), { round: true })
}
fender([[0, -1.925], [.20, -1.925], [.38, -1.920], [.50, -1.900], [.60, -1.855], [.68, -1.785], [.728, -1.710], [.748, -1.645]], -1, "_Guard")
fender([[0, 2.040], [.20, 2.034], [.38, 2.012], [.50, 1.978], [.60, 1.925], [.68, 1.850], [.728, 1.775], [.748, 1.705]], 1, "_PlateRG")
twin("preto_Guard", () => tube([[.36, .435, -1.66], [.37, .425, -1.80], [.38, .41, -1.918]], .012, 8))
twin("preto_PlateRG", () => tube([[.36, .435, 1.72], [.37, .425, 1.86], [.38, .41, 2.005]], .012, 8))
plate(car, "PlateFront", { at: [0, .285, -1.905], end: -1, tilt: -.05 })

/* ---------- estribos ---------- */
twin("preto", () => {
  const rows = [SHUT - .012, POST, .700].map(z => [[.600, .266], [.756, .262], [.764, .266], [.764, .274], [.756, .282], [.610, .293]].map(([x, y]) => [x, y, z])), soup = new Soup()
  soup.grid(rows.map(q => [...q, q[0]])); return soup
})
twin("friso", mesh => sweep(mesh, span(8, SHUT - .010, .698).map(z => [[.755, .2825], [.763, .280], [.7685, .275], [.7685, .266], [.764, .2615], [.757, .263], [.757, .274]].map(([x, y]) => [x, y, z])), { round: false }))
for (const x of [.655, .677, .699, .721, .743]) twin("preto", () => roundedBox([.007, .005, 1.29], .002, 1).place(([a, b, c]) => [x + a, .2885 - (x - .61) * .082 + b, .045 + c]))

/* ---------- miudezas ---------- */
const grip = (z, y) => onSide([[z, y], [z + 1e-4, y]], 1)[0]
twin("friso", () => {
  const p = grip(.255, .822), soup = tube([[p[0] + .004, .822, .305], [p[0] + .024, .822, .292], [p[0] + .029, .822, .24], [p[0] + .026, .822, .195]], t => lerp(.010, .0075, t), 10)
  return soup.join(lathe([[.019, -.006], [.019, .003], [.014, .007], [0, .008]], 22).place(([x, y, z]) => [grip(.305, .822)[0] + z, .822 + y, .305 + x]))
})
// Puxador do capô e emblema.
{
  const p = hull.hit([0, .60, -3], [0, 0, 1], 2)
  car.put("friso", tube(bend([[0, .665, p[2] + .016], [0, .640, p[2] - .026], [0, .555, p[2] - .030], [0, .528, p[2] - .002]], .02, 5), .0085, 10))
  const q = onTop([[.0001, -.700], [.0001, -.7001]], 1)[0], n = hull.normal(q)
  const { LETTER } = require("./folga.cjs"), { emblem } = require("./details.cjs"), { metal, dark } = emblem(LETTER, .034), at = stand(q, [0, n[1], n[2]])
  car.put("friso", metal.place(at)); car.put("serigrafia", dark.place(at))
}
{ // Luz da placa, placa e fechadura do cofre
  const y = .795, p = hull.hit([0, y, 3], [0, 0, -1], 2), hump = new Soup()
  const rows = span(10, 0, 1).map(t => range(30, i => {
    const a = i / 30 * Math.PI * 2, k = Math.cos(t * Math.PI / 2) ** .55
    return [.135 * Math.cos(a) * k, y + .030 * Math.sin(a) * k - .012 * t, p[2] - .030 + .092 * Math.sin(t * Math.PI / 2)]
  }))
  hump.grid(rows, true); car.put("pintura_Pod", hump)
  car.put("preto", roundedBox([.20, .010, .030], .003).place(([a, b, c]) => [a, y - .036 + b, p[2] + .036 + c]))
  const lowP = hull.hit([0, .652, 3], [0, 0, -1], 2)
  plate(car, "PlateRear", { at: [0, .652, lowP[2] + .016], end: 1, tilt: .20 })
  const k = hull.hit([0, .505, 3], [0, 0, -1], 2)
  car.put("friso", roundedBox([.030, .040, .018], .006).place(([a, b, c]) => [a, .505 + b, k[2] + .004 + c]))
  car.put("friso", lathe([[.015, 0], [.013, .010], [0, .012]], 18).place(([a, b, c]) => [a, .498 + b, k[2] + .012 + c]))
}
mirror(car, { at: [.812, 1.015, -.455], size: [.062, .044, .030], root: [.622, .945, -.520], material: "friso", square: 2.4, arm: "friso", thick: [.0095, .008] })
const onGlass = path => path.map(([x, y]) => onFace([[x, y], [x + 1e-4, y]], 1)[0])
wiper(car, hull, onGlass, { from: [-.40, 1.083], to: [.02, 1.105], pivot: [-.235, 1.046] })
wiper(car, hull, onGlass, { from: [.06, 1.098], to: [.44, 1.068], pivot: [.185, 1.046] })
// Antena de para-lama, do lado do motorista.
{ const p = onSide([[-.70, .930], [-.7001, .930]], 1)[0]; car.put("friso_Aerial", tube([[-p[0], p[1], p[2]], [-p[0] - .004, p[1] + .30, p[2] + .06], [-p[0] - .006, p[1] + .62, p[2] + .12]], t => lerp(.0032, .0014, t), 6)) }
// Dois canos finos saindo do avental.
for (const x of [-.205, .205]) {
  car.put("cromado_Pipe", tube([[x, .246, 1.72], [x, .243, 1.88], [x, .238, 1.985]], .0165, 16))
  car.put("cromado_Pipe", lathe([[.0165, 0], [.0160, .003], [.0135, .003], [.0128, 0], [.0120, -.030]], 18).place(([a, b, c]) => [x + a, .238 + b, 1.985 + c]))
}
car.points.Pipe = [-.205, .238, 1.985]

/* ---------- rodas ---------- */
wheels(car, (put, size) => {
  const width = .150, bead = .196, w = seat(width)
  tyre(put, { r: size, rim: bead, width })
  brake(put, { rim: bead })
  put("aroLiga", barrel(bead, w - .002))
  // Aço com dez rasgos na beirada e calotinha cromada.
  const holes = range(10, i => {
    const a = (i + .5) / 10 * Math.PI * 2
    return corners([[.139, -.020, .008], [.156, -.022, .008], [.156, .022, .008], [.139, .020, .008]], .008, 4).map(([p, q]) => { const t = q / p; return [Math.cos(a + t) * p, Math.sin(a + t) * p] })
  })
  const rise = (x, y) => { const d = Math.hypot(x, y); return w - .030 + .020 * smooth((d - .160) / .018) + .014 * smooth((.128 - d) / .022) - .006 * smooth((.104 - d) / .012) }
  put("aroLiga", stamped({ outline: ring(.190, 80), holes, seeds: [.181, .174, .166, .160, .131, .124, .116, .108, .102, .096].flatMap(d => ring(d, Math.round(d * 420))), rise, depth: .012, step: .022, turn: 14 }))
  put("friso", lathe([[.092, w - .024], [.093, w - .012], [.088, w - .002], [.074, w + .008], [.052, w + .013], [.050, w + .016], [.030, w + .019], [0, w + .020]], 48))
})

/* ---------- escuro por trás ---------- */
const wells = [[f, fore], [r, aft]].map(([z, shape]) => ({ z, y: HUB, r: ARCH, deep: .40, low: .264, shape }))
lining(car, hull, { from: -1.755, to: 1.83, floor: .252, inset: .022, wells })
for (const w of wells) well(car, w.shape, w)

car.tell({
  wide: .785, rim: .196, tyre: .150, hood: [-.27, 1.235, -.62], exit: [-.79, .16, .72], covered: ["_Guard", "_PlateF", "_PlateRG"],
  surface: { defogger: [1.08, 1.29, .40, .030], seats: [.30, 1.05, .30, 1.06], far_window: [.96, 1.30, -.50, 1.05], far_post: [.31, .42], sheet: [-1.90, 3.80] },
  optics: { split: 9, bulb: [.562, .645, .050], blinker_bulb: [.568, .87] },
})

// Linhas que o interior e as peças da oficina também seguem.
module.exports = { hull, car, egg, onSide, onFace, onBack, onTop, chain, rev, centre, roofLine, shieldHalf, backHalf, doorPane, rearPane, panes, BELT }
if (require.main === module) car.save(process.argv[2] ?? path.resolve(__dirname, "../../../generated/lab"))
