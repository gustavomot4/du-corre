// Peças que só um carro tem (D-122). O `<carro>-kit.cjs` diz quais em `own`, com o
// nome `<vaga>_<estilo>` da ficha em game/data/parts, e kit.cjs desenha junto com as
// outras. Metros, +X à direita, +Y para cima, frente em -Z.
const { lerp, clamp, smooth, add, scale, cross, unit, range, span, Soup, roundedBox, lathe, tube, bend } = require("../hatch-v3/shapes.cjs")
const { solid, patch, shell, backing, behind, blade, blob, curve, overHood, reach } = require("../hatch-v3/kit.cjs")

const at = (soup, p) => soup.place(q => add(q, p))
const both = f => { for (const s of [-1, 1]) f(s) }

/* ---------- som ---------- */
// Alto-falante virado para trás, com a borda para fora da tábua. O cone vai no
// material `cone`, que o jogo mexe com a música (game/godot/cars/boombox.gd).
function driver(out, [x, y, z], r, { ring = true, bolts = 8 } = {}) {
  const high = .16 * r + .012, put = (key, profile, n = 40) => out[key].join(at(lathe(profile, n), [x, y, z]))
  put("aluminio", [[r, 0], [r, high], [r * .985, high + .004], [r * .90, high + .004], [r * .885, high]])
  // Borda de borracha, meia rosca entre o aro e o cone.
  put("preto", [...span(8, 0, Math.PI)].map(a => [r * (.81 + .075 * Math.cos(a)), high - .002 + r * .055 * Math.sin(a)]))
  put("cone", [[r * .735, high - .002], [r * .33, high - r * .15], [r * .31, high - r * .13], [r * .24, high - r * .085], [r * .13, high - r * .055], [0, high - r * .045]])
  for (const i of range(bolts, i => i)) {
    const a = (i + .5) / bolts * Math.PI * 2
    out.preto.join(at(lathe([[.0055, 0], [.0055, .003], [.003, .004], [0, .004]], 6), [x + r * .943 * Math.cos(a), y + r * .943 * Math.sin(a), z + high + .003]))
  }
  if (ring) put("led", [[r * 1.055, 0], [r * 1.055, .007], [r * 1.0, .007]], 48)
}
// Corneta: boca retangular que afunila até a garganta.
function horn(out, [x, y, z], wide, tall) {
  const ring = (w, h, d, r) => [[1, 1], [-1, 1], [-1, -1], [1, -1]].flatMap(([a, b], k) =>
    span(4, k, k + 1).map(t => { const q = t * Math.PI / 2; return [a * (w / 2 - r) + r * Math.cos(q), b * (h / 2 - r) + r * Math.sin(q), d] }))
  const soup = new Soup(), rows = [ring(wide, tall, 0, .012), ring(wide, tall, .046, .012), ring(wide - .012, tall - .012, .050, .010),
    ...span(6, 0, 1).map(t => ring(lerp(wide - .022, .045, Math.sqrt(t)), lerp(tall - .022, .040, t ** .7), lerp(.047, .006, t), lerp(.010, .018, t)))]
  soup.grid(rows, true)
  out.aluminio.join(at(soup, [x, y, z]))
  out.preto.join(at(lathe([[.036, .0055], [.036, .0065], [0, .0065]], 20), [x, y, z]))
}
function tweeter(out, p, r = .046) {
  out.cromado.join(at(lathe([[r, 0], [r, .012], [r * .9, .016], [r * .55, .008]], 28), p))
  out.preto.join(at(lathe([[r * .55, .008], [r * .42, .012], [r * .2, .020], [0, .022]], 24), p))
}

