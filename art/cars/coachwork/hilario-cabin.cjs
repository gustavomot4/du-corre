// Interior do Toca Hilário 3.0: cabine dupla alta, painel cinza-escuro com a moldura
// prateada em pé no meio, a tela entre duas saídas de ar compridas, o ar-condicionado
// digital embaixo e, no console, a alavanca da tração ao lado da do câmbio. Referências em
// generated/carros/hilario/notas.md.

const fs = require("node:fs")
const path = require("node:path")
const { lerp, clamp, smooth, add, sub, range, span, roundedBox, lathe, tube, frame, Soup } = require("../hatch-v3/shapes.cjs")
const { save, windows, fascia, binnacle, boxVent, tunnel, both, soupOf } = require("./interior.cjs")
const { stamped } = require("./details.cjs")
const { Mesh, corners, dense, curve } = require("./skin.cjs")
const { BURROW } = require("./toca.cjs")
const outer = require("./hilario.cjs")

const { skin, onScreen, side, loop, chain, lines } = outer

/* ---------- a cabine vista como a de um carro baixo ---------- */
// A biblioteca desenha para um carro de chão a 26 cm e com o motorista no meio do
// entre-eixos. Aqui o chão fica 34 cm mais alto e os bancos, 27 cm mais à frente. Em vez de
// corrigir cada peça, a picape inteira desce e recua, a biblioteca desenha nela como num
// carro qualquer, e no fim `settle` devolve tudo ao lugar.
const SHIFT = [0, .340, -.270]
const inner = p => sub(p, SHIFT), real = p => add(p, SHIFT), inward = list => list.map(inner), outward = list => list.map(real)
const low = {
  at(look, [u, v]) {
    const p = look === "side" ? skin.at(look, [u - SHIFT[2], v + SHIFT[1]]) : skin.at(look, [u, v - SHIFT[2]])
    return p && inner(p)
  },
  normal: p => skin.normal(real(p)),
  panel(mesh, { outline, holes = [], ...rest }) {
    const sheet = skin.panel(new Mesh(), { ...rest, outline: outward(outline), holes: holes.map(outward) })
    for (let i = 0; i < sheet.positions.length; i += 3) for (const k of [1, 2]) sheet.positions[i + k] -= SHIFT[k]
    return sheet
  },
}

const X = -.370, EYE = [X, 1.226, .250]
const belt = curve([[-1.0, .944], [-.70, .949], [.25, .968], [.60, .973], [1.40, .978]])
const STACK = { at: [0, .842, -.448], tilt: -12 }
const stack = frame(STACK.at, STACK.tilt)

/* ---------- casca ---------- */
const rev = list => [...list].reverse()
const { glassSide, glassTop, glassFoot, roofLine, roofRear, cabFoot, cabLook } = lines
const cabEdge = lines.cabEdge.slice(0, -1), corner = cabEdge[cabEdge.length - 1]
const sash = side([[corner[2] - .012, 1.300], ...span(34, .98, -.930).map(z => [z, belt(z - SHIFT[2]) + SHIFT[1] - .018])], .05)
const regions = [
  { from: "screen", material: "panel", outline: loop(chain(rev(glassTop), rev(glassSide), rev(glassFoot))), holes: [lines.shieldPane] },
  { from: "top", material: "lining", outline: loop([...rev(glassTop), ...roofLine, ...roofRear.slice(1)]) },
  { from: "roofside", material: "panel", pair: true, outline: [...glassSide, ...roofLine, ...cabEdge, ...sash], holes: [lines.doorGlass, lines.rearGlass, lines.sail] },
  { from: cabLook, material: "panel", outline: loop(chain(rev(roofRear), cabEdge, cabFoot)), holes: [lines.cabPane] },
].map(r => ({ ...r, outline: inward(r.outline), holes: r.holes?.map(inward) }))
const panes = [
  { name: "Front", from: "screen", outline: lines.shieldPane },
  { name: "Side", from: "side", outline: lines.doorGlass, wide: .013 },
  { name: "Side", from: "side", outline: lines.rearGlass, wide: .013 },
  { name: "Side", from: "side", outline: lines.sail, wide: .010 },
  { name: "Rear", from: cabLook, outline: lines.cabPane, wide: .024 },
].map(p => ({ ...p, outline: inward(p.outline) }))
const wipers = { L: [-.620, .60], R: [.020, .56] }
const base = x => onScreen([[x, 1.374], [x, 1.375]])[0]
const up = onScreen([[0, 1.374], [0, 1.62]])
const extras = windows(skin, {
  front: lines.shieldPane, rear: lines.cabPane, screen: k => k ? up[up.length - 1] : up[0], wipers,
  side: { points: [...lines.doorGlass, ...lines.rearGlass], opening: [1.318, 1.722, -.800, .822], slopes: [-.330, .76, 2, 0], post: [.045, .130] },
})

