// O que os carros da Xodó têm em comum: o emblema, um coração dentro do aro.
const { range } = require("../hatch-v3/shapes.cjs")
const { emblem } = require("./details.cjs")

const HEART = range(34, i => {
  const t = i / 34 * Math.PI * 2
  return [.040 * 16 * Math.sin(t) ** 3, .040 * (13 * Math.cos(t) - 5 * Math.cos(2 * t) - 2 * Math.cos(3 * t) - Math.cos(4 * t)) + .06]
})
// `tilt` positivo deita a beirada de cima para dentro do carro.
const badge = (car, at, end, r, tilt = 0) => {
  const c = Math.cos(tilt), s = Math.sin(tilt), { metal, dark } = emblem(HEART, r)
  const place = ([x, y, z]) => [at[0] + x * end, at[1] + y * c + z * s, at[2] + end * (z * c - y * s)]
  car.put("friso", metal.place(place)); car.put("serigrafia", dark.place(place))
}

module.exports = { HEART, badge }
