// Medidas do Rolê Moleza para as peças da oficina (ver HATCH em hatch-v3/kit.cjs).
const { lerp } = require("../hatch-v3/shapes.cjs")
const { car } = require("./moleza.cjs")
const { louver } = require("./proprias.cjs")

const { front, rear } = car.wheels
// O para-choque é de plástico sem pintura, e conta como lataria.
const metal = ["pintura", "plasticoEscuro", "preto"]
module.exports = {
  axles: [front.z, rear.z], hub: front.r, arch: .358, raise: () => 0,
  cover: ["pintura"], metal: [...metal, "caixaRoda"], bar: ["pintura", "plasticoEscuro"],
  front: { straight: .640, turn: .15, back: -1.90, limit: 1.150, tuck: .16, heights: [.34, .38, .42, .46, .50, .54], y: y => lerp(.155, .546, (y - .118) / .382) },
  rear: { straight: .650, turn: .14, back: 1.98, limit: 1.160, tuck: .15, heights: [.34, .38, .42, .46, .50, .54], y: y => lerp(.160, .548, (y - .118) / .382), open: .62 },
  side: { foot: .283, materials: metal, low: { front: -.060, rear: -.060, door: .030 }, even: true, box: [[-.42, -.13], [-.42, .15], [-.29, .37], [.29, .37], [.42, .15], [.42, -.13]] },
  hood: [[0, -1.918], [.37, -1.902], [.46, -1.865], [.530, -1.60], [.610, -1.20], [.645, -.86], [.45, -.895], [.25, -.930], [0, -.940]],
  // Sedã: aerofólio vai na tampa do porta-malas.
  deck: { from: 1.64, least: .75, half: .58 }, tall: { dz: .62, dy: -.36, wide: .92 }, roof: { dz: -.10, dy: .02, wide: .92 },
  own: { louver_slats: (out, tools) => louver(out, tools) },
}
