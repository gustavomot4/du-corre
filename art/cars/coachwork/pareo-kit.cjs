// Medidas do Xodó Páreo para as peças da oficina (ver HATCH em hatch-v3/kit.cjs).
const { lerp } = require("../hatch-v3/shapes.cjs")
const { car } = require("./pareo.cjs")

const { front, rear } = car.wheels
const metal = ["pintura", "plasticoEscuro", "preto"]
module.exports = {
  axles: [front.z, rear.z], hub: front.r, arch: .345, raise: () => 0,
  cover: ["pintura"], metal: [...metal, "caixaRoda"], bar: ["pintura", "plasticoEscuro"],
  front: { straight: .600, turn: .17, back: -1.70, limit: 1.075, tuck: .16, heights: [.34, .38, .42, .46, .50, .54], y: y => lerp(.150, .550, (y - .118) / .382) },
  rear: { straight: .620, turn: .15, back: 1.58, limit: .950, tuck: .15, heights: [.36, .40, .44, .48, .52, .56], y: y => lerp(.150, .510, (y - .118) / .382), open: .60 },
  side: { foot: .314, materials: metal, low: { front: -.170, rear: -.300, door: .026 }, even: true, box: [[-.43, -.13], [-.43, .15], [-.29, .37], [.29, .37], [.43, .15], [.43, -.13]] },
  hood: [[0, -1.825], [.30, -1.800], [.40, -1.74], [.47, -1.62], [.560, -1.25], [.615, -.93], [.52, -.895], [.25, -.955], [0, -.965]],
  tall: { dz: -.38, dy: .04, wide: .92 }, roof: { dz: -.12, dy: .03, wide: .94 },
}
