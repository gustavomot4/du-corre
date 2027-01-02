// Interior do Rolê De Vinte 4.0: cabine alta de dois lugares e meio, com banco inteiriço
// partido em um terço e dois terços. O painel preto tem um bloco em pé na frente do
// motorista, com as saídas de ar quadriculadas, os relógios, o ar e o rádio, e recua do
// lado do carona. Alavanca comprida no assoalho e freio de mão de puxar. Referências em
// generated/carros/devinte/notas.md.

const fs = require("node:fs")
const path = require("node:path")
const { lerp, smooth, add, sub, unit, range, span, Soup, roundedBox, lathe, tube, bend, frame, turnX } = require("../hatch-v3/shapes.cjs")
const stock = require("../hatch-v3/cabin.cjs")
const cockpit = require("../hatch-v3/cockpit.cjs")
const strip = require("./strip.cjs")
const { save, windows, fascia, knob, both, soupOf } = require("./interior.cjs")
const { corners, dense } = require("./skin.cjs")
const { stamped } = require("./details.cjs")
const { ARROW } = require("./seta.cjs")
const outer = require("./devinte.cjs")

const { skin, wall, onScreen, side, loop, chain, lines } = outer
const X = -.400, FLOOR = .600, EYE = [X, 1.560, .150]
// Frente do bloco do motorista, frente do lado do carona e o alto dos dois.
const FACE = -.560, BACK = -.632, HIGH = 1.322

/* ---------- casca ---------- */
// Moldura da porta e colunas de lata, e teto de forro claro, com a borracha nos vidros.
const rev = list => [...list].reverse()
const { glassSide, glassTop, glassFoot, roofLine, roofRear, cabEdge, cabFoot, cabLook } = lines
const SASH = 1.318
const sash = side(span(24, .385, -.760).map(z => [z, SASH]), .05)
const regions = [
  { from: "screen", material: "trim", outline: loop(chain(rev(glassTop), rev(glassSide), rev(glassFoot))), holes: [lines.shieldPane] },
  { from: "top", material: "lining", outline: loop([...rev(glassTop), ...roofLine, ...roofRear.slice(1)]) },
  { from: "roofside", material: "silver", pair: true, outline: [...glassSide, ...roofLine, ...cabEdge, ...sash], holes: [lines.doorGlass, lines.vent] },
  { from: cabLook, material: "silver", outline: loop(chain(rev(roofRear), cabEdge, cabFoot)), holes: [lines.cabPane] },
]
const panes = [
  { name: "Front", from: "screen", outline: lines.shieldPane },
  { name: "Side", from: "side", outline: lines.doorGlass, wide: .012 },
  { name: "Side", from: "side", outline: lines.vent, wide: .010 },
  { name: "Rear", from: cabLook, outline: lines.cabPane, wide: .026 },
]
const wipers = { L: [-.640, .54], R: [.030, .54] }
const base = x => onScreen([[x, 1.378], [x, 1.379]])[0]
const up = onScreen([[0, 1.378], [0, 1.60]])
const extras = windows(skin, {
  front: lines.shieldPane, rear: lines.cabPane, screen: k => k ? up[up.length - 1] : up[0], wipers,
  side: { points: [...lines.doorGlass, ...lines.vent], opening: [1.362, 1.740, -.625, .222], slopes: [-.345, 1.32, 2, 0], post: [.40, .41] },
})

/* ---------- medidas ---------- */
const WHEEL = {
  at: [X, 1.172, -.388], tilt: -30, radius: .203, figure: ARROW, spokes: [-20, 200], wide: .056,
  pad: [[-.066, .046, .014], [.066, .046, .014], [.098, -.066, .018], [-.098, -.066, .018]],
}
const GEAR = [0, .716, -.400], BRAKE = [.118, .732, -.440]
const DIALS = { at: [X, 1.198, -.6120], tilt: -13 }
const SEATS = { x: X, drop: .370, slide: -.040, width: .7201 }
// Os dois pedaços do banco: [meio, largura].
const BENCH = [[-.480, .550], [.283, .950]]
const CARD = .846

