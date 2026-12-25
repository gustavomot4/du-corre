// O que os carros quadrados da Folga têm em comum: o emblema, a lateral, o
// para-brisa e as portas. O Gole e a Saideira são o mesmo carro até a coluna de trás.

const { clamp, smooth, lerp, span } = require("../hatch-v3/shapes.cjs")
const { folded, dense, flow, corners } = require("./skin.cjs")
const { emblem } = require("./details.cjs")

/* ---------- emblema ---------- */
// Um F deitado para trás dentro do aro.
const LETTER = [[-.38, -.58], [-.10, -.58], [-.10, -.12], [.28, -.12], [.28, .12], [-.10, .12], [-.10, .32], [.42, .32], [.42, .58], [-.38, .58]].map(([x, y]) => [x + y * .28, y])
const badge = (car, at, end, r) => {
  const { metal, dark } = emblem(LETTER, r), place = ([x, y, z]) => [at[0] + x * end, at[1] + y, at[2] + end * z]
  car.put("friso", metal.place(place)); car.put("serigrafia", dark.place(place))
}

/* ---------- lateral e cabine ---------- */
// Quanto a lata foge da vertical: embaixo, acima do vinco do meio e acima do ombro.
const profile = folded([[.15, -.075], [.235, -.056], [.30, -.030], [.408, -.004], [.424, 0], [1.4, 0]], .008)
const lean = folded([[-.6, 0], [0, 0], [.6, .174]], .009)
const chamfer = folded([[-.6, 0], [0, 0], [.6, .54]], .009)
const lip = folded([[-.4, 0], [0, 0], [.072, .019], [.4, .019]], .006)
const cabinSide = (y, z) => .703 - .43 * (y - .968) - .014 * smooth((z - 1.1) / .7) + .006 * Math.sin(Math.PI * clamp((y - .95) / .4))
const screen = (x, y) => -.815 + (y - .96) * 1.479 + lerp(.078, .026, clamp((y - .96) / .37)) * (x / .65) ** 2 - .010 * Math.sin(Math.PI * clamp((y - .96) / .37))

/* ---------- linhas de corte ---------- */
// `belt` é a altura do pé dos vidros, `strip` a do friso e `sill` a da soleira.
function lines(skin, { belt, strip, sill }) {
  const side = (path, step) => skin.trace("side", path, step), rev = path => [...path].reverse()
  const onScreen = path => skin.drape("screen", dense(path, .014).map(([x, y]) => [x, y, screen(x, y)]))
  const glassSide = onScreen([[.648, .972], [.527, 1.318]])
  const glassTop = onScreen(flow([[.527, 1.318], [.4, 1.330], [.2, 1.338], [0, 1.340]]))
  const glassFoot = onScreen([[0, .972], [.648, .972]])
  const shieldPane = onScreen(corners([[-.496, 1.304], [.496, 1.304], [.612, .996], [-.612, .996]], .03))
  const shutTop = [-.768, belt(-.768)], postTop = [.430, belt(.430)]
  const shutHigh = side(flow([shutTop, [-.780, .75], [-.781, .62], [-.777, strip]]))
  const shutLow = side(flow([[-.777, strip], [-.770, .42], [-.757, sill]]))
  const postHigh = side(flow([postTop, [.434, .75], [.433, .62], [.429, strip]]))
  const postLow = side(flow([[.429, strip], [.422, .42], [.406, sill]]))
  const waist = side(span(60, shutTop[0], postTop[0]).map(z => [z, belt(z)]))
  const chain = (...parts) => parts.flatMap((p, i) => i ? p.slice(1) : p)
  // Contorno da janela da porta, da coluna de trás até o pé do para-brisa.
  const frame = side(chain([[postTop[0], postTop[1]], [.434, 1.1], [.428, 1.322]], [[.428, 1.322], [-.165, 1.322]], flow([[-.165, 1.322], [-.215, 1.312], [-.27, 1.280]]), [[-.27, 1.280], [-.735, .934]], [[-.735, .934], shutTop]))
  const doorGlass = side(dense(corners([[-.312, .944, .008], [.352, .962, .008], [.350, 1.292, .012], [-.165, 1.292, .05], [-.312, 1.196, .008]], .01), .016))
  const vent = side(dense(corners([[-.652, .942, .008], [-.345, .944, .008], [-.345, 1.168, .008]], .01), .016))
  const doorFrame = rev(chain(rev(waist), side([shutTop], 1), rev(frame))).slice(0, -1)
  const handle = side(corners([[.360, .846], [.235, .846], [.235, .892], [.360, .892]], .018))
  return { onScreen, glassSide, glassTop, glassFoot, shieldPane, shutHigh, shutLow, postHigh, postLow, waist, frame, doorFrame, doorGlass, vent, handle }
}

module.exports = { LETTER, badge, profile, lean, chamfer, lip, cabinSide, screen, lines }
