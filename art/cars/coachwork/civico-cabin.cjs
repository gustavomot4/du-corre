// Interior do Marra Cívico Sim: o painel em dois andares, com o visor do velocímetro lá
// longe, embaixo do vidro, e os mostradores redondos atrás do volante; miolo com dois
// botões grandes, console com a manopla de alumínio e bancos pretos de abas altas.
// Referências no README.

const { lerp, smooth, add, range, span, roundedBox, lathe, tube, frame, turnX } = require("../hatch-v3/shapes.cjs")
const { save, windows, fascia, binnacle, boxVent, tunnel, soupOf } = require("./interior.cjs")
const { stamped } = require("./details.cjs")
const { corners, dense } = require("./skin.cjs")
const { CREST } = require("./marra.cjs")
const outer = require("./civico.cjs")

const { skin, belt, onScreen, side, loop, chain, lines } = outer
const X = -.365, EYE = [X, 1.165, .270]
const STACK = { at: [0, .775, -.428], tilt: -12 }
const stack = frame(STACK.at, STACK.tilt)

/* ---------- casca ---------- */
const rev = path => [...path].reverse()
const { glassSide, glassTop, glassFoot, roofLine, aftTop, aftSide, aftFoot } = lines
const sash = side(span(40, 1.80, -1.03).map(z => [z, belt(z) - .02]), .05)
const regions = [
  { from: "screen", material: "panel", outline: loop(chain(rev(glassTop), rev(glassSide), rev(glassFoot))), holes: [lines.shieldPane] },
  { from: "top", material: "lining", outline: loop([...rev(glassTop), ...roofLine, ...aftTop]) },
  { from: "roofside", material: "panel", pair: true, outline: [...glassSide, ...roofLine, ...aftSide, ...sash], holes: [lines.sail, lines.doorGlass, lines.rearGlass, lines.quarterGlass] },
  { from: "hatch", material: "panel", outline: loop(chain(rev(aftTop), aftSide, aftFoot)), holes: [lines.aftPane] },
]
const panes = [
  { name: "Front", from: "screen", outline: lines.shieldPane },
  { name: "Side", from: "side", outline: lines.sail, wide: .010 },
  { name: "Side", from: "side", outline: lines.doorGlass, wide: .013 },
  { name: "Side", from: "side", outline: lines.rearGlass, wide: .012 },
  { name: "Side", from: "side", outline: lines.quarterGlass, wide: .010 },
  { name: "Rear", from: "hatch", outline: lines.aftPane },
]
const wipers = { L: [-.60, .62], R: [.04, .56] }
const base = x => onScreen([[x, .955], [x, .956]])[0]
const up = onScreen([[0, .955], [0, 1.26]])
const extras = windows(skin, {
  front: lines.shieldPane, rear: lines.aftPane, screen: k => k ? up[up.length - 1] : up[0], wipers,
  side: { points: [...lines.doorGlass, ...lines.rearGlass], opening: [.965, 1.318, -.69, 1.24], slopes: [-.05, .36, .90, .70], post: [.200, .420] },
})