const at3 = (soup, p) => soup.place(q => add(q, p))
const box = (size, r, n) => roundedBox(size, r, n)

/* ---------- portas ---------- */
// O nome depois do @ diz em que nó do jogo a malha vai morar: ver `regroup`.
const CARDS = "@DoorCards", MAT = "@Carpet"
const bins = () => new Proxy({}, { get: (own, key) => own[key] ??= new Soup() })
function doors(out) {
  const half = bins()
  const at = (x, y, z) => [x, y, z]
  // Da borracha do vidro desce um forro só, com a quina macia em cima.
  const profile = bend([[.925, 1.318], [.868, 1.334], [CARD, 1.316], [CARD - .004, 1.18], [CARD - .004, .66], [CARD + .010, FLOOR - .01]], .016, 4)
  const rows = span(20, -.930, .372).map(z => profile.map(([x, y]) => at(x, y, z)))
  half.dash.grid(rows)
  // Tecido em cima, com o friso, e carpete embaixo.
  const sheet = (soup, [z0, z1], [y0, y1], deep, cut = 0) => {
    const ring = corners([[z0, y0], [z1, y0], [z1, y1], [z0 + cut, y1]], .030, 5), mid = [(z0 + z1) / 2, (y0 + y1) / 2], X0 = CARD - .003
    const pull = k => ring.map(p => p.map((v, i) => lerp(v, mid[i], k)))
    soup.grid([ring.map(([z, y]) => [X0, y, z]), ring.map(([z, y]) => [X0 - deep * .7, y, z]), pull(.014).map(([z, y]) => [X0 - deep, y, z])], true)
    soup.grid(span(4, .014, 1).map(t => pull(t).map(([z, y]) => [X0 - deep, y, z])), true)
  }
  sheet(half.insert, [-.700, .300], [1.060, 1.285], .012)
  sheet(half.carpet, [-.740, .310], [.655, .935], .008)
  const IN = CARD - .014
  // Apoio de braço que é também o puxador, maçaneta, manivela, trava e alto-falante.
  const pull = bend([[IN + .010, .985, -.420], [IN - .046, .992, -.395], [IN - .052, .998, -.050], [IN + .010, .992, -.010]], .035, 5)
  half.black.join(tube(pull, .0170, 12))
  half.black.join(at3(box([.030, .056, .470], .012, 3), [IN + .004, .985, -.215]))
  half.black.join(at3(box([.012, .052, .130], .005, 2), [IN + .002, 1.190, -.570]))
  half.chrome.join(at3(box([.012, .018, .092], .006, 2), [IN - .010, 1.194, -.566]))
  const crank = [IN - .002, 1.105, -.470]
  half.black.join(lathe([[.028, 0], [.026, .008], [.011, .017], [0, .018]], 24).place(([x, y, z]) => add([-z, y, x], crank)))
  half.chrome.join(tube([[-.015, 0, 0], [-.026, -.032, .046], [-.028, -.054, .092]], .0062, 8).place(p => add(p, crank)))
  half.black.join(lathe([[0, .038], [.0120, .036], [.0135, .018], [.0105, 0]], 16).place(([x, y, z]) => add([-.028 - z, y - .054, x + .092], crank)))
  half.black.join(lathe([[0, .010], [.066, .012], [.074, .016], [.080, .004]], 36).place(([x, y, z]) => [CARD - .008 - z, .800 + y, -.560 + x]))
  for (const k of [-.045, -.0225, 0, .0225, .045]) half.panel.join(at3(box([.004, .0035, 2 * Math.sqrt(.062 ** 2 - k * k)], .0015, 1), [CARD - .021, .800 + k, -.560]))
  half.black.join(lathe([[.0055, 0], [.0065, .016], [.0045, .024], [0, .025]], 12).place(([x, y, z]) => [.872 + x, 1.330 + z, .245 + y]))
  out.trim.join(both(tube(span(10, -.740, .300).map(z => [.893, 1.334, z]), .0075, 8)))
  for (const [key, soup] of Object.entries(half)) out[key + CARDS].join(both(soup))
}

