// Medidas do Rolê Charrete para as peças da oficina (ver HATCH em hatch-v3/kit.cjs).
const { lerp } = require("../hatch-v3/shapes.cjs")
const { car } = require("./charrete.cjs")
const { chrome, louver } = require("./proprias.cjs")

const { front, rear } = car.wheels
const metal = ["pintura", "preto"]
module.exports = {
  axles: [front.z, rear.z], hub: front.r, arch: .337, raise: () => 0,
  cover: ["pintura"], metal: [...metal, "caixaRoda"], bar: ["pintura"],
  front: { straight: .610, turn: .14, back: -1.74, limit: 1.150, tuck: .14, heights: [.36, .40, .45, .49, .53], y: y => lerp(.160, .550, (y - .118) / .382) },
  rear: { straight: .630, turn: .13, back: 1.96, limit: 1.180, tuck: .14, heights: [.36, .40, .45, .49, .53], y: y => lerp(.170, .550, (y - .118) / .382), open: .62 },
  // O avental cola na chapa pintada, e não na barra preta do para-choque.
  valance: { straight: .66, turn: .10, back: 1.90, limit: 1.120, tuck: .06, heights: [.32, .35, .38] },
  side: { foot: .272, materials: metal, low: { front: -.040, rear: -.040, door: .040 }, even: true, box: [[-.40, -.13], [-.40, .15], [-.28, .36], [.28, .36], [.40, .15], [.40, -.13]] },
  hood: [[0, -1.868], [.44, -1.850], [.575, -1.79], [.600, -1.50], [.615, -.92], [.55, -.850], [.25, -.868], [0, -.872]],
  // Sedã: aerofólio vai na tampa do porta-malas.
  deck: { from: 1.55, least: .7, half: .53 }, tall: { dz: .46, dy: -.43, wide: .88 }, roof: { dz: -.15, dy: 0, wide: .90 },
  own: {
    front_chrome: (out, tools) => chrome(out, tools.front, { low: .420, high: .552, claws: .33 }),
    rear_chrome: (out, tools) => chrome(out, tools.rear, { low: .420, high: .552, claws: .36 }),
    louver_slats: (out, tools) => louver(out, tools),
  },
}
