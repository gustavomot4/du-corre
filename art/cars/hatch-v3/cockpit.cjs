// Peças de dentro que a oficina vende e que mudam de lugar em cada carro: freio de mão,
// relógios e a garrafa de nitro. cabin.cjs chama fit() com a função que cria cada grupo.
// Um grupo `<nó>_<estilo>` ocupa o lugar do nó original. Volantes, manoplas e bancos são
// iguais em todos e saem de coachwork/common.cjs.

const {
  lerp, clamp, smooth, add, sub, scale, cross, unit, range, span, deg, Soup, roundedBox, lathe, tube, bend, turnX, frame, tiltX, facing,
} = require("./shapes.cjs")

const circle = (n, r, z = 0, from = 0) => range(n, i => {
  const a = from + i / n * Math.PI * 2
  return [r * Math.cos(a), r * Math.sin(a), z]
})
const ball = (r, n = 24) => lathe(range(13, i => {
  const a = lerp(-90, 90, i / 12)
  return [Math.max(0, r * Math.cos(deg(a))), r * Math.sin(deg(a))]
}), n)
// Leva o eixo Z da forma para a direção `way`, com a origem em `at`.
const aim = (at, way) => {
  const z = unit(way), x = unit(cross(Math.abs(z[1]) > .95 ? [0, 0, 1] : [0, 1, 0], z)), y = cross(z, x)
  return p => add(at, add(add(scale(x, p[0]), scale(y, p[1])), scale(z, p[2])))
}

// Freio de mão hidráulico: alavanca alta de rali, com o cilindro na frente e a mangueira.
function hydraulic(out) {
  out.black.join(roundedBox([.07, .012, .16], .005).place(p => add(p, [0, .002, -.01])))
  for (const s of [-1, 1]) out.chrome.join(roundedBox([.006, .07, .06], .0025, 1).place(p => add(p, [s * .021, .038, 0])))
  out.chrome.join(tube([[-.027, .05, 0], [.027, .05, 0]], .006, 12))
  out.chrome.join(tube([[0, .03, 0], [0, .17, -.012], [0, .255, -.03]], t => lerp(.0125, .0095, t), 14))
  out.harness.join(tube([[0, .25, -.029], [0, .31, -.042], [0, .385, -.058]], t => .0165 + .0016 * Math.sin(t * 22), 18))
  out.black.join(ball(.0168, 18).place(p => add(p, [0, .388, -.0586])))
  out.chrome.join(tube([[0, .092, -.012], [0, .088, -.075]], .0045, 10))
  out.black.join(tube([[0, .088, -.07], [0, .086, -.085]], .017, 18))
  out.chrome.join(tube([[0, .086, -.085], [0, .08, -.16]], .0135, 18))
  hose(out, [[0, .08, -.16], [.004, .075, -.2], [.03, .02, -.2], [.05, .004, -.12]])
}

/* ---------- relógios ---------- */
// Copo com aro; o jogo põe o mostrador e o ponteiro no nó Dial_<nome>.
function cup(out, at, way, r, depth) {
  const place = aim(at, way)
  out.black.join(lathe([[r * .5, -depth], [r * .92, -depth * .82], [r * 1.04, -depth * .35], [r * 1.06, .002]], 40).place(place))
  out.chrome.join(lathe([[r * 1.06, .002], [r * 1.07, .0055], [r * 1.02, .0075], [r * .985, .003], [r * .98, -.003]], 44).place(place))
  return place
}
function clocks(group, DRIVER, name, list, extra) {
  group(`Gauges_${name}`, out => {
    for (const { at, r, depth } of list) cup(out, at, sub(DRIVER, at), r, depth)
    extra?.(out)
  })
  for (const { dial, at } of list) {
    const way = unit(sub(DRIVER, at))
    group(`Dial_${name}_${dial}`, null, add(at, scale(way, -.001)), facing(way))
  }
}

