// Medidas do Toca Coroa para as peças da oficina (ver HATCH em hatch-v3/kit.cjs).
const { lerp } = require("../hatch-v3/shapes.cjs")
const { car, above, lines } = require("./coroa.cjs")

const { front, rear } = car.wheels
const metal = ["pintura", "plasticoEscuro", "preto"]
// Até aqui é vidro: o pé da frente do varal encosta nele, e não na lataria.
const GLASS_END = lines.aftFoot[lines.aftFoot.length - 1][2] + .02
module.exports = {
  axles: [front.z, rear.z], hub: front.r, arch: .364, raise: () => 0,
  cover: ["pintura"], metal: [...metal, "caixaRoda"], bar: ["pintura", "plasticoEscuro"],
  front: { straight: .600, turn: .18, back: -1.93, limit: 1.150, tuck: .18, heights: [.34, .38, .42, .46, .50, .53], y: y => lerp(.160, .530, (y - .118) / .382) },
  rear: { straight: .620, turn: .15, back: 2.00, limit: 1.170, tuck: .15, heights: [.38, .42, .46, .50, .54, .57], y: y => lerp(.165, .545, (y - .118) / .382), open: .60, rise: .276, fin: .026 },
  side: { foot: .252, materials: metal, low: { front: -.070, rear: -.045, door: -.010 }, even: true, box: [[-.43, -.13], [-.43, .15], [-.255, .385], [.255, .385], [.43, .15], [.43, -.13]] },
  // Da faixa cromada ao limpador, por dentro da linha dos para-lamas.
  hood: [[0, -2.170], [.20, -2.140], [.36, -2.070], [.50, -1.985], [.600, -1.860], [.672, -1.62], [.700, -1.36], [.668, -1.285], [.50, -1.335], [.30, -1.368], [0, -1.382]],
  // Sedã: aerofólio vai na tampa do porta-malas, que é curta.
  lid: { half: .560, from: .960 }, deck: { from: 1.900, least: .7, half: .560 },
  tall: { dz: .600, dy: -.300, wide: .94, top: (x, z) => above([[Math.abs(x), z], [Math.abs(x) + 1e-4, z]], 1)[0][1] + (z < GLASS_END ? .020 : 0) },
  roof: { dz: -.06, dy: .01, wide: .92 },
}
