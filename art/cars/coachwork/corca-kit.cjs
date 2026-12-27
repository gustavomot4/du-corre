// Medidas do Rolê Corça para as peças da oficina (ver HATCH em hatch-v3/kit.cjs).
const { lerp } = require("../hatch-v3/shapes.cjs")
const { car } = require("./corca.cjs")
const { boot } = require("./proprias.cjs")

const { front, rear } = car.wheels
module.exports = {
  axles: [front.z, rear.z], hub: front.r, arch: .342, raise: () => 0,
  cover: ["pintura", "serigrafia"], metal: ["pintura", "caixaRoda"],
  // Os para-choques novos cobrem da régua para baixo. O de trás guarda a janela da placa.
  front: { straight: .45, turn: .36, back: -1.64, limit: 1.066, tuck: .10, heights: [.28, .32, .36, .40, .44, .48], y: y => lerp(.135, .548, (y - .118) / .382) },
  rear: {
    straight: .45, turn: .30, back: 1.60, limit: .934, tuck: .06, heights: [.34, .38, .42, .46, .50], y: y => lerp(.165, .598, (y - .118) / .382), open: .50,
    plate: [[0, .455], [.222, .455], [.222, .312], [0, .312]],
  },
  side: { foot: .315, materials: ["pintura"], low: { front: .045, rear: -.055, door: .045 }, even: true, tail: .368, box: [[-.425, -.13], [-.425, .28], [-.318, .405], [.318, .405], [.425, .28], [.425, -.13]] },
  // Beiço e lâmina do teto param antes da quina arredondada, e o rabo de pato, na emenda da tampa.
  rim: { half: .455 }, lid: { half: .53 },
  hood: [[0, -1.862], [.30, -1.846], [.405, -1.80], [.455, -1.64], [.525, -1.38], [.590, -1.12], [.612, -.985], [.50, -1.014], [.30, -1.056], [0, -1.076]],
  tall: { dz: -.16, dy: .005, wide: .90 }, roof: { dz: -.09, dy: .020, wide: .96 },
  own: {
    trunk_boot: (out, tools) => boot(out, tools),
  },
}
