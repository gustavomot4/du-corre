// Medidas do Folga Galope para as peças da oficina (ver HATCH em hatch-v3/kit.cjs).
const { lerp } = require("../hatch-v3/shapes.cjs")
const { car } = require("./galope.cjs")

const { front, rear } = car.wheels
const metal = ["pintura", "plasticoEscuro", "preto"]
module.exports = {
  axles: [front.z, rear.z], hub: front.r, arch: .368, raise: () => 0,
  cover: ["pintura"], metal: [...metal, "caixaRoda"], bar: ["pintura", "plasticoEscuro"],
  front: { straight: .600, turn: .18, back: -1.86, limit: 1.130, tuck: .18, heights: [.34, .38, .42, .46, .50, .54], y: y => lerp(.150, .548, (y - .118) / .382) },
  rear: { straight: .620, turn: .16, back: 1.79, limit: 1.100, tuck: .15, heights: [.38, .42, .46, .50, .54], y: y => lerp(.155, .530, (y - .118) / .382), open: .62, rise: .290, fin: .026, plate: [[0, .540], [.202, .540], [.202, .368], [0, .368]] },
  side: { foot: .297, materials: metal, low: { front: -.110, rear: -.085, door: -.012 }, even: true, box: [[-.44, -.13], [-.44, .15], [-.285, .385], [.285, .385], [.44, .15], [.44, -.13]] },
  // Do alto da grade até o limpador, por dentro da linha dos faróis.
  hood: [[0, -1.990], [.30, -1.968], [.40, -1.915], [.50, -1.800], [.600, -1.620], [.655, -1.38], [.682, -1.025], [.55, -1.055], [.32, -1.090], [0, -1.105]],
  lid: { half: .600 }, tall: { dz: -.20, dy: .035, wide: .97 }, roof: { dz: -.04, dy: .03, wide: .92 },
}