/* ---------- tapete, banco e caçamba ---------- */
function shellWork(out) {
  const hump = z => bend([[-.235, FLOOR - .01], [-.150, .706], [.150, .706], [.235, FLOOR - .01]], .055, 6).map(([x, y]) => [x, y + .10 * smooth((-z - .72) / .22), z])
  out["rubber" + MAT].grid(span(14, -.975, .300).map(hump))
  // Borracha canelada dos dois lados do túnel.
  for (const s of [-1, 1]) for (const x of span(13, .290, .800)) out["rubber" + MAT].join(at3(box([.012, .006, .560], .0025, 1), [s * x, FLOOR + .002, -.560]))
  // Quebra-sóis largos, com a haste.
  for (const s of [-1, 1]) {
    out.lining.join(box([.500, .018, .165], .008, 3).place(p => add(turnX(8)(p), [s * .365, 1.772, -.372])))
    out.black.join(tube([[s * .100, 1.778, -.448], [s * .635, 1.778, -.448]], .0055, 8))
  }
  // Caixão do banco, de lata preta.
  out.black.join(at3(box([1.36, .165, .430], .020, 3), [0, .682, .030]))
  // O que se vê pelo vidro de trás: a caçamba, a grade e o estepe.
  for (const part of outer.parts) {
    const into = { pintura: out.pintura, cacamba: out.pintura, preto: out.trimOutside, pneu: out.rubber }[part.material]
    if (!into || part.name.includes("Wheel")) continue
    const { positions: P, indices: I } = part
    for (let i = 0; i < I.length; i += 3) {
      const t = [0, 1, 2].map(k => [0, 1, 2].map(axis => P[I[i + k] * 3 + axis]))
      if (t.every(([, y, z]) => z > .468 && y > ({ pintura: 1.246, cacamba: 0 }[part.material] ?? 1.15))) into.tri(...t)
    }
  }
}