// Paredão de som em pé na caçamba, de costas para a cabine. A base passa entre as
// caixas de roda e a parte larga começa acima delas.
function wall(out, { floor, inner, half, front, step, back, top }) {
  const deep = back - front, middle = (front + back) / 2
  out.preto.join(at(roundedBox([inner * 2, step - floor + .03, deep], .008), [0, (floor + step + .03) / 2, middle]))
  out.preto.join(at(roundedBox([half * 2, top - step, deep], .012), [0, (step + top) / 2, middle]))
  // A tábua da frente é da cor do carro, com um fio de luz em volta.
  const [w, low, high] = [half - .022, step + .022, top - .022]
  out.pintura.join(at(roundedBox([w * 2, high - low, .014], .005), [0, (low + high) / 2, back + .003]))
  const path = [[0, low], [w, low], [w, high], [-w, high], [-w, low], [0, low]].map(([x, y]) => [x, y, back + .008])
  out.led.join(tube(bend(path, .03).slice(0, -1), .0055, 8, true))
  // Quinas de alumínio e cantoneiras, como caixa de show.
  both(s => { for (const z of [front + .004, back - .004]) out.aluminio.join(at(roundedBox([.026, top - step + .004, .026], .004, 1), [s * (half - .010), (step + top) / 2, z])) })
  for (const z of [front + .004, back - .004]) out.aluminio.join(at(roundedBox([half * 2 + .006, .026, .026], .004, 1), [0, top - .010, z]))
  both(s => { for (const y of [step + .03, top - .012]) for (const z of [front + .02, back - .02]) out.cromado.join(at(roundedBox([.062, .062, .062], .012), [s * (half - .026), y - .014, z])) })
  // Três graves, quatro médios e a fileira de cornetas.
  const face = back + .010, tall = high - low, sub = Math.min(w * 2 / 3 / 2 - .016, tall * .245)
  const rows = [low + sub + .028, low + 2 * sub + .028 + tall * .165, high - tall * .125]
  for (const x of [-1, 0, 1]) driver(out, [x * w * 2 / 3 * .985, rows[0], face], sub)
  for (const x of [-1.5, -.5, .5, 1.5]) driver(out, [x * w * .485, rows[1], face], tall * .125, { bolts: 6 })
  for (const x of [-1, 0, 1]) horn(out, [x * w * .655, rows[2], face], w * .43, tall * .155)
  for (const x of [-.5, .5]) tweeter(out, [x * w * .655, rows[2], face])
  both(s => tweeter(out, [s * w * .938, rows[2], face], .034))
  // Módulos na base, com aletas e a luz de ligado.
  both(s => {
    const x = s * inner * .5, y = lerp(floor, step, .52)
    out.aluminio.join(at(roundedBox([inner * .86, .105, .05], .006), [x, y, back + .018]))
    for (const h of span(6, -.040, .040)) out.aluminio.join(at(roundedBox([inner * .86, .005, .064], .002, 1), [x, y + h, back + .020]))
    out.led.join(at(roundedBox([.05, .006, .006], .002, 1), [x, y + .046, back + .052]))
  })
}

/* ---------- caçamba ---------- */
// Capota marítima: lona esticada na beirada da caçamba, com os arcos marcando por
// baixo e os botões em volta.
function cover(out, { half, front, back, edge }) {
  const bows = 5, sag = (x, t) => {
    const k = Math.cos(Math.PI * t * bows), over = 1 - (x / half) ** 4
    return (.012 + .014 * Math.sin(Math.PI * Math.min(Math.max(t, 0), 1)) + .007 * k * k) * over
  }
  const top = (x, t) => { const z = lerp(front, back(x), t); return [x, edge(z) + sag(x, t), z] }
  const across = span(28, -half, half), along = span(60, 0, 1)
  // Folha com espessura: por cima, a bainha que desce em volta e o avesso.
  const cloth = new Soup()
  cloth.grid(along.map(t => across.map(x => top(x, t))))
  cloth.grid(along.map(t => across.map(x => add(top(x, t), [0, -.006, 0]))).reverse())
  const round = [...across.map(x => [x, 0]), ...along.slice(1).map(t => [half, t]), ...[...across].reverse().slice(1).map(x => [x, 1]), ...[...along].reverse().slice(1, -1).map(t => [-half, t])]
  const lip = fall => round.map(([x, t]) => {
    const p = top(x, t), side = Math.abs(x) > half - 1e-6 ? Math.sign(x) : 0, end = t < 1e-6 ? -1 : t > 1 - 1e-6 ? 1 : 0
    return [p[0] + side * (fall ? .008 : 0), p[1] - fall, p[2] + end * (fall ? .008 : 0)]
  })
  const hem = new Soup()
  hem.grid([lip(0), lip(.010), lip(.034)], true)
  out.lona.join(cloth).join(hem)
  const stud = (x, y, z) => out.cromado.join(at(lathe([[.0085, 0], [.0085, .003], [.005, .006], [0, .0065]], 14).place(([a, b, c]) => [a, c, -b]), [x, y, z]))
  both(s => { for (const t of span(9, .04, .96)) { const [x, y, z] = top(s * (half - .022), t); stud(x, y - .001, z) } })
  for (const x of span(8, -half + .07, half - .07)) for (const t of [.018, .982]) { const [a, y, z] = top(x, t); stud(a, y - .001, z) }
}

