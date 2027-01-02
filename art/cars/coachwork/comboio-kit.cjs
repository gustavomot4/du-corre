// Medidas do Folga Comboio para as peças da oficina (ver HATCH em hatch-v3/kit.cjs), as
// saias, as abas, o quebra-mato e o avental desenhados nele e a lista do que não serve numa perua.
const { lerp, smooth, add, scale, unit, span, roundedBox, lathe, tube, bend, Soup } = require("../hatch-v3/shapes.cjs")
const kit = require("../hatch-v3/kit.cjs")
const { hull, car, front: nose, flank, LOW, MOUTHS } = require("./comboio.cjs")
const { solid, lamp } = kit

const { front, rear } = car.wheels
const metal = ["pintura", "plasticoEscuro", "preto"]
const both = soup => { const other = new Soup(); for (const [a, b, c] of soup.triangles) other.tri(...[a, c, b].map(([x, y, z]) => [-x, y, z])); return other.join(soup) }

/* ---------- abas ---------- */
// A boca da frente é redonda e a de trás é reta em cima, com a roda meio escondida: a aba
// da biblioteca, um anel em volta do cubo, só serviria na primeira. Aqui o perfil [quanto se
// afasta da boca, quanto sai da lata] corre pelo contorno de cada uma. Atrás ela para em cima
// da ponta do para-choque.
const TRACKS = [MOUTHS[0], MOUTHS[1].filter(([z, y]) => z < 1.5 || y > .500)].map((path, i) => path.map((p, k) => {
  const a = path[Math.max(k - 1, 0)], b = path[Math.min(k + 1, path.length - 1)], n = unit([b[1] - a[1], a[0] - b[0], 0])
  const out = n[0] * (p[0] - [front.z, rear.z][i]) + n[1] * (p[1] - .36) > 0 ? 1 : -1
  return { p, n: [n[0] * out, n[1] * out] }
}))
const edge = ({ p, n }, d, o) => { const z = p[0] + n[0] * d, y = p[1] + n[1] * d; return [flank(Math.max(y, LOW + .004), z) + o, y, z] }
const flare = section => both(TRACKS.reduce((soup, track) => soup.join(solid(track.map(t => section.map(([d, o]) => edge(t, d, o))))), new Soup()))
const rubber = out => out.preto.join(flare([[-.006, -.035], [-.008, .016], [-.001, .029], [.016, .033], [.034, .023], [.049, .007], [.052, -.006], [.006, -.006], [.004, -.035]]))
const bolted = out => {
  out.pintura.join(flare([[-.006, -.035], [-.009, .030], [.002, .045], [.026, .048], [.046, .037], [.060, .013], [.092, .010], [.097, .005], [.098, -.006], [.006, -.006], [.004, -.035]]))
  const head = () => lathe([[.0085, -.004], [.0085, .003], [.006, .0062], [0, .0066]], 10), bolts = new Soup()
  for (const track of TRACKS) {
    const far = track.map((t, i) => i ? Math.hypot(t.p[0] - track[i - 1].p[0], t.p[1] - track[i - 1].p[1]) : 0).map((s => d => s += d)(0)), n = Math.round(far[far.length - 1] / .125)
    for (const s of span(n, .03, far[far.length - 1] - .03)) {
      const at = edge(track[far.findIndex(d => d >= s)], .077, .0085)
      bolts.join(head().place(([x, y, z]) => add(at, [z, y, -x])))
    }
  }
  out.cromado.join(both(bolts))
}