/* ---------- painel ---------- */
// Saída de ar em grade de quadradinhos, com a moldura.
function gridVent(out, place, [w, h], nx, ny) {
  const put = (soup, p) => soup.place(q => place(add(q, p)))
  out.gloss.join(put(box([w + .016, h + .016, .012], .006, 2), [0, 0, -.003]))
  out.black.join(put(box([w, h, .012], .003, 1), [0, 0, -.001]))
  for (const x of span(nx, -w / 2, w / 2)) out.panel.join(put(box([.0030, h, .007], .001, 1), [x, 0, .0065]))
  for (const y of span(ny, -h / 2, h / 2)) out.panel.join(put(box([w, .0030, .007], .001, 1), [0, y, .0065]))
}
function dashboard(out) {
  doors(out)
  shellWork(out)
  // O topo vai até o pé do vidro, que é curvo. O lado do carona é acolchoado e recua.
  const at = (x, [z, y]) => [x, y, z + .060 * Math.abs(x / .84) ** 2 * smooth((-.66 - z) / .12)]
  fascia(out, {
    profile: [[-.884, 1.356], [-.846, 1.338], [-.790, 1.325], [-.700, 1.320], [-.648, 1.312], [BACK + .004, 1.285], [BACK, 1.110], [BACK - .012, 1.000], [-.700, .965], [-.820, .955]],
    radius: .020, half: .850, split: 1.060, at, hard: "dash",
  })
  const on = (x, y, z = 0) => p => [x + p[0], y + p[1], BACK + z + p[2]]
  // Faixa comprida de frisos entre as duas grades, na frente do carona.
  out.black.join(box([.400, .088, .010], .006, 2).place(on(.405, 1.218, .000)))
  for (const y of span(7, 1.184, 1.252)) out.panel.join(box([.388, .0042, .008], .0016, 1).place(on(.405, y, .006)))
  gridVent(out, on(.706, 1.218, .004), [.118, .088], 7, 5)
  // Porta-luvas com trinco, e a bandeja aberta embaixo.
  out.panel.join(box([.520, .104, .016], .010, 3).place(on(.455, 1.102, .002)))
  out.chrome.join(knob(.0120, .012).place(on(.455, 1.130, .010)))
  out.black.join(box([.560, .050, .016], .008, 2).place(on(.455, 1.010, .000)))
  out.dash.join(box([.590, .018, .070], .008, 3).place(on(.455, .978, .020)))
  out.mark.join(box([.088, .0042, .002], .001, 1).place(on(.640, 1.150, .0108)))

  // Bloco do motorista: uma chapa em pé com a boca dos relógios, e o corpo atrás.
  const B = { x0: -.800, x1: .128, y0: .978, y1: 1.330 }, mid = [(B.x0 + B.x1) / 2, (B.y0 + B.y1) / 2]
  const window = corners([[X - .178, 1.126], [X + .178, 1.126], [X + .178, 1.276], [X - .178, 1.276]], .022, 5)
  const plate = soupOf(stamped({ outline: dense(corners([[B.x0, B.y0], [B.x1, B.y0], [B.x1, B.y1], [B.x0, B.y1]], .026, 6), .03, true), holes: [dense(window, .03, true)], rise: () => 0, depth: .075, step: .07, bevel: .006 }))
  out.dash.join(plate.place(p => add(p, [0, 0, FACE])))
  out.dash.join(box([B.x1 - B.x0 - .004, .030, .250], .012, 3).place(p => add(p, [mid[0], B.y1 - .016, FACE - .130])))
  for (const [x, w] of [[(B.x0 + X - .190) / 2, X - .190 - B.x0 - .01], [(B.x1 + X + .190) / 2, B.x1 - X - .190 - .01]]) out.dash.join(box([w, B.y1 - B.y0 - .02, .100], .010, 2).place(p => add(p, [x, mid[1], FACE - .058])))
  out.dash.join(box([.400, .135, .100], .010, 2).place(p => add(p, [X, B.y0 + .074, FACE - .058])))
  // Fundo da boca e os aros dos dois relógios.
  const dial = frame(DIALS.at, DIALS.tilt)
  out.black.join(box([.372, .170, .012], .006, 2).place(p => dial(add(p, [0, 0, -.0068]))))
  for (const x of [-.066, .066]) out.black.join(lathe([[.0610, -.002], [.0618, .008], [.0590, .011], [.0556, .008], [.0546, .0010]], 48).place(([a, b, c]) => dial([x + a, b, c])))
  const front = (x, y, z = 0) => p => [x + p[0], y + p[1], FACE + z + p[2]]
  // Esquerda: a grade de ar em cima e os dois reloginhos embaixo dela.
  gridVent(out, front(-.690, 1.252, .003), [.118, .088], 7, 5)
  out.black.join(box([.150, .094, .008], .010, 2).place(front(-.690, 1.120, .001)))
  for (const [x, a] of [[-.727, 130], [-.655, 64]]) {
    const on = front(x, 1.120, .004)
    out.gloss.join(lathe([[.0330, -.002], [.0336, .006], [.0315, .009], [.0290, .006], [.0284, .0012], [0, .001]], 36).place(on))
    for (const b of [150, 120, 90, 60, 30]) {
      const c = Math.cos(b * Math.PI / 180), s = Math.sin(b * Math.PI / 180), long = b % 60 === 30 ? .0070 : .0045
      out.mark.join(box([long, .0015, .0010], .0003, 1).place(([u, v, w]) => on([c * (.0225 + u) - s * v, s * (.0225 + u) + c * v, .0022 + w])))
    }
    const c = Math.cos(a * Math.PI / 180), s = Math.sin(a * Math.PI / 180)
    out.alert.join(tube([[-.005 * c, -.005 * s, .0042], [.020 * c, .020 * s, .0042]], .0010, 6).place(on))
    out.black.join(lathe([[.0048, 0], [.0044, .005], [0, .0056]], 14).place(on))
  }
  // Botão puxado dos faróis e o acendedor, na tira de baixo.
  for (const x of [-.735, -.675]) out.black.join(knob(.0125, .024).place(front(x, 1.030)))
  out.mark.join(box([.010, .0022, .001], .0004, 1).place(front(-.735, 1.0305, .0246)))
  // Direita: grade de ar, tecla cega, as corrediças do ar e o rádio.
  const R = -.040
  gridVent(out, front(R + .042, 1.266, .003), [.170, .060], 10, 3)
  for (const x of [R - .082, R - .082]) out.black.join(box([.040, .060, .010], .004, 2).place(front(x, 1.266, .002)))
  out.panel.join(box([.276, .084, .008], .008, 2).place(front(R + .016, 1.170, .001)))
  for (const [i, x] of [-.062, .030, -.018].entries()) {
    const y = 1.196 - i * .026
    out.black.join(box([.196, .0062, .004], .002, 1).place(front(R + .016, y, .0055)))
    out[i ? "mark" : "alert"].join(box([.0095, .0165, .014], .003, 1).place(front(R + .016 + x, y, .0110)))
  }
  out.black.join(box([.212, .070, .010], .005, 2).place(front(R + .016, 1.078, .001)))
  out.gloss.join(box([.190, .052, .016], .004, 2).place(front(R + .016, 1.078, .004)))
  for (const s of [-1, 1]) out.chrome.join(knob(.0118, .022).place(front(R + .016 + s * .078, 1.080, .012)))
  for (const i of range(5, k => k)) out.black.join(box([.0175, .0070, .008], .002, 1).place(front(R - .022 + i * .019, 1.0600, .0120)))
  out.black.join(box([.120, .030, .012], .005, 2).place(front(R + .016, 1.012, .002)))
  out.chrome.join(box([.040, .0050, .005], .002, 1).place(front(R + .016, 1.018, .009)))

  // Coluna, chave, alavancas e os pedais, que pendem de trás do painel.
  const column = frame(WHEEL.at, WHEEL.tilt)
  out.black.join(box([.092, .088, .170], .020, 3).place(p => column(add(p, [0, -.006, -.140]))))
  out.chrome.join(lathe([[0, .012], [.011, .012], [.013, 0]], 16).place(([x, y, z]) => column([.046 + z, y, x - .110])))
  out.black.join(tube([[-.03, .004, -.085], [-.10, .012, -.080], [-.190, .024, -.062]], t => lerp(.0055, .0088, t), 8).place(column))
  for (const [far, w, h] of [[.160, .052, .130], [.020, .074, .060], [-.120, .074, .060]]) {
    out.rubber.join(box([w, h, .016], .006, 2).place(p => add(turnX(-36)(p), [X + far, .735, -.800])))
    for (const k of [-.018, 0, .018]) out.black.join(box([w * .84, .0045, .006], .002, 1).place(p => add(turnX(-36)(add(p, [0, k, .009])), [X + far, .735, -.800])))
    out.black.join(tube([[X + far, .735, -.812], [X + far, .860, -.890], [X + far, .960, -.900]], .0085, 6))
  }
  // Aba da coifa: a sanfona anda com a alavanca e vem da biblioteca.
  out.rubber.join(lathe([[.098, 0], [.094, .010], [.062, .017], [.056, .020]], 28).place(([x, y, z]) => [GEAR[0] + x, .700 + z, GEAR[2] + y * 1.15]))
}