/* ---------- painel ---------- */
const WHEEL = { at: [X, .885, -.285], tilt: -24, radius: .184, figure: CREST, spokes: [2, 178, 248, 292], wide: .050, pad: [[-.074, .056, .034], [.074, .056, .034], [.040, -.072, .026], [-.040, -.072, .026]] }
const GEAR = [.012, .470, -.190]
// Sete tracinhos de um algarismo apagado, em [x, y, deitado].
const SEGMENTS = [[0, 1, 1], [0, 0, 1], [0, -1, 1], [-1, .5, 0], [1, .5, 0], [-1, -.5, 0], [1, -.5, 0]]
function dashboard(out) {
  // Dentro do capelinho de baixo o painel afunda, para os mostradores aparecerem inteiros.
  const dip = (x, z) => .080 * smooth((.208 - Math.abs(x - X)) / .03) * smooth((-.478 - z) / .05) * smooth((z + .78) / .10)
  // A onda: alto na frente do motorista, desce no meio e sobe de leve até a porta do carona.
  const wave = x => .022 * smooth((x + .14) / .30) - .008 * smooth((x - .36) / .30)
  const at = (x, [z, y]) => [x, y - dip(x, z) - wave(x) * smooth((y - .84) / .08), z - .070 * Math.abs(x / .72) ** 2.2 * smooth((z + .85) / .35)]
  const on = (soup, x, y, z) => soup.place(p => add(at(x + p[0], [z, y + p[1]]), [0, 0, p[2]]))
  const flat = (outline, high, depth = .012) => soupOf(stamped({ outline: dense(outline, .008, true), rise: () => high, depth, step: .03, bevel: .003 }))
  fascia(out, {
    profile: [[-1.24, .912], [-1.06, .950], [-.90, .972], [-.74, .972], [-.60, .952], [-.500, .918], [-.452, .872], [-.452, .815], [-.478, .786], [-.486, .660], [-.56, .575], [-.72, .530]],
    radius: .040, half: .745, split: .808, at,
  })

  // Andar de cima: o visor largo e baixo, com o velocímetro no meio, a temperatura de um
  // lado e o tanque do outro. Os algarismos ficam apagados: quem marca é o de baixo.
  binnacle(out, { x: X, y: .962, z: -.800, back: -1.06, wide: .252, high: .108, square: 3.0, lean: .050, thick: .945 })
  const visor = frame([X, 1.0265, -.868], -9), show = (soup, x, y, z = .0042) => soup.place(p => visor(add(p, [x, y, z])))
  out.gloss.join(soupOf(stamped({ outline: dense(corners([[-.196, -.030], [.196, -.030], [.180, .028], [-.180, .028]], .016, 5), .012, true), rise: () => .003, depth: .006, step: .05, bevel: .001 })).place(p => visor(p)))
  for (const x of [-.034, 0, .034]) for (const [u, v, lying] of SEGMENTS) out.panel.join(show(roundedBox(lying ? [.0155, .0034, .001] : [.0034, .0150, .001], .0004, 1), x + u * .0098 + v * .0030, v * .0165 - .001))
  for (const s of [-1, 1]) for (const i of range(9, k => k)) {
    const a = lerp(-.95, .95, i / 8), full = i < (s < 0 ? 4 : 7)
    out[full ? "shift" : "panel"].join(roundedBox([.0155, .0046, .001], .0004, 1).place(([x, y, z]) => {
      const r = .034 + x
      return visor([s * (.098 + r * Math.cos(a) - y * Math.sin(a)), r * Math.sin(a) + y * Math.cos(a) - .001, z + .0042])
    }))
  }
  out.mark.join(show(roundedBox([.020, .0026, .001], .0004, 1), .070, -.0160))

  // Andar de baixo: capelinho redondo atrás do volante, com a moldura prateada.
  binnacle(out, { x: X, y: .874, z: -.474, back: -.74, wide: .212, high: .168, square: 2.6, lean: .034, thick: .950 })
  const column = frame(WHEEL.at, WHEEL.tilt)
  out.black.join(lathe([[.046, -.22], [.048, -.10], [.042, -.054], [0, -.050]], 30).place(column))
  for (const s of [-1, 1]) out.black.join(tube([[s * .03, .01, -.085], [s * .1, .012, -.08], [s * .168, .016, -.065]], t => lerp(.0065, .0105, t), 8).place(column))

  // Saídas de ar quadradas nas pontas, e as duas do meio ladeando o rádio.
  for (const s of [-1, 1]) boxVent(out, p => add(at(s * .655 + p[0], [-.455, .846]), [0, p[1], p[2]]), [.098, .070], 5)
  for (const s of [-1, 1]) boxVent(out, p => add(at(s * .148 + p[0], [-.4545, .838]), [0, p[1], p[2]]), [.058, .082], 6)
  // Filete prateado que corre pela onda até a porta, a tampa do airbag e o porta-luvas.
  out.silver.join(on(roundedBox([.410, .010, .008], .003, 2), .395, .806, -.455))
  out.panel.join(on(roundedBox([.330, .090, .024], .034, 5), .400, .872, -.462))
  out.panel.join(on(roundedBox([.410, .116, .022], .022, 4), .395, .716, -.482))
  out.black.join(on(roundedBox([.090, .020, .012], .007), .395, .756, -.469))
  // Partida no botão vermelho, à esquerda do volante.
  const start = p => add(at(-.630, [-.478, .742]), p)
  out.chrome.join(lathe([[.0200, -.004], [.0205, .006], [.0175, .008]], 30).place(start)); out.alert.join(lathe([[.0172, .004], [.0160, .009], [0, .0098]], 28).place(start))

  // Visor do rádio, largo e fino, no capuz dele em cima do miolo.
  binnacle(out, { x: 0, y: .902, z: -.492, back: -.74, wide: .118, high: .078, square: 3.4, lean: .028, thick: .93 })
  out.gloss.join(roundedBox([.206, .046, .006], .006, 2).place(([x, y, z]) => frame([0, .937, -.5300], -14)([x, y, z])))

  // Miolo: CD, dois botões grandes de aro cromado, teclas entre eles e o ar embaixo.
  const put = (soup, x, y, z = 0) => soup.place(p => stack(add(p, [x, y, z])))
  const plate = corners([[-.116, .126, .020], [.116, .126, .020], [.112, -.060, .05], [.094, -.190, .030], [-.094, -.190, .030], [-.112, -.060, .05]], .03, 6)
  out.panel.join(put(flat(rev(plate), .004, .12), 0, 0))
  const face = corners([[-.108, .118, .016], [.108, .118, .016], [.104, -.020, .022], [-.104, -.020, .022]], .02, 5)
  out.silver.join(put(flat(rev(face), .0080), 0, 0))
  out.black.join(put(roundedBox([.150, .014, .006], .003, 2), 0, .097, .0075))
  out.gloss.join(put(roundedBox([.126, .0036, .004], .001, 1), 0, .097, .0096))
  const dial = (x, y, r, high) => {
    out.chrome.join(put(lathe([[r * 1.14, 0], [r * 1.14, high * .30], [r * 1.02, high * .40]], 36), x, y, .006))
    out.black.join(put(lathe([[r, 0], [r * .97, high * .86], [r * .86, high], [0, high]], 36), x, y, .006))
    out.mark.join(put(roundedBox([.0022, r * .42, .001], .0004, 1), x, y + r * .58, .0064 + high))
  }
  for (const s of [-1, 1]) dial(s * .070, .038, .0235, .020)
  for (const y of [.064, .046, .028, .010]) for (const x of [-.0155, .0155]) out.black.join(put(roundedBox([.028, .0135, .006], .003, 2), x, y, .0085))
  // Ar-condicionado: três botões de girar e as teclas de baixo.
  dial(-.062, -.064, .0185, .016); dial(.062, -.064, .0185, .016); dial(0, -.072, .0165, .016)
  out.alert.join(put(roundedBox([.026, .013, .006], .003, 2), 0, -.036, .0045))
  for (const x of [-.045, -.015, .015, .045]) out.black.join(put(roundedBox([.026, .012, .006], .003, 2), x, -.106, .0045))
  out.black.join(put(roundedBox([.140, .042, .010], .010, 3), 0, -.152, .0015))

  // Console: a chapa prateada da alavanca, a costura vermelha da coifa e os porta-copos.
  tunnel(out, { gear: GEAR, from: -.46, to: .34, wide: .215 })
  out.silver.join(roundedBox([.128, .010, .170], .005, 3).place(p => add(p, [GEAR[0], .457, GEAR[2] + .004])))
  out.black.join(roundedBox([.110, .010, .146], .005, 3).place(p => add(p, [GEAR[0], .459, GEAR[2] + .004])))
  out.stitch.join(tube(range(36, i => { const a = i / 36 * Math.PI * 2; return [GEAR[0] + .0515 * Math.cos(a), .4685, GEAR[2] + .0610 * Math.sin(a)] }), .0015, 5, true))
  for (const z of [.085, .175]) {
    const cup = p => add([p[0], p[2], -p[1]], [.050, .455, z])
    out.chrome.join(lathe([[.0405, .000], [.0400, .005], [.0365, .005]], 32).place(cup)); out.gloss.join(lathe([[.0366, .004], [0, .003]], 28).place(cup))
  }
  out.vinyl.join(roundedBox([.170, .078, .230], .022, 4).place(p => add(p, [0, .520, .345])))
  // Pedais de alumínio com borrachinhas.
  for (const [far, w, h] of [[.09, .038, .092], [-.015, .056, .046], [-.115, .056, .046]]) {
    const press = p => add(turnX(-38)(p), [X + far, .4, -.655])
    out.chrome.join(roundedBox([w, h, .004], .0018, 2).place(([x, y, z]) => press([x, y, z + .0086])))
    for (const x of [-.30, 0, .30]) for (const y of h > .06 ? [-.33, -.11, .11, .33] : [-.24, .24]) out.rubber.join(lathe([[.0046, 0], [.0040, .0022], [0, .0026]], 10).place(p => press(add(p, [x * w, y * h, .0104]))))
  }
}

