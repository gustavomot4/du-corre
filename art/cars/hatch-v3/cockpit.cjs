// Peças de dentro que a oficina vende: volantes, manoplas, banco concha,
// relógios e a garrafa de nitro. cabin.cjs chama fit() com a função que cria
// cada grupo. Um grupo `<nó>_<estilo>` ocupa o lugar do nó original.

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

/* ---------- volantes: o aro no plano XY, de frente para o motorista ---------- */
const DISH = -.036
// Raio de metal com furos ovais, do miolo até o aro.
function spoke(soup, angle, radius, wide, holes) {
  const a = deg(angle), c = Math.cos(a), s = Math.sin(a)
  const place = ([r, w, z]) => [r * c - w * s, r * s + w * c, z + DISH * smooth((radius - .012 - r) / .1)]
  const from = .034, to = radius - .004, step = (to - from) / holes
  const half = r => wide / 2 * lerp(1.25, .9, (r - from) / (to - from))
  for (let i = 0; i < holes; i++) {
    const r0 = from + i * step, mid = r0 + step / 2, n = 28
    const hole = circle(n, 1).map(([x, y]) => [mid + x * step * .3, y * half(mid) * .52])
    const rim = circle(n, 1).map(([x, y]) => {
      const k = 1 / Math.max(Math.abs(x), Math.abs(y)), r = mid + x * k * step / 2
      return [r, y * k * half(r)]
    })
    const ring = (list, z) => list.map(([r, w]) => place([r, w, z]))
    soup.grid([ring(hole, .0017), ring(rim, .0017)], true)
    soup.grid([ring(rim, -.0017), ring(hole, -.0017)], true)
    soup.grid([ring(hole, -.0017), ring(hole, .0017)], true)
  }
  for (const side of [-1, 1]) {
    soup.grid([-.0017, .0017].map(z => span(8, from, to).map(r => place([r, side * half(r), z]))))
  }
}
function boss(out, radius, face = "black") {
  out.black.join(lathe([[.03, -.1], [.044, -.07], [.046, -.04]], 32))
  out.chrome.join(lathe([[.046, -.04], [.047, -.034], [.043, -.031], [.027, -.031]], 36))
  out[face].join(lathe([[.028, -.031], [.028, -.024], [.024, -.019], [0, -.017]], 32))
  for (const p of circle(6, .037, -.031)) out.black.join(lathe([[.0028, .0025], [0, .0025]], 8).place(q => add(p, q)))
}
const WHEELS = {
  sport(out) {
    const radius = .168
    out.leather.join(tube(circle(72, radius), .0158, 14, true))
    out.stitch.join(tube(circle(72, radius - .0148, .0035), .0011, 5, true))
    for (const angle of [0, 180, 270]) spoke(out.chrome, angle, radius, .05, 4)
    boss(out, radius)
  },
  wood(out) {
    const radius = .182
    out.wood.join(tube(circle(80, radius), .0122, 14, true))
    out.chrome.join(tube(circle(80, radius - .0095, 0), .0052, 8, true))
    for (const p of circle(16, radius + .001, .0118, .2)) out.chrome.join(lathe([[.0036, 0], [.0026, .0013], [0, .0016]], 10).place(q => add(p, q)))
    for (const angle of [0, 180, 270]) spoke(out.chrome, angle, radius, .036, 5)
    boss(out, radius, "wood")
  },
  race(out) {
    // Base reta: o círculo cortado embaixo, com as quinas redondas.
    const radius = .17, flat = -.128, half = Math.sqrt(radius ** 2 - flat ** 2)
    const arc = range(56, i => {
      const from = Math.atan2(flat, half), a = lerp(from, Math.PI - from, i / 55)
      return [radius * Math.cos(a), radius * Math.sin(a), 0]
    })
    const ring = [...arc, ...span(10, -half + .02, half - .02).map(x => [x, flat, 0])]
    out.suede.join(tube(ring, .0162, 14, true))
    const top = arc.filter(([x, y]) => y > 0 && Math.abs(x) < .014)
    out.yellow.join(tube(top.length > 1 ? top : [[.012, radius, 0], [-.012, radius, 0]], .0168, 14))
    // Chapa que afunda no meio e abre em dois braços e um pé.
    const slab = (rows, z) => {
      out.black.grid(rows.map(r => r.map(p => add(p, [0, 0, z]))))
      out.black.grid(rows.map(r => [...r].reverse().map(p => add(p, [0, 0, -z]))))
      for (const k of [0, rows[0].length - 1]) out.black.grid([z, -z].map(d => rows.map(r => add(r[k], [0, 0, d]))))
    }
    const deep = r => DISH * smooth((.15 - r) / .07)
    slab(span(40, -.156, .156).map(x => {
      const h = lerp(.034, .021, smooth((Math.abs(x) - .05) / .09))
      return [-h, 0, h].map(y => [x, y, deep(Math.abs(x))])
    }), .003)
    slab(span(16, -.02, -.122).map(y => {
      const w = lerp(.024, .038, smooth((-y - .04) / .08))
      return [-w, 0, w].map(x => [x, y, deep(-y + .026)])
    }), .003)
    boss(out, radius)
    const buttons = [["alert", -.09, .012], ["yellow", -.062, .012], ["mark", .062, .012], ["blue", .09, .012], ["black", -.075, -.013], ["black", .075, -.013]]
    for (const [material, x, y] of buttons) {
      out[material].join(lathe([[.0076, 0], [.0074, .006], [.006, .0078], [0, .0084]], 18).place(p => add(p, [x, y, .003 + deep(Math.abs(x))])))
    }
  },
  chain(out) {
    // Elos soldados, um deitado e um em pé.
    const radius = .155, links = 26
    for (let i = 0; i < links; i++) {
      const a = i / links * Math.PI * 2, out_ = [Math.cos(a), Math.sin(a), 0], along = [-Math.sin(a), Math.cos(a), 0]
      const side = i % 2 ? [0, 0, 1] : out_, middle = scale(out_, radius)
      const oval = range(20, k => {
        const b = k / 20 * Math.PI * 2, c = Math.cos(b)
        return add(middle, add(scale(along, Math.sign(c) * Math.abs(c) ** .8 * .0245), scale(side, Math.sin(b) * .0128)))
      })
      out.chrome.join(tube(oval, .0056, 8, true))
    }
    for (const angle of [30, 150, 270]) {
      const a = deg(angle), rod = r => [r * Math.cos(a), r * Math.sin(a), DISH * smooth((radius - r) / .1)]
      out.chrome.join(tube(span(8, .03, radius - .006).map(rod), .0062, 10))
    }
    boss(out, radius, "alert")
  },
}