const plan = {
  regions, panes, wipers, dashboard, extras: { ...extras, dash: "#9fe0a8" }, onScreen: base,
  eye: EYE, wheel: WHEEL, gear: GEAR, lever: 1.42, gaiter: "rubber", handbrake: BRAKE, inner: [0, 1.690, -.385], stalk: [0, 1.812, -.452], visor: -.330, lamp: -.060,
  cluster: { at: frame(DIALS.at, DIALS.tilt)([0, 0, .0006]), tilt: DIALS.tilt },
  radio: { at: [-.024, 1.0865, FACE + .0126], tilt: 0 },
  mirror: { at: [1.036, 1.412, -.430], size: [.080, .090], root: [.905, 1.268, -.585], material: "trimOutside", round: .20, thick: [.015, .017] },
  hood: [-.865, 1.120, -.80],
  // Forro de porta, banco e pedal são os daqui: os da biblioteca foram feitos para quem tem
  // o chão a 27 cm da rua, e não a 60.
  doors: { belt: () => 1.330, cards: [[-.900, -.8999, "bare"], [.3600, .3601, "bare"]], post: .355, floor: FLOOR, slim: -.170 },
  seats: { x: SEATS.x, drop: SEATS.drop, slide: SEATS.slide, bolster: [.006, .012], headrest: "frame", width: SEATS.width },
  // Parede atrás do banco. O estepe anda na caçamba: o da biblioteca fica debaixo do assoalho.
  back: { at: y => wall(Math.max(y, 1.28)) - .030, low: FLOOR - .01, high: 1.316, spare: [0, .250, .050] },
  spots: { copo: [-.085, 1.408, -.640], pillar: [-.705, 1.452, -.560], trio: [.330, 1.356, -.690] },
  colors: {
    silver: "#b9b9b4", dash: "#1f2022", panel: "#2b2c2f", lining: "#c3c0b6", trim: "#141517", fabric: "#64686e", insert: "#6b6f76", vinyl: "#2c2e32", carpet: "#1d1e20",
    rubber: "#1a1b1d", alert: "#c8301f", leather: "#17181a",
  },
}

