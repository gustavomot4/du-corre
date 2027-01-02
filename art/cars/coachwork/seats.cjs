// Bancos da oficina, um de cada vez e com o meio em x = 0: o jogo põe um do lado do
// motorista e outro do carona. As alturas são as do banco de fábrica sem `drop` nem
// `slide`. O tecido usa os nomes do carro (fabric e vinyl), para a tapeçaria e a
// cor escolhidas valerem aqui também.

const { lerp, clamp, smooth, add, range, span, Soup, roundedBox, lathe, tube, bend, turnX } = require("../hatch-v3/shapes.cjs")
const { TURN, circle, ball, aim, shift, dashed } = require("./forms.cjs")

const SIT = ([u, y, z]) => [u, .4 + y + .045 * (1 - z / .5), -.2 + z]
const recline = (angle, y = .45, z = .245) => { const turn = turnX(-angle); return p => add(turn(p), [0, y, z]) }

/* ---------- estofado ---------- */
// Um estofado inteiro, da frente até as costas. `v` vai de 0 a 1 ao longo de `long`; `half(v)`
// é a meia largura, `wing(v)`, o quanto a aba avança, `thick(v)`, a espessura no meio, e
// `split(v)`, onde o meio vira aba. `groove(x, z, u)` afunda os gomos. `keys` são os
// materiais do meio, da aba, das costas e do vivo na emenda.
function padded(out, { long, half, wing = () => 0, thick, split = () => .56, rise = [.5, .88], groove = () => 0, ends = [.09, .09], keys, place, rows = 34, edge = .05, rim = .034 }) {
  const us = span(30, -1, 1), vs = range(rows + 1, i => { const t = i / rows; return lerp(t, .5 - .5 * Math.cos(Math.PI * t), .75) })
  const close = v => Math.sqrt(Math.max(0, 1 - Math.max(0, 1 - v / ends[0], 1 - (1 - v) / ends[1]) ** 2.4))
  const surface = (u, v, back) => {
    const a = Math.abs(u), k = Math.max(close(v), .02), w = wing(v) * smooth((a - rise[0]) / (rise[1] - rise[0]))
    const body = lerp(thick(v), rim, smooth((a - rise[0]) / (.95 - rise[0]))), round = Math.max(0, (a - (1 - edge)) / edge), fall = 1 - Math.sqrt(Math.max(0, 1 - round * round))
    const x = u * half(v) * lerp(.93, 1, k), z = v * long, mid = w + body * .42
    const y = back ? mid - body * .5 * k * (1 - fall) : mid + body * .5 * k * (1 - fall) - (a < split(v) ? groove(x, z, u) * k : 0)
    return [x, y, z]
  }
  const front = vs.map(v => us.map(u => surface(u, v))), rear = vs.map(v => us.map(u => surface(u, v, true)))
  const at = list => list.map(r => r.map(place)), F = at(front), B = at(rear)
  const middle = (i, j) => Math.abs((us[j] + us[j + 1]) / 2) < split((vs[i] + vs[i + 1]) / 2)
  out[keys.middle].grid(F, false, middle)
  out[keys.side].grid(F, false, (i, j) => !middle(i, j))
  out[keys.back ?? keys.side].grid(B.map(r => [...r].reverse()))
  for (const i of [0, rows]) out[keys.side].grid([F[i], B[i]])
  const line = (u, by = 0, from = .05, to = .95) => span(30, from, to).map(v => place(add(surface(typeof u === "function" ? u(v) : u, v), [0, by, 0])))
  if (keys.piping) for (const s of [-1, 1]) out[keys.piping].join(tube(line(v => s * split(v), .0005), .0032, 7))
  return { surface: (u, v, by = 0) => place(add(surface(u, v), [0, by, 0])), line, back: (u, v) => place(surface(u, v, true)) }
}
const channels = (step, deep = .007, wide = .1) => (x, z) => deep * Math.exp(-((((z / step % 1 + 1) % 1 - .5) / wide) ** 2))
const flutes = (step, deep = .007, wide = .1) => x => deep * Math.exp(-((((x / step % 1 + 1.5) % 1 - .5) / wide) ** 2))
// Trilhos e a caixa embaixo do assento.
function base(out, wide = .40) {
  out.black.join(shift(roundedBox([wide, .085, .44], .02), [0, .345, .04]))
  for (const s of [-1, 1]) out.steel.join(shift(roundedBox([.028, .022, .52], .004, 1), [s * wide * .44, .293, .04]))
}
// Cinto de quatro ou seis pontas: alças que saem dos furos do encosto, abdominal e a fivela.
function harness(out, { lean, top, holes = .088, chest = .07, lap = [.235, .50, .14], legs = false }) {
  const strap = (points, w, flat = [1, 0, 0]) => {
    const path = bend(points, .05, 4), side = k => path.map(p => add(p, flat.map(v => v * k * w)))
    out.harness.grid([side(-1), side(1)])
    out.harness.grid([side(1), side(-1)].map(r => r.map(p => add(p, [0, -.0016, .0008]))))
    for (const k of [-.84, .84]) out.strap.join(dashed(path.map(p => add(add(p, flat.map(v => v * k * w)), [0, .0009, -.0006])), { long: .008, step: .016, r: .0007 }))
  }
  const buckle = [0, .590, .045]
  for (const s of [-1, 1]) {
    strap([lean([s * holes, .010, top]), lean([s * holes, chest + .008, top - .035]), lean([s * (holes - .010), chest + .004, top - .22]), lean([s * .048, chest + .032, .20]), add(buckle, [s * .016, .010, .018])], .024)
    strap([[s * lap[0], lap[1] + .01, lap[2]], [s * .19, lap[1] + .075, lap[2] - .035], [s * .09, .588, .062], add(buckle, [s * .030, .002, .004])], .023, [0, .25, -.97])
    // Regulador de metal em cada alça.
    for (const [x, y, z] of [[s * (holes - .007), chest + .010, top - .16]]) {
      out.steel.join(roundedBox([.056, .005, .030], .002).place(p => lean(add(p, [x, y, z]))))
      out.black.join(roundedBox([.046, .006, .005], .002, 1).place(p => lean(add(p, [x, y + .002, z]))))
    }
    if (legs) strap([add(buckle, [s * .008, -.004, -.02]), [s * .03, .555, -.03], [s * .055, .515, -.075]], .016)
  }
  const face = aim(buckle, [0, .78, -.42])
  out.steel.join(lathe([[.0330, -.006], [.0340, .002], [.0320, .008], [.0260, .0105]], 34).place(face))
  out.red.join(lathe([[.0260, .0100], [.0250, .0140], [.0120, .0160], [0, .0164]], 30).place(face))
  for (const s of [-1, 1]) out.steel.join(roundedBox([.005, .030, .003], .001, 1).place(([x, y, z]) => face([x + s * .010, y, z + .0160])))
}
// Furo por onde a alça passa, com a moldura.
function grommet(out, lean, x, y, z, [w, h] = [.033, .016]) {
  const ring = (k, d) => range(28, i => { const a = i / 28 * TURN, c = Math.cos(a), s = Math.sin(a); return lean([x + Math.sign(c) * Math.abs(c) ** .5 * (w + k), y + d, z + Math.sign(s) * Math.abs(s) ** .5 * (h + k)]) })
  out.gloss.grid([ring(.009, -.004), ring(.008, .004), ring(.003, .006), ring(0, .001)], true)
  out.black.fan(ring(.002, .0008))
}

