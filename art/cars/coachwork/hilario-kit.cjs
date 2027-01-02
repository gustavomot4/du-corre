// Medidas do Toca Hilário para as peças da oficina (ver HATCH em hatch-v3/kit.cjs). Carro
// alto: as peças de baixo param a mais de 30 cm do chão, as saias vestem o estribo de
// fábrica, e o que iria na tampa do porta-malas vai em pé na tampa da caçamba.
const { lerp } = require("../hatch-v3/shapes.cjs")
const { car, back, stern, BED, TOP, STEP, ARCH } = require("./hilario.cjs")
const { wall, cover } = require("./proprias.cjs")
const kit = require("../hatch-v3/kit.cjs")
const { rollbar } = require("../hatch-v3/wings.cjs")

const { front, rear } = car.wheels
const metal = ["pintura", "plasticoEscuro", "friso", "aluminio"]
const CAP = TOP + .017
const gate = (x, z) => z > 2.40 ? CAP : BED.floor + .010
const FIT = {
  // `hub` é o meio da boca da caixa de roda, seis centímetros acima do cubo.
  axles: [front.z, rear.z], hub: .446, arch: ARCH, raise: () => 0,
  cover: ["pintura"], metal: [...metal, "caixaRoda"], bar: metal,
  front: { straight: .580, turn: .30, back: -2.130, limit: 1.140, tuck: .12, heights: [.50, .58, .66, .74], y: y => lerp(.375, .822, (y - .118) / .382) },
  rear: {
    straight: .660, turn: .19, back: 2.500, limit: .990, tuck: .12, heights: [.50, .56, .62, .68], y: y => lerp(.392, .722, (y - .118) / .382), open: .58, rise: .446,
    plate: [[0, .480], [.318, .480], [.300, .240], [0, .240]],
  },
  side: {
    foot: STEP.high - .006, materials: metal, low: { front: .010, rear: -.066, door: -.045 }, even: true,
    box: [[-.545, -.03], [-.545, .175], [-.415, .405], [-.235, .535], [.235, .535], [.415, .405], [.545, .175], [.545, -.03]],
  },
  hood: [[0, -2.245], [.42, -2.215], [.52, -2.150], [.555, -1.90], [.590, -1.50], [.600, -1.16], [.56, -1.125], [.30, -1.165], [0, -1.175]],
  tall: { dz: 1.150, dy: .200, wide: 1.06, top: gate },
  // A maçaneta abre um buraco na tampa: a busca da borda começa acima dele. O beiço de
  // borracha sobe para a beirada da caçamba e deixa a luz de freio à mostra.
  lid: { from: 1.200, half: .660, lift: .027 }, rim: { half: .46 }, roof: { dz: -.100, dy: .420, wide: .96 }, rack: { dz: -.060, dy: .420, wide: .98, long: .86 },
  // Ficam de fora o difusor e a asa de arrancada, sem função num carro tão alto, o compressor
  // de motor a gasolina e as asas de hatch e de sedã, que a loja não oferece para picape.
  skip: /^(rear_diffuser|hood_blower|wing_(box|bubble|drag|ducktail|hatch|kick|pedestal|street|twin))$/,
  own: {
    // O paredão vai no fundo, atrás do santantônio: os dois podem andar juntos.
    trunk_wall: out => wall(out, { floor: BED.floor + .010, inner: BED.deep - .025, half: .735, front: 1.925, step: 1.190, back: 2.395, top: 1.930 }),
    trunk_cover: out => cover(out, { half: BED.half - .004, front: BED.front + .010, back: x => back(TOP) - stern(Math.abs(x)) - .020, edge: () => CAP + .004 }),
    wing_rollbar: out => rollbar(kit)(out, { floor: BED.floor + .010, half: .530, front: 1.190, high: 1.850 }),
  },
}

module.exports = FIT
