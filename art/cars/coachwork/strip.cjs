// O que aparece quando a dieta tira o forro: lata pintada, portas de fibra e a gaiola.
// Cada pedaço é um nó que o jogo liga e desliga (game/godot/cars/cabin/cabin.gd). As
// medidas saem da chapa do próprio carro: `wall(y, z)` é a parede e `roof(x, z)`, o teto.

const { lerp, clamp, smooth, add, sub, scale, unit, cross, range, span, Soup, roundedBox, lathe, tube, bend } = require("../hatch-v3/shapes.cjs")
const { circle, aim, shift } = require("./forms.cjs")

const both = soup => { const other = new Soup(); for (const [a, b, c] of soup.triangles) other.tri(...[a, c, b].map(([x, y, z]) => [-x, y, z])); return other.join(soup) }

// As medidas que os três pedaços dividem.
function measures({ plan, wall, roof, wheels }) {
  const { belt, cards, floor, slim = 0, post } = plan.doors, low = cards[0][0], high = cards[cards.length - 1][1]
  const shelf = plan.rear?.shelf, end = shelf ? shelf[2] + .01 : plan.back.at(floor + .1) - .004
  const axle = wheels.rear.z, seat = plan.rear ? plan.rear.z : Infinity
  const ground = z => floor + .002 + .105 * smooth((z - seat + .02) / .10)
  const half = (y, z) => Math.min(wall(Math.max(y, .46), z), .9) - .030
  const arch = z => plan.rear ? .30 + Math.sqrt(Math.max(0, .345 ** 2 - (z - axle) ** 2)) : 0
  return { belt, cards, floor, slim, post, low, high, end, axle, seat, ground, half, arch, lip: shelf?.[0], wall, roof, plan }
}