// Estribo de tubo, preso por baixo da soleira, com borracha onde pisa.
function sidestep(out, { x, y, from, to, inside, under }) {
  both(s => {
    const path = bend([[inside, y + .03, from - .06], [x, y, from + .02], [x, y, to - .02], [inside, y + .03, to + .06]], .07, 6).map(([a, b, c]) => [s * a, b, c])
    out.cromado.join(tube(path, .030, 18))
    for (const k of [.27, .73]) {
      const z = lerp(from, to, k)
      out.preto.join(at(roundedBox([.11, .010, .26], .004), [s * (x - .004), y + .029, z]))
      for (const d of span(7, -.105, .105)) out.preto.join(at(roundedBox([.10, .006, .012], .002, 1), [s * (x - .004), y + .036, z + d]))
    }
    for (const k of [.12, .5, .88]) {
      const z = lerp(from, to, k)
      out.preto.join(tube(bend([[s * x, y, z], [s * (inside + .02), y + .004, z], [s * (inside - .02), under + .012, z]], .03), .013, 10))
    }
  })
}

/* ---------- para-choques ---------- */
// Lâmina cromada que veste a barra de fábrica, com duas garras de ponta de borracha.
// `low` e `high` são a altura dela no carro e `claws`, a distância das garras.
function chrome(out, line, { low, high, claws, end = .03 }) {
  const far = line.end((low + high) / 2, .06, .008) - end, middle = (low + high) / 2
  // Inteira de ponta a ponta: duas metades deixariam uma emenda no meio.
  out.friso.join(blade(line, -far, far * 1.0001, 128, s => {
    // As pontas afinam e voltam para a lataria.
    const k = Math.sqrt(clamp((far - Math.abs(s)) / .06)), o = v => lerp(.004, v, k), y = v => lerp(middle, v, .35 + .65 * k)
    return [[-.05, y(high - .006)], [o(.026), y(high)], [o(.046), y(high - .012)], [o(.058), y(lerp(middle, high, .45))], [o(.060), middle], [o(.058), y(lerp(middle, low, .45))], [o(.046), y(low + .012)], [o(.026), y(low)], [-.05, y(low + .006)]]
  }))
  for (const s of [-claws, claws]) {
    const claw = (key, wide, grow, tall) => out[key].join(solid(span(10, -1, 1).map(t => {
      const w = wide * Math.sqrt(1 - .55 * t * t), y = middle + tall * t, o = .056 + grow * (1 - .5 * t * t)
      return [[-w, .03], [-w, o - .008], [-w * .7, o], [w * .7, o], [w, o - .008], [w, .03]].map(([d, h]) => line.at(s + d, y, h))
    })))
    claw("friso", .026, .030, (high - low) / 2 + .022)
    claw("preto", .015, .038, (high - low) / 2 + .004)
  }
}

