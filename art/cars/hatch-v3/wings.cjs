// Aerofólios que combinam com o desenho de cada carro. Carro redondo ganha peça em curva,
// que continua o teto ou a tampa: bolha, dois andares, arco de pé, rabo de baleia. Carro
// quadrado ganha reta e quina: beiço de borracha, caixa, tampa virada, asa de arrancada.
// Quem vai em qual fica em game/data/parts/wing (`body`). Recebem as mesmas ferramentas das
// peças de kit.cjs, que os reúne com os de sempre.

const { lerp, clamp, smooth, add, sub, scale, unit, range, span, roundedBox, tube, bend } = require("./shapes.cjs")

// `form` são os ajudantes de kit.cjs: across, solid, slab e airfoil.
module.exports = ({ across, solid, slab, airfoil }) => {
  const plus = (soup, at) => soup.place(p => add(p, at))
  // Ponta arredondada: 1 no meio e quase nada na beirada, com `n` mais alto mais quadrada.
  const taper = (x, half, n = 8, least = .05) => Math.max((1 - Math.min(Math.abs(x / half), 1) ** n) ** .5, least)

  // Teto que continua para trás e empina na ponta. Devolve a altura e o fim dele.
  function hood(out, { rim, top }, { long, lift, flick, half = rim.half, key = "pintura", round = 8, from = .15 }) {
    const at = x => {
      const k = taper(x, half, round), e = rim.edge(x), y = z => top(x, z), last = y(e - .005), slope = clamp((last - y(e - .07)) / .065, -.34, .02)
      return { k, e, y, last, tip: [e + long * k, last + .004 + slope * long * k * .75 + (lift + flick) * k] }
    }
    out[key].join(across(half, 46, x => {
      const { k, e, y, last, tip: [tz, th] } = at(x), body = last + lift * k
      const bow = t => [lerp(e, tz, t), lerp(body, th, t) - flick * k * .55 * Math.sin(Math.PI * t)]
      return [
        [e - from, y(e - from) - .005], [e - from + .004, y(e - from + .004) + .0015], [e - from * .55, y(e - from * .55) + .002 + lift * k * .40], [e - .02, y(e - .02) + .002 + lift * k * .92],
        bow(.30), bow(.58), bow(.82), [tz - .004, th], [tz + .002, th - .004], [tz, th - .013],
        [lerp(e, tz, .6), lerp(last, th, .5) - .020 * k - .006], [e + .012, last - .020], [e - .02, y(e - .02) - .012], [e - from * .6, y(e - from * .6) - .010],
      ].map(([z, h]) => [x, h, z])
    }))
    return at
  }
  // Brake light: a régua vermelha embutida na cara de trás, seguindo a curva dela.
  function light(out, tip, half, high = .010) {
    out.preto.join(solid(span(18, -half - .008, half + .008).map(x => { const [z, y] = tip(x); return [[z - .006, y + high / 2 + .002], [z + .0024, y + high / 2 + .002], [z + .0024, y - high / 2 - .002], [z - .006, y - high / 2 - .002]].map(([d, h]) => [x, h, d]) })))
    out.refletor.join(solid(span(18, -half, half).map(x => { const [z, y] = tip(x); return [[z - .004, y + high / 2], [z + .0042, y + high / 2], [z + .0042, y - high / 2], [z - .004, y - high / 2]].map(([d, h]) => [x, h, d]) })))
  }
  // Lâmina em arco: sobe de um lado, atravessa e desce do outro, sem emenda. `path(t)` dá o
  // bordo de ataque em [x, y, z] para t de −1 a 1, e a corda engrossa no pé.
  function arch(out, path, { chord, thick, tilt, foot = 1.25, key = "pintura", n = 64 }) {
    const ts = range(n + 1, i => Math.sin((i / n - .5) * Math.PI)), rings = ts.map((t, i) => {
      const a = path(ts[Math.max(i - 1, 0)]), b = path(ts[Math.min(i + 1, n)]), d = unit([b[0] - a[0], b[1] - a[1], 0]), p = path(t)
      const level = clamp(d[0]), c = chord * lerp(foot, 1, level)
      return airfoil(c, lerp(thick * 1.1, thick, level) * .255 / chord * (chord / .255), tilt * level, .03).map(([z, h]) => [p[0] - d[1] * h, p[1] + d[0] * h, p[2] + z])
    })
    out[key].join(solid(rings))
  }

  return {
    // Bolha de teto: o carro redondo ganha mais um palmo de teto, com a luz de freio na ponta.
    bubble(out, tools) {
      const at = hood(out, tools, { long: .195, lift: .018, flick: .030, round: 6 })
      light(out, x => { const { tip: [z, h] } = at(x); return [z + .0005, h - .0095] }, .17)
    },
    // Dois andares: um beiço no teto e, por cima, a lâmina em arco que nasce das pontas dele.
    twin(out, tools) {
      const half = tools.rim.half * .965, at = hood(out, tools, { long: .105, lift: .012, flick: .006, round: 7 })
      const high = x => .088 * Math.max(1 - Math.abs(x / half) ** 7, 0) ** .42
      arch(out, t => { const x = t * half, { e, last, k } = at(x); return [x, last + .010 * k + high(x) - .004, e - .012 + .040 * smooth(high(x) / .088)] }, { chord: .165, thick: .020, tilt: 9, foot: .62 })
      light(out, x => { const { tip: [z, h] } = at(x); return [z + .0005, h - .0085] }, .14, .009)
    },
    // Arco de pé dos sedãs redondos: pernas que viram asa, e a luz de freio no meio dela.
    pedestal(out, { rim, top }) {
      const half = rim.half * .965, tall = .150, back = x => rim.edge(Math.min(Math.abs(x), half) * .9)
      const rise = x => tall * Math.max(1 - Math.abs(x / half) ** 9, 0) ** .36
      const path = t => { const x = t * half, h = rise(x), z = back(x) - .205 + .055 * smooth(h / tall); return [x, top(clamp(x, -half * .985, half * .985), z + .09) - .010 + h, z] }
      arch(out, path, { chord: .175, thick: .027, tilt: 5, foot: 1.02, n: 84 })
      const tip = x => { const [, y, z] = path(x / half); return [z + .1735, y + .0165] }
      light(out, tip, .15, .009)
      // Sapata de borracha embaixo de cada perna.
      for (const s of [-1, 1]) {
        const x = s * half * .988, z = back(x) - .115
        out.preto.join(solid(span(8, -.088, .088).map(d => { const y = top(x - s * .012, z + d); return [[-.016, -.004], [-.014, .006], [.008, .006], [.010, -.006]].map(([a, h]) => [x + s * (a - .004), y + h, z + d]) })))
      }
    },
    // Beiço de borracha dos quadrados: preto, reto, colado na tampa.
    rubber(out, { lid, rim, top, fit }) {
      // `lid.lift` sobe o beiço onde ele taparia a luz de freio da tampa.
      const deck = !!fit.deck, half = deck ? rim.half : lid.half, lift = fit.lid?.lift ?? 0
      out.vinil.join(across(half, 30, x => {
        const k = taper(x, half, 26, .22)
        if (deck) {
          const e = rim.edge(x), y = z => top(x, z), last = y(e - .004), h = last + .004 + .056 * k
          return [[e - .120, y(e - .120) - .005], [e - .118, y(e - .118) + .003], [e - .070, y(e - .070) + .010 + .010 * k], [e - .020, lerp(last, h, .66)], [e + .008, h], [e + .017, h - .001], [e + .019, h - .010], [e + .013, last + .010], [e + .004, last - .006], [e - .03, y(e - .03) - .012]].map(([z, v]) => [x, v, z])
        }
        const y = lid.line(x), face = f => lid.back(x, y - f), z0 = face(.008), out_ = z0 + .012 + .070 * k
        return [[z0 - .012, y - .004], [z0 + .003, y + .003], [lerp(z0, out_, .5), y + .012 * k], [out_ - .008, y + .030 * k], [out_, y + .030 * k], [out_ + .002, y + .030 * k - .010], [lerp(face(.05), out_, .60), y - .020], [face(.058) + .004, y - .056], [face(.060) - .012, y - .060], [z0 - .012, y - .03]].map(([z, v]) => [x, v + lift, z])
      }))
    },
    // Caixa de teto: chapa reta com quina viva e as abas descendo na coluna.
    box(out, { rim, top }) {
      const half = Math.min(rim.half, rim.wide * .97), edge = x => rim.edge(Math.min(x, half)), long = .165
      const line = x => { const e = edge(x), last = top(x, e - .005); return { e, last, tip: [e + long - .018 * (x / half) ** 2, last + .016] } }
      out.pintura.join(across(half, 30, x => {
        const { e, last, tip: [z, h] } = line(x), y = d => top(x, e - d)
        return [[e - .130, y(.130) - .005], [e - .127, y(.127) + .004], [e - .060, y(.060) + .014], [e, last + .021], [z - .012, h + .006], [z, h - .002], [z, h - .030], [z - .010, h - .034], [e + .012, last - .014], [e - .02, y(.02) - .008], [e - .07, y(.07) - .006]].map(([d, v]) => [x, v, d])
      }))
      // Filete de borracha na ponta e as abas de lado.
      out.preto.join(across(half - .002, 30, x => { const { tip: [z, h] } = line(x); return [[z - .014, h + .0062], [z - .003, h + .011], [z + .006, h + .010], [z + .006, h - .006], [z - .002, h - .008]].map(([d, v]) => [x, v, d]) }))
      for (const s of [-1, 1]) {
        const x = s * (half - .007), { e, last, tip: [z, h] } = line(half - .007)
        out.pintura.join(solid([[-.008, 1], [.008, 1]].map(([a]) => [[e - .012, last + .010], [z - .016, h + .004], [z - .001, h - .002], [z - .006, h - .050], [e + .075, last - .078], [e + .058, last - .068], [e + .004, last - .020]].map(([d, v]) => [x + a, v, d]))))
      }
    },
    // Tampa virada dos cupês quadrados: a chapa sobe de lado a lado e acaba num corte reto.
    kick(out, { rim, top }) {
      const half = rim.half, tall = .112, shape = x => {
        const k = taper(x, half, 22, .10), e = rim.edge(x), y = z => top(x, z), last = y(e - .004)
        return { k, e, y, last, h: last + .004 + tall * k }
      }
      out.pintura.join(across(half, 44, x => {
        const { k, e, y, last, h } = shape(x), climb = t => [e - .215 * (1 - t), lerp(y(e - .215 * (1 - t)), h, smooth(t) ** 1.25 * 1) + .002]
        return [[e - .222, y(e - .222) - .006], ...[.03, .22, .42, .60, .76, .90].map(climb), [e - .004, h], [e + .008, h - .001], [e + .011, h - .010], [e + .002, last + .012], [e, last - .008], [e - .03, y(e - .03) - .012], [e - .12, y(e - .12) - .010]].map(([z, v]) => [x, v, z])
      }))
      // Painel preto na cara de trás, entre dois frisos.
      const inner = half * .93, face = x => { const { e, last, h } = shape(x); return { e, low: last + .020, high: h - .020 } }
      out.preto.join(solid(span(30, -inner, inner).map(x => { const { e, low, high } = face(x); return [[e - .002, high], [lerp(e + .002, e + .011, .8) + .0025, high], [lerp(e + .002, e + .011, .1) + .0025, low], [e - .002, low]].map(([z, v]) => [x, v, z]) })))
      for (const which of ["low", "high"]) out.friso.join(tube(span(24, -inner, inner).map(x => { const f = face(x); return [x, f[which], f.e + (which === "low" ? .0045 : .0110)] }), .0022, 7))
    },
    // Asa de arrancada: lâmina larga e reta entre duas placas altas, em varões que nascem
    // na tampa. No hatch ela fica atrás do vidro, no ar que passa rente ao teto.
    drag(out, { lid, rim, top, fit }) {
      const deck = !!fit.deck, half = Math.min((deck ? rim.half : lid.half) + .06, .70), long = .300, tail = deck ? rim.edge(0) : lid.back(0, lid.line(0) - .05)
      const nose = tail - (deck ? .235 : .130), level = deck ? top(0, tail - .02) + .205 : top(0, rim.edge(0) - .01) - .105, high = z => level + (z - nose) * .120
      out.pintura.join(solid(span(20, -half, half).map(x => [[0, -.002], [.012, .012], [.10, .019], [long - .01, .011], [long, .004], [long - .01, -.004], [.10, -.010], [.012, -.011]].map(([z, v]) => [x, high(nose + z) + v, nose + z]))))
      // Lábio de regulagem na ponta.
      out.preto.join(solid(span(20, -half, half).map(x => [[long - .004, .004], [long + .002, .042], [long + .007, .042], [long + .004, .000]].map(([z, v]) => [x, high(nose + long) + v, nose + z]))))
      for (const s of [-1, 1]) {
        out.preto.join(slab([[-.050, -.095], [-.060, -.060], [-.060, .030], [-.042, .068]], [[long + .045, -.095], [long + .060, -.060], [long + .060, .092], [long + .042, .115]], s * (half + .004), .007).place(([x, y, z]) => [x, level + y, nose + z]))
        for (const z of [.03, long - .05]) out.aluminio.join(tube([[s * (half + .010), high(nose + z), nose + z], [s * (half - .012), high(nose + z), nose + z]], .008, 10))
        // Varões: dois pares em pé e uma escora deitada, com a sapata na lataria.
        const feet = deck ? [[.16, -.060, .10], [.42, -.060, .10], [.29, -.200, .17]] : [[.14, .030, .09], [.38, .030, .09], [.26, .150, .20]]
        for (const [x, by, head] of feet) {
          const foot = deck ? [s * x, top(s * x, tail + by), tail + by] : [s * x, lid.line(s * x) - by, lid.back(s * x, lid.line(s * x) - by)]
          const up = deck ? [0, 1, 0] : [0, .35, .94]
          out.aluminio.join(tube([add(foot, scale(up, -.006)), [s * x, high(nose + head) - .004, nose + head]], .0085, 10))
          out.aluminio.join(roundedBox([.046, .046, .010], .003, 1).place(([a, v, c]) => { const q = deck ? [a, c, v] : [a, v * up[2] + c * up[1], c * up[2] - v * up[1]]; return add(foot, q) }))
        }
      }
    },
  }
}