/* ---------- assoalho e porta-malas ---------- */
function floorPan(out, m) {
  const { ground, half, arch, low, high, end, floor, belt, seat, lip, slim } = m
  const edge = z => Math.min(half(.5, z), .735 - slim), zs = span(84, low + .07, end), rib = z => z < seat ? 1 : .6
  const height = (x, z) => {
    const a = Math.abs(x), y = ground(z)
    // Nervuras ao comprido na frente e atravessadas no porta-malas.
    const long = a > .21 && a < edge(z) - .06 ? .0075 * smooth(Math.sin((a - .21) * 66) * 1.4 + .2) : 0, wide = a < edge(z) - .22 ? .0075 * smooth(Math.sin((z - seat) * 52) * 1.4 + .2) : 0
    const well = arch(z) > .31 ? lerp(y, Math.max(arch(z), y), smooth((a - edge(z) + .215) / .035)) : y
    return well + (z < seat ? long * clamp((seat - z) / .08) : wide * clamp((z - seat - .12) / .05) * (well > y + .002 ? 0 : 1)) * rib(z)
  }
  const us = span(64, -1, 1)
  out.sheet.grid(zs.map(z => us.map(u => { const x = u * edge(z); return [x, height(x, z), z] })))
  // Parede de fogo, por baixo do painel.
  out.sheet.grid([[floor, low + .08], [floor + .09, low - .02], [.9, low - .08]].map(([y, z]) => [-edge(low + .1), 0, edge(low + .1)].map(x => [x, y, z])))
  // Túnel de lata, com a travessa dos bancos.
  const hump = z => bend([[-.168, floor - .004], [-.123, .406], [.123, .406], [.168, floor - .004]], .05, 5).map(([x, y]) => [x, y, z])
  out.sheet.grid(span(4, low + .0, Math.min(seat, end - .02)).map(hump))
  for (const s of [-1, 1]) for (const z of [-.16, .25]) out.sheet.join(shift(roundedBox([edge(0) - .17, .030, .055], .010, 2), [s * (edge(0) + .17) / 2, floor + .014, z]))
  // Lados do porta-malas, do assoalho até a cintura, com os furos da fábrica.
  if (high + .02 < end) {
    const row = z => { const top = belt(Math.min(z, high + .1)) - .01; return span(12, 0, 1).map(t => { const y = lerp(height(edge(z), z) - .01, top, t); return [Math.min(half(y, z), edge(z) + .05) + .004, y, z] }) }
    const side = new Soup(); side.grid(span(16, high - .03, end).map(row)); out.sheet.join(both(side))
  }
  // Fundo do porta-malas ou a parede atrás dos bancos, com duas nervuras.
  const top = lip ?? m.plan.back.high, back = y => (lip ? end : m.plan.back.at(y) - .006) - .010 * smooth(1 - Math.abs(((y - .5) * 5) % 1 - .5) / .16)
  out.sheet.grid(span(26, ground(end) - .01, top).map(y => span(20, -1, 1).map(u => [u * (half(y, Math.min(end, 2.0)) + .004), y, back(y)])))
  // Manta asfáltica que não quis sair, chicote e as fitas que o seguram.
  for (const [x, z, w, d] of [[.42, -.34, .26, .30], [-.40, .02, .24, .16], [.40, .46, .30, .22]]) if (z < Math.min(seat, end) - .12) {
    out.bitumen.grid(span(10, -d / 2, d / 2).map(c => span(10, -w / 2, w / 2).map(a => [x + a * (1 + .05 * Math.sin(c * 40)), height(x + a * (1 + .05 * Math.sin(c * 40)), z + c + .010 * Math.sin(a * 46)) + .0065, z + c + .010 * Math.sin(a * 46)])))
  }
  const run = span(40, low + .14, Math.min(end - .06, 1.9)).map(z => { const x = -(edge(z) - (arch(z) > .31 ? .225 : .05)); return [x, height(x, z) + .011, z] })
  out.black.join(tube(run, .0075, 7))
  for (let i = 4; i < run.length; i += 6) out.mark.join(tube([add(run[i], [0, 0, -.006]), add(run[i], [0, 0, .006])], .0086, 8))
}
// Travessas do teto nu. A chapa dele é a do forro, em interior.cjs.
function roofRibs(out, { roof, plan }) {
  const from = plan.visor - .02, to = (plan.rear ? plan.rear.shelf[1] : plan.back.at(1)) - .12
  const n = to - from > .9 ? 4 : 2
  for (const z of span(n, from, to).slice(0, -1)) {
    const half = span(40, .62, .3).find(x => roof(x, z) > roof(0, z) - .055) ?? .4, rail = k => span(18, -half, half).map(x => [x, roof(x, z) - .016 - (k === 0 || k === 3 ? 0 : .014), z + [-.030, -.018, .018, .030][k]])
    out.sheet.grid(range(4, rail))
  }
}

/* ---------- portas ---------- */
// A lata de dentro da porta e, por cima, a folha de fibra com puxador de fita.
function doorSkins(out, { belt, cards, floor, half, slim }) {
  const side = new Proxy({}, { get: (own, key) => own[key] ??= new Soup() })
  for (const [from, to, kind] of cards) {
    const inner = (y, z) => Math.min(half(y, z), .715 - slim), rows = span(20, from, to)
    side.sheet.grid(rows.map(z => { const top = belt(z) - .004; return [[inner(top, z) + .016, top], [inner(top, z) - .006, top - .004], ...span(5, top - .03, .47).map(y => [inner(y, z) - .008 * smooth((top - y) / .1), y]), [inner(.46, z) - .002, .30], [inner(.46, z) - .012, floor - .01]].map(([x, y]) => [x, y, z]) }))
    if (to - from < .30) continue
    // Folha de fibra: contorno de cantos redondos, furos de alívio e rebites.
    const [a, b] = [from + .07, to - .05], mid = (a + b) / 2, high = belt(mid) - .07, foot = .345, skin = (y, z, by = 0) => [inner(y, z) - .016 - by, y, z]
    const us = span(18, 0, 1), cut = t => Math.min(1, Math.min(t, 1 - t) / .10), curve = t => 1 - (1 - cut(t)) ** 2
    const sheet = us.map(u => span(10, 0, 1).map(v => { const k = .030 * (1 - Math.sqrt(curve(u))); return skin(lerp(foot + k, high - k + (belt(lerp(a, b, u)) - belt(mid)), v), lerp(a, b, u)) }))
    side.fibre.grid(sheet); side.fibre.grid([sheet[0], sheet[0].map(p => add(p, [.008, 0, 0]))]); side.fibre.grid([sheet[18], sheet[18].map(p => add(p, [.008, 0, 0]))])
    for (const k of [0, 10]) side.fibre.grid([sheet.map(r => r[k]), sheet.map(r => add(r[k], [.008, 0, 0]))])
    for (const u of [1, 5, 9, 13, 17]) for (const v of [1, 9]) side.steel.join(lathe([[.0060, 0], [.0052, .0022], [0, .0030]], 12).place(aim(sheet[u][v], [-1, 0, 0])))
    if (kind !== "door") continue
    // Puxador de fita vermelha e a correia que segura o vidro.
    const loop = (z0, z1, y, drop) => span(12, 0, 1).map(t => skin(y - drop * Math.sin(t * Math.PI), lerp(z0, z1, t), .010 + .020 * Math.sin(t * Math.PI)))
    const ribbon = (path, w) => { side.harness.grid(path.map(p => [add(p, [0, -w, 0]), add(p, [0, w, 0])])); for (const p of [path[0], path[path.length - 1]]) side.steel.join(lathe([[.0090, -.002], [.0080, .003], [0, .004]], 14).place(aim(add(p, [-.001, 0, 0]), [-1, 0, 0]))) }
    ribbon(loop(mid - .02, mid + .20, high - .085, .020), .014); ribbon(loop(a + .10, a + .17, high - .060, .012), .010)
  }
  for (const [material, soup] of Object.entries(side)) out[material].join(both(soup))
}