/* ---------- vidro de trás ---------- */
// Persiana: ripas deitadas que sobem do vidro, uma por cima da outra, entre duas
// longarinas que seguem a borda dele.
function louver(out, { pane }, { slats = 6, tilt = .046, lift = .012, inset = .012 } = {}) {
  const from = .03, to = .97, wide = t => pane.half(clamp(t)) - inset, step = (to - from) / slats
  for (const s of [-1, 1]) out.preto.join(solid(span(30, from, to).map(t => {
    const w = wide(t)
    return [[w, .002], [w, lift + .012], [w - .020, lift + .012], [w - .020, .002]].map(([x, by]) => pane.at(s * x, t, by))
  })))
  for (const i of range(slats, k => k)) {
    const low = from + i * step, high = low + step * 1.5
    out.preto.join(solid(span(36, -1, 1).map(k => {
      // A ponta de baixo levanta: é por ali que quem dirige enxerga.
      const x = k * (Math.min(wide(low), wide(Math.min(high, to))) - .004), bow = 1 - .25 * k ** 6
      return [[low, lift + tilt * bow], [low + .004, lift + tilt * bow + .005], [Math.min(high, .99), lift + .007], [Math.min(high, .99), lift]].map(([t, by]) => pane.at(x, t, by))
    })))
  }
  // Reforço no meio, por baixo das ripas.
  out.preto.join(solid(span(20, from, to).map(t => [[-.008, .002], [-.008, lift + .010], [.008, lift + .010], [.008, .002]].map(([x, by]) => pane.at(x, t, by)))))
}
// Painel de som no lugar do vidro de trás: dois graves, dois médios, cornetas e o fio
// de luz em volta, tudo virado para a rua.
function boot(out, { pane }, { from = .02, to = .98, inset = .008, by = .016 } = {}) {
  const { up, out: away, long } = pane, right = cross(up, away)
  // Plano da tábua: o ponto mais saltado do vidro manda.
  const base = pane.at(0, 0), face = by + Math.max(...span(10, from, to).flatMap(t => span(8, 0, 1).map(k => {
    const p = pane.at(k * (pane.half(t) - .02), t), d = p.map((v, i) => v - base[i])
    return d[0] * away[0] + d[1] * away[1] + d[2] * away[2]
  })))
  const put = soup => soup.place(([x, y, z]) => add(base, add(add(scale(right, x), scale(up, y)), scale(away, z))))
  const edge = [...span(24, from, to).map(t => [pane.half(t) - inset, t * long]), ...span(24, to, from).map(t => [inset - pane.half(t), t * long])]
  const ring = (cut, z) => edge.map(([x, y]) => [x - Math.sign(x) * cut, lerp(y, long / 2, cut / (long / 2)), z])
  out.preto.join(put(solid([ring(0, face - .06), ring(0, face - .006), ring(.006, face)])))
  const own = Object.fromEntries(Object.keys(out).map(k => [k, new Soup()]))
  own.led.join(tube(ring(.022, face + .003), .0045, 8, true))
  const low = pane.half(.30) - inset, high = pane.half(.80) - inset, sub = Math.min(long * .285, low * .40), mid = long * .125
  const rows = [long * .06 + sub + .012, long * .80], side = low - sub - .040, three = side > 2 * sub + .020
  for (const x of three ? [-side, 0, side] : [-side, side]) driver(own, [x, rows[0], face], sub)
  const wide = Math.min((high - 2 * mid - .10) * 1.1, .62), tall = long * .20
  both(s => {
    driver(own, [s * (high - mid - .045), rows[1], face], mid, { bolts: 6 })
    horn(own, [s * wide * .27, rows[1], face], wide * .46, tall)
  })
  tweeter(own, [0, rows[1], face], Math.min(wide * .038, .03))
  if (!three) {
    // No meio dos dois graves, o módulo com as aletas e a luz de ligado.
    const room = Math.min((side - sub) * 1.6, .22)
    own.aluminio.join(at(roundedBox([room, long * .36, .022], .006), [0, rows[0], face + .008]))
    for (const y of span(7, -.15, .15)) own.aluminio.join(at(roundedBox([room, .005, .036], .002, 1), [0, rows[0] + long * y, face + .012]))
    own.led.join(at(roundedBox([.05, .006, .006], .002, 1), [0, rows[0] + long * .195, face + .010]))
  }
  for (const key in own) out[key].join(put(own[key]))
}

/* ---------- teto ---------- */
// Teto de vinil: a pele do próprio teto, da borda do para-brisa à coluna de trás,
// com um friso onde ela acaba.
function vinyl(out, { canopy, flank }, { low, trim }) {
  out.vinil.join(canopy(low, .0028))
  both(s => out.friso.join(tube(span(30, ...trim).map(z => { const y = low(z); return [s * (flank.hit([3, y, z], [-1, 0, 0])[0] + .003), y, z] }), .0055, 8)))
}