/* ---------- as de um carro só ---------- */
// Rabo de baleia do Fuzuê: a prateleira que sai da tampa do motor, com a grade em cima e o
// beiço de borracha em volta.
module.exports.whale = ({ across, solid }) => (out, { lid }) => {
  const half = Math.min(lid.half, .46), y0 = lid.line(0) - .046, reach = x => .285 * Math.max(1 - Math.abs(x / half) ** 3.2, 0) ** .5
  const wall = (x, y) => lid.back(clamp(x, -half * .96, half * .96), y), tray = (x, t) => y0 - .010 * (x / half) ** 2 + .030 * t ** 2
  out.pintura.join(across(half, 48, x => {
    const r = reach(x), a = wall(x, y0), low = y0 - .125, tip = a + r
    return [[a - .020, y0 - .006], [a, tray(x, 0)], [a + r * .35, tray(x, .35)], [a + r * .7, tray(x, .7)], [tip - .006, tray(x, 1)], [tip + .004, tray(x, 1) - .008], [tip - .004, tray(x, 1) - .022], [a + r * .55, y0 - .052], [wall(x, y0 - .085) + r * .16, y0 - .090], [wall(x, low) + .002, low], [wall(x, low) - .016, low - .004], [a - .020, y0 - .06]].map(([z, h]) => [x, h, z])
  }))
  // Borracha de pé em toda a volta da prateleira.
  const rim = span(56, -half * .985, half * .985).map(x => { const r = reach(x); return [x, tray(x, 1), wall(x, y0) + r] })
  out.vinil.join(solid(rim.map((p, i) => {
    const a = rim[Math.max(i - 1, 0)], b = rim[Math.min(i + 1, rim.length - 1)], d = unit([b[0] - a[0], 0, b[2] - a[2]]), side = [-d[2], 0, d[0]], k = Math.sin(Math.PI * i / (rim.length - 1)) ** .25
    return [[-.016, -.010], [-.011, .012 + .016 * k], [.004, .016 + .022 * k], [.011, .012 + .020 * k], [.008, -.012]].map(([o, h]) => add(add(p, scale(side, o)), [0, h, 0]))
  })))
  // Grade do motor afundada na prateleira.
  const wide = half * .56, deep = [.14, .74]
  out.tela.join(solid(span(20, -wide, wide).map(x => { const r = reach(x), a = wall(x, y0); return [[a + r * deep[0], 0], [a + r * deep[1], deep[1]], [a + r * deep[1], deep[1]], [a + r * deep[0], 0]].map(([z, t], i) => [x, tray(x, t || deep[0]) + (i < 2 ? .0022 : -.006), z]) })))
  for (const t of span(8, deep[0], deep[1])) out.preto.join(solid(span(20, -wide - .008, wide + .008).map(x => { const z = wall(x, y0) + reach(x) * t, y = tray(x, t); return [[z - .005, y - .004], [z - .004, y + .0065], [z + .003, y + .0075], [z + .005, y - .004]].map(([d, h]) => [x, h, d]) })))
}