/* ---------- gaiola ---------- */
// Arco principal atrás dos bancos, pernas pela coluna do para-brisa, X nas portas, no arco
// e no teto, e as escoras até as caixas de roda de trás.
function cage(out, { floor, wall, roof, plan, axle, end }) {
  const R = .0185, { foot, up } = plan.extras, glass = y => foot[2] + (y - foot[1]) * up[2] / up[1]
  const bar = (path, r = R, key = "cage") => out[key].join(tube(path, r, 12))
  const hoopZ = Math.min(.63 + (plan.seats.slide ?? 0), plan.back ? plan.back.at(.9) - .075 : 9)
  const inside = (y, z, by = .052) => Math.min(wall(Math.max(y, .5), z), .78) - by
  const ceiling = z => { const x = span(50, .66, .30).find(q => roof(q, z) > roof(0, z) - .060) ?? .42; return [x - .030, roof(x, z) - .052] }
  const [hx, hy] = ceiling(hoopZ), belt = .92
  const leg = s => [[s * inside(.5, hoopZ, .070), floor + .01, hoopZ], [s * inside(.7, hoopZ, .066), .70, hoopZ], [s * inside(belt, hoopZ), belt, hoopZ], [s * hx, hy, hoopZ]]
  const main = bend([...leg(-1), ...leg(1).reverse()], .09, 6); bar(main, .0200)
  const onLeg = (y, s) => { const [a, b, c, d] = leg(s), [p, q] = y < .7 ? [a, b] : y < belt ? [b, c] : [c, d]; return p.map((v, i) => lerp(v, q[i], clamp((y - p[1]) / (q[1] - p[1])))) }
  // Pernas da frente.
  const topY = foot[1] + up[1] * .0 + (plan.extras.front_opening[2] - foot[1]) * .97, headZ = glass(topY) + .065, [fx, fy] = ceiling(headZ + .03)
  const front = s => {
    const low = foot[1] + .02, zl = glass(low) + .070
    return [[s * hx, hy - .002, hoopZ], [s * lerp(hx, fx, .5), ceiling((hoopZ + headZ) / 2)[1], (hoopZ + headZ) / 2], [s * fx, fy, headZ + .03], [s * (inside(low, zl, .040)), low, zl], [s * inside(.7, zl + .05, .058), .68, zl + .035], [s * inside(.5, zl + .10, .066), floor + .01, zl + .06]]
  }
  for (const s of [-1, 1]) bar(bend(front(s), .075, 6))
  bar([[-fx, fy, headZ + .03], [0, fy + .010, headZ + .025], [fx, fy, headZ + .03]])
  const A = (y, s) => { const f = front(s), [p, q] = y > .68 ? [f[3], f[4]] : [f[4], f[5]]; return p.map((v, i) => lerp(v, q[i], clamp((p[1] - y) / (p[1] - q[1])))) }
  for (const s of [-1, 1]) {
    // Portas: um X, com a chapinha no cruzamento.
    const [a, b, c, d] = [onLeg(.68, s), A(.37, s), onLeg(.36, s), A(.66, s)]
    bar([a, scale(add(a, b), .5).map((v, i) => i ? v : v - s * .004), b]); bar([c, scale(add(c, d), .5).map((v, i) => i ? v : v - s * .004), d])
    for (const p of [[s * inside(.5, hoopZ, .070), floor + .004, hoopZ], front(s)[5]]) {
      out.cage.join(shift(roundedBox([.105, .006, .105], .003, 1), [p[0], floor + .006, p[2]]))
      for (const [x, z] of [[-.038, -.038], [.038, -.038], [-.038, .038], [.038, .038]]) out.steel.join(lathe([[.0085, 0], [.0085, .006], [0, .0066]], 6).place(aim([p[0] + x, floor + .009, p[2] + z], [0, 1, 0])))
    }
    // Espuma onde a cabeça bate.
    const pad = bend(front(s), .075, 6), cut = pad.filter(p => p[2] > headZ + .12 && p[2] < hoopZ - .10 && p[1] > 1.0)
    if (cut.length > 1) out.foam.join(tube(cut, .034, 12))
    else { const m = [front(s)[1], front(s)[2]].map((p, i) => i ? p.map((v, k) => lerp(v, front(s)[1][k], .2)) : p.map((v, k) => lerp(v, front(s)[0][k], .7))); out.foam.join(tube(m, .034, 12)) }
    if (plan.rear) bar([[s * hx * .96, hy - .03, hoopZ], [s * .47, .66, Math.min(axle + .02, end - .16)]])
  }
  // Diagonais do arco, barra dos cintos e o X do teto.
  bar([onLeg(hy - .06, -1), onLeg(.40, 1)]); bar([onLeg(hy - .06, 1), onLeg(.40, -1)])
  bar([onLeg(.90, -1), onLeg(.90, 1)])
  if (plan.rear) { const e = Math.min(axle + .02, end - .16); bar([[hx * .90, hy - .05, hoopZ + .03], [-.45, .68, e - .02]], .0165) }
  const over = s => [[s * hx * .98, hy - .002, hoopZ], [0, roof(0, (hoopZ + headZ) / 2) - .045, (hoopZ + headZ) / 2 + .01], [-s * fx * .98, fy, headZ + .03]]
  for (const s of [-1, 1]) bar(over(s), .0165)
  // Extintor deitado no assoalho do carona.
  const hold = aim([-plan.wheel.at[0], floor + .085, -.30], [1, 0, 0])
  out.red.join(lathe([[0, -.150], [.045, -.146], [.056, -.128], [.056, .105], [.046, .134], [.022, .150], [.018, .160]], 30).place(hold))
  out.steel.join(lathe([[.018, .158], [.018, .176], [.024, .178], [.024, .190], [0, .192]], 18).place(hold))
  out.mark.join(lathe([[.0565, -.055], [.0568, -.054], [.0568, .050], [.0565, .051]], 30).place(hold))
  for (const x of [-.085, .070]) out.steel.join(lathe([[.0570, x - .011], [.0590, x - .010], [.0590, x + .010], [.0570, x + .011]], 30).place(hold))
  for (const x of [-.085, .070]) out.black.join(roundedBox([.022, .060, .045], .004, 1).place(p => add(p, [-plan.wheel.at[0] + x, floor + .026, -.30])))
}

const MATERIALS = { sheet: "#b9bcc0", bitumen: "#191a1c", fibre: "#2a2c30", steel: "#a9adb2", cage: "#c9ccd0", foam: "#141517", red: "#a81820" }

module.exports = { measures, floorPan, roofRibs, doorSkins, cage, MATERIALS }