/* ---------- capô ---------- */
// Seis cornetas de carburador para fora do capô, em fila por cima do motor.
function stacks(out, tools, { x = .10, from = -1.60, to = -1.04, count = 6 }) {
  const { top, fit } = tools, place = reach(fit), mid = (from + to) / 2, wide = .088
  const hole = blob([[x - wide, from - .05], [x + wide, from - .05], [x + wide, to + .05], [x - wide, to + .05]], .02)
  // Moldura em volta do recorte e o escuro lá dentro.
  out.preto.join(overHood(tools, () => .0022, hole, { u: [40, x - .16, x + .16], v: [60, from - .12, to + .12], bevel: 0, depth: 0 }))
  out.friso.join(overHood(tools, () => .008, (a, b) => Math.min(hole(a, b) + .012, .004 - hole(a, b)), { u: [90, x - .16, x + .16], v: [160, from - .12, to + .12], bevel: .003, depth: .009 }))
  const zs = range(count, i => place(lerp(from + .015, to - .015, i / (count - 1)))), base = Math.min(...zs.map(z => top(x, z)))
  // Corpos de alumínio, dois a dois, como os três carburadores duplos.
  for (let i = 0; i < count; i += 2) out.aluminio.join(at(roundedBox([.112, .060, Math.abs(zs[i + 1] - zs[i]) + .076], .010), [x, base + .016, (zs[i] + zs[i + 1]) / 2]))
  for (const z of zs) {
    const y = base + .044, stand = soup => soup.place(([a, b, c]) => [x + a, y + c, z - b])
    out.friso.join(stand(lathe([[.034, 0], [.034, .014], [.028, .019], [.029, .052], [.036, .076], [.047, .088], [.050, .090], [.049, .093], [.045, .091], [.033, .079], [.0255, .052], [.0245, .012]], 32)))
    out.tela.join(stand(lathe([[.0246, .018], [0, .018]], 24)))
    out.friso.join(tube([[x - .0245, y + .020, z], [x + .0245, y + .020, z]], .0026, 6))
  }
  out.friso.join(tube([[x + .066, base + .030, place(from) - .01], [x + .066, base + .030, place(to) + .01]], .0055, 8))
  for (let i = 0; i < count; i += 2) out.friso.join(tube([[x + .050, base + .030, (zs[i] + zs[i + 1]) / 2], [x + .066, base + .030, (zs[i] + zs[i + 1]) / 2]], .004, 6))
}
// Capô de arrancada: a corcova nasce no bico e abre a boca para o para-brisa.
function cowl(out, tools, { tall = .062, half = [.17, .30], pins = [.36, .42] }) {
  const { top, fit } = tools, place = reach(fit), from = -1.80, to = -.865
  const hill = (x, z) => {
    const t = clamp((z - from) / (to - from)), w = lerp(half[0], half[1], t)
    return tall * smooth(t / .55) * (1 - smooth((Math.abs(x) - w * .80) / (w * .32)))
  }
  const cut = (x, z) => Math.min(hill(x, z) - .0016, to - z)
  out.pintura.join(overHood(tools, (x, z) => hill(x, z) + .0006, cut, { u: [90, -.42, .42], v: [70, -1.84, to + .004] }))
  // A boca, virada para trás, com o fundo escuro.
  const z = place(to), w = half[1] * 1.05, mouth = new Soup(), xs = span(40, -w, w)
  mouth.grid([xs.map(x => [x, top(x, z) + .001, z - .012]), xs.map(x => [x, top(x, z) + hill(x, to) + .0002, z - .012])])
  out.tela.join(mouth)
  out.preto.join(solid(xs.map(x => { const y = top(x, z) + hill(x, to); return [[y + .0022, z + .003], [y + .0022, z - .012], [y - .004, z - .012], [y - .004, z + .003]].map(([h, d]) => [x, h, d]) })))
  // Quatro presilhas.
  both(s => { for (const [x, d] of [[pins[0], -1.76], [pins[1], -1.02]]) {
    const q = [s * x, top(s * x, place(d)), place(d)]
    out.friso.join(lathe([[.021, -.010], [.021, .003], [.017, .005], [0, .005]], 22).place(([a, b, c]) => [q[0] + a, q[1] + .003 + c, q[2] - b]))
    out.friso.join(tube([[q[0], q[1], q[2]], [q[0], q[1] + .024, q[2]]], .004, 8))
    out.friso.join(tube([[q[0] - .016, q[1] + .017, q[2]], [q[0] + .016, q[1] + .017, q[2]]], .0016, 6))
  } })
}