// Santantônio da Saideira: dois arcos na caçamba e uma lâmina curta entre as orelhas dele.
module.exports.rollbar = ({ solid, airfoil }) => (out, { floor, half, front, high, step = .27 }) => {
  const hoop = (z, top, r, lean = 0) => out.cromado.join(tube(bend([[-half, floor, z], [-half + .004, lerp(floor, top, .6), z + lean * .6], [-half + .075, top, z + lean], [half - .075, top, z + lean], [half - .004, lerp(floor, top, .6), z + lean * .6], [half, floor, z]], .10, 8), r, 14))
  hoop(front, high, .0300, .050); hoop(front + step, high - .17, .0240, .030)
  for (const s of [-1, 1]) {
    // Travessa de lado a lado dos arcos e a mão-francesa até o fundo.
    out.cromado.join(tube([[s * (half - .012), high - .200, front + .040], [s * (half - .012), high - .215, front + step + .024]], .0200, 12))
    out.cromado.join(tube([[s * (half - .010), high - .22, front + step + .022], [s * (half - .130), floor, front + step + .40]], .0200, 12))
    for (const [x, z] of [[half, front], [half, front + step], [half - .130, front + step + .40]]) out.preto.join(plus2(roundedBox([.085, .010, .085], .004, 1), [s * x, floor + .004, z]))
    out.aluminio.join(solid([-.005, .005].map(a => [[front + .028, high - .012], [front + .026, high + .075], [front + .060, high + .098], [front + .200, high + .110], [front + .215, high + .080], [front + .090, high - .012]].map(([z, y]) => [s * .40 + a, y, z]))))
  }
  out.pintura.join(solid(span(30, -half + .01, half - .01).map(x => airfoil(.215, .030, 8).map(([z, y]) => [x, high + .092 - .010 * (x / half) ** 2 + y, front + .020 + z]))))
  out.preto.join(solid(span(30, -half + .01, half - .01).map(x => [[.204, .030], [.210, .056], [.215, .056], [.214, .026]].map(([z, y]) => [x, high + .092 - .010 * (x / half) ** 2 + y, front + .020 + z]))))
}
const plus2 = (soup, at) => soup.place(p => add(p, at))
