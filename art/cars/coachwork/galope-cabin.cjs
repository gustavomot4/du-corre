// Interior do Folga Galope GTI Turbo: painel preto e sóbrio de tampa larga, capelinho em
// arco com dois mostradores redondos de aro cromado, duas saídas de ar no alto do miolo, a
// fileira de botões com o pisca-alerta no meio e a moldura prateada do rádio e do ar.
// Referências no README.

const { clamp, lerp, smooth, add, range, span, roundedBox, lathe, tube, frame, turnX } = require("../hatch-v3/shapes.cjs")
const { save, windows, fascia, binnacle, boxVent, tunnel, both, soupOf } = require("./interior.cjs")
const { stamped } = require("./details.cjs")
const { Mesh, corners, dense } = require("./skin.cjs")
const { LETTER } = require("./folga.cjs")
const outer = require("./galope.cjs")

const { skin, onScreen, side, loop, chain, lines } = outer
const X = -.352, EYE = [X, 1.178, .235]
const belt = z => lerp(.868, .952, clamp((z + .75) / 1.95))
const STACK = { at: [0, .775, -.432], tilt: -12 }
const stack = frame(STACK.at, STACK.tilt)

/* ---------- casca ---------- */
const rev = path => [...path].reverse()
const { glassSide, glassTop, glassFoot, roofLine, roofRear, gateSide } = lines
const tailEnd = gateSide[gateSide.length - 1]
const sash = side([[tailEnd[2] - .02, tailEnd[1] - .02], ...span(34, 1.60, -.82).map(z => [z, belt(z) - .02])], .05)
// O forro do lado passa um dedo da tampa, para o canto não mostrar o céu.
const brim = side(gateSide.map(([, y, z]) => [z + .012 + .012 * smooth((y - 1.0) / .06), y - .002]), 1)
const lidFoot = span(20, tailEnd[0], 0).slice(1).map(x => skin.at("rear", [x, tailEnd[1]]))
const regions = [
  { from: "screen", material: "panel", outline: loop(chain(rev(glassTop), rev(glassSide), rev(glassFoot))), holes: [lines.shieldPane] },
  { from: "top", material: "lining", outline: loop([...rev(glassTop), ...roofLine, ...roofRear.slice(1)]) },
  { from: "roofside", material: "panel", pair: true, outline: [...glassSide, ...roofLine, ...brim, ...sash], holes: [lines.doorGlass, lines.rearGlass, lines.rearVent] },
  { from: "hatch", material: "panel", outline: loop([...rev(roofRear), ...gateSide.slice(1), ...lidFoot]), holes: [lines.lidPane] },
]
const panes = [
  { name: "Front", from: "screen", outline: lines.shieldPane },
  { name: "Side", from: "side", outline: lines.doorGlass, wide: .014 },
  { name: "Side", from: "side", outline: lines.rearGlass, wide: .012 },
  { name: "Side", from: "side", outline: lines.rearVent, wide: .010 },
  { name: "Rear", from: "hatch", outline: lines.lidPane },
]
const wipers = { L: [-.58, .60], R: [.06, .55] }
const base = x => onScreen([[x, 1.000], [x, 1.001]])[0]
const up = onScreen([[0, 1.000], [0, 1.27]])
const extras = windows(skin, {
  front: lines.shieldPane, rear: lines.lidPane, screen: k => k ? up[up.length - 1] : up[0], wipers,
  side: { points: [...lines.doorGlass, ...lines.rearGlass], opening: [.905, 1.338, -.53, 1.19], slopes: [-.20, .62, 1.02, 1.19], post: [.165, .345] },
})

