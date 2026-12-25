// Medidas do Folga Gole para as peças da oficina (ver HATCH em hatch-v3/kit.cjs).
const { lerp } = require("../hatch-v3/shapes.cjs")
const { car } = require("./gole.cjs")

const { front, rear } = car.wheels
const metal = ["pintura", "saia", "preto"]
module.exports = {
  axles: [front.z, rear.z], hub: front.r, arch: .340, raise: () => 0,
  cover: ["pintura"], metal: [...metal, "caixaRoda"],
  front: { straight: .665, turn: .14, back: -1.77, limit: 1.150, floor: .335, heights: [.36, .40, .44, .48, .52], y: y => lerp(.165, .570, (y - .118) / .382), dz: .150 },
  rear: { straight: .665, turn: .13, back: 1.73, limit: 1.090, floor: .335, heights: [.36, .40, .44, .48, .52], y: y => lerp(.175, .570, (y - .118) / .382), dz: -.010 },
  side: { half: .826, dx: -.018, dy: .025, materials: metal, low: { front: -.040, rear: -.040, door: .040 }, even: true, box: [[-.43, -.13], [-.43, .20], [-.29, .395], [.29, .395], [.43, .20], [.43, -.13]] },
  hood: [[0, -1.868], [.44, -1.862], [.505, -1.83], [.512, -1.50], [.512, -.93], [.49, -.905], [.25, -.925], [0, -.930]],
  edge: { dz: -.335, dy: 0, wide: .84 }, lid: { dz: -.030, dy: 0, wide: 1 },
  tall: { dz: -.33, dy: -.06, wide: .92 }, roof: { dz: -.18, dy: 0, wide: .98 },
}
