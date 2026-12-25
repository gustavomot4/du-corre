// Medidas da Folga Saideira para as peças da oficina (ver HATCH em hatch-v3/kit.cjs).
const { lerp } = require("../hatch-v3/shapes.cjs")
const { car, BED, TOP } = require("./saideira.cjs")

const { front, rear } = car.wheels
const metal = ["pintura", "plastico", "preto"]
// Na picape a asa vai em pé na tampa da caçamba, com os estais no assoalho dela.
const gate = (x, z) => z > 1.98 ? TOP + .017 : BED.floor + .006
module.exports = {
  axles: [front.z, rear.z], hub: front.r, arch: .340, raise: () => 0,
  cover: ["pintura"], metal: [...metal, "caixaRoda"],
  front: { straight: .665, turn: .14, back: -1.77, limit: 1.150, floor: .335, heights: [.36, .40, .44, .48], y: y => lerp(.165, .540, (y - .118) / .382), dz: .150 },
  rear: { straight: .665, turn: .13, back: 2.00, limit: 1.200, floor: .335, heights: [.36, .40, .44, .48], y: y => lerp(.175, .540, (y - .118) / .382), dz: .260 },
  side: { half: .826, dx: -.010, dy: .025, materials: metal, low: { front: -.040, rear: -.040, door: .040 }, even: true, box: [[-.43, -.13], [-.43, .20], [-.29, .395], [.29, .395], [.43, .20], [.43, -.13]] },
  hood: [[0, -1.850], [.44, -1.842], [.505, -1.81], [.512, -1.50], [.512, -.93], [.49, -.905], [.25, -.925], [0, -.930]],
  edge: { dz: -.985, dy: 0, wide: .82 }, lid: { dz: .300, dy: 0, wide: 1, top: () => TOP + .017 },
  tall: { dz: .730, dy: -.20, wide: .98, top: gate },
  roof: { dz: -.17, dy: 0, wide: .95 }, rack: { dz: -.225, dy: 0, wide: .95, long: .56 },
}
