// Interior do Xodó Único Mil: painel de prateleira aberta, caixa de instrumentos com um
// satélite de teclas de cada lado, volante de dois raios caídos e tecido quadriculado.
// Referências no README.

const { lerp, smooth, add, range, span, roundedBox, lathe, tube, frame } = require("../hatch-v3/shapes.cjs")
const { save, windows, fascia, binnacle, tunnel } = require("./interior.cjs")
const { HEART } = require("./xodo.cjs")
const outer = require("./unico.cjs")

const { skin, onScreen, side, loop, chain, lines } = outer
const X = -.345, EYE = [X, 1.175, .25], BELT = .930
const STACK = { at: [0, .690, -.470], tilt: -8 }
const stack = frame(STACK.at, STACK.tilt)

/* ---------- casca ---------- */
const rev = path => [...path].reverse()
const { glassSide, glassTop, glassFoot, roofLine, roofRear, gateSide } = lines
const cut = gateSide.findIndex(p => p[1] < .955), edge = gateSide.slice(0, cut + 1), tailEnd = edge[edge.length - 1]
const sash = side([[tailEnd[2] - .02, tailEnd[1] - .02], ...span(30, 1.45, -.68).map(z => [z, BELT - .02])], .05)
const lidFoot = span(20, tailEnd[0], 0).slice(1).map(x => skin.at("rear", [x, tailEnd[1]]))
const regions = [
  { from: "screen", material: "panel", outline: loop(chain(rev(glassTop), rev(glassSide), rev(glassFoot))), holes: [lines.shieldPane] },
  { from: "top", material: "lining", outline: loop([...rev(glassTop), ...roofLine, ...roofRear.slice(1)]) },
  { from: "roofside", material: "panel", pair: true, outline: [...glassSide, ...roofLine, ...edge.slice(1), ...sash], holes: [lines.doorGlass, lines.rearPane] },
  { from: "hatch", material: "panel", outline: loop([...rev(roofRear), ...edge.slice(1), ...lidFoot]), holes: [lines.lidPane] },
]
const panes = [
  { name: "Front", from: "screen", outline: lines.shieldPane },
  { name: "Side", from: "side", outline: lines.doorGlass, wide: .014 },
  { name: "Side", from: "side", outline: lines.rearPane },
  { name: "Rear", from: "hatch", outline: lines.lidPane },
]
const wipers = { L: [-.50, .62], R: [.06, .52] }
const base = x => onScreen([[x, 1.010], [x, 1.011]])[0]
const up = onScreen([[0, 1.010], [0, 1.24]])
const extras = windows(skin, {
  front: lines.shieldPane, rear: lines.lidPane, screen: k => k ? up[up.length - 1] : up[0], wipers,
  side: { points: [...lines.doorGlass, ...lines.rearPane], opening: [.945, 1.315, -.48, 1.33], slopes: [-.20, .97, 1.165, 1.95], post: [.384, .506] },
})