/* ---------- manoplas: a origem é o pé da alavanca ---------- */
const stick = (out, top, r = .0062) => out.chrome.join(tube([[0, .07, 0], [0, lerp(.07, top, .5), .012], [0, top, .03]], r, 12))
const LEVERS = {
  "eight-ball"(out) {
    stick(out, .235)
    const at = [0, .262, .031]
    out.gloss.join(ball(.0275, 32).place(p => add(at, p)))
    // O círculo branco com o oito olha para o motorista.
    const face = aim(at, [-.35, .72, .6])
    const cap = r => Math.sqrt(.0278 ** 2 - r ** 2)
    out.mark.join(lathe([[.0128, cap(.0128)], [.008, cap(.008)], [0, .0279]], 28).place(face))
    for (const [y, r] of [[.0036, .0026], [-.0032, .0033]]) {
      out.black.join(tube(circle(20, r).map(([x, h]) => [x, y + h, cap(Math.hypot(x, y + h)) + .0004]), .0009, 6, true).place(face))
    }
  },
  crab(out) {
    stick(out, .228)
    // Bloco de acrílico âmbar, com o siri por cima da resina.
    const at = [0, .262, .031], tilt = turnX(34)
    const put = soup => soup.place(p => add(at, tilt([p[0], p[2], -p[1]])))
    out.amber.join(put(lathe([[0, -.03], [.02, -.029], [.031, -.017], [.033, 0], [.03, .013], [.022, .0185], [0, .02]], 8)))
    out.chrome.join(put(lathe([[.012, -.036], [.017, -.034], [.0175, -.028]], 20)))
    const body = ball(.0105, 18).place(([x, y, z]) => [x * 1.35, y * .95, .0195 + z * .34])
    out.crab.join(put(body))
    for (const s of [-1, 1]) {
      for (let i = 0; i < 3; i++) {
        const y = .004 - i * .0052
        out.crab.join(put(tube([[s * .012, y, .0195], [s * .019, y + .0012, .0215], [s * .0235, y - .004, .0185]], .0011, 6)))
      }
      out.crab.join(put(tube([[s * .0105, .006, .0195], [s * .0165, .0115, .0215], [s * .0125, .0175, .021]], t => lerp(.0014, .0027, t), 7)))
      out.crab.join(put(tube([[s * .0125, .0175, .021], [s * .008, .0205, .0208]], t => lerp(.0024, .0006, t), 6)))
      out.mark.join(put(ball(.0013, 8).place(p => add(p, [s * .004, .0105, .0228]))))
    }
  },
  short(out) {
    stick(out, .165, .0075)
    out.chrome.join(lathe([[.013, 0], [.0175, .004], [.0185, .03], [.0165, .05], [.012, .058], [0, .06]], 28).place(([x, y, z]) => [x, .16 + z, .03 - y]))
    for (let i = 0; i < 5; i++) {
      out.alert.join(lathe([[.0184, 0], [.0193, .001], [.0193, .003], [.0184, .004]], 28).place(([x, y, z]) => [x, .167 + i * .0076 + z, .03 - y]))
    }
    out.black.join(tube([[0, .06, 0], [0, .075, 0]], .02, 18))
  },
  pistol(out) {
    // Alavanca alta de câmbio de corrida, com punho de revólver.
    out.black.join(tube([[0, .06, -.02], [0, .2, -.028], [0, .33, -.03]], t => lerp(.0115, .009, t), 12))
    for (const y of [.12, .17, .22]) out.chrome.join(tube([[-.0128, y, -.0255], [.0128, y, -.0255]], .0042, 10))
    const spine = bend([[0, .322, -.036], [0, .352, -.02], [0, .35, .024], [0, .296, .058]], .026, 5)
    out.wood.join(tube(spine, t => .0128 + .0062 * smooth((t - .3) / .5), 14).place(([x, y, z]) => [x * .92, y, z]))
    out.chrome.join(tube(bend([[0, .322, -.018], [0, .3, -.012], [0, .303, .018], [0, .33, .024]], .012, 4), .0021, 7))
    out.chrome.join(tube([[0, .331, -.002], [0, .312, .002]], .0024, 7))
    out.alert.join(lathe([[.0058, 0], [.0054, .006], [0, .0068]], 14).place(([x, y, z]) => [x, .362 + z, -.012 - y]))
  },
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

/* ---------- bancos concha com cinto de quatro pontas ---------- */
function buckets(out, cushion, driver) {
  for (const x of [driver, -driver]) {
    cushion(out, .49, .5, .1, .085, 1, ([u, y, z]) => [x + u, .4 + y + .05 * (1 - z / .5), -.2 + z])
    const lean = p => add(turnX(-74)(p), [x, .45, .25])
    const slim = z => 1 - .12 * smooth((z - .2) / .15) + .16 * smooth((z - .42) / .1) - .42 * smooth((z - .62) / .12)
    cushion(out, .5, .86, .05, .085, 1, ([u, y, z]) => lean([u * slim(z), y, z]))
    // Casco de fibra atrás do estofado.
    const back = span(24, -.03, .885).map(z => span(16, -1, 1).map(u => {
      const wing = smooth((Math.abs(u) - .55) / .4)
      return lean([u * .262 * slim(clamp(z, 0, .86)), -.035 + .1 * wing, z])
    }))
    out.gloss.grid(back)
    for (const s of [-1, 1]) {
      out.black.join(roundedBox([.052, .012, .05], .005).place(p => lean(add(p, [s * .09, .055, .6]))))
      // Alças dos ombros e tiras da cintura, até a fivela.
      const strap = (points, w) => out.harness.grid(points.map(p => [add(p, [-w, 0, 0]), add(p, [w, 0, 0])]))
      strap([[s * .09, .062, .66], [s * .088, .064, .58], [s * .075, .06, .4], [s * .045, .075, .22], [s * .02, .1, .1]].map(lean), .023)
      const belt = [[s * .225, .53, .13], [s * .16, .565, .1], [s * .08, .575, .07], [s * .02, .578, .06]]
      out.harness.grid(belt.map(p => [add(p, [x, 0, -.022]), add(p, [x, .012, .022])]))
      out.chrome.join(roundedBox([.05, .006, .03], .0025).place(p => lean(add(p, [s * .082, .0665, .46]))))
    }
    out.chrome.join(lathe([[.03, 0], [.03, .009], [.025, .013], [0, .014]], 24).place(aim([x, .582, .06], [0, .8, -.35])))
    out.black.join(roundedBox([.42, .1, .46], .02).place(p => add(p, [x, .335, .04])))
  }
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
function fit(group, { WHEEL, GEAR, HANDBRAKE, cushion, drop = 0, slide = 0, spots = {} }) {
  const { eye: DRIVER, copo, pillar, trio } = { ...SPOTS, ...spots }
  for (const [style, make] of Object.entries(WHEELS)) group(`SteeringWheel_${style}`, make, WHEEL.at, tiltX(WHEEL.tilt))
  for (const [style, make] of Object.entries(LEVERS)) group(`GearLever_${style}`, make, GEAR)
  group("Handbrake_hydraulic-handbrake", hydraulic, HANDBRAKE)
  group("Seats_bucket", out => {
    const own = Object.fromEntries(Object.keys(out).map(k => [k, new Soup()]))
    buckets(own, cushion, WHEEL.at[0])
    for (const key in own) out[key].join(drop || slide ? own[key].place(p => add(p, [0, drop, slide])) : own[key])
  })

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
  stitch: "#b3141c", wood: "#6e3517", suede: "#1d1d1f", yellow: "#e2b21a", blue: "#1f4fc4", amber: "#c4741a", crab: "#8f2413", harness: "#b0161c", shift: "#ff3a1c", steelHose: "#9aa0a6",
}

module.exports = { fit, MATERIALS }