// As cores dos pedaços que moram em outro nó são as mesmas.
const OTHER = { ...stock.MATERIALS, ...plan.colors }
for (const key of ["dash", "panel", "insert", "carpet", "black", "chrome"]) plan.colors[key + CARDS] = OTHER[key]
plan.colors["rubber" + MAT] = OTHER.rubber

/* ---------- o que a biblioteca supõe de um carro baixo ---------- */
// Os dois bancos da biblioteca viram os dois pedaços do inteiriço, com três encostos de
// cabeça vazados. O encosto da biblioteca fica calado: o aro dele torce nos cantos.
const HEADS = [[-.440], [.050, .480]], MUTED = ["vinyl", "black", "chrome"]
function cushion(out, width, long, depth, bolster, channels, place) {
  if (width !== SEATS.width) return own.cushion(out, width, long, depth, bolster, channels, place)
  for (const key of MUTED) delete out[key].join
  const big = place([0, 0, 0])[0] > 0 ? 1 : 0, [mid, wide] = BENCH[big], put = ([u, y, z]) => { const p = place([0, y, z]); return [mid + u, p[1], p[2]] }
  own.cushion(out, wide, long, depth, bolster, channels, put)
  if (channels !== 7) return
  for (const x of HEADS[big]) {
    const lean = ([u, y, z]) => { const p = place([0, y, z]); return [x + u, p[1], p[2]] }
    const ring = bend([[0, .045, .670], [-.118, .045, .670], [-.104, .045, .820], [.104, .045, .820], [.118, .045, .670], [0, .045, .670]], .045, 6).slice(0, -1)
    out.vinyl.join(tube(ring.map(lean), .027, 12, true))
    for (const s of [-.055, .055]) out.chrome.join(tube([[s, .045, .6], [s, .045, .68]].map(lean), .006, 8))
  }
  for (const key of MUTED) out[key].join = () => out[key]
}
// Freio de mão de puxar: o punho em T embaixo do painel, do lado da porta.
function pullBrake(out) {
  const [x, y, z] = sub([-.655, .952, -.545], BRAKE)
  out.black.join(tube([[x - .058, y, z], [x + .058, y, z]], .0120, 14))
  out.chrome.join(tube([[x, y, z - .004], [x, y + .006, z - .190]], .0075, 10))
}
const lifted = (out, by, make) => {
  const mine = bins()
  make(mine)
  for (const [key, soup] of Object.entries(mine)) out[key].join(soup.place(p => add(p, by)))
}
// As garrafas de nitro foram feitas para um assoalho a 26 cm do chão.
const BOTTLE = [.060, FLOOR - .262, -.020]
const fit = (group, spots) => own.fit((name, fill, ...rest) => group(name, name.startsWith("Bottle_") ? out => lifted(out, BOTTLE, fill) : fill, ...rest), spots)
// O que a dieta mostra também tem altura fixa: desenha num carro `RISE` mais baixo e sobe.
const RISE = .305
// `further` leva o arco da gaiola mais para trás, rente à parede, para livrar o banco.
const raised = (make, further = 0) => (out, m) => lifted(out, [0, RISE, 0], mine => make(mine, {
  ...m, floor: m.floor - RISE, cards: [[-.900, .360, "door"]], belt: z => m.belt(z) - RISE, ground: z => m.ground(z) - RISE,
  half: (y, z) => m.half(y + RISE, z), wall: (y, z) => m.wall(y + RISE, z), roof: (x, z) => m.roof(x, z) - RISE,
  plan: {
    ...m.plan, back: { ...m.plan.back, at: y => m.plan.back.at(y + RISE) + further, high: m.plan.back.high - RISE },
    extras: { ...extras, foot: sub(extras.foot, [0, RISE, 0]), front_opening: extras.front_opening.map((v, i) => i ? v - RISE : v) },
  },
}))
// Os espelhos miram o olho de quem senta neste banco, e não o do Hatch 03.
const mirrorNormal = (at, seen) => unit(add(unit(sub(EYE, at)), unit(seen)))

