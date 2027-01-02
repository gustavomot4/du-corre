// Como as peças da oficina se encaixam no Rolê De Vinte. Ver a função build em
// art/cars/hatch-v3/kit.cjs. Carro alto e de caçamba: as peças de baixo descem da lataria
// até bem longe do chão, e as de trás moram na tampa.
const { lerp, add, unit, span, Soup, lathe } = require("../hatch-v3/shapes.cjs")
const kit = require("../hatch-v3/kit.cjs")
const { rollbar } = require("../hatch-v3/wings.cjs")
const { wall, sidestep } = require("./proprias.cjs")
const { car, side, mouth, BED, RAIL } = require("./devinte.cjs")
const { solid, airfoil } = kit

const { front, rear } = car.wheels
const metal = ["pintura", "plastico", "plasticoEscuro", "preto"]
// A biblioteca procura a beira dos para-choques até 44 cm do chão e a da soleira até 34.
// Aqui elas estão a 47 e a 45: as peças são desenhadas com o carro mais baixo e sobem depois
// (`lift`, em kit.cjs).
const LIFT = .130
const both = soup => { const other = new Soup(); for (const [a, b, c] of soup.triangles) other.tri(...[a, c, b].map(([x, y, z]) => [-x, y, z])); return other.join(soup) }

/* ---------- abas ---------- */
// A boca da roda é quase quadrada: a aba da biblioteca é um anel. O perfil [quanto se afasta
// da boca, quanto sai da lata] corre pelo contorno, da soleira até o para-choque na frente e
// até o pé da caçamba atrás.
const TRACKS = [mouth(0, .470, .676), mouth(1, .545, .470)].map((path, i) => path.map((p, k) => {
  const a = path[Math.max(k - 1, 0)], b = path[Math.min(k + 1, path.length - 1)], n = unit([b[1] - a[1], a[0] - b[0], 0])
  const out = n[0] * (p[0] - [front.z, rear.z][i]) + n[1] * (p[1] - front.r) > 0 ? 1 : -1
  return { p, n: [n[0] * out, n[1] * out] }
}))
// Os vincos da lateral passam por baixo: vale a chapa mais saltada por perto.
const skinAt = ([z, y]) => Math.max(...[-.03, 0, .03].map(d => side([[z, y + d]])[0][0]))
const edge = ({ p, n }, d, o) => { const at = [p[0] + n[0] * d, p[1] + n[1] * d]; return [(o < 0 ? side([at])[0][0] : skinAt(at)) + o, at[1], at[0]] }
const flare = section => both(TRACKS.reduce((soup, track) => soup.join(solid(track.map(t => section.map(([d, o]) => edge(t, d, o))))), new Soup()))
const rubber = out => out.preto.join(flare([[-.006, -.035], [-.008, .018], [-.001, .038], [.018, .044], [.044, .032], [.066, .010], [.070, -.006], [.006, -.006], [.004, -.035]]))
function bolted(out) {
  out.pintura.join(flare([[-.006, -.035], [-.009, .036], [.002, .055], [.030, .058], [.054, .045], [.070, .016], [.106, .011], [.112, .005], [.113, -.006], [.006, -.006], [.004, -.035]]))
  const head = () => lathe([[.0095, -.004], [.0095, .003], [.0066, .0066], [0, .0070]], 10), bolts = new Soup()
  for (const track of TRACKS) {
    let sum = 0
    const far = track.map((t, i) => sum += i ? Math.hypot(t.p[0] - track[i - 1].p[0], t.p[1] - track[i - 1].p[1]) : 0)
    for (const s of span(Math.round(sum / .14), .03, sum - .03)) {
      const at = edge(track[far.findIndex(d => d >= s)], .089, .0125)
      bolts.join(head().place(([x, y, z]) => add(at, [z, y, -x])))
    }
  }
  out.cromado.join(both(bolts))
}

/* ---------- medidas ---------- */
// O varal vai em pé na caçamba, com a asa e os estais no assoalho dela.
const fit = {
  lift: LIFT,
  // O que não faz sentido numa picape a diesel desta altura. Sai da vitrine em `without` e `body`.
  skip: /^(front_race|rear_diffuser|hood_blower|flares_box|skirts_blade|wing_(ducktail|street|hatch|gt|bubble|twin|pedestal|box|kick|drag))$/,
  axles: [front.z, rear.z], hub: front.r - LIFT, arch: .500, raise: () => 0,
  cover: ["pintura"], metal: [...metal, "caixaRoda"], bar: ["pintura", "plasticoEscuro"],
  front: { straight: .880, turn: .11, back: -1.960, limit: 1.070, tuck: .10, heights: [.37, .41, .45, .49], y: y => lerp(.300, .640, (y - .118) / .382) - LIFT },
  rear: { straight: .900, turn: .09, back: 2.440, limit: 1.140, tuck: .08, heights: [.39, .43, .47, .51], y: y => lerp(.320, .670, (y - .118) / .382) - LIFT, open: .68, plain: true, rise: .478 - LIFT, plate: [[0, .540], [.226, .540], [.226, .322], [0, .322]] },
  side: { foot: .500 - LIFT, ends: [-.957, .957], materials: metal, low: { front: -.030, rear: -.030, door: -.020 }, even: true, box: [[-.60, -.02], [-.60, .30], [-.42, .560], [.42, .560], [.60, .30], [.60, -.02]] },
  hood: [[0, -2.040], [.50, -2.030], [.565, -2.00], [.560, -1.55], [.555, -1.04], [.53, -1.010], [.25, -1.005], [0, -1.005]],
  lid: { from: RAIL - LIFT - .20 },
  tall: { dz: 1.060, dy: .330 - LIFT, wide: 1.20, top: () => BED.floor + .002 - LIFT }, roof: { dz: -.42, dy: .43, wide: .95 }, rack: { dz: -.34, dy: .43, wide: 1.05, long: .60 },
  own: {
    flares_rubber: rubber, "flares_bolt-on": bolted,
    // O estepe anda em pé do lado esquerdo, logo atrás da cabine: o paredão vem depois dele.
    trunk_wall: out => wall(out, { floor: BED.floor + .006, inner: BED.deep - .020, half: .800, front: 1.440, step: 1.030, back: 1.900, top: 1.860 }),
    wing_rollbar: out => rollbar({ solid, airfoil })(out, { floor: BED.floor + .006, half: .760, front: .640, high: 1.900 }),
    skirts_step: out => sidestep(out, { x: 1.000, y: .425, from: front.z + .60, to: rear.z - .60, inside: .840, under: .452 }),
  },
}
module.exports = fit