/* ---------- garrafas de nitro, deitadas no assoalho do carona ---------- */
// `ahead` anda no assoalho em direção ao painel e `side`, para a porta; `r` é o raio e `long`, o comprimento
// do corpo sobre o da garrafa de rua. A válvula fica do lado da porta. O vermelho é o do
// cinto, porque cada carro tem a sua cor de "alert".
function bottle(out, { ahead = 0, side = 0, r = .058, long = 1, color = "blue", bands = 1 }) {
  const put = frame([.36, .385, -.42], -28), k = r / .058
  const ring = (material, x, wide, high) => out[material].join(lathe([[r + high - .0002, x - wide], [r + high, x - wide + .002], [r + high, x + wide - .002], [r + high - .0002, x + wide]], 32)
    .place(([x, y, z]) => put([z + side, y, -x - ahead])))
  const along = (material, rows, sides) => out[material].join(lathe(rows, sides).place(([x, y, z]) => put([z + side, y, -x - ahead])))
  const end = .13 * long
  along(color, [[0, -.075 * k - end], [.04 * k, -.07 * k - end], [.056 * k, -.05 * k - end], [r, -.03 * k - end], [r, end], [.05 * k, .035 * k + end], [.028 * k, .06 * k + end], [.018, .07 * k + end]], 32)
  ring("mark", 0, .061 * long, .0006)
  for (const x of bands === 1 ? [0] : [-.026 * long, .026 * long]) ring("harness", x, .012 * k, .0009)
  const neck = .07 * k + end
  along("chrome", [[.018, neck], [.018, neck + .022], [.011, neck + .025], [.011, neck + .045], [0, neck + .047]], 18)
  along("harness", [[.017, neck + .047], [.02, neck + .051], [.02, neck + .059], [0, neck + .062]], 10)
  for (const x of [-.85 * end, .77 * end]) ring("chrome", x, .011, .0025)
  // De onde sai a mangueira.
  return put([neck + .025 + side, .012, -ahead])
}
const hose = (out, points) => out.steelHose.join(tube(bend(points, .05, 5), .0052, 8))
const BOTTLES = {
  small(out) {
    hose(out, [bottle(out, { r: .041, long: .62, color: "yellow" }), [.55, .45, -.5], [.52, .42, -.68], [.4, .4, -.8]])
  },
  street(out) {
    hose(out, [bottle(out, {}), [.62, .45, -.5], [.55, .42, -.68], [.4, .4, -.8]])
  },
  double(out) {
    // Duas iguais, lado a lado, com as mangueiras se juntando num T.
    const tee = [.6, .47, -.55]
    for (const [ahead, side] of [[-.066, -.035], [.066, .02]]) hose(out, [bottle(out, { ahead, side, bands: 2 }), add(tee, [.015, .012, -ahead * .7]), tee])
    out.chrome.join(ball(.011, 14).place(p => add(tee, p)))
    hose(out, [tee, [.55, .42, -.68], [.4, .4, -.8]])
  },
}

// `spots` diz onde cada relógio fica; as medidas de fábrica são as do Hatch 03.
const SPOTS = { eye: [-.36, 1.2, .27], copo: [-.098, 1.012, -.575], pillar: [-.598, 1.052, -.505], trio: [0, .988, -.53] }
function fit(group, { HANDBRAKE, spots = {} }) {
  const { eye: DRIVER, copo, pillar, trio } = { ...SPOTS, ...spots }
  group("Handbrake_hydraulic-handbrake", hydraulic, HANDBRAKE)
  clocks(group, DRIVER, "tacho", [{ dial: "rpm", at: copo, r: .054, depth: .085 }], out => {
    const [x0, y0, z0] = copo, foot = z0 - .045
    out.black.join(tube([[x0, y0 - .082, foot], [x0, y0 - .047, z0 - .04], [x0, y0 - .022, z0 - .037]], .012, 12))
    out.black.join(lathe([[.026, 0], [.026, .008], [.012, .014]], 24).place(([x, y, z]) => [x0 + x, y0 - .072 + z, foot - y]))
    out.black.join(tube([add(copo, [.02, .05, -.03]), add(copo, [.028, .066, -.012])], .0095, 14))
  })
  // A luz de troca acende sozinha: fica num nó próprio.
  const lamp = add(copo, [.028, .066, -.012])
  group("ShiftLight", out => out.shift.join(lathe([[.0085, 0], [.0082, .005], [.005, .009], [0, .0102]], 20).place(aim([0, 0, 0], sub(DRIVER, lamp)))), lamp)
  clocks(group, DRIVER, "boost", [{ dial: "boost", at: pillar, r: .029, depth: .045 }], out => {
    const pod = [[-.067, -.092, -.095], [-.024, -.022, -.06], [-.014, -.002, -.04], [-.062, .068, .035]]
    out.panel.join(tube(pod.map(p => add(pillar, p)), t => .012 + .015 * Math.sin(t * Math.PI), 14))
  })
  clocks(group, DRIVER, "trio", [["boost", -.072], ["oil", 0], ["nitro", .072]].map(([dial, x]) => ({ dial, at: add(trio, [x, 0, 0]), r: .029, depth: .06 })), out => {
    out.black.join(roundedBox([.225, .03, .09], .012, 3).place(p => add(p, add(trio, [0, -.036, -.045]))))
  })

  for (const [style, make] of Object.entries(BOTTLES)) group(`Bottle_${style}`, make)
}

const MATERIALS = {
  stitch: "#b3141c", yellow: "#e2b21a", blue: "#1f4fc4", harness: "#b0161c", shift: "#ff3a1c", steelHose: "#9aa0a6",
}

module.exports = { fit, MATERIALS }
