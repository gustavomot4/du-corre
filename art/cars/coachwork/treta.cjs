// O que os carros da Treta têm em comum: o emblema, um estouro de briga de gibi dentro do
// aro, com as pontas tortas de propósito.
const { range } = require("../hatch-v3/shapes.cjs")
const { emblem } = require("./details.cjs")

// Nove pontas, cada uma com o tamanho e o rumo dela: [ângulo em graus, raio].
const SPIKES = [[92, .76], [54, .58], [18, .74], [-20, .56], [-58, .77], [-96, .55], [-133, .74], [-172, .58], [133, .72]]
const CLASH = SPIKES.flatMap(([angle, far], i) => {
  const next = SPIKES[(i + 1) % SPIKES.length][0], gap = ((angle - next) % 360 + 360) % 360
  return [[angle, far], [angle - gap * .5, i % 2 ? .34 : .30]].map(([a, r]) => [r * Math.cos(a * Math.PI / 180), r * Math.sin(a * Math.PI / 180)])
})
// `tilt` positivo deita a beirada de cima para dentro do carro.
const badge = (car, at, end, r, tilt = 0) => {
  const c = Math.cos(tilt), s = Math.sin(tilt), { metal, dark } = emblem(CLASH, r)
  const place = ([x, y, z]) => [at[0] + x * end, at[1] + y * c + z * s, at[2] + end * (z * c - y * s)]
  car.put("friso", metal.place(place)); car.put("serigrafia", dark.place(place))
}

module.exports = { CLASH, badge }
