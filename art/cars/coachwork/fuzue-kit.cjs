// Medidas do Folga Fuzuê para as peças da oficina (ver HATCH em hatch-v3/kit.cjs).
const { lerp } = require("../hatch-v3/shapes.cjs")
const { car } = require("./fuzue.cjs")
const { across, solid } = require("../hatch-v3/kit.cjs")
const { whale } = require("../hatch-v3/wings.cjs")

const { front, rear } = car.wheels
const metal = ["pintura"]
module.exports = {
  axles: [front.z, rear.z], hub: front.r, arch: .360, raise: () => 0,
  cover: metal, metal: [...metal, "trim", "caixaRoda"], bar: metal,
  // As lâminas cromadas saem com a peça: o que ela veste é o avental e os para-lamas.
  front: { straight: .300, turn: .42, back: -1.40, limit: .860, tuck: .16, heights: [.29, .33, .37, .41, .45], y: y => lerp(.150, .500, (y - .118) / .382) },
  rear: { straight: .300, turn: .42, back: 1.50, limit: .880, tuck: .16, heights: [.29, .33, .37, .41, .45], y: y => lerp(.150, .500, (y - .118) / .382), open: .42 },
  // A saia pende do estribo, e não da porta.
  side: { foot: .288, materials: ["pintura", "preto", "friso"], low: { front: -.130, rear: -.120, door: -.020 }, even: true, box: [[-.41, -.10], [-.41, .20], [-.29, .39], [.29, .39], [.41, .20], [.41, -.10]] },
  hood: [[0, -1.70], [.18, -1.66], [.29, -1.52], [.40, -1.25], [.50, -.95], [.52, -.72], [.40, -.660], [.20, -.655], [0, -.655]],
  // Os pinos do capô ficam mais perto do meio: a ponta dele é estreita.
  pins: .200,
  tall: { dz: -.55, dy: -.08, wide: .74 }, roof: { dz: .02, dy: 0, wide: .78 },
  rim: { half: .47 },
  own: { wing_whale: whale({ across, solid }) },
}
