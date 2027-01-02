// Manoplas da oficina, com a haste. A origem é o pé da alavanca, +Y para cima e +Z para
// trás, onde está o motorista. `GATE_AT` é o meio da bola numa alavanca de altura comum.

const { lerp, smooth, add, sub, scale, unit, range, span, Soup, roundedBox, lathe, tube, bend, turnX } = require("../hatch-v3/shapes.cjs")
const { TURN, circle, ball, aim, shift, thread, dashed, molded, melt, carve, egg } = require("./forms.cjs")

const GATE_AT = [0, .262, .031]
// O alto da manopla olha para quem dirige.
const FACE = [-.16, .86, .48]
// A haste passa pelo meio do anel da coifa, a .112 de altura.
const stick = (out, top, r = .0062, key = "chrome") => out[key].join(tube([[0, .050, 0], [0, .112, .0028], [0, lerp(.112, top, .5), .0130], [0, top, .03]], r, 14))
// Peça torneada de pé na ponta da haste, com o eixo um pouco deitado para trás.
const turned = (out, key, profile, { n = 40, at = [0, .2, .024], lean = 8 } = {}) => {
  const tip = turnX(lean)
  out[key].join(lathe(profile, n).place(([x, y, z]) => add(at, tip([x, z, -y]))))
  return p => add(at, tip([p[0], p[2], -p[1]]))
}

/* ---------- desenho das marchas ---------- */
// Traços de cada número numa caixa de 1 × 1,6, e o H com as posições deles.
const DIGITS = {
  1: [[[-.3, .5], [.1, .8], [.1, -.8]]],
  2: [[[-.45, .45], [-.3, .75], [.1, .8], [.42, .55], [.36, .15], [-.45, -.8], [.5, -.8]]],
  3: [[[-.45, .8], [.42, .8], [-.05, .15], [.35, .0], [.45, -.4], [.1, -.8], [-.45, -.6]]],
  4: [[[.25, -.8], [.25, .8], [-.5, -.35], [.5, -.35]]],
  5: [[[.42, .8], [-.35, .8], [-.42, .1], [.1, .2], [.45, -.15], [.35, -.65], [-.05, -.82], [-.45, -.6]]],
  R: [[[-.4, -.8], [-.4, .8], [.2, .8], [.42, .5], [.2, .08], [-.4, .08]], [[.02, .08], [.45, -.8]]],
}
// O H das marchas num disco de raio `r`. `place` leva [x, y, fora] para a manopla.
function gate(out, key, place, r, thick = .00055) {
  const line = path => out[key].join(thread(path.map(([x, y]) => place([x * r, y * r, 0])), thick, 5))
  for (const x of [-.44, 0, .44]) line([[x, .36], [x, 0], [x, -.36]])
  line([[-.44, 0], [0, 0], [.44, 0]])
  for (const [name, x, y] of [["1", -.44, .62], ["2", -.44, -.62], ["3", 0, .66], ["4", 0, -.66], ["5", .44, .62], ["R", .44, -.62]]) {
    for (const path of DIGITS[name]) line(path.map(([a, b]) => [x + a * .17, y + b * .13]))
  }
}
// Número grande, em fita, para a bola de sinuca.
const ribbon = (path, r) => tube(path, r, 7)

