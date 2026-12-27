// Medidas do Folga Gole para as peças da oficina (ver HATCH em hatch-v3/kit.cjs).
const { lerp } = require("../hatch-v3/shapes.cjs")
const { car } = require("./gole.cjs")
const { cowl, drag } = require("./proprias.cjs")

const { front, rear } = car.wheels
const metal = ["pintura", "saia", "preto"]
module.exports = {
  axles: [front.z, rear.z], hub: front.r, arch: .340, raise: () => 0,
  cover: ["pintura"], metal: [...metal, "caixaRoda"], bar: ["pintura", "saia"],
  front: { straight: .665, turn: .14, back: -1.77, limit: 1.150, tuck: .16, heights: [.36, .40, .44, .48, .52], y: y => lerp(.165, .570, (y - .118) / .382) },
  rear: { straight: .665, turn: .13, back: 1.73, limit: 1.090, tuck: .17, heights: [.36, .40, .44, .48, .52], y: y => lerp(.175, .570, (y - .118) / .382), open: .62 },
  side: { foot: .308, materials: metal, low: { front: -.058, rear: -.058, door: .030 }, even: true, box: [[-.43, -.13], [-.43, .20], [-.29, .395], [.29, .395], [.43, .20], [.43, -.13]] },
  hood: [[0, -1.868], [.44, -1.862], [.505, -1.83], [.512, -1.50], [.512, -.93], [.49, -.905], [.25, -.925], [0, -.930]],
  tall: { dz: -.33, dy: -.06, wide: .92 }, roof: { dz: -.18, dy: 0, wide: .98 },
  own: {
    front_drag: (out, tools) => drag(out, tools, { turbo: [.17, .68, .075] }),
    hood_cowl: (out, tools) => cowl(out, tools, {}),
  },
}