/* ---------- frente de arrancada ---------- */
// Casca lisa com a boca larga, o radiador de ar atrás dela e a turbina saindo pela
// grade. `turbo` é o centro da boca da turbina, em [x, y], e o raio dela.
function drag(out, { front, nose }, { turbo: [tx, ty, r] }) {
  const mouth = blob([[0, .415], [.50, .415], [.54, .36], [.50, .175], [0, .175]], .018)
  const plain = curve([[.12, .030], [.18, .032], [.30, .026], [.42, .024], [.47, .018]])
  shell(out, front, { top: .5, bottom: () => .125, shape: plain, holes: [mouth] })
  backing(out, front, { from: .14, to: .46, reach: .62, hole: mouth })
  // Radiador de ar: colmeia de alumínio com as duas caixas nas pontas.
  const o = (s, y) => behind(front, s, y) + .012
  for (const y of span(13, .195, .395)) out.aluminio.join(solid(span(40, -.40, .40).map(s => [[0, -.0035], [.012, -.0035], [.012, .0035], [0, .0035]].map(([d, h]) => front.point(s, y + h, o(s, y) + d)))))
  for (const s of [-.435, .435]) out.aluminio.join(solid(span(8, .182, .408).map(y => [[-.036, 0], [-.030, .022], [.030, .022], [.036, 0]].map(([d, h]) => front.point(s + d, y, o(s, y) + h)))))
  // Cinta de reboque.
  out.refletor.join(solid(span(10, 0, 1).map(t => { const y = lerp(.165, .06, t), d = lerp(.010, .040, Math.min(t * 4, 1)) + .014 * Math.sin(t * Math.PI); return [[.26, d], [.30, d], [.30, d + .004], [.26, d + .004]].map(([s, h]) => front.point(s, y, h)) })))
  // Turbina: a boca, o rotor com as pás, o caracol e o cano que desce até o radiador.
  const z = Math.min(...span(6, -r, r).map(d => nose(tx + d, ty))) - .052, put = soup => soup.place(([a, b, c]) => [tx - a, ty + b, z - c])
  out.aluminio.join(put(lathe([[r * .98, -.030], [r, .020], [r * .99, .030], [r * .93, .034], [r * .88, .028], [r * .74, -.004], [r * .72, -.020]], 40)))
  out.tela.join(put(lathe([[r * .74, -.018], [0, -.018]], 32)))
  for (const i of range(12, k => k)) {
    const a = i / 12 * Math.PI * 2, tip = a + .34, turn = (v, m, c) => [m * Math.cos(v), m * Math.sin(v), c]
    out.aluminio.join(put(solid([[turn(a, r * .16, .010), turn(a + .09, r * .16, .010), turn(a + .09, r * .16, -.014), turn(a, r * .16, -.014)], [turn(tip, r * .68, -.002), turn(tip + .03, r * .68, -.002), turn(tip + .03, r * .68, -.016), turn(tip, r * .68, -.016)]])))
  }
  out.friso.join(put(lathe([[r * .20, -.014], [r * .19, .010], [r * .13, .020], [r * .06, .026], [0, .026]], 20)))
  const snail = span(36, 0, 1).map(t => { const a = lerp(-.75, 1, t) * Math.PI; return [r * 1.10 * Math.cos(a), r * 1.10 * Math.sin(a), -.004] })
  out.aluminio.join(put(tube(snail, t => r * lerp(.14, .42, t), 18)))
  // Sai do caracol para baixo, por fora da lata, e entra na caixa do radiador.
  const thick = r * .40, sx = tx + r * 1.10, over = (x, y) => [x, y, nose(x, y) - .030 - thick]
  const path = [[sx, ty, z + .004], [sx, ty - r * .9, Math.min(z + .004, over(sx, ty - r)[2])], over(lerp(sx, .42, .45), front.high(.485)), over(.425, front.high(.44)), front.point(.435, .385, .030), front.point(.435, .34, .012)]
  out.friso.join(tube(bend(path, .05, 6), thick, 20))
  // Luva de silicone na emenda.
  const sleeve = [path[1], path[2]].map((p, i) => p.map((v, k) => lerp(path[1][k], path[2][k], [.30, .62][i])))
  out.refletor.join(tube(sleeve, thick * 1.10, 20))
}

module.exports = { wall, cover, sidestep, chrome, louver, boot, vinyl, stacks, cowl, drag, driver, horn, tweeter }