/* ---------- saias ---------- */
// A biblioteca procura a beira da soleira até 34 cm do chão, e a do Comboio está a 39. Aqui o
// perfil [quanto sai da lata, altura] corre de uma boca de roda à outra, fechado em volta.
const ENDS = [-.852, .724]
const skirt = (section, [from, to] = ENDS, n = 46) => solid(span(n, from, to).map(z => section(z).map(([o, y]) => [flank(Math.max(y, LOW + .004), z) + o, y, z])))
const shade = (z, k) => k * (smooth((z - .15) / .5) + .5 * smooth((-z - .45) / .3))
const SKIRTS = {
  street: out => out.pintura.join(both(skirt(() => [[-.004, .426], [.004, .424], [.011, .390], [.020, .350], [.032, .300], [.035, .284], [.029, .274], [-.030, .274], [-.034, .380], [-.006, .400]]))),
  sport(out) {
    const swell = z => shade(z, .016), face = z => [[.010, .398], [.016, .378], [.020, .352], [.044 + swell(z), .300], [.054 + swell(z), .262]]
    out.pintura.join(both(skirt(z => [[-.004, .430], [.004, .428], ...face(z), [.050 + swell(z), .248], [-.030, .248], [-.034, .380], [-.006, .400]])))
    out.preto.join(both(skirt(z => [[-.028, .250], [.056 + swell(z), .250], [.072 + swell(z), .242], [.072 + swell(z), .234], [-.028, .234]], [ENDS[0] + .012, ENDS[1] - .012])))
    // Entrada de ar falsa antes da roda de trás, na parte que mais salta.
    const at = (z, t) => { const [a, b] = [face(z)[2], face(z)[3]]; return [flank(LOW + .004, z) + lerp(a[0], b[0], t), lerp(a[1], b[1], t), z] }
    const hole = [[.420, .12], [.640, .12], [.668, .88], [.470, .88]]
    out.tela.join(both(solid([-.004, .0022].map(d => hole.map(([z, t]) => add(at(z, t), [d, d * .5, 0]))))))
    out.pintura.join(both(tube([...hole, hole[0]].flatMap(([z, t], i, all) => i ? span(6, 0, 1).slice(1).map(k => at(lerp(all[i - 1][0], z, k), lerp(all[i - 1][1], t, k))) : []), .0045, 8, true)))
  },
  // A lâmina fica abaixo de 31 cm, até onde o jogo procura a saia para pôr o escape de lado.
  blade(out) {
    const swell = z => .018 * smooth((z + .84) / 1.4), last = ENDS[1] - .014, x = flank(LOW + .004, last) + .070 + swell(last)
    out.preto.join(both(skirt(() => [[-.004, .426], [.004, .424], [.010, .385], [.015, .305], [.011, .298], [-.030, .298], [-.034, .384], [-.006, .400]])))
    out.carbono.join(both(skirt(z => [[-.050, .303], [.078 + swell(z), .301], [.088 + swell(z), .295], [.078 + swell(z), .289], [-.050, .289]], [ENDS[0] + .014, last])))
    out.carbono.join(both(solid([-.0035, .0035].map(d => [[last - .24, .294], [last - .13, .368], [last - .09, .398], [last - .01, .416], [last - .004, .384], [last, .294]].map(([z, y]) => [x + d, y, z])))))
    for (const z of span(3, ENDS[0] + .18, ENDS[1] - .36)) out.aluminio.join(both(tube([[flank(.40, z) + .006, .385, z], [flank(.40, z) + .066 + swell(z), .296, z]], .0045, 8)))
  },
}

/* ---------- quebra-mato ---------- */
// O da biblioteca encosta no nariz, e aqui o para-choque fica na frente dele. Este passa
// por fora da lâmina, com uma travessa embaixo da grade e um arco em volta de cada farol.
function bullbar(out) {
  const r = .021, z = (x, y, off = .085) => Math.min(nose(Math.abs(x), y) - off, y < .62 ? -2.352 + .30 * Math.max(Math.abs(x) - .42, 0) : 9)
  const put = points => points.map(([x, y, off]) => [x, y, z(x, y, off)])
  out.friso.join(tube(bend(put([[-.39, .368], [-.37, .62, .13], [-.35, .935], [.35, .935], [.37, .62, .13], [.39, .368]]), .09, 8), r, 14))
  out.friso.join(tube(put([[-.385, .385], [.385, .385]]), r * .8, 12))
  out.friso.join(tube(span(12, -.366, .366).map(x => [x, .665, z(.366, .665, .112)]), r * .8, 12))
  for (const s of [-1, 1]) {
    out.friso.join(tube(bend(put([[s * .352, .915], [s * .56, .940], [s * .700, .900], [s * .712, .700], [s * .60, .645, .10], [s * .366, .645, .115]]), .075, 7), r * .76, 12))
    // Braço chapado que atravessa a lâmina até a longarina, e a mão que segura a ponta do arco.
    const into = nose(.385, .455) + .030, from = z(.385, .455) - .004
    out.preto.join(roundedBox([.030, .070, into - from], .006, 2).place(p => add(p, [s * .386, .455, (into + from) / 2])))
    const tip = put([[s * .707, .790]])[0]
    out.friso.join(tube([tip, [s * .690, .775, nose(.690, .775) + .020]], r * .55, 10))
    lamp(out, [s * .175, .765, z(.175, .765, .105)], .078, .070)
    out.preto.join(roundedBox([.016, .090, .020], .004, 1).place(p => add(p, [s * .175, .705, z(.175, .765, .105) + .045])))
  }
}