/* ---------- painel ---------- */
const WHEEL = { at: [X, .902, -.305], tilt: -24, radius: .190, figure: HEART, spokes: [206, 334], wide: .064, pad: [[-.046, .052, .012], [.046, .052, .012], [.066, -.050, .016], [-.066, -.050, .016]] }
const GEAR = [0, .445, -.17]
function dashboard(out) {
  const at = (x, [z, y]) => [x, y, z - .020 * (x / .7) ** 2 * smooth((z + .8) / .3)]
  // A tampa desce até o fundo da prateleira, e a beirada sobe de novo.
  fascia(out, {
    profile: [[-.88, .985], [-.80, .975], [-.70, .955], [-.590, .885], [-.545, .872], [-.510, .902], [-.462, .902], [-.436, .876], [-.440, .820], [-.480, .800], [-.500, .690], [-.550, .600], [-.66, .550]],
    radius: .016, half: .715, split: .808, at,
  })
  binnacle(out, { x: X, y: .895, z: -.478, back: -.745, wide: .200, high: .142, square: 7, lean: .030, thick: .965 })
  // Satélites: uma caixa de cada lado, ao alcance dos dedos.
  for (const s of [-1, 1]) {
    out.dash.join(roundedBox([.070, .122, .125], .010, 3).place(p => add(p, [X + s * .236, .948, -.492])))
    out.black.join(roundedBox([.058, .106, .010], .004).place(p => add(p, [X + s * .236, .948, -.429])))
    for (const [i, y] of span(2, .982, .914).entries()) {
      out.panel.join(roundedBox([.046, .027, .012], .004).place(p => add(p, [X + s * .236, y, -.424])))
      out[i === 0 && s > 0 ? "alert" : "mark"].join(roundedBox([.011, .003, .002], .0008, 1).place(p => add(p, [X + s * .236, y + .004, -.4172])))
    }
  }
  // Cinzeiro que corre na beirada, porta-luvas e as caixas das pontas.
  out.panel.join(roundedBox([.110, .046, .070], .010, 3).place(p => add(at(.145 + p[0], [-.456, .892 + p[1]]), [0, 0, p[2]])))
  out.black.join(roundedBox([.074, .006, .040], .002, 1).place(p => add(at(.145 + p[0], [-.456, .917 + p[1]]), [0, 0, p[2]])))
  out.dash.join(roundedBox([.100, .125, .120], .030, 4).place(p => add(at(.640 + p[0], [-.492, .880 + p[1]]), [0, 0, p[2]])))
  out.black.join(roundedBox([.020, .034, .008], .008, 3).place(p => add(at(.640 + p[0], [-.432, .910 + p[1]]), [0, 0, p[2]])))
  out.panel.join(roundedBox([.385, .105, .020], .006).place(p => add(at(.385 + p[0], [-.487, .738 + p[1]]), [0, 0, p[2]])))
  out.black.join(roundedBox([.046, .018, .012], .004).place(p => add(at(.385 + p[0], [-.474, .775 + p[1]]), [0, 0, p[2]])))

  const column = frame(WHEEL.at, WHEEL.tilt)
  out.black.join(roundedBox([.084, .072, .15], .012, 3).place(p => column(add(p, [0, -.004, -.125]))))
  for (const s of [-1, 1]) out.black.join(tube([[s * .03, .01, -.085], [s * .1, .010, -.08], [s * .170, .012, -.065]], t => lerp(.0065, .011, t), 8).place(column))

  // Miolo: duas grades de ar, o comando deslizante e o vão do rádio.
  const put = (soup, x, y, z = 0) => soup.place(p => stack(add(p, [x, y, z])))
  out.panel.join(put(roundedBox([.212, .262, .13], .008, 3), 0, -.005, -.066))
  for (const x of [-.050, .050]) {
    out.black.join(put(roundedBox([.090, .068, .006], .004), x, .080, .001))
    for (const v of span(4, -.024, .024)) out.panel.join(put(roundedBox([.082, .0030, .012], .001, 1), x, .080 + v, .004))
    for (const u of span(5, -.032, .032)) out.panel.join(put(roundedBox([.0030, .060, .010], .001, 1), x + u, .080, .005))
  }
  out.gloss.join(put(roundedBox([.190, .058, .008], .003), 0, .004))
  out.black.join(put(roundedBox([.130, .006, .003], .001, 1), .010, -.004, .005))
  out.mark.join(put(roundedBox([.100, .002, .002], .0006, 1), .010, .016, .0045))
  out.black.join(put(roundedBox([.012, .022, .020], .003), .044, -.004, .012))
  out.gloss.join(put(roundedBox([.186, .054, .012], .003), 0, -.066, .001))
  for (const x of [-.076, .076]) out.black.join(put(lathe([[0, .024], [.010, .024], [.012, .020], [.0128, .004]], 24), x, -.066, .002))
  for (const i of range(5, k => k)) out.panel.join(put(roundedBox([.0165, .0075, .008], .002, 1), -.038 + i * .019, -.085, .009))
  tunnel(out, { from: -.30, to: -.04, wide: .15 })
  // Extintor vermelho no pé do carona.
  const hang = p => add(p, [.330, .455, -.520])
  out.alert.join(lathe([[0, -.115], [.030, -.112], [.036, -.100], [.036, .080], [.028, .104], [.012, .112]], 26).place(([x, y, z]) => hang([x, z, -y])))
  out.black.join(lathe([[.013, .108], [.013, .136], [0, .138]], 16).place(([x, y, z]) => hang([x, z, -y])))
  out.black.join(roundedBox([.018, .010, .070], .003).place(p => hang(add(p, [0, .138, .020]))))
  out.chrome.join(lathe([[.0375, -.030], [.0385, -.024], [.0385, -.012], [.0375, -.006]], 26).place(([x, y, z]) => hang([x, z, -y])))
}

const plan = {
  regions, panes, wipers, dashboard, extras: { ...extras, dash: "#9fe07a" }, onScreen: base,
  eye: EYE, wheel: WHEEL, gear: GEAR, gaiter: "rubber", handbrake: [.02, .455, .2], inner: [0, 1.258, -.150], stalk: [0, 1.312, -.345], visor: -.125,
  cluster: { at: [X, .964, -.592], tilt: -12 },
  radio: { at: stack([0, -.0595, .0078]), tilt: STACK.tilt },
  mirror: { at: [.800, .985, -.530], size: [.066, .043], root: [.690, .965, -.545], material: "trimOutside", round: .35 },
  hood: [-.80, .62],
  doors: { belt: () => BELT + .002, cards: [[-.75, .420, "door"], [.440, 1.32, "side"]], post: .45, floor: .26 },
  seats: { x: X, drop: -.020, headrest: "pad", width: .49 },
  rear: { z: .64, drop: -.02, width: 1.20, shelf: [.945, 1.27, 1.60] },
  spots: { copo: [.050, 1.020, -.640], pillar: [-.580, 1.040, -.48], trio: [.330, .935, -.560] },
  colors: { dash: "#2a2c30", panel: "#34373b", lining: "#b9b5ab", trim: "#1d1e21", fabric: "#33363b", insert: "#8b8d8e", vinyl: "#2a2c30", carpet: "#1b1c1e", alert: "#c41a1c" },
}

module.exports = folder => save("unico", skin, plan, outer.parts, folder)