/* ---------- caveira ---------- */
function skull() {
  // Em centímetros: o rosto olha para +Z, o queixo fica em −Y.
  const field = (x, y, z) => {
    const p = [Math.abs(x), y, z], q = [x, y, z]
    let d = egg(q, [0, .55, -.35], [1.72, 1.62, 2.02])
    d = melt(d, egg(p, [.0, -.55, .70], [1.18, 1.15, .95]), .5)
    d = melt(d, egg(p, [1.12, -.18, .72], [.48, .34, .72]), .28)
    d = melt(d, egg(q, [0, .62, 1.18], [1.28, .34, .48]), .30)
    d = melt(d, egg(q, [0, -1.52, .78], [.86, .52, .74]), .34)
    d = melt(d, egg(p, [1.02, -1.05, .05], [.26, .72, .48]), .25)
    d = carve(d, egg(p, [1.60, -.52, .35], [.34, .66, .85]), .18)
    d = carve(d, egg(p, [.62, .08, 1.72], [.50, .46, .78]), .16)
    d = carve(d, egg(p, [.15, -.58, 1.72], [.17, .34, .42]), .07)
    d = carve(d, egg(p, [1.72, .35, .35], [.24, .55, .55]), .30)
    // Dentes: dois andares de coluninhas.
    const jaw = Math.hypot(q[0] / .84, (q[2] - .62) / 1.04), row = Math.abs(q[1] + 1.10) < .34
    if (row && q[2] > .5) {
      const a = Math.atan2(q[0], q[2] - .55), tooth = Math.abs(((a / .235) % 1 + 1.5) % 1 - .5)
      d += .075 * smooth((tooth - .33) / .17) + .10 * smooth(1 - Math.abs(q[1] + 1.10) / .05) * smooth((1.25 - jaw) / .1)
    }
    return d
  }
  return molded(field, [[-2.0, -2.25, -2.6], [2.0, 2.4, 2.1]], .17)
}
// O siri, de barriga para baixo no plano XY, olhando para +Y.
function crab(out, put, k = 1) {
  const at = p => put(scale(p, k))
  const shell = ball(1, 22).place(([x, y, z]) => { const wide = 1 + .16 * Math.sin(y * 2.2); return [x * .0108 * wide, y * .0078 + .0012 * x * x, Math.max(z, -.35) * .0046] })
  out.crab.join(shell.place(at))
  for (const s of [-1, 1]) {
    out.crab.join(tube([[s * .0095, .001, .0005], [s * .0138, .0022, .001], [s * .0158, .0005, 0]].map(at), t => lerp(.0011, .0003, t) * k, 6))
    for (const i of range(4, q => q)) {
      const y = .0030 - i * .0036, out_ = .0168 - i * .0012
      out.crab.join(tube([[s * .0080, y, .0002], [s * (.0080 + out_) * .62, y + .0020 - i * .0011, .0038], [s * out_, y - .0026 - i * .0010, -.0028]].map(at), t => lerp(.00125, .0004, t) * k, 6))
    }
    // Garra: braço, palma e os dois dedos.
    out.crab.join(tube([[s * .0078, .0055, .0005], [s * .0132, .0090, .0022], [s * .0108, .0138, .0020]].map(at), t => lerp(.0013, .0019, t) * k, 7))
    out.crab.join(ball(1, 12).place(([x, y, z]) => at([s * (.0100 + x * .0029), .0158 + y * .0036, .0020 + z * .0021])))
    for (const [a, b, c] of [[.0082, .0188, .0064], [.0114, .0192, .0092]]) out.crab.join(tube([[s * .0098, .0176, .0020], [s * a, b, .0020], [s * c, .0222, .0018]].map(at), t => lerp(.0013, .0003, t) * k, 6))
    out.crab.join(tube([[s * .0030, .0068, .0026], [s * .0034, .0082, .0044]].map(at), .0005 * k, 5))
    out.gloss.join(ball(.0009 * k, 8).place(p => add(p, at([s * .0034, .0083, .0049]))))
  }
}

