// Medidas do Rolê Corça para as peças da oficina (ver HATCH em hatch-v3/kit.cjs).
const { lerp } = require("../hatch-v3/shapes.cjs")
const { car, stern } = require("./corca.cjs")

const { front, rear } = car.wheels
module.exports = {
  axles: [front.z, rear.z], hub: front.r, arch: .342, raise: () => 0,
  cover: ["pintura", "serigrafia"], metal: ["pintura", "caixaRoda"],
  // Os para-choques novos cobrem da régua para baixo. O de trás guarda a janela da placa.
  front: { straight: .45, turn: .36, back: -1.64, limit: 1.066, floor: .245, heights: [.28, .32, .36, .40, .44, .48], y: y => lerp(.135, .548, (y - .118) / .382), dz: .02 },
  rear: {
    straight: .45, turn: .30, back: 1.60, limit: .934, floor: .33, heights: [.34, .38, .42, .46, .50], y: y => lerp(.165, .598, (y - .118) / .382), dz: -.085,
    plate: [[0, .455], [.222, .455], [.222, .312], [0, .312]],
  },
  side: { half: .872, dx: 0, dy: 0, materials: ["pintura"], low: { front: .060, rear: -.035, door: .055 }, even: true, box: [[-.425, -.13], [-.425, .28], [-.318, .405], [.318, .405], [.425, .28], [.425, -.13]] },
  hood: [[0, -1.862], [.30, -1.846], [.405, -1.80], [.455, -1.64], [.525, -1.38], [.590, -1.12], [.612, -.985], [.50, -1.014], [.30, -1.056], [0, -1.076]],
  edge: { dz: -.165, dy: .010, wide: .86 }, lid: { dz: -.020, dy: 0, wide: .74, bow: stern },
  tall: { dz: -.16, dy: .005, wide: .90 }, roof: { dz: -.09, dy: .020, wide: .96 },
}
