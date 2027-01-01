// O emblema da Marra: a crista do galo de briga, três pontas jogadas para trás em cima de
// uma testa erguida. Quem tem marra anda de crista alta.
// O topete cabe num círculo de raio 1, olhando para a esquerda de quem vê.

const { emblem } = require("./details.cjs")
const { glide, corners } = require("./skin.cjs")

const CREST = corners([
  ...glide([[-.60, -.46], [-.70, -.20], [-.66, .10], [-.50, .32]], .08).slice(0, -1), [-.36, .42, .05],
  ...glide([[-.40, .22], [-.36, .06], [-.26, .02]], .06).slice(0, -1), [-.24, .02, .03],
  ...glide([[-.20, .28], [-.04, .54]], .10), [.20, .76, .06],
  ...glide([[.12, .48], [.12, .24], [.19, .13]], .08).slice(0, -1), [.20, .12, .03],
  ...glide([[.32, .32], [.48, .44]], .10), [.74, .52, .06],
  ...glide([[.60, .28], [.55, .04], [.56, -.16], [.62, -.36]], .08).slice(0, -1), [.64, -.48, .05],
  ...glide([[.36, -.36], [.02, -.32], [-.32, -.37]], .10),
], .02, 3)
// `end` é -1 na frente e 1 atrás; `tilt` positivo deita a beirada de cima para dentro.
const badge = (car, at, end, r, tilt = 0) => {
  const c = Math.cos(tilt), s = Math.sin(tilt), { metal, dark } = emblem(CREST, r)
  const place = ([x, y, z]) => [at[0] + x * end, at[1] + y * c + z * s, at[2] + end * (z * c - y * s)]
  car.put("friso", metal.place(place)); car.put("serigrafia", dark.place(place))
}

module.exports = { CREST, badge }