/* ---------- avental de trás ---------- */
// O da biblioteca é do tamanho do para-choque e some debaixo da lâmina preta. Este desce da
// barra da lata em cada canto, do lado do silencioso até a boca da roda.
function apron(out) {
  const C = [.560, 1.722]
  const rows = span(40, 0, Math.PI / 2).map(a => {
    const d = [Math.sin(a), 0, Math.cos(a)], p = hull.hit([C[0] + d[0], .425, C[1] + d[2]], scale(d, -1), 1)
    const n = hull.normal(p), flat = unit([n[0], 0, n[2]]), k = smooth(a / .55), low = lerp(.372, .292, k)
    return [[.0010, .430], [.0045, .424], [.008, .398], [.014 + .006 * k, lerp(.398, low, .6)], [.012 + .006 * k, low + .006], [.006 + .006 * k, low], [-.008, low + .002], [-.010, .380], [-.008, .424]].map(([o, y]) => add([p[0], y, p[2]], scale(flat, o)))
  })
  out.pintura.join(both(solid(rows)))
}

/* ---------- medidas ---------- */
const fit = {
  // Capô não há, e o motor é atrás. As asas de tampa não têm onde nascer: o vidro ocupa a
  // porta de trás até em cima. O resto a vitrine não vende para este carro (`without` e `body`).
  skip: /^(hood_|front_race|rear_diffuser|flares_box|wing_(ducktail|rubber|box|kick|pedestal|drag))/,
  // A boca de trás é mais comprida que a da frente, e a biblioteca tem um raio só: o centro
  // dela anda para trás, e o para-choque acaba onde a boca começa.
  axles: [front.z, 1.290], hub: front.r, arch: .385, raise: () => 0,
  cover: ["pintura"], metal: [...metal, "caixaRoda"], bar: ["pintura", "plasticoEscuro"],
  // Os para-choques trocados vestem a saia do nariz e a da traseira, sem a lâmina de fábrica.
  front: { straight: .550, turn: .28, back: -1.845, limit: 1.150, tuck: .16, heights: [.42, .46, .50, .54], y: y => lerp(.205, .580, (y - .118) / .382) },
  rear: { straight: .550, turn: .28, back: 1.700, limit: .985, tuck: .14, heights: [.42, .46, .50], y: y => lerp(.215, .505, (y - .118) / .382), open: .62 },
  side: { foot: .425, materials: metal, low: { front: -.050, rear: -.060, door: -.020 }, box: [[-.45, -.13], [-.45, .20], [-.30, .410], [.30, .410], [.45, .20], [.45, -.13]] },
  // Só para a biblioteca ter de onde medir: o Comboio não tem capô.
  hood: [[0, -1.70], [.40, -1.66], [.50, -1.50], [.50, -1.20], [.50, -1.00], [.40, -.96], [0, -.95]],
  lid: { from: .950, half: .455 },
  tall: { dz: .360, dy: .470, wide: 1 }, roof: { dz: -1.600, dy: 0, wide: 1.10 }, rack: { dz: -.960, dy: 0, wide: 1.16, long: 1.90 },
  own: { ...Object.fromEntries(Object.entries(SKIRTS).map(([style, fill]) => ["skirts_" + style, fill])), front_bullbar: bullbar, rear_apron: apron, flares_rubber: rubber, "flares_bolt-on": bolted },
}

module.exports = fit