/* ---------- painel ---------- */
const WHEEL = { at: [X, .892, -.312], tilt: -24, radius: .186, figure: LETTER, spokes: [6, 174, 270], wide: .056, pad: [[-.082, .050, .046], [.082, .050, .046], [.046, -.072, .034], [-.046, -.072, .034]] }
const GEAR = [0, .458, -.165], CLUSTER = { at: [X, .9660, -.606], tilt: -12 }
function dashboard(out) {
  // Dentro do capelinho o painel afunda, para os mostradores aparecerem inteiros.
  const dip = (x, z) => .060 * smooth((.212 - Math.abs(x - X)) / .03) * smooth((-.492 - z) / .05) * smooth((z + .86) / .10)
  const at = (x, [z, y]) => {
    const t = Math.abs(x / .74)
    return [x, y - dip(x, z) - .042 * t ** 2.4 * smooth((-.64 - z) / .22), z - .058 * t ** 2.4 * smooth((z + .8) / .3)]
  }
  const on = (soup, x, y, z) => soup.place(p => add(at(x + p[0], [z, y + p[1]]), [0, 0, p[2]]))
  const flat = (outline, high, depth = .012) => soupOf(stamped({ outline: dense(outline, .008, true), rise: () => high, depth, step: .03, bevel: .003 }))
  fascia(out, {
    profile: [[-1.060, .9490], [-.94, .9570], [-.68, .966], [-.545, .944], [-.462, .902], [-.446, .846], [-.458, .800], [-.478, .776], [-.488, .655], [-.56, .572], [-.70, .530]],
    radius: .045, half: .745, split: .790, at,
  })
  // Saia escura do pé do para-brisa até embaixo do painel, para os cantos não mostrarem a rua.
  const foot = [...rev(lines.glassFoot).map(([x, y, z]) => [-x, y, z]), ...lines.glassFoot.slice(1)]
  const skirt = [[.014, .010], [.085, .050]].map(([down, aft]) => foot.map(([x, y, z]) => [x * .985, y - down, z + aft]))
  out.panel.grid(skirt); out.panel.grid(rev(skirt))
  // Capelinho num arco só, largo e baixo.
  binnacle(out, { x: X, y: .872, z: -.474, back: -.86, wide: .226, high: .178, square: 2.35, lean: .040, thick: .948 })
  // Aros cromados dos dois mostradores grandes.
  const dials = frame(CLUSTER.at, CLUSTER.tilt)
  for (const s of [-1, 1]) out.chrome.join(lathe([[.0585, -.006], [.0585, .0015], [.0570, .0032], [.0552, .0015], [.0552, -.004]], 52).place(p => dials(add(p, [s * .066, 0, 0]))))

  // Ar nas pontas, com a rodinha do lado, e o botão giratório do farol embaixo.
  for (const s of [-1, 1]) {
    const place = p => add(at(s * .640 + p[0], [-.4500, .862]), [0, p[1], p[2]])
    boxVent(out, place, [.092, .068], 6)
    out.black.join(roundedBox([.010, .052, .012], .003, 2).place(p => place(add(p, [-s * .0580, 0, .003]))))
  }
  const light = p => add(at(-.640 + p[0], [-.4700, .742]), [0, p[1], p[2]])
  out.black.join(lathe([[.0330, -.006], [.0325, .006], [.0270, .008], [.0250, .0200], [0, .0215]], 36).place(light))
  out.mark.join(roundedBox([.0022, .0140, .001], .0004, 1).place(p => light(add(p, [0, .014, .0218]))))
  for (const a of [-.9, -.3, .3, .9]) out.mark.join(roundedBox([.0045, .0020, .001], .0004, 1).place(p => light(add(p, [.0298 * Math.sin(a), .0298 * Math.cos(a), .0072]))))

  // Lado do carona: o oval do airbag na tampa lisa, e o porta-luvas com o puxador.
  out.panel.join(on(flat(corners([[-.020, -.006], [.020, -.006], [.020, .006], [-.020, .006]], .0058, 5), .0015, .004), .300, .858, -.4470))
  out.panel.join(on(roundedBox([.420, .128, .022], .020, 4), .375, .708, -.4830))
  out.black.join(on(roundedBox([.090, .022, .012], .007), .375, .750, -.4700))

  // Portas de vidro elétrico. A biblioteca só tem manivela, então os forros são de outro
  // tipo, sem ela: aqui entram a maçaneta, o puxador, os botões e o porta-trecos.
  for (const [from, to] of [[-.675, .1415], [.3745, .9705]]) {
    const arm = (from + to) / 2 + .02, high = belt(arm) + .004 - .1, front = arm - .15 + .02
    out.chrome.join(both(roundedBox([.010, .015, .064], .0045, 2).place(p => add(p, [.6880, high - .020, arm - .160]))))
    out.black.join(both(tube([[.676, high - .206, arm + .105], [.658, high - .160, arm + .116], [.657, high - .100, arm + .124], [.690, high - .052, arm + .130]], t => .0105 + .0025 * Math.sin(Math.PI * t), 12)))
    out.black.join(both(roundedBox([.046, .010, .094], .004, 1).place(p => add(p, [.676, high - .1935, front + .040]))))
    for (const i of range(from < 0 ? 2 : 1, k => k)) out.panel.join(both(roundedBox([.016, .010, .026], .003, 1).place(p => add(p, [.676, high - .1870, front + .022 + i * .036]))))
    out.panel.join(both(roundedBox([.050, .090, (to - from) * .78], .016, 2).place(p => add(p, [.687, .350, arm + .03]))))
  }

  const column = frame(WHEEL.at, WHEEL.tilt)
  out.black.join(lathe([[.046, -.22], [.048, -.10], [.042, -.054], [0, -.050]], 30).place(column))
  for (const s of [-1, 1]) out.black.join(tube([[s * .03, .01, -.085], [s * .1, .012, -.08], [s * .168, .016, -.065]], t => lerp(.0065, .0105, t), 8).place(column))

  // Miolo, de cima para baixo: as duas saídas de ar com a rodinha no meio, os botões, e a
  // moldura prateada com o rádio, o ar-condicionado digital e a gavetinha.
  const put = (soup, x, y, z = 0) => soup.place(p => stack(add(p, [x, y, z])))
  const hood = corners([[-.120, .162, .024], [.120, .162, .024], [.116, .046, .010], [-.116, .046, .010]], .03, 6)
  out.panel.join(put(flat(rev(hood), .0040, .10), 0, 0))
  for (const s of [-1, 1]) boxVent(out, p => stack(add(p, [s * .0570, .1180, .0060])), [.092, .062], 6)
  out.black.join(put(roundedBox([.0085, .050, .012], .003, 2), 0, .1180, .0095))
  for (const i of range(5, k => k)) {
    const x = (i - 2) * .0430
    out.black.join(put(roundedBox([.0400, .0250, .010], .004, 2), x, .0645, .0045))
    if (i !== 2) out.mark.join(put(roundedBox([.0100, .0022, .001], .0004, 1), x, .0655, .0097))
  }
  out.alert.join(put(flat(corners([[-.0095, -.0070], [.0095, -.0070], [0, .0090]], .003), .0015, .004), 0, .0640, .0098))
  const face = corners([[-.108, .044, .008], [.108, .044, .008], [.096, -.196, .018], [-.096, -.196, .018]], .03, 6)
  // Só a moldura é prateada: o corpo do console, atrás dela, é preto como o painel.
  out.silver.join(put(flat(rev(face), .0050, .010), 0, 0))
  out.black.join(put(flat(rev(face), -.0040, .12), 0, 0))
  out.black.join(put(flat(rev(corners([[-.092, .032, .005], [.092, .032, .005], [.0815, -.184, .010], [-.0815, -.184, .010]], .03, 5)), .0066), 0, 0))
  // Rádio: visor, seis teclas embaixo e o botão de volume na ponta.
  out.gloss.join(put(roundedBox([.116, .030, .006], .003, 2), -.006, .0080, .0070))
  for (const i of range(6, k => k)) out.panel.join(put(roundedBox([.0150, .0085, .006], .002, 1), -.0500 + i * .0175, -.0180, .0072))
  for (const y of [.014, .002]) out.panel.join(put(roundedBox([.0140, .0095, .006], .002, 1), -.0740, y, .0072))
  for (const y of [.018]) out.panel.join(put(roundedBox([.130, .0022, .004], .001, 1), -.004, y + .010, .0080))
  out.chrome.join(put(lathe([[.0108, 0], [.0108, .0060], [.0098, .0070]], 28), .0700, .0030, .0060)); out.black.join(put(lathe([[.0100, 0], [.0094, .0130], [.0080, .0140], [0, .0140]], 28), .0700, .0030, .0060))
  out.silver.join(put(roundedBox([.176, .0040, .008], .0015, 1), 0, -.0365, .0066))
  // Ar-condicionado: visor no meio e teclas dos dois lados.
  out.gloss.join(put(roundedBox([.078, .0260, .006], .003, 2), 0, -.0620, .0070))
  for (const [x, w] of [[-.021, .016], [.021, .016]]) out.alert.join(put(roundedBox([w, .0052, .001], .0004, 1), x, -.0610, .0102))
  for (const s of [-1, 1]) for (const y of [-.0540, -.0705]) for (const x of [.0500, .0690]) out.panel.join(put(roundedBox([.0165, .0120, .006], .003, 2), s * x, y, .0072))
  for (const i of range(6, k => k)) out.panel.join(put(roundedBox([.0205, .0110, .006], .003, 2), -.0575 + i * .0230, -.0930, .0070))
  out.silver.join(put(roundedBox([.168, .0040, .008], .0015, 1), 0, -.1100, .0066))
  // Gavetinha e a tampa do cinzeiro.
  out.panel.join(put(roundedBox([.148, .0500, .010], .006, 3), 0, -.1465, .0050))
  out.black.join(put(roundedBox([.050, .0080, .006], .003, 2), 0, -.1310, .0095))

  // A grade preta de água entre o capô e o vidro: aqui vem inteira, e não recortada.
  out.trimOutside.join(soupOf(skin.panel(new Mesh(), { from: "top", outline: lines.cowl, gap: 0, bevel: 0, wall: false, sink: .004, step: .05 })))

  // Console: chapa prateada em volta da coifa, e dois porta-copos atrás dela.
  tunnel(out, { gear: GEAR, from: -.47, to: .32, wide: .208 })
  const lid = p => add([p[0], p[2], -p[1]], [GEAR[0], .4525, GEAR[2]])
  out.silver.join(flat(corners([[-.058, -.088], [.058, -.088], [.050, .084], [-.050, .084]], .020, 6), .0050).place(lid))
  out.black.join(flat(corners([[-.050, -.080], [.050, -.080], [.043, .076], [-.043, .076]], .016, 6), .0066).place(lid))
  for (const z of [.020, .104]) {
    const cup = p => add([p[0], p[2], -p[1]], [.050, .4530, z])
    out.black.join(lathe([[.0385, .000], [.0380, .006], [.0345, .006]], 32).place(cup)); out.gloss.join(lathe([[.0346, .004], [0, .003]], 28).place(cup))
  }
  // Pedais de alumínio com borrachinhas, como no de verdade.
  for (const [far, w, h] of [[.09, .038, .092], [-.015, .056, .046], [-.115, .056, .046]]) {
    const press = p => add(turnX(-38)(p), [X + far, .4, -.655])
    out.chrome.join(roundedBox([w, h, .004], .0018, 2).place(([x, y, z]) => press([x, y, z + .0086])))
    for (const x of [-.28, 0, .28]) for (const y of h > .06 ? [-.33, -.11, .11, .33] : [-.24, .24]) out.rubber.join(roundedBox([w * .20, .0042, .0026], .0008, 1).place(p => press(add(p, [x * w, y * h, .0112]))))
  }
}

