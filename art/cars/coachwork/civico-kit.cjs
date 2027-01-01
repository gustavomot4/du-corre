// Medidas do Marra Cívico para as peças da oficina (ver HATCH em hatch-v3/kit.cjs).
const { lerp } = require("../hatch-v3/shapes.cjs")
const { car, above, lines } = require("./civico.cjs")

const { front, rear } = car.wheels
const metal = ["pintura", "plasticoEscuro", "preto"]
// Até aqui é vidro: o pé da frente do varal encosta nele, e não na lataria.
const GLASS_END = lines.aftFoot[lines.aftFoot.length - 1][2] + .02
module.exports = {
  axles: [front.z, rear.z], hub: front.r, arch: .364, raise: () => 0,
  cover: ["pintura"], metal: [...metal, "caixaRoda"], bar: ["pintura", "plasticoEscuro"],
  front: { straight: .600, turn: .17, back: -1.94, limit: 1.150, tuck: .18, heights: [.34, .38, .42, .46, .50, .54], y: y => lerp(.160, .548, (y - .118) / .382) },
  rear: { straight: .620, turn: .15, back: 2.00, limit: 1.170, tuck: .15, heights: [.38, .42, .46, .50, .54, .57], y: y => lerp(.165, .545, (y - .118) / .382), open: .60 },
  side: { foot: .290, materials: metal, low: { front: -.070, rear: -.045, door: -.010 }, even: true, box: [[-.43, -.13], [-.43, .15], [-.255, .385], [.255, .385], [.43, .15], [.43, -.13]] },
  // Capô curto, que abre de dentro para fora até o pé do para-brisa.
  hood: [[0, -2.085], [.30, -2.062], [.45, -2.030], [.500, -1.995], [.586, -1.775], [.642, -1.55], [.686, -1.31], [.690, -1.215], [.50, -1.372], [.30, -1.428], [0, -1.450]],
  // Sedã: aerofólio vai na tampa do porta-malas, que é curta.
  lid: { half: .550, from: .860 }, deck: { from: 1.860, least: .7, half: .560 },
  tall: { dz: .560, dy: -.335, wide: .94, top: (x, z) => above([[Math.abs(x), z], [Math.abs(x) + 1e-4, z]], 1)[0][1] + (z < GLASS_END ? .020 : 0) },
  roof: { dz: -.06, dy: 0, wide: .92 },
}