const LEVERS = {
  // A bola do jogo: resina preta, disco branco e o oito de verdade, no tamanho da de sinuca pequena.
  "eight-ball"(out) {
    stick(out, .238)
    turned(out, "chrome", [[.0062, -.002], [.0115, 0], [.0125, .004], [.0105, .009], [.0098, .016]], { at: [0, .222, .0272], n: 28 })
    const R = .0272, at = add(GATE_AT, [0, .001, 0])
    out.lacquer.join(ball(R, 40).place(p => add(at, p)))
    const face = aim(at, FACE), cap = r => Math.sqrt((R + .00022) ** 2 - r * r)
    out.ivory.join(lathe([[.0140, cap(.0140) - .0003], [.0137, cap(.0137)], [.0095, cap(.0095)], [.005, cap(.005)], [0, R + .00022]], 36).place(face))
    for (const [y, r] of [[.0040, .0030], [-.0036, .0039]]) {
      const path = circle(22, r).map(([x, h]) => [x * .92, y + h]).map(([x, h]) => [x, h, cap(Math.hypot(x, h)) + .0001])
      out.lacquer.join(tube(path, .00125, 7, true).place(face))
    }
  },
  // Siri de verdade (quase) dentro da resina, em cima da areia da praia.
  crab(out) {
    stick(out, .222)
    const put = turned(out, "chrome", [[.0065, -.004], [.0150, -.002], [.0195, .001], [.0205, .0045], [.0195, .0065]], { at: [0, .224, .0278], n: 36, lean: 14 })
    const dome = [[.0206, .0062], ...span(20, -38, 90).map(a => [.0242 * Math.cos(a * Math.PI / 180), .0240 + .0252 * Math.sin(a * Math.PI / 180)])]
    out.sand.join(lathe([[.0200, .0066], [.0216, .0088], [.0222, .0128], [.0150, .0150], [.0070, .0142], [0, .0152]], 30).place(([x, y, z]) => put([x, y, z + .0011 * Math.sin(x * 420) * Math.cos(y * 380)])))
    crab(out, ([x, y, z]) => { const [a, b, c] = turnX(-30)([x, y, z]); return put([a, b - .001, c + .0245]) }, .98)
    // Uma concha e as bolhas que o artesão não tirou.
    out.ivory.join(lathe([[.0036, 0], [.0030, .0016], [.0012, .0026], [0, .0028]], 9).place(([x, y, z]) => put([x + .0125, y - .0115, z + .0152])))
    for (const [x, y, z, r] of [[-.013, .006, .036, .0011], [.011, .010, .040, .0009], [.006, -.014, .034, .0013], [-.009, -.011, .030, .0008]]) out.ivory.join(ball(r, 8).place(p => put(add(p, [x, y, z]))))
    out.resin.join(lathe(dome, 44).place(put))
  },
  // Tarugo serrilhado e anodizado, baixo, com as marchas gravadas no alto.
  short(out) {
    stick(out, .158, .0075, "steel")
    const at = [0, .150, .0290], low = [[.0070, -.004], [.0125, -.002], [.0150, .002], [.0150, .008], [.0135, .0095]]
    const put = turned(out, "red", low, { at, lean: 10 })
    // Serrilha: o raio sobe e desce em losangos.
    const knurl = new Soup(), rows = span(26, .0095, .0420).map(z => range(72, i => {
      const a = i / 72 * TURN, u = (i / 72 * 24 + z * 340) % 1, v = ((i / 72 * 24 - z * 340) % 1 + 1) % 1
      const r = .0166 + .0008 * (Math.min(u, 1 - u) + Math.min(v, 1 - v)) * 1.6
      return [r * Math.cos(a), r * Math.sin(a), z]
    }))
    knurl.grid(rows, true); out.steel.join(knurl.place(put))
    out.red.join(lathe([[.0166, .0415], [.0184, .0425], [.0190, .0455], [.0190, .0545], [.0178, .0580]], 48).place(put))
    out.steel.join(lathe([[.0178, .0580], [.0165, .0592], [.0160, .0586]], 48).place(put))
    out.gloss.join(lathe([[.0161, .0587], [.008, .0592], [0, .0594]], 40).place(put))
    const up = ([x, y, z]) => put([x, y, .0594 - (x * x + y * y) * 2.4 + z])
    gate(out, "mark", up, .0150, .00045)
  },
  // Alavanca alta de câmbio de corrida com punho de revólver: nogueira, gatilho e parafusos.
  pistol(out) {
    out.satin.join(tube([[0, .050, 0], [0, .116, .0025], [0, .150, -.0100], [0, .205, -.0265], [0, .335, -.030]], t => .0078 + .0032 * smooth((t - .25) / .12) - .0016 * t, 16))
    for (const y of [.215, .245, .275]) out.steel.join(tube([[-.0122, y, -.0285], [.0122, y, -.0285]], .0040, 12))
    const spine = bend([[0, .322, -.040], [0, .357, -.022], [0, .354, .024], [0, .288, .062]], .028, 8), n = spine.length - 1
    const rows = spine.map((p, i) => {
      const t = i / n, along = unit(sub(spine[Math.min(i + 1, n)], spine[Math.max(i - 1, 0)])), up = [0, along[2], -along[1]]
      const grow = .0115 + .0070 * smooth((t - .30) / .40) + .0026 * smooth((t - .86) / .14), finger = t > .5 ? .0016 * Math.cos((t - .5) * 42) : 0
      return range(26, k => {
        const a = k / 26 * TURN, c = Math.cos(a), s = Math.sin(a), belly = s < 0 ? finger : 0
        return add(p, add([c * grow * .84, 0, 0], scale(up, s * (grow * 1.10 + belly))))
      })
    })
    const grip = new Soup(); grip.grid(rows, true); grip.fan(rows[0]); grip.fan([...rows[n]].reverse()); out.wood.join(grip)
    // Espinha de aço por cima, gatilho com guarda e os parafusos das talas.
    out.steel.join(tube(spine.slice(1, -1).map((p, i) => add(p, scale([0, unit(sub(spine[i + 2], spine[i]))[2], -unit(sub(spine[i + 2], spine[i]))[1]], .0115 + .0078 * smooth((i / n - .26) / .40)))), .0034, 8))
    out.steel.join(tube(bend([[0, .334, -.020], [0, .302, -.016], [0, .300, .016], [0, .330, .026]], .014, 6), .0020, 8))
    out.brass.join(tube(bend([[0, .334, -.001], [0, .320, .004], [0, .308, .000]], .01, 4), t => lerp(.0030, .0018, t), 8))
    for (const s of [-1, 1]) for (const [y, z, x] of [[.349, .012, .0140], [.314, .050, .0170]]) {
      out.brass.join(lathe([[.0038, 0], [.0036, .0012], [.0018, .0018], [0, .0018]], 14).place(([a, b, c]) => [s * (x + c), y + b, z + a]))
    }
    out.alert.join(lathe([[.0062, 0], [.0060, .0058], [.0040, .0074], [0, .0078]], 18).place(([x, y, z]) => [x, .3685 + z, -.012 - y]))
  },
  // Pera de madeira com virola de latão e as marchas num disco cromado.
  wood(out) {
    stick(out, .215, .0058)
    const at = [0, .208, .0262], body = [[.0098, .010], [.0112, .016], [.0160, .027], [.0218, .040], [.0240, .050], [.0232, .059], [.0195, .0665], [.0150, .0695]]
    const put = turned(out, "wood", body, { at, lean: 12 })
    for (const z of [.0262, .0300]) { const r = .0160 + (z - .027) * .44; out.inlay.join(tube(circle(44, r, z), .0008, 5, true).place(put)) }
    out.brass.join(lathe([[.0062, -.004], [.0108, -.002], [.0112, .003], [.0098, .0055], [.0106, .008], [.0100, .0108]], 32).place(put))
    out.chrome.join(lathe([[.0152, .0692], [.0152, .0712], [.0140, .0718], [0, .0722]], 40).place(put))
    gate(out, "lacquer", ([x, y, z]) => put([x, y, .0722 - (x * x + y * y) * 2 + z]), .0138, .00050)
  },
  // Bolinha de golfe, com as covinhas no lugar.
  golf(out) {
    stick(out, .240, .0058)
    turned(out, "chrome", [[.0060, -.004], [.0100, -.002], [.0104, .006], [.0078, .0080], [.0120, .0110], [.0128, .0135]], { at: [0, .226, .0274], n: 32 })
    const R = .0232, at = add(GATE_AT, [0, -.001, 0]), pits = range(150, i => { const y = 1 - (i + .5) / 75, r = Math.sqrt(1 - y * y), a = i * 2.39996; return [r * Math.cos(a), y, r * Math.sin(a)] })
    const soup = new Soup(), rows = span(44, -90, 90).map(lat => range(84, i => {
      const a = i / 84 * TURN, c = Math.cos(lat * Math.PI / 180), p = [c * Math.cos(a), Math.sin(lat * Math.PI / 180), c * Math.sin(a)]
      let best = -1
      for (const q of pits) best = Math.max(best, p[0] * q[0] + p[1] * q[1] + p[2] * q[2])
      const away = Math.acos(Math.min(1, best)) / .128
      return add(at, scale(p, R - .00085 * Math.max(0, 1 - away * away)))
    }))
    soup.grid(rows, true); out.ivory.join(soup)
  },
  // Caveira de osso velho, de cara para o motorista.
  skull(out) {
    stick(out, .232)
    turned(out, "steel", [[.0062, -.003], [.0125, -.001], [.0140, .004], [.0120, .009], [.0110, .012], [0, .0125]], { at: [0, .214, .0265], n: 36 })
    // Encara quem dirige, que senta à esquerda.
    const look = turnX(-22), [c, s] = [Math.cos(-.42), Math.sin(-.42)], put = ([x, y, z]) => { const [a, b, d] = look([x * .0110, y * .0110, z * .0110]); return add([0, .2585, .0300], [a * c + d * s, b, d * c - a * s]) }
    out.bone.join(skull().place(put))
    for (const s of [-1, 1]) {
      out.black.join(ball(.40, 14).place(p => put(add(p, [s * .60, .07, .98]))))
      out.alert.join(ball(.115, 10).place(p => put(add(p, [s * .59, .08, 1.36]))))
    }
  },
  // Gota de titânio queimado: do ouro ao azul, conforme a altura.
  titanium(out) {
    stick(out, .205, .0070, "steel")
    const body = [[.0072, -.006], [.0104, -.004], [.0108, .004], [.0098, .007], [.0102, .016], [.0132, .030], [.0178, .046], [.0206, .060], [.0202, .070], [.0172, .0785], [.0112, .0842], [.0050, .0862], [0, .0866]]
    const put = turned(out, "burnt", body, { at: [0, .192, .0250], n: 48, lean: 10 })
    for (const z of [.0095, .0125]) out.steel.join(tube(circle(40, .0101, z), .0007, 5, true).place(put))
  },
  // Couro costurado com chapinha de alumínio, de esportivo de concessionária.
  leather(out) {
    stick(out, .2, .0062)
    const at = [0, .196, .0250], tip = turnX(10), put = ([x, y, z]) => add(at, tip([x, z, -y]))
    const form = [[.0100, 0, .0105], [.0118, .006, .0120], [.0130, .020, .0140], [.0165, .038, .0190], [.0212, .052, .0240], [.0222, .062, .0250], [.0200, .0710, .0225], [.0150, .0760, .0165]]
    const skin = new Soup(), ring = ([rx, z, ry]) => range(36, i => { const a = i / 36 * TURN, c = Math.cos(a), s = Math.sin(a); return [Math.sign(c) * Math.abs(c) ** .86 * rx, Math.sign(s) * Math.abs(s) ** .86 * ry - .004 * smooth((z - .03) / .04), z] })
    skin.grid(form.map(ring), true); out.leather.join(skin.place(put))
    for (const s of [-1, 1]) out.red.join(dashed(form.slice(1).map(([rx, z, ry]) => [s * (rx * .80 + .0004), ry * .58 - .004 * smooth((z - .03) / .04) + .0006, z]), { r: .0007 }).place(put))
    out.satin.join(lathe([[.0085, -.006], [.0118, -.004], [.0122, .0015], [.0104, .0030]], 32).place(put))
    out.brushed.join(lathe([[.0152, .0752], [.0150, .0774], [.0138, .0782], [0, .0786]], 40).place(([x, y, z]) => put([x, y * 1.08 - .004, z])))
    gate(out, "gloss", ([x, y, z]) => put([x, y * 1.06 - .004, .0786 - (x * x + y * y) * 1.6 + z]), .0140, .0005)
  },
  // Torneira de chope: cabo alto, colarinho dourado e a espuma no alto.
  tap(out) {
    stick(out, .165, .0075)
    const at = [0, .152, .0270]
    const put = turned(out, "lacquer", [[.0112, .020], [.0135, .034], [.0172, .066], [.0198, .100], [.0205, .122], [.0190, .1290]], { at, lean: 6, n: 44 })
    out.brass.join(lathe([[.0080, -.004], [.0150, -.001], [.0158, .004], [.0120, .008], [.0108, .0120], [.0140, .0150], [.0140, .0185], [.0112, .0210]], 40).place(put))
    out.brass.join(lathe([[.0192, .1280], [.0216, .1300], [.0220, .1345], [.0200, .1375]], 44).place(put))
    out.cream.join(ball(1, 26).place(([x, y, z]) => put([x * .0206, y * .0206, .1385 + Math.max(z, -.1) * .0150 + .0012 * Math.sin(x * 9) * Math.cos(y * 8)])))
    for (const [x, y, z, r] of [[.010, .006, .1455, .0080], [-.009, .008, .1460, .0076], [-.003, -.010, .1455, .0082], [.013, -.008, .1415, .0060]]) out.cream.join(ball(r, 14).place(p => put(add(p, [x, y, z]))))
    // Escudo com a estrela, virado para o motorista.
    const face = ([x, y, z]) => { const h = .088 + y; const r = lerp(.0172, .0198, (h - .066) / .034); return put([x, -Math.sqrt(Math.max(r * r - x * x, 0)) - z, h]) }
    out.brass.join(tube(circle(36, 1).map(([a, b]) => face([a * .0122, b * .0175, .0004])), .0011, 6, true))
    out.red.join(new Soup().join((() => { const s = new Soup(); s.grid(span(8, .02, 1).map(k => circle(36, k).map(([a, b]) => face([a * .0118, b * .0170, .0003]))), true); return s })()))
    const star = range(10, i => { const a = i / 10 * TURN + Math.PI / 2, r = i % 2 ? .0032 : .0080; return face([r * Math.cos(a), r * Math.sin(a), .0009]) })
    const middle = face([0, 0, .0014]); star.forEach((p, i) => out.mark.tri(middle, p, star[(i + 1) % 10]))
  },
}

