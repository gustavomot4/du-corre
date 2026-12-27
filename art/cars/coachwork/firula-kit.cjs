// Medidas da Firula 26 para as peças da oficina (ver HATCH em hatch-v3/kit.cjs).
const { lerp } = require("../hatch-v3/shapes.cjs")
const { car } = require("./firula.cjs")

const { front, rear } = car.wheels
const metal = ["pintura", "plasticoEscuro", "preto"]
module.exports = {
  axles: [front.z, rear.z], hub: front.r, arch: .340, raise: () => 0,
  cover: ["pintura"], metal: [...metal, "caixaRoda"], bar: ["pintura", "plasticoEscuro"],
  front: { straight: .600, turn: .14, back: -1.76, limit: 1.050, tuck: .16, heights: [.34, .38, .42, .46, .50, .54], y: y => lerp(.150, .550, (y - .118) / .382) },
  rear: { straight: .620, turn: .15, back: 1.58, limit: .950, tuck: .15, heights: [.36, .40, .44, .48, .52, .56], y: y => lerp(.150, .510, (y - .118) / .382), open: .60 },
  side: { foot: .302, materials: metal, low: { front: -.120, rear: -.220, door: .026 }, even: true, box: [[-.43, -.13], [-.43, .15], [-.29, .37], [.29, .37], [.43, .15], [.43, -.13]] },
  hood: [[0, -1.905], [.26, -1.890], [.36, -1.84], [.50, -1.70], [.640, -1.45], [.680, -1.02], [.56, -1.020], [.25, -1.100], [0, -1.115]],
  tall: { dz: -.42, dy: .01, wide: .96 }, roof: { dz: -.12, dy: .01, wide: .92 },
}
