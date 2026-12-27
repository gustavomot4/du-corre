// Medidas do Folga Gole Bolota para as peças da oficina (ver HATCH em hatch-v3/kit.cjs).
const { lerp } = require("../hatch-v3/shapes.cjs")
const { car } = require("./bolota.cjs")

const { front, rear } = car.wheels
const metal = ["pintura", "plasticoEscuro", "preto"]
module.exports = {
  axles: [front.z, rear.z], hub: front.r, arch: .352, raise: () => 0,
  cover: ["pintura"], metal: [...metal, "caixaRoda"], bar: ["pintura", "plasticoEscuro"],
  front: { straight: .600, turn: .17, back: -1.70, limit: 1.075, tuck: .16, heights: [.34, .38, .42, .46, .50, .54], y: y => lerp(.150, .550, (y - .118) / .382) },
  rear: { straight: .620, turn: .15, back: 1.58, limit: .950, tuck: .15, heights: [.36, .40, .44, .48, .52, .56], y: y => lerp(.150, .550, (y - .118) / .382), open: .60 },
  side: { foot: .318, materials: metal, low: { front: -.120, rear: -.240, door: .026 }, even: true, box: [[-.43, -.13], [-.43, .20], [-.30, .395], [.30, .395], [.43, .20], [.43, -.13]] },
  hood: [[0, -1.955], [.33, -1.935], [.44, -1.86], [.50, -1.62], [.585, -1.30], [.640, -1.03], [.55, -.955], [.25, -.985], [0, -.990]],
  tall: { dz: -.46, dy: -.01, wide: .96 }, roof: { dz: -.23, dy: 0, wide: .98 },
}