// A de fábrica: bola de baquelite gasta, com as marchas em branco no alto.
function factory(out) {
  stick(out, .236)
  turned(out, "chrome", [[.0062, -.004], [.0102, -.002], [.0106, .004], [.0092, .0080]], { at: [0, .222, .0272], n: 24 })
  const R = .0238, at = [0, .2535, .0305], face = aim(at, FACE)
  out.gloss.join(ball(R, 32).place(p => add(at, p)))
  gate(out, "mark", ([x, y, z]) => face([x, y, Math.sqrt(Math.max(R * R - x * x - y * y, 0)) + z + .0001]), .0160, .0005)
}

/* ---------- coifa ---------- */
// Couro franzido, da moldura no console até o pescoço da haste. Fica num nó próprio, que o
// jogo entorta junto com a alavanca sem tirar a base do lugar.
const BOOT = { wide: .052, long: .062, high: .112 }
function gaiter(out) {
  const { wide, long, high } = BOOT, soup = new Soup(), sides = 72
  const row = t => range(sides, i => {
    const a = i / sides * TURN, c = Math.cos(a), s = Math.sin(a), square = lerp(5, 2, smooth(t * 1.6)), k = (Math.abs(c) ** square + Math.abs(s) ** square) ** (-1 / square)
    const in_ = lerp(1, .17, t ** .62), fold = .0042 * Math.sin(a * 11 + 1.3 * Math.sin(a * 3)) * Math.sin(Math.PI * Math.min(t * 1.25, 1)) ** .8
    const sag = .004 * Math.sin(t * Math.PI * 3) * (1 - t)
    return [c * k * (wide * in_ + sag) + c * fold, .004 + t * (high - .004), s * k * (long * in_ + sag) + s * fold]
  })
  soup.grid(span(18, 0, 1).map(row), true)
  out.leather.join(soup)
  out.chrome.join(lathe([[.0100, high - .008], [.0118, high - .005], [.0118, high + .002], [.0096, high + .004]], 26).place(([x, y, z]) => [x, z, -y + .0025]))
  for (const t of [0, Math.PI / 2, Math.PI, Math.PI * 1.5]) {
    const i = Math.round((t / TURN + .125) * sides) % sides
    out.stitch.join(dashed(span(14, .03, .86).map(k => { const p = row(k)[i]; return [p[0] * 1.012, p[1] + .0008, p[2] * 1.012] }), { long: .0046, step: .0076, r: .0006 }))
  }
}
// A moldura da coifa no console, que não se mexe.
function collar(out, gear, key = "gloss") {
  const { wide, long } = BOOT, ring = (grow, y) => range(48, i => {
    const a = i / 48 * TURN, c = Math.cos(a), s = Math.sin(a), k = (Math.abs(c) ** 5 + Math.abs(s) ** 5) ** (-1 / 5)
    return add(gear, [c * k * (wide + grow), y, s * k * (long + grow)])
  })
  out[key].grid([ring(.010, .006), ring(.0095, .0125), ring(.006, .0150), ring(.0015, .0142), ring(-.001, .008)], true)
}

module.exports = { LEVERS, factory, gaiter, collar }