/* ---------- painel ---------- */
const WHEEL = {
  at: [X, .915, -.300], tilt: -25, radius: .190, figure: BURROW, spokes: [4, 176, 236, 304], wide: .046,
  pad: [[-.074, .050, .040], [.074, .050, .040], [.060, -.066, .030], [-.060, -.066, .030]],
}
const GEAR = [-.012, .462, -.190], TRANSFER = [.066, .458, -.120]
const CLUSTER = { at: [X, .9880, -.606], tilt: -12 }
const SLIM = -.055
function dashboard(out) {
  // Dentro do capelinho o painel afunda, para os mostradores aparecerem inteiros.
  const dip = (x, z) => .070 * smooth((.216 - Math.abs(x - X)) / .03) * smooth((-.492 - z) / .05) * smooth((z + .84) / .10)
  const at = (x, [z, y]) => {
    const t = Math.abs(x / .76)
    return [x, y - dip(x, z) - .020 * t ** 2.4 * smooth((-.60 - z) / .22), z - .050 * t ** 2.4 * smooth((z + .8) / .3) + .120 * t ** 2.4 * smooth((-.74 - z) / .3)]
  }
  const on = (soup, x, y, z) => soup.place(p => add(at(x + p[0], [z, y + p[1]]), [0, 0, p[2]]))
  const flat = (outline, high, depth = .012) => soupOf(stamped({ outline: dense(outline, .008, true), rise: () => high, depth, step: .03, bevel: .003 }))
  fascia(out, {
    profile: [[-1.08, .964], [-.96, .982], [-.80, .992], [-.60, .986], [-.510, .962], [-.466, .918], [-.456, .850], [-.466, .806], [-.484, .782], [-.494, .664], [-.56, .575], [-.70, .530]],
    radius: .038, half: .790, split: .800, at,
  })
  // Saia escura do pé do para-brisa até embaixo do painel, para os cantos não mostrarem a rua.
  const foot = inward([...rev(lines.glassFoot).map(([x, y, z]) => [-x, y, z]), ...lines.glassFoot.slice(1)])
  const skirt = [[.012, .010], [.090, .050]].map(([down, aft]) => foot.map(([x, y, z]) => [x * .985, y - down, z + aft]))
  out.panel.grid(skirt); out.panel.grid(rev(skirt))

  // Capelinho largo, de ombro quadrado, com os aros prateados dos mostradores.
  binnacle(out, { x: X, y: .892, z: -.474, back: -.84, wide: .228, high: .182, square: 2.9, lean: .036, thick: .950 })
  const dials = frame(CLUSTER.at, CLUSTER.tilt)
  for (const s of [-1, 1]) out.silver.join(lathe([[.0595, -.006], [.0595, .0018], [.0572, .0034], [.0552, .0015], [.0552, -.004]], 52).place(p => dials(add(p, [s * .066, 0, 0]))))
  const column = frame(WHEEL.at, WHEEL.tilt)
  out.black.join(lathe([[.046, -.22], [.048, -.10], [.042, -.054], [0, -.050]], 30).place(column))
  for (const s of [-1, 1]) out.black.join(tube([[s * .03, .01, -.085], [s * .1, .012, -.08], [s * .172, .016, -.065]], t => lerp(.0065, .0105, t), 8).place(column))
  // Do volante: a chapa prateada dos raios do lado, com os botões do som.
  for (const s of [-1, 1]) {
    out["silver@SteeringWheel"].join(roundedBox([.058, .040, .012], .006, 2).place(([x, y, z]) => [s * (.112 + x), .006 + y * lerp(1.15, .85, clamp((x + .03) / .06)), -.0060 + z]))
    for (const y of [-.007, .019]) out["black@SteeringWheel"].join(roundedBox([.030, .0120, .006], .003, 2).place(p => add(p, [s * .110, y, .0015])))
  }

  // Ar nas pontas, em pé, com o porta-copo de puxar embaixo de cada um.
  for (const s of [-1, 1]) {
    const place = p => add(at(s * .682 + p[0], [-.4560, .885]), [0, p[1], p[2]])
    out.silver.join(roundedBox([.104, .104, .012], .016, 3).place(p => place(add(p, [0, 0, -.003]))))
    boxVent(out, place, [.080, .080], 6)
    out.panel.join(on(roundedBox([.110, .024, .016], .006, 2), s * .678, .794, -.470))
  }
  for (const i of range(3, k => k)) out.black.join(on(roundedBox([.030, .024, .012], .004, 2), -.690 + i * .038, .742, -.489))
  // Carona: porta-luvas de cima e de baixo, cada um com o puxador dele.
  out.dash.join(on(roundedBox([.380, .098, .018], .018, 4), .395, .890, -.4600))
  out.black.join(on(roundedBox([.090, .016, .010], .006), .395, .858, -.4490))
  out.panel.join(on(roundedBox([.400, .124, .022], .020, 4), .395, .710, -.4880))
  out.black.join(on(roundedBox([.100, .020, .012], .007), .395, .752, -.4750))

  // Miolo: moldura prateada que estreita para baixo.
  const put = (soup, x, y, z = 0) => soup.place(p => stack(add(p, [x, y, z])))
  const face = [[-.186, .108, .020], [.186, .108, .020], [.176, -.030, .030], [.128, -.168, .022], [-.128, -.168, .022], [-.176, -.030, .030]], within = k => rev(corners(face.map(([x, y, r]) => [x * (1 - k / .15), y - k * Math.sign(y), r]), .03, 6))
  out.panel.join(put(flat(within(-.004), -.0060, .12), 0, 0))
  out.silver.join(put(flat(within(0), .0060, .014), 0, 0))
  for (const s of [-1, 1]) boxVent(out, p => stack(add(p, [s * .1400, .0440, .0060])), [.050, .108], 8)
  // Tela com os botões dos lados e dois giratórios nos cantos de baixo.
  out.black.join(put(roundedBox([.204, .122, .012], .006, 2), 0, .0420, .0040))
  out.gloss.join(put(roundedBox([.148, .084, .004], .003, 2), 0, .0560, .0105))
  for (const s of [-1, 1]) {
    for (const y of range(4, k => .0880 - k * .0210)) out.panel.join(put(roundedBox([.0170, .0130, .005], .002, 1), s * .0880, y, .0110))
    out.silver.join(put(lathe([[.0115, 0], [.0115, .0060], [.0102, .0070]], 28), s * .0860, -.0045, .0095)); out.black.join(put(lathe([[.0104, 0], [.0098, .0130], [.0084, .0140], [0, .0140]], 28), s * .0860, -.0045, .0095))
  }
  for (const i of range(6, k => k)) out.panel.join(put(roundedBox([.0200, .0110, .005], .002, 1), -.0575 + i * .0230, -.0045, .0110))
  // Pisca-alerta entre a tela e o ar.
  out.black.join(put(roundedBox([.046, .0180, .008], .004, 2), 0, -.0360, .0060))
  out.alert.join(put(flat(corners([[-.0080, -.0056], [.0080, -.0056], [0, .0076]], .003), .0015, .004), 0, -.0365, .0100))
  // Ar digital: visor no meio, temperatura e ventilador em teclas de balanço dos lados.
  out.black.join(put(roundedBox([.226, .070, .010], .010, 3), 0, -.0900, .0040))
  out.gloss.join(put(roundedBox([.104, .0280, .005], .003, 2), 0, -.0770, .0085))
  for (const [x, w] of [[-.034, .018], [-.004, .010], [.030, .024]]) out.mark.join(put(roundedBox([w, .0070, .001], .0004, 1), x, -.0765, .0113))
  for (const s of [-1, 1]) {
    out.silver.join(put(roundedBox([.0300, .0480, .008], .007, 3), s * .0840, -.0890, .0085))
    for (const t of [-1, 1]) out.black.join(put(roundedBox([.0100, .0022, .001], .0004, 1), s * .0840, -.0890 + t * .0145, .0128))
  }
  for (const i of range(5, k => k)) out.panel.join(put(roundedBox([.0200, .0140, .005], .002, 1), -.0460 + i * .0230, -.1080, .0090))
  // Nicho com a tomada de 12 volts.
  out.black.join(put(roundedBox([.190, .0300, .010], .008, 3), 0, -.1460, .0035))
  out.chrome.join(put(lathe([[.0115, 0], [.0115, .0040], [.0095, .0050]], 26), .060, -.1460, .0080)); out.black.join(put(lathe([[.0096, .0036], [0, .0030]], 24), .060, -.1460, .0080))
  // Relógio e computador de bordo numa caixinha em cima do painel.
  const clock = frame([0, .9930, -.5300], -16)
  out.dash.join(roundedBox([.196, .052, .110], .018, 4).place(p => clock(add(p, [0, -.004, -.052]))))
  out.gloss.join(roundedBox([.160, .0300, .006], .004, 2).place(p => clock(add(p, [0, -.002, .0020]))))
  for (const [x, w] of [[-.050, .026], [-.006, .034], [.050, .020]]) out.mark.join(roundedBox([w, .0080, .001], .0004, 1).place(p => clock(add(p, [x, -.002, .0052]))))

  // A grade preta entre o capô e o vidro.
  const cowl = [...lines.glassFoot.map(([x, y, z]) => [x, y - .004, z - .012])], ahead = cowl.map(([x, y, z]) => [x * 1.03, y - .020, z - .100])
  out.trimOutside.grid([cowl, ahead].map(row => { const r = inward(row); return [...rev(r).map(([x, y, z]) => [-x, y, z]), ...r.slice(1)] }))

  /* portas: a biblioteca só tem a manivela, então aqui entram a maçaneta cromada no
     nicho prateado, os botões do vidro, o porta-trecos e o puxador. */
  const door = key => out[`${key}@DoorCards`]
  for (const [from, to, keys] of [[-.575, .2395, 4], [.4735, 1.0, 1]]) {
    const middle = (from + to) / 2, arm = middle + .02, high = belt(arm) - .1, pull = keys > 1 ? from + .165 : from + .075, out_ = .050 + .005
    door("silver").join(both(roundedBox([.010, .050, .118], .0048, 2).place(p => add(p, [.677 + out_, high - .002, pull]))))
    door("black").join(both(roundedBox([.010, .034, .098], .0045, 2).place(p => add(p, [.6745 + out_, high - .002, pull]))))
    door("chrome").join(both(roundedBox([.010, .015, .080], .0045, 2).place(p => add(p, [.6680 + out_, high - .002, pull + .004]))))
    door("silver").join(both(roundedBox([.052, .010, .190], .0045, 2).place(p => add(p, [.668 + out_, high - .1935, arm - .050]))))
    for (const k of range(keys, i => i)) door("black").join(both(roundedBox([.017, .010, .028], .003, 1).place(p => add(p, [.668 + out_ + (k % 2 - .5) * (keys > 1 ? .022 : 0), high - .1860, arm - .105 + (k >> 1) * .040]))))
    door("black").join(both(tube([[.676 + out_, high - .204, arm + .100], [.655 + out_, high - .150, arm + .112], [.655 + out_, high - .090, arm + .120], [.690 + out_, high - .046, arm + .126]], t => .0110 + .0025 * Math.sin(Math.PI * t), 12)))
    door("panel").join(both(roundedBox([.054, .092, (to - from) * .80], .016, 2).place(p => add(p, [.676 + out_, .345, arm + .02]))))
  }

  // Console: desce do painel até a alavanca, de beirada prateada.
  const slope = new Soup()
  slope.grid([[-.500, .680], [-.446, .600], [-.384, .522], [-.320, .476], [-.262, .462]].map(([z, y]) => [[-.112, y - .09], [-.110, y - .010], [-.102, y], [.102, y], [.110, y - .010], [.112, y - .09]].map(([x, h]) => [x, h, z])))
  out.panel.join(slope)
  tunnel(out, { from: -.46, to: .34, wide: .224 })
  const lid = (z, high = .4525) => p => add([p[0], p[2], -p[1]], [0, high, z])
  out.silver.join(flat(corners([[-.092, -.108], [.104, -.108], [.104, .092], [-.092, .092]], .022, 6), .0050).place(lid(-.170)))
  out.black.join(flat(corners([[-.082, -.098], [.094, -.098], [.094, .082], [-.082, .082]], .018, 6), .0066).place(lid(-.170)))
  // Alavanca da tração, curta, com coifa própria e a bola marcada.
  const lever = p => add(p, TRANSFER)
  out.leather.join(lathe([[.030, .002], [.027, .012], [.019, .030], [.011, .052], [.0085, .060]], 26).place(([x, y, z]) => lever([x, z, y])))
  out.chrome.join(tube([[0, .050, 0], [0, .118, .012]].map(lever), .0055, 12))
  out.leather.join(lathe([[0, -.020], [.011, -.018], [.0165, -.004], [.0185, .010], [.0150, .022], [0, .026]], 26).place(([x, y, z]) => lever([x, .134 + z, .014 - y])))
  out.mark.join(roundedBox([.0140, .0012, .0040], .0005, 1).place(p => lever(add(p, [0, .1602, .014]))))
  for (const z of [.046, .132]) {
    const cup = p => add([p[0], p[2], -p[1]], [.054, .4545, z])
    out.silver.join(lathe([[.0405, .000], [.0400, .005], [.0362, .005]], 32).place(cup)); out.gloss.join(lathe([[.0364, .004], [0, .003]], 28).place(cup))
  }
  // Apoio de braço com porta-objetos.
  out.vinyl.join(roundedBox([.180, .094, .290], .024, 4).place(p => add(p, [0, .524, .365])))
  out.black.join(roundedBox([.050, .012, .014], .004, 2).place(p => add(p, [0, .545, .218])))
}