const plan = {
  regions, panes, wipers, dashboard, extras: { ...extras, dash: "#ff5a48", cloth: "ribbed" }, onScreen: base,
  eye: EYE, wheel: WHEEL, gear: GEAR, lever: .86, handbrake: [-.066, .452, .200], inner: [0, 1.278, -.245], stalk: [0, 1.318, -.375], visor: -.275,
  cluster: { at: [X, .9510, -.584], tilt: -12 },
  radio: { at: [0, .9375, -.5258], tilt: -14 },
  mirror: { at: [.935, .985, -.665], size: [.094, .054], root: [.775, .915, -.705], material: "pintura", arm: "pintura", round: .85, thick: [.040, .030] },
  hood: [-1.10, .70, -1.12],
  doors: { belt: z => belt(z) + .006, cards: [[-.853, .2885, "door"], [.2855, 1.266, "door"], [1.262, 1.50, "side"]], post: .310, floor: .245, slim: -.020 },
  seats: { x: X, drop: -.034, slide: .010, bolster: [.046, .070], headrest: "frame", width: .52 },
  rear: { z: .70, drop: -.030, width: 1.26, shelf: [.992, 1.30, 1.78, .060], slim: -.02 },
  spots: { copo: [-.085, .990, -.560], pillar: [-.640, 1.030, -.660], trio: [.290, .945, -.600] },
  colors: { silver: "#84888d", dash: "#2a2c30", panel: "#35383d", lining: "#a19f99", trim: "#1b1c1f", fabric: "#202124", insert: "#2b2c30", vinyl: "#1f2023", carpet: "#141516", alert: "#c8201c", stitch: "#b3141c" },
}

module.exports = folder => save("civico", skin, plan, outer.parts, folder)
