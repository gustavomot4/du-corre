// O que os carros da Toca têm em comum: o emblema, a boca de uma toca. Um morro de terra
// com a entrada em arco no meio, dentro do aro.
const { span } = require("../hatch-v3/shapes.cjs")
const { emblem } = require("./details.cjs")

// Meia elipse, de um pé ao outro: [meia largura, base, altura].
const arch = (half, base, high, n) => span(n, 0, 1).map(t => [half * Math.cos(t * Math.PI), base + high * Math.sin(t * Math.PI)])
// O morro alarga no pé, como terra que escorreu, e a entrada é mais alta que larga.
const BURROW = [[.655, -.50], ...arch(.560, -.34, .96, 22), [-.655, -.50], [-.265, -.50], ...arch(.265, -.30, .52, 14).reverse(), [.265, -.50]]
// `tilt` positivo deita a beirada de cima para dentro do carro.
const badge = (car, at, end, r, tilt = 0) => {
  const c = Math.cos(tilt), s = Math.sin(tilt), { metal, dark } = emblem(BURROW, r)
  const place = ([x, y, z]) => [at[0] + x * end, at[1] + y * c + z * s, at[2] + end * (z * c - y * s)]
  car.put("friso", metal.place(place)); car.put("serigrafia", dark.place(place))
}

module.exports = { BURROW, badge }