const plan = {
  // O que `settle` grava é `extras`, no lugar de verdade; aqui vai o que a biblioteca mede.
  regions, panes, wipers, dashboard, onScreen: x => inner(base(x)),
  extras: { ...extras, foot: inner(extras.foot), front_opening: extras.front_opening.map((v, i) => i ? v - SHIFT[1] : v), dash: "#ff9a4a", cloth: "ribbed" },
  eye: EYE, wheel: WHEEL, gear: GEAR, lever: .96, handbrake: [-.066, .458, .170], inner: [0, 1.318, -.262], stalk: [0, 1.372, -.332], visor: -.092,
  cluster: CLUSTER,
  radio: { at: stack([0, .0560, .0130]), tilt: STACK.tilt },
  mirror: { at: inner([1.008, 1.372, -.752]), size: [.094, .078], root: inner([.800, 1.262, -.830]), material: "friso", round: .50, thick: [.034, .038] },
  hood: [-.775, .66, -.95],
  doors: { belt: z => belt(z) + .004, cards: [[-.735, .3110, "power"], [.3140, 1.1870, "power"], [1.1872, 1.316, "side"]], post: .362, floor: .255, slim: SLIM },
  seats: { x: X, drop: .016, bolster: [.040, .058], headrest: "pad", width: .53 },
  rear: { z: .585, drop: .016, width: 1.32, shelf: [.925, 1.215, 1.298, .082], slim: SLIM },
  spots: { copo: [-.080, 1.040, -.640], pillar: [-.648, 1.062, -.560], trio: [.300, 1.020, -.620] },
  colors: {
    silver: "#85898e", friso: "#d5d8db", dash: "#2c2e32", panel: "#393c41", lining: "#b4b2ab", trim: "#202124", fabric: "#45474c", insert: "#54565b", vinyl: "#3b3d42", carpet: "#1c1d1f", alert: "#d0241c",
  },
}
const HOMES = { "silver@SteeringWheel": "silver", "black@SteeringWheel": "black" }
for (const key of ["silver", "black", "chrome", "panel"]) HOMES[`${key}@DoorCards`] = key
for (const key in HOMES) plan.colors[key] = "#808080"