const SEATS = {
  // Concha de pista: peça única de fibra com feltro, abas altas e cinto de quatro pontas.
  bucket(out) {
    base(out)
    const keys = { middle: "fabric", side: "vinyl", back: "lacquer", piping: "piping" }
    padded(out, { long: .51, half: v => lerp(.228, .248, v), wing: v => lerp(.066, .100, v), thick: v => lerp(.085, .070, v), rise: [.50, .80], keys, place: SIT, ends: [.16, .10], groove: channels(.085, .006) })
    const lean = recline(73, .455, .255)
    const waist = v => .262 - .030 * smooth((v - .16) / .2) + .038 * smooth((v - .42) / .16) - .128 * smooth((v - .70) / .15) - .012 * smooth((v - .90) / .1)
    padded(out, {
      long: .88, half: waist, wing: v => .150 * (1 - smooth(v / .30)) + .105 * smooth(v / .30) * (1 - smooth((v - .62) / .16)) + .040, thick: v => .062 - .012 * smooth((v - .6) / .2), rise: [.56, .84],
      split: v => lerp(.60, .66, smooth((v - .6) / .2)), keys, place: lean, ends: [.05, .07], groove: (x, z) => z > .22 && z < .56 ? channels(.085, .006)(x, z) : 0, rows: 46, edge: .07,
    })
    for (const s of [-1, 1]) grommet(out, lean, s * .088, .056, .640)
    harness(out, { lean, top: .640, chest: .058 })
  },
  // Reclinável de esportivo: abas gordas, vivo na emenda, apoio de cabeça vazado e o botão do lado.
  sport(out) {
    base(out)
    const keys = { middle: "fabric", side: "vinyl", back: "vinyl", piping: "piping" }
    padded(out, { long: .52, half: () => .258, wing: v => lerp(.045, .066, v), thick: v => .125, rise: [.52, .82], split: () => .57, keys, place: SIT, ends: [.17, .08], groove: channels(.074, .008), edge: .12, rim: .100 })
    const lean = recline(73, .455, .250)
    padded(out, {
      long: .64, half: v => .256 - .010 * smooth((v - .55) / .2) - .055 * smooth((v - .76) / .24), wing: v => .078 * smooth(v / .12) * (1 - .55 * smooth((v - .60) / .3)), thick: v => lerp(.110, .080, v), rise: [.52, .80],
      split: v => lerp(.57, .62, v), keys, place: lean, ends: [.07, .10], groove: channels(.074, .008), edge: .12, rim: .085,
    })
    for (const s of [-.058, .058]) out.chrome.join(tube([[s, .045, .60], [s, .045, .72]], .0065, 10).place(lean))
    // Apoio de cabeça de moldura, com a rede no meio.
    const loop_ = bend([[0, .05, .690], [-.140, .05, .690], [-.118, .05, .872], [.118, .05, .872], [.140, .05, .690], [0, .05, .690]], .055, 7).slice(0, -1)
    out.vinyl.join(tube(loop_, .029, 14, true).place(([x, y, z]) => lean([x, .05 + (y - .05) * 1.15, z])))
    for (const k of span(6, -.075, .075)) out.black.join(tube([[k, .05, .71], [k * .9, .05, .855]], .0016, 5).place(lean))
    for (const h of span(5, .725, .840)) out.black.join(tube([[-.10, .05, h], [.10, .05, h]], .0016, 5).place(lean))
    // Regulagem do encosto, dos dois lados.
    for (const s of [-1, 1]) {
      const hinge = aim([s * .262, .455, .235], [s, 0, 0])
      out.black.join(lathe([[.052, -.03], [.050, .012], [.040, .018], [.034, .018]], 30).place(hinge))
      out.gloss.join(lathe([[.033, .012], [.032, .034], [.027, .039], [0, .040]], 26).place(hinge))
      for (const [x, y] of circle(9, .0325)) out.gloss.join(ball(.0052, 8).place(([a, b, c]) => hinge([x + a, y + b, .024 + c * 2])))
    }
  },
  // Casca seca: a fibra aparente e só três almofadinhas coladas. O resto é coragem.
  shell(out) {
    for (const s of [-1, 1]) for (const z of [-.10, .20]) out.steel.join(tube([[s * .190, .285, z], [s * .205, .425, z + .02]], .0085, 10))
    for (const z of [-.10, .20]) out.steel.join(tube([[-.190, .300, z], [.190, .300, z]], .0085, 10))
    const keys = { middle: "shell", side: "shell" }
    padded(out, { long: .52, half: v => lerp(.228, .248, v), wing: v => lerp(.075, .110, v), thick: () => .022, rise: [.48, .86], keys, place: p => SIT(add(p, [0, .028, 0])), ends: [.10, .05], edge: .06, rim: .020 })
    const lean = recline(74, .470, .265)
    const half = v => .258 - .034 * smooth((v - .16) / .2) + .040 * smooth((v - .44) / .14) - .132 * smooth((v - .70) / .13)
    const wing = v => .165 * (1 - smooth(v / .30)) + .112 * smooth(v / .30) * (1 - smooth((v - .62) / .14)) + .062
    padded(out, { long: .90, half, wing, thick: () => .020, rise: [.52, .90], keys, place: lean, ends: [.02, .06], edge: .05, rim: .018, rows: 46 })
    const cushion = { middle: "fabric", side: "vinyl" }, flat = (at, w, h, d, over) => padded(out, { long: h, half: () => w, thick: () => d, rise: [.7, .95], split: () => .84, keys: cushion, place: p => at(add(p, over)), ends: [.18, .18], edge: .2, rim: d * .7, rows: 16 })
    flat(p => SIT(p), .135, .36, .034, [0, .048, .07])
    flat(lean, .130, .30, .030, [0, .020, .20]); flat(lean, .084, .13, .034, [0, .018, .715])
    for (const s of [-1, 1]) {
      grommet(out, lean, s * .086, .021, .625, [.030, .014])
      // Parafusos da casca nas ferragens.
      for (const z of [-.08, .20]) out.steel.join(lathe([[.010, 0], [.009, .004], [0, .0055]], 6).place(aim([s * .248, .478, z], [s, .25, 0])))
    }
    harness(out, { lean, top: .625, chest: .045, legs: true })
  },
  // Cadeira gamer com trilho: ombros de asa, faixas, almofada de lombar e de pescoço.
  gamer(out) {
    base(out, .44)
    const keys = { middle: "fabric", side: "vinyl", back: "vinyl", piping: "piping" }
    padded(out, { long: .52, half: v => lerp(.235, .252, smooth(v * 2)), wing: () => .052, thick: () => .120, rise: [.60, .86], split: () => .50, keys, place: SIT, ends: [.16, .07], edge: .12, rim: .100 })
    const lean = recline(75, .455, .250)
    const half = v => .232 + .034 * smooth((v - .34) / .14) - .018 * smooth((v - .62) / .1) - .082 * smooth((v - .74) / .10) + .016 * smooth((v - .88) / .08)
    const back = padded(out, { long: .96, half, wing: v => .030 + .058 * smooth((v - .30) / .14) * (1 - smooth((v - .66) / .10)) + .012 * smooth((v - .8) / .1), thick: v => lerp(.095, .072, v), rise: [.60, .88], split: () => .46, keys, place: lean, ends: [.05, .06], edge: .11, rim: .070, rows: 52 })
    // Faixas coloridas que descem pelas abas.
    for (const s of [-1, 1]) for (const u of [.56, .62]) out.piping.grid([back.line(s * u, .0045, .06, .72), back.line(s * (u + .035), .0045, .06, .72)])
    for (const s of [-1, 1]) grommet(out, lean, s * .068, .066, .770, [.030, .020])
    const pillow = (w, h, d, over, key = "vinyl") => {
      out[key].join(ball(1, 30).place(([x, y, z]) => { const q = v => Math.sign(v) * Math.abs(v) ** .62; return lean(add([q(x) * w, q(z) * d, q(y) * h], over)) }))
      for (const s of [-1, 1]) out.piping.join(tube(circle(36, 1).map(([a, b]) => lean(add([s * w * .74 + .004 * s, b * d * .97, a * h * .97], over))), .0030, 6, true))
    }
    pillow(.150, .066, .046, [0, .092, .185]); pillow(.112, .050, .036, [0, .092, .850])
    for (const s of [-1, 1]) out.strap.grid([[.10, .070, .850], [.118, .060, .930], [.120, .030, .958]].map(([x, y, z]) => [-.010, .010].map(k => lean([s * .062 + k, y - .012, z]))))
  },
  // Poltrona baixa dos anos 1970: larga, em gomos, sem apoio de cabeça e com friso cromado.
  lounge(out) {
    base(out, .44)
    const keys = { middle: "fabric", side: "vinyl", back: "vinyl", piping: "piping" }
    padded(out, { long: .53, half: () => .272, wing: () => .014, thick: () => .150, rise: [.62, .90], split: () => .76, keys, place: SIT, ends: [.20, .10], edge: .16, rim: .125, groove: flutes(.052, .010) })
    const lean = recline(70, .450, .255)
    const back = padded(out, { long: .56, half: v => .272 - .030 * smooth((v - .7) / .3), wing: () => .016, thick: v => lerp(.125, .085, v), rise: [.62, .90], split: () => .76, keys, place: lean, ends: [.10, .16], edge: .16, rim: .085, groove: flutes(.052, .010) })
    const edge = [...back.line(-1, -.03, .05, .96), ...back.line(1, -.03, .05, .96).reverse()]
    out.chrome.join(tube(edge, .0055, 8))
    for (const s of [-1, 1]) {
      const pin = aim([s * .278, .462, .245], [s, 0, 0])
      out.chrome.join(lathe([[.034, -.01], [.034, .004], [.028, .009], [0, .011]], 30).place(pin))
      out.chrome.join(tube([[s * .285, .43, .16], [s * .292, .425, .10], [s * .292, .432, .05]], .0055, 8))
    }
  },
}

module.exports = { SEATS }