// A biblioteca junta tudo o que o painel desenha no nó Cabin. Os forros de porta e o tapete
// daqui precisam ir para os nós deles, senão a dieta não os tira.
function regroup(file) {
  const glb = fs.readFileSync(file), long = glb.readUInt32LE(12), gltf = JSON.parse(glb.subarray(20, 20 + long)), rest = glb.subarray(20 + long)
  const kinds = gltf.materials.map(m => m.name), groups = gltf.nodes.filter(n => n.mesh === undefined)
  gltf.nodes.forEach((node, i) => {
    const mesh = gltf.meshes[node.mesh], [key, home] = mesh ? kinds[mesh.primitives[0].material].split("@") : []
    if (!home) return
    mesh.primitives[0].material = kinds.indexOf(key)
    node.name = mesh.name = `${home}_${key}_own`
    for (const group of groups) if (group.children) group.children = group.children.filter(c => c !== i)
    const to = groups.find(group => group.name === home)
    to.children = [...to.children ?? [], i]
  })
  // O banco da oficina deita mais que este: fica mais à frente para não furar a parede.
  groups.find(group => group.name === "Cabin").extras.seat[2] = -.105
  // As cores com @ são as últimas da lista: saem sem mudar o número das outras.
  gltf.materials = gltf.materials.filter(m => !m.name.includes("@"))
  const json = Buffer.from(JSON.stringify(gltf)), text = Buffer.concat([json, Buffer.alloc((4 - json.length % 4) % 4, 0x20)]), head = Buffer.from(glb.subarray(0, 20))
  head.writeUInt32LE(20 + text.length + rest.length, 8); head.writeUInt32LE(text.length, 12)
  fs.writeFileSync(file, Buffer.concat([head, text, rest]))
}

const own = { fit: cockpit.fit, stock: { ...stock }, cushion: stock.cushion, strip: { ...strip } }
module.exports = folder => {
  // As trocas só valem enquanto este carro é gravado.
  cockpit.fit = fit
  Object.assign(stock, { handbrake: pullBrake, cushion, mirrorNormal })
  Object.assign(strip, { floorPan: raised(own.strip.floorPan), doorSkins: raised(own.strip.doorSkins), cage: raised(own.strip.cage, .040) })
  try { save("devinte", skin, plan, outer.parts, folder) } finally {
    cockpit.fit = own.fit
    Object.assign(stock, own.stock); Object.assign(strip, own.strip)
  }
  regroup(path.join(folder, "devinte-cabin.glb"))
}