/* ---------- de volta ao lugar ---------- */
// No arquivo pronto: leva cada pedaço com @ para o nó dele, sobe a cabine e grava as janelas
// nas medidas da picape.
function settle(file) {
  const glb = fs.readFileSync(file), long = glb.readUInt32LE(12), gltf = JSON.parse(glb.subarray(20, 20 + long)), rest = Buffer.from(glb.subarray(20 + long))
  const kinds = gltf.materials.map(m => m.name), groups = gltf.nodes.filter(n => n.mesh === undefined), home = groups.find(g => g.name === "Cabin")
  for (const i of [...home.children]) {
    const node = gltf.nodes[i], mesh = gltf.meshes[node.mesh], kind = kinds[mesh.primitives[0].material], key = HOMES[kind]
    if (!key) continue
    const to = groups.find(g => g.name === kind.split("@")[1])
    mesh.primitives[0].material = kinds.indexOf(key)
    node.name = mesh.name = `${to.name}_${key}_own`
    home.children = home.children.filter(c => c !== i); to.children = [...to.children ?? [], i]
  }
  gltf.materials = gltf.materials.filter(m => !m.name.includes("@"))
  for (const group of groups) {
    // Quem tem lugar próprio muda de lugar. O resto foi desenhado na origem: andam os pontos.
    if (group.translation.some(v => v)) { group.translation = real(group.translation); continue }
    for (const i of group.children ?? []) {
      const spot = gltf.accessors[gltf.meshes[gltf.nodes[i].mesh].primitives[0].attributes.POSITION], from = 8 + gltf.bufferViews[spot.bufferView].byteOffset
      for (let n = 0; n < spot.count; n++) for (const k of [1, 2]) { const at = from + n * 12 + k * 4; rest.writeFloatLE(rest.readFloatLE(at) + SHIFT[k], at) }
      spot.min = real(spot.min); spot.max = real(spot.max)
    }
  }
  home.extras = { ...home.extras, foot: extras.foot, front_opening: extras.front_opening, seat: real(home.extras.seat) }
  const json = Buffer.from(JSON.stringify(gltf)), text = Buffer.concat([json, Buffer.alloc((4 - json.length % 4) % 4, 0x20)]), head = Buffer.from(glb.subarray(0, 20))
  head.writeUInt32LE(20 + text.length + rest.length, 8); head.writeUInt32LE(text.length, 12)
  fs.writeFileSync(file, Buffer.concat([head, text, rest]))
}
// As peças de fora, para o capô e os eixos, no mesmo carro baixo.
const lowered = parts => Object.assign(parts.filter(p => ["pintura", "preto"].includes(p.material) && !p.name.includes("Wheel")).map(p => ({ ...p, positions: Float32Array.from(p.positions, (v, i) => v - SHIFT[i % 3]) })), {
  wheels: Object.fromEntries(["front", "rear"].map(k => [k, { ...parts.wheels[k], z: parts.wheels[k].z - SHIFT[2] }])),
})

module.exports = folder => {
  save("hilario", low, plan, lowered(outer.parts), folder)
  settle(path.join(folder, "hilario-cabin.glb"))
}
