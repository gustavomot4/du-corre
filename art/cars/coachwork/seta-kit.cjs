// Medidas do Rolê Seta para as peças da oficina (ver HATCH em hatch-v3/kit.cjs).
const { lerp } = require("../hatch-v3/shapes.cjs")
const { car } = require("./seta.cjs")
const { boot } = require("./proprias.cjs")

const { front, rear } = car.wheels
module.exports = {
  axles: [front.z, rear.z], hub: front.r, arch: .335, raise: () => 0,
  cover: ["pintura"], metal: ["pintura", "caixaRoda"],
  // A placa da frente fica acima do para-choque novo; a de trás, também.
  front: { straight: .45, turn: .36, back: -1.62, limit: 1.065, tuck: .10, heights: [.27, .30, .34, .38, .42], y: y => lerp(.128, .528, (y - .118) / .382) },
  rear: { straight: .45, turn: .30, back: 1.60, limit: .965, tuck: .06, heights: [.33, .36, .39], y: y => lerp(.150, .405, (y - .118) / .382), open: .52, rise: .300 },
  side: { foot: .304, materials: ["pintura"], low: { front: .042, rear: -.055, door: .042 }, even: true, box: [[-.415, -.13], [-.415, .27], [-.31, .405], [.31, .405], [.415, .27], [.415, -.13]] },
  // O rabo de pato para antes da lanterna.
  lid: { half: .47 },
  hood: [[0, -1.900], [.30, -1.885], [.42, -1.80], [.50, -1.60], [.57, -1.30], [.615, -1.02], [.630, -.872], [.45, -.885], [0, -.915]],
  tall: { dz: -.33, dy: -.01, wide: .90 }, roof: { dz: -.17, dy: 0, wide: .94 },
  own: {
    trunk_boot: (out, tools) => boot(out, tools),
  },
}
