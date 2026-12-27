// Medidas do Xodó Único para as peças da oficina (ver HATCH em hatch-v3/kit.cjs).
const { lerp } = require("../hatch-v3/shapes.cjs")
const { car } = require("./unico.cjs")

const { front, rear } = car.wheels
const metal = ["pintura", "plasticoEscuro"]
module.exports = {
  axles: [front.z, rear.z], hub: front.r, arch: .345, raise: () => 0,
  cover: ["pintura"], metal: [...metal, "caixaRoda"], bar: metal,
  front: { straight: .620, turn: .13, back: -1.74, limit: 1.110, tuck: .17, heights: [.36, .40, .44, .48, .52, .558], y: y => lerp(.160, .570, (y - .118) / .382) },
  rear: { straight: .640, turn: .13, back: 1.60, limit: 1.015, tuck: .15, heights: [.36, .40, .44, .48, .52, .558], y: y => lerp(.170, .570, (y - .118) / .382), open: .60 },
  side: { foot: .345, materials: [...metal, "preto"], low: { front: -.050, rear: -.050, door: .026 }, even: true, box: [[-.43, -.13], [-.43, .20], [-.30, .395], [.30, .395], [.43, .20], [.43, -.13]] },
  hood: [[0, -1.790], [.40, -1.782], [.447, -1.76], [.468, -1.55], [.512, -1.10], [.520, -.945], [.40, -.945], [.2, -.970], [0, -.980]],
  tall: { dz: -.36, dy: -.01, wide: .92 }, roof: { dz: -.17, dy: 0, wide: .90 },
}
