// Medidas do Xodó Dobro para as peças da oficina (ver HATCH em hatch-v3/kit.cjs).
const { lerp } = require("../hatch-v3/shapes.cjs")
const { car } = require("./dobro.cjs")

const { front, rear } = car.wheels
const metal = ["pintura", "plastico", "plasticoEscuro", "preto"]
module.exports = {
  axles: [front.z, rear.z], hub: front.r, arch: .402, raise: () => 0,
  // O para-choque e as molduras são de plástico cinza, e não de lata pintada.
  cover: ["pintura"], metal: [...metal, "caixaRoda"], bar: ["plastico", "plasticoEscuro"],
  // O da oficina troca só a metade de baixo: a grade e a seta, mais em cima, ficam.
  front: { straight: .560, turn: .26, back: -1.86, limit: 1.150, tuck: .14, heights: [.34, .38, .42, .46, .50, .54], y: y => lerp(.195, .610, (y - .118) / .382) },
  rear: { straight: .620, turn: .20, back: 1.88, limit: 1.080, tuck: .13, heights: [.34, .37, .40, .43, .46], y: y => lerp(.185, .488, (y - .118) / .382), open: .62, plate: [[0, .468], [.212, .468], [.212, .322], [0, .322]] },
  side: { foot: .345, materials: ["pintura", "plastico", "plasticoEscuro"], low: { front: .012, rear: .012, door: -.095 }, even: true, box: [[-.465, -.10], [-.465, .17], [-.310, .405], [.310, .405], [.465, .17], [.465, -.10]] },
  hood: [[0, -1.960], [.30, -1.945], [.42, -1.900], [.50, -1.810], [.610, -1.640], [.690, -1.400], [.700, -1.150], [.58, -1.165], [.32, -1.200], [0, -1.215]],
  rim: { half: .560 }, tall: { dz: .44, dy: .46, wide: .98 }, roof: { dz: .10, dy: .46, wide: .92 },
}
