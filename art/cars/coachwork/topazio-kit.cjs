// Medidas do Rolê Topázio para as peças da oficina (ver HATCH em hatch-v3/kit.cjs).
const { lerp, clamp } = require("../hatch-v3/shapes.cjs")
const { car } = require("./topazio.cjs")
const { louver, vinyl, stacks } = require("./proprias.cjs")

const { front, rear } = car.wheels
// A lâmina cromada de trás conta: o para-choque da oficina veste por cima dela.
const metal = ["pintura", "preto", "friso"]
module.exports = {
  axles: [front.z, rear.z], hub: front.r, arch: .368, raise: () => 0,
  cover: ["pintura", "faixa"], metal: [...metal, "caixaRoda"], bar: ["pintura"],
  front: { straight: .690, turn: .14, back: -1.76, limit: 1.060, tuck: .20, heights: [.36, .40, .45, .49, .53], y: y => lerp(.160, .538, (y - .118) / .382) },
  rear: { straight: .700, turn: .13, back: 2.34, limit: 1.080, tuck: .14, heights: [.36, .40, .45, .49, .53], y: y => lerp(.170, .555, (y - .118) / .382), open: .62 },
  // O avental cola na chapa pintada, e não na lâmina cromada do para-choque.
  valance: { straight: .72, turn: .10, back: 2.28, limit: 1.150, tuck: .06, heights: [.32, .35, .38] },
  side: { foot: .290, materials: ["pintura", "preto"], low: { front: -.040, rear: -.040, door: .040 }, even: true, box: [[-.42, -.13], [-.42, .15], [-.30, .39], [.30, .39], [.42, .15], [.42, -.13]] },
  hood: [[0, -1.955], [.46, -1.940], [.668, -1.90], [.692, -1.70], [.712, -.80], [.50, -.800], [.25, -.815], [0, -.820]],
  // Cupê: aerofólio vai na tampa do porta-malas.
  // A tampa é rasa: embaixo dela já é o painel preto das lanternas.
  lid: { half: .640, from: .815 },
  deck: { from: 1.90, least: .7, half: .60 }, tall: { dz: .72, dy: -.44, wide: .96 }, roof: { dz: .02, dy: 0, wide: .92 },
  own: {
    louver_slats: (out, tools) => louver(out, tools, { slats: 7 }),
    // O vinil acaba na linha da cintura, que desce com o teto até a tampa.
    roof_vinyl: (out, tools) => vinyl(out, tools, { low: z => lerp(.932, .962, clamp((z - 1.05) / .1)), trim: [1.155, 1.600] }),
    hood_stacks: (out, tools) => stacks(out, tools, {}),
  },
}
