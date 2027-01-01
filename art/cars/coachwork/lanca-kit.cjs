// Medidas do Treta Lança para as peças da oficina (ver HATCH em hatch-v3/kit.cjs).
const { lerp } = require("../hatch-v3/shapes.cjs")
const { car, above, lines } = require("./lanca.cjs")

const { front, rear } = car.wheels
const metal = ["pintura", "plasticoEscuro", "preto"]
// Até aqui é vidro: o pé da frente do varal encosta nele, e não na lataria.
const GLASS_END = lines.aftFoot[lines.aftFoot.length - 1][2] + .02
module.exports = {
  axles: [front.z, rear.z], hub: front.r, arch: .381, raise: () => 0,
  cover: ["pintura"], metal: [...metal, "caixaRoda"], bar: ["pintura", "plasticoEscuro"],
  front: { straight: .560, turn: .18, back: -1.92, limit: 1.078, tuck: .18, heights: [.30, .36, .42, .48, .54, .60], y: y => lerp(.165, .570, (y - .118) / .382) },
  rear: { straight: .580, turn: .16, back: 2.02, limit: 1.165, tuck: .16, heights: [.38, .42, .46, .50, .54, .60], y: y => lerp(.165, .570, (y - .118) / .382), open: .60, rise: .270 },
  // O avental cola na ponta de baixo do difusor.
  valance: { straight: .62, turn: .14, back: 2.00, limit: 1.150, tuck: .06, heights: [.26, .29, .32] },
  side: { foot: .300, materials: metal, low: { front: -.060, rear: -.050, door: -.010 }, even: true, box: [[-.45, -.13], [-.45, .15], [-.27, .400], [.27, .400], [.45, .15], [.45, -.13]] },
  // O capô abre da boca até o pé do para-brisa, e a beirada da frente desce até o farol.
  hood: [[0, -2.095], [.26, -2.075], [.38, -2.020], [.50, -1.925], [.640, -1.800], [.700, -1.700], [.722, -1.500], [.736, -1.300], [.730, -1.120], [.60, -1.185], [.40, -1.232], [.20, -1.258], [0, -1.266]],
  lid: { half: .545, from: .735 }, deck: { from: 1.870, least: .7, half: .560 },
  tall: { dz: .560, dy: -.250, wide: .96, top: (x, z) => above([[Math.abs(x), z], [Math.abs(x) + 1e-4, z]], 1)[0][1] + (z < GLASS_END ? .020 : 0) },
  roof: { dz: -.02, dy: 0, wide: .94 },
}