const plan = {
  regions, panes, wipers, dashboard, extras: { ...extras, dash: "#ff4f3c", cloth: "ribbed" }, onScreen: base,
  eye: EYE, wheel: WHEEL, gear: GEAR, lever: .90, handbrake: [-.050, .455, .215], inner: [0, 1.288, -.205], stalk: [0, 1.345, -.345], visor: -.190,
  cluster: CLUSTER,
  radio: { at: stack([-.006, .0080, .0108]), tilt: STACK.tilt },
  mirror: { at: [.915, .986, -.560], size: [.093, .052], root: [.764, .930, -.640], material: "pintura", round: .80, thick: [.026, .036] },
  hood: [-.83, .80, -1.60],
  doors: { belt: z => belt(z) + .004, cards: [[-.835, .2115, "power"], [.2145, 1.0405, "power"], [1.0408, 1.44, "side"]], post: .230, floor: .250, slim: -.012 },
  seats: { x: X, drop: -.022, bolster: [.042, .062], headrest: "pad", width: .52 },
  rear: { z: .66, drop: -.022, width: 1.24, shelf: [.962, 1.24, 1.76, .035], slim: -.012 },
  spots: { copo: [-.068, 1.008, -.700], pillar: [-.622, 1.052, -.580], trio: [.210, .978, -.640] },
  colors: { silver: "#9a9ea3", dash: "#25272a", panel: "#2f3236", lining: "#a9a7a1", trim: "#1a1b1e", fabric: "#1d1e21", insert: "#2a2b2f", vinyl: "#1c1d20", carpet: "#151617", alert: "#d3231c" },
}

module.exports = folder => save("galope", skin, plan, outer.parts, folder)
