// O que o interior de todo carro desta pasta tem: casca com colunas e vidros,
// forros de porta, bancos, espelhos, limpadores e as peças da oficina. Cada
// carro traz o painel e as medidas dele. Os nomes dos nós são os que o jogo
// procura (game/godot/cars/cabin/cabin.gd). Metros, +X à direita, frente em -Z.

const fs = require("node:fs")
const path = require("node:path")
const {
  lerp, clamp, smooth, add, sub, scale, dot, cross, unit, range, span, deg, Soup, roundedBox, lathe, tube, bend, turnX, frame, tiltX, facing,
} = require("../hatch-v3/shapes.cjs")
const stock = require("../hatch-v3/cabin.cjs")
const cockpit = require("../hatch-v3/cockpit.cjs")
const { toGLB } = require("../hatch-v3/hatch.js")
const { Mesh, corners, dense } = require("./skin.cjs")
const { emblem, stamped, loose: soupOf } = require("./details.cjs")
const levers = require("./levers.cjs")
const strip = require("./strip.cjs")

// Para pedir só um pedaço a quem desenha vários: o resto cai aqui e some.
const NOWHERE = new Proxy({}, { get: () => new Soup() })

const mirrored = soup => {
  const other = new Soup()
  for (const [a, b, c] of soup.triangles) other.tri(...[a, c, b].map(([x, y, z]) => [-x, y, z]))
  return other
}
const both = soup => mirrored(soup).join(soup)

/* ---------- casca: teto, colunas e vidros ---------- */
// `regions` são pedaços da chapa vistos por dentro, com as janelas recortadas, e
// `panes`, os vidros. Os do lado vêm só do direito.
function shell(skin, { regions, panes }, out) {
  const bare = { gap: 0, bevel: 0, wall: false, turn: 14 }
  for (const { from, outline, holes = [], material, pair, halved, sink = .02 } of regions) {
    const soup = soupOf(skin.panel(new Mesh(), { ...bare, from, outline, holes, halved, sink, step: .06 }))
    out[material].join(pair ? both(soup) : soup)
  }
  for (const { name, from, outline, wide = .021, pair = name === "Side" } of panes) {
    const glass = soupOf(skin.panel(new Mesh(), { ...bare, from, outline, sink: .003, step: .09 }))
    out["glass" + name].join(pair ? both(glass) : glass)
    // Acabamento que cobre a beirada do vidro e a quina do recorte.
    const n = outline.length, normals = outline.map(p => skin.normal(p)), middle = scale(outline.reduce(add), 1 / n)
    const ring = depth => outline.map((p, i) => sub(p, scale(normals[i], depth)))
    const outward = outline.map((p, i) => {
      const o = unit(cross(sub(outline[(i + 1) % n], outline[(i + n - 1) % n]), normals[i]))
      return dot(o, sub(p, middle)) > 0 ? o : scale(o, -1)
    })
    const push = (base, k) => base.map((p, i) => add(p, scale(outward[i], k)))
    const soup = new Soup()
    soup.grid([ring(.002), ring(.02), push(ring(.028), .005), push(ring(.028), wide), push(ring(.012), wide + .006)], true)
    out.trim.join(pair ? both(soup) : soup)
  }
}

/* ---------- painel ---------- */
// Perfil [z, y] do painel levado de porta a porta; `at(x, ponto)` curva ele.
// Acima de `split` é a parte macia; abaixo, o plástico claro.
function fascia(out, { profile, radius, half, split, at, soft = "dash", hard = "panel", columns = 56 }) {
  const outline = bend(profile, radius)
  const rows = span(columns, -half, half).map(x => outline.map(p => at(x, p)))
  const top = outline.filter(([, y]) => y > split).length
  out[soft].grid(rows.map(r => r.slice(0, top)))
  out[hard].grid(rows.map(r => r.slice(top - 1)))
}
// Capelinho dos mostradores: borda, túnel e fundo. `square` 2 é redondo e 8, caixa.
function binnacle(out, { x, y, z, back, wide, high, square, lean = .025, material = "dash", thick = .955 }) {
  const row = (at, grow, t) => {
    const w = lerp(wide * .87, wide, t) * grow, h = lerp(high * .14, high, t) * grow
    return range(33, i => {
      const a = i / 32 * Math.PI, c = Math.cos(a), s = Math.sin(a)
      return [x - Math.sign(c) * Math.abs(c) ** (2 / square) * w, y + s ** (2 / square) * h, at - lean * (1 - s)]
    })
  }
  const rise = at => smooth((at - back) / ((z - back) * .7))
  out[material].grid([...span(10, back, z - .012).map(at => row(at, 1, rise(at))), row(z, .985, 1), row(z + .005, thick, 1)])
  out.black.grid([row(z + .005, thick, 1), row(z - .004, thick - .03, 1), row(z - .142, thick - .085, 1)])
  out.black.fan(row(z - .142, thick - .085, 1))
}
// Saída de ar redonda, com aletas que acompanham o círculo.
function roundVent(out, place, r) {
  const turned = soup => soup.place(place)
  out.gloss.join(turned(lathe([[r * 1.12, -.012], [r * 1.14, .004], [r * 1.06, .009], [r, .006], [r * .97, -.016]], 36)))
  out.black.join(turned(lathe([[r * .98, -.015], [0, -.015]], 30)))
  for (const t of [-.62, -.31, 0, .31, .62]) {
    const wide = Math.sqrt(1 - t * t) * r * 1.9
    out.panel.join(turned(roundedBox([wide, .0024, .016], .001, 1).place(p => add(turnX(20)(p), [0, t * r, -.002]))))
  }
  out.panel.join(turned(lathe([[.0075, .002], [.007, .009], [0, .010]], 16)))
}
// Saída de ar retangular de cantos redondos, com aletas deitadas.
function boxVent(out, place, [w, h], slats = 5) {
  const turned = soup => soup.place(place)
  out.gloss.join(turned(roundedBox([w + .010, h + .010, .014], h * .24, 3)))
  out.black.join(turned(roundedBox([w, h, .016], h * .22, 3)))
  for (const y of span(slats - 1, -h * .36, h * .36)) out.panel.join(turned(roundedBox([w * .95, .0024, .012], .001, 1).place(p => add(turnX(18)(p), [0, y, .006]))))
  out.panel.join(turned(roundedBox([.022, .006, .010], .002, 1).place(p => add(p, [0, 0, .013]))))
}
const knob = (r, high) => lathe([[0, high], [r * .78, high], [r * .89, high - .004], [r, .006], [r * 1.1, .005]], 26)

/* ---------- portas ---------- */
// `cards` são os forros de um lado: [de, até, "door" ou "side"]. `slim` é quanto a
// cabine é mais estreita, de cada lado, que a dos carros quadrados. Os forros saem em
// `forros`, os cintos em `cintos` e o carpete em `chão`: cada um é um nó do jogo.
function doors(wall, { belt, cards, post, floor, slim = 0 }, { lining = NOWHERE, belts = NOWHERE, carpet = NOWHERE }) {
  const [lowZ, highZ] = [cards[0][0], cards[cards.length - 1][1]]
  const half = new Proxy({}, { get: (own, key) => own[key] ??= new Soup() })
  const card = z => {
    const by = belt(z), bx = wall(by, z), near = smooth((-z - .45) / .35)
    return bend([
      [bx - .012 + slim, by - .01], [bx - .05 + slim, by + .012], [.688 - near * .012, by - .004], [.676, by - .115], [.694, by - .165],
      [.694, .5], [.68, .46], [.684, .3], [.67, floor - .005],
    ], .016, 3).map(([x, y]) => [x, y, z])
  }
  for (const [from, to, kind] of cards) {
    const rows = span(26, from, to).map(card), split = Math.round(rows[0].length * .56)
    half.dash.grid(rows.map(r => r.slice(0, split)))
    half.panel.grid(rows.map(r => r.slice(split - 1)))
    // Tecido no meio, com o mesmo padrão do banco. Pedaço curto fica liso.
    const [a, b] = [from + .16, Math.min(to - .07, 1.0)], arm = (a + b) / 2 + .02, high = belt(arm) - .1
    if (b - a < .15) continue
    half.insert.join(roundedBox([.012, .17, b - a], .005).place(p => add(p, [.692, high - .155, (a + b) / 2])))
    const rest = kind === "door" ? .34 : .30
    half.dash.join(roundedBox([.07, .042, rest], .017, 3).place(([x, y, z]) => [.668 + x, high - .215 + y + .012 * Math.cos(z * 9), arm + z]))
    if (kind === "door") {
      half.chrome.join(roundedBox([.012, .02, .085], .006).place(p => add(p, [.672, high, a + .06])))
      half.black.join(roundedBox([.008, .036, .115], .004).place(p => add(p, [.68, high, a + .06])))
      const crank = [.678, high - .295, a + .13]
      half.black.join(lathe([[0, .02], [.02, .018], [.023, 0]], 20).place(([x, y, z]) => add([-z, y, x], crank)))
      half.black.join(tube([[-.018, 0, 0], [-.024, -.02, .035], [-.026, -.042, .08]], .0068, 8).place(p => add(p, crank)))
      half.rubber.join(lathe([[0, .034], [.0105, .032], [.012, .018], [.009, 0]], 14).place(([x, y, z]) => add([-.026 - z, y - .042, x + .08], crank)))
      half.panel.join(roundedBox([.05, .1, (b - a) * .72], .014).place(p => add(p, [.675, .345, arm + .04])))
    } else {
      // Cinzeiro de quem vai atrás.
      half.black.join(roundedBox([.014, .03, .075], .005).place(p => add(p, [.684, high - .02, arm - .16])))
    }
    const horn = kind === "door" ? [.4, a + .11] : [.42, arm]
    half.black.join(lathe([[0, .006], [.062, .008], [.07, .012], [.075, .004]], 30).place(([x, y, z]) => [.685 - z, horn[0] + y, horn[1] + x]))
  }
  const finish = (bins, out) => { for (const [material, soup] of Object.entries(bins)) out[material].join(both(slim ? soup.place(([x, y, z]) => [x - slim, y, z]) : soup)) }
  finish(half, lining)
  // Cinto na coluna, com a argola em cima.
  const held = { strap: new Soup(), black: new Soup() }
  const side = y => Math.min(wall(Math.max(y, belt(post)), post) - .036 + slim, .68)
  const high = belt(post) + .27, strap = [[side(high), high, post - .02], [side(belt(post)), belt(post) + .02, post - .02], [.66, .62, post - .035], [.62, .42, post - .045]]
  held.strap.grid(strap.map(p => [add(p, [0, 0, -.023]), add(p, [0, 0, .023])]))
  held.black.join(roundedBox([.018, .05, .075], .007).place(p => add(p, [side(high) - .006, high + .005, post - .02])))
  finish(held, belts)

  const wide = span(8, lowZ - .08, highZ)
  const edge = .69 - slim
  carpet.carpet.grid(wide.map(z => [-edge, 0, edge].map(x => [x, floor, z])))
  carpet.carpet.grid([[floor, lowZ + .08], [floor + .09, lowZ - .02], [.9, lowZ - .08]].map(([y, z]) => [-edge, 0, edge].map(x => [x, y, z])))
  // Forro dos pés, do painel até a parede do motor.
  for (const x of [slim - .70, .70 - slim]) lining.carpet.grid([lowZ - .10, lowZ + .06].map(z => [floor - .01, .92].map(y => [x, y, z])))
}
function pedals(out, x) {
  for (const [far, w, h] of [[.09, .042, .1], [-.015, .062, .052], [-.115, .062, .052]]) {
    out.rubber.join(roundedBox([w, h, .014], .005).place(p => add(turnX(-38)(p), [x + far, .4, -.655])))
    out.black.join(tube([[x + far, .4, -.665], [x + far, .52, -.74]], .007, 6))
  }
}
// Console baixo. O carpete do túnel e a coifa da alavanca têm nós próprios.
const HUMP = z => bend([[-.17, .27], [-.125, .41], [.125, .41], [.17, .27]], .05, 5).map(([x, y]) => [x, y, z])
function tunnel(out, { from, to, wide = .2 }) {
  out.panel.join(roundedBox([wide, .07, to - from], .022, 3).place(p => add(p, [0, .42, (from + to) / 2])))
}

/* ---------- bancos ---------- */
// `headrest` é "pad", o encosto cheio, ou "frame", o vazado dos esportivos. `drop` e
// `slide` descem e andam o banco inteiro. `place` é −1 para o motorista e 1 para o carona.
function seat(into, place, { x, drop = 0, slide = 0, bolster = [.035, .05], headrest = "pad", width = .5 }) {
  const out = Object.fromEntries(Object.keys(into).map(k => [k, new Soup()]))
  const side = -place * x
  stock.cushion(out, width, .5, .13, bolster[0], 5, ([u, y, z]) => [side + u, .4 + drop + y + .035 * (1 - z / .5), -.2 + z])
  const lean = p => add(turnX(-72)(p), [side, .46 + drop, .235])
  stock.cushion(out, width, .62, .085, bolster[1], 7, ([u, y, z]) => lean([u * (1 - .16 * smooth((z - .34) / .28)), y, z]))
  if (headrest === "pad") out.vinyl.join(roundedBox([.27, .085, .17], .038, 4).place(p => lean(add(p, [0, .05, .745]))))
  else {
    const loop = bend([[0, .05, .66], [-.125, .05, .66], [-.105, .05, .84], [.105, .05, .84], [.125, .05, .66], [0, .05, .66]], .045, 6).slice(0, -1)
    out.vinyl.join(tube(loop, .026, 12, true).place(lean))
    for (const h of [.72, .765]) out.black.join(tube([[-.11, .05, h], [.11, .05, h]], .004, 6).place(lean))
  }
  for (const s of [-.055, .055]) out.chrome.join(tube([[s, .045, .6], [s, .045, .7]], .006, 8).place(lean))
  out.black.join(roundedBox([.42, .1 + Math.min(drop, 0), .46], .02).place(p => add(p, [side, .335 + drop / 2, .04])))
  for (const key in out) into[key].join(slide ? out[key].place(p => add(p, [0, 0, slide])) : out[key])
}
function rearSeat(out, wall, { z, drop = 0, width = 1.24, shelf, slim = 0 }) {
  stock.cushion(out, width, .46, .13, .012, 5, ([u, y, v]) => [u, .38 + drop + y + .03 * (1 - v / .46), z + v])
  const back = p => add(turnX(-66)(p), [0, .43 + drop, z + .43])
  stock.cushion(out, width, .56, .09, .012, 7, back)
  // Bagagito de lado a lado, e o forro escuro entre ele e o assoalho.
  const [y, from, to, lift = .07] = shelf, half = at => wall(y, at) - .012
  const across = (at, h = 0) => [-1, 0, 1].map(s => [s * half(at), y + h, at])
  out.panel.grid([across(from, -.022), ...span(12, from, to).map(at => across(at)), across(to, lift)])
  const deep = z + .70
  out.carpet.grid([.24, y].map(h => [slim - .76, 0, .76 - slim].map(x => [x, h, deep])))
}

// Cabine de picape: no lugar do banco de trás, a parede, em z = `at(y)`, e o
// estepe em pé atrás do carona. Conta como banco de trás: a dieta tira os dois.
function backWall(out, wall, { at, low, high, spare }) {
  const row = y => [-1, 0, 1].map(s => [s * (wall(Math.max(y, .5), at(y)) - .012), y, at(y)]), split = lerp(low, high, .72)
  out.carpet.grid(span(6, low, split).map(row))
  out.panel.grid(span(4, split, high).map(row))
  const lean = p => add(turnX(-14)(p), spare)
  out.rubber.join(lathe([[.186, -.078], [.215, -.088], [.262, -.084], [.284, -.064], [.284, .064], [.262, .084], [.215, .088], [.186, .078]], 44).place(lean))
  out.panel.join(lathe([[.186, .074], [.178, .070], [.170, .030], [.120, .018], [.095, .040], [.034, .040], [.030, .022], [0, .022]], 36).place(lean))
  // Borboleta que prende a roda.
  out.black.join(lathe([[.026, .022], [.024, .050], [.010, .056], [0, .056]], 16).place(lean))
}

/* ---------- o que se vê de fora ---------- */
// Capô recortado das peças prontas da pista, e retrovisores com a concha aberta.
// `hood` é [até que z, acima de que altura, até que z vão as peças pretas].
function outside(parts, { hood, mirror }, out) {
  for (const part of parts) {
    if (!["pintura", "preto"].includes(part.material) || part.name.includes("Wheel")) continue
    const { positions: P, indices: I } = part
    for (let i = 0; i < I.length; i += 3) {
      const t = [0, 1, 2].map(k => [0, 1, 2].map(axis => P[I[i + k] * 3 + axis]))
      const [, y, z] = scale(t.reduce(add), 1 / 3)
      if (z < (part.material === "preto" ? hood[2] ?? hood[0] : hood[0]) && y > hood[1]) out[part.material === "pintura" ? "pintura" : "trimOutside"].tri(...t)
    }
  }
  const { at: [mx, my, mz], size: [w, h], root, material, round, arm = "trimOutside", thick = [.022, .032] } = mirror
  for (const side of [-1, 1]) {
    const at = [side * mx, my, mz], place = stock.plane(at, stock.mirrorNormal(at, stock.sideSight(side)))
    const ring = (f, z) => bend([[-w * f, 0], [-w * f, h * f], [w * f, h * f], [w * f, -h * f], [-w * f, -h * f], [-w * f, 0]], h * round, 6).map(([x, y]) => place([x, y, z]))
    out.trimOutside.grid([ring(1, -.002), ring(1.006, .006), ring(1.07, .008), ring(1.1, .002)])
    out[material].grid([ring(1.1, .002), ring(1.09, -.03), ring(.96, -.052), ring(.6, -.066), ring(.02, -.07)])
    out[arm].join(tube([[side * (mx - .06), my - .03, mz - .035], [side * lerp(root[0], mx, .4), lerp(root[1], my, .4), root[2]], [side * root[0], root[1], root[2]]], t => lerp(...thick, t), 12))
  }
}

/* ---------- volantes ---------- */
const circle = (n, r, z = 0) => range(n, i => [r * Math.cos(i / n * Math.PI * 2), r * Math.sin(i / n * Math.PI * 2), z])
// Aro de espuma com raios largos e almofada no meio. `buttons` põe a buzina em
// quatro botões redondos, um na raiz de cada raio. `pad` é [largura, altura] ou o
// contorno dela, em [x, y, raio do canto]. `drill` faz os raios de metal, com
// tantos furos em cada um.
function wheelWith({ radius, spokes, wide, pad, buttons, drill = 0, figure }) {
  return out => {
    out.leather.join(tube(circle(64, radius), .0155, 14, true))
    for (const a of spokes) {
      const c = Math.cos(deg(a)), s = Math.sin(deg(a)), long = radius - .035
      // O raio de chapa é reto; o de espuma faz a curva.
      const sunk = r => -.03 * (drill ? clamp((radius - r) / long) : smooth((radius - .02 - r) / .1))
      out[drill ? "chrome" : "black"].join(roundedBox([long, wide, drill ? .005 : .018], drill ? .002 : .008).place(([x, y, z]) => {
        const r = .035 + x + long / 2, w = y * lerp(1.45, .85, r / radius)
        return [r * c - w * s, r * s + w * c, z + sunk(r)]
      }))
      for (const r of drill ? span(drill - 1, radius * .46, radius * .80) : []) {
        out.black.join(lathe([[lerp(.0115, .0085, r / radius), .0032], [0, .0032]], 22).place(([x, y, z]) => [r * c + x, r * s + y, sunk(r + x * c + y * s) + z]))
      }
      if (buttons) {
        const at = [c * .092, s * .092, -.016]
        out.gloss.join(lathe([[.0165, 0], [.016, .006], [.013, .008], [0, .0085]], 24).place(p => add(p, at)))
        out.chrome.join(lathe([[.0175, -.002], [.0178, .003], [.0165, .004]], 24).place(p => add(p, at)))
      }
    }
    const [w, h] = pad
    out.panel.join(Array.isArray(w)
      ? soupOf(stamped({ outline: dense(corners(pad, .02, 8), .008, true), rise: (x, y) => .003 - 1.6 * x * x - 1.2 * y * y, depth: .05, step: .02, bevel: .006 }))
      : roundedBox([w, h, .05], .02, 4).place(([x, y, z]) => [x * (1 + y * 1.4), y - .006, z - .026 + .006 * Math.cos(x * 16)]))
    const { metal, dark } = emblem(figure, .019), lift = p => add(p, [0, 0, .003])
    out.chrome.join(metal.place(lift)); out.gloss.join(dark.place(lift))
  }
}

// A coifa sanfonada de borracha, de carro antigo.
function rubberBoot(out) {
  out.rubber.join(lathe([[.060, .006], [.056, .016], [.045, .028], [.049, .037], [.035, .054], [.039, .062], [.024, .082], [.014, .096], [.0095, .104]], 32).place(([x, y, z]) => [x, z, -y * 1.08]))
}

/* ---------- montagem ---------- */
/* `plan` tem as medidas do carro: ver seta-cabin.cjs. `parts` são as peças de
   fora, para o capô. Grava <id>-cabin.glb com, no nó Cabin, o que os shaders
   precisam saber das janelas. */
function save(id, skin, plan, parts, folder) {
  const colors = { ...stock.MATERIALS, ...strip.MATERIALS, ...plan.colors }, list = [], groups = []
  const group = (name, fill, at = [0, 0, 0], rotation, extras) => {
    const bin = Object.fromEntries(Object.keys(colors).map(k => [k, new Soup()])), children = []
    fill?.(bin)
    for (const [material, soup] of Object.entries(bin)) {
      if (!soup.triangles.length) continue
      children.push(list.length)
      const part = { name: `${name}_${material}`, material, ...soup.bake() }
      if (!part.positions.every(Number.isFinite) || !part.normals.every(Number.isFinite)) throw Error(part.name)
      list.push(part)
    }
    groups.push({ name, translation: at, rotation, children: children.length ? children : undefined, extras })
  }
  const wall = (y, z) => skin.at("side", [-z, y])?.[0] ?? .7
  // Fora do teto de um carro estreito não há chapa: conta como muito baixo.
  const roof = (x, z) => skin.at("top", [x, -z])?.[1] ?? -9
  const { eye, wheel, cluster, gear, lever = 1, handbrake, inner, wipers, radio } = plan
  const linings = plan.regions.filter(r => r.material === "lining")
  group("Cabin", out => {
    shell(skin, { ...plan, regions: plan.regions.filter(r => r.material !== "lining") }, out)
    plan.dashboard(out)
    doors(wall, plan.doors, { belts: out })
    pedals(out, eye[0])
    if (plan.gaiter !== "rubber") levers.collar(out, gear)
    const housing = stock.plane(inner, stock.mirrorNormal(inner, stock.INNER_SIGHT))
    out.black.join(roundedBox([.236, .068, .03], .014, 3).place(([x, y, z]) => housing([x, y, z - .0165])))
    out.black.join(tube([add(inner, [0, 0, -.03]), plan.stalk], .008, 8))
    const lampZ = plan.lamp ?? .42, lamp = [0, roof(0, lampZ) - .022, lampZ]
    out.panel.join(roundedBox([.13, .02, .07], .008).place(p => add(p, lamp)))
    out.mark.join(roundedBox([.08, .008, .045], .003).place(p => add(p, add(lamp, [0, -.011, 0]))))
    // Quebra-sóis rentes ao teto e alça do carona.
    for (const side of [-1, 1]) out.lining.join(roundedBox([.3, .015, .13], .007).place(([x, y, z]) => {
      const [px, pz] = [side * (.31 + x), plan.visor + z]
      return [px, roof(px, pz) - .034 + y, pz]
    }))
  }, undefined, undefined, { ...plan.extras, up: undefined, up_glass: plan.extras.up, seat: [wheel.at[0], plan.seats.drop ?? 0, plan.seats.slide ?? 0], lever: (lever - 1) * .245 })
  // O que a dieta tira, cada coisa num nó, e o que aparece debaixo dela.
  group("Headliner", out => shell(skin, { regions: linings, panes: [] }, out))
  group("DoorCards", out => doors(wall, plan.doors, { lining: out }))
  group("Carpet", out => { doors(wall, plan.doors, { carpet: out }); out.carpet.grid([HUMP(-.82), HUMP(plan.back ? .6 : Math.min(1, plan.rear.z + .35))]) })
  group("SeatRear", out => plan.rear ? rearSeat(out, wall, plan.rear) : backWall(out, wall, plan.back))
  const nude = strip.measures({ plan, wall, roof, wheels: parts.wheels })
  group("BareFloor", out => strip.floorPan(out, nude))
  group("BareRoof", out => {
    shell(skin, { regions: linings.map(r => ({ ...r, material: "sheet", sink: .012 })), panes: [] }, out)
    strip.roofRibs(out, nude)
  })
  group("DoorPanels", out => strip.doorSkins(out, nude))
  group("Cage", out => strip.cage(out, nude))
  group("SeatDriver", out => seat(out, -1, plan.seats))
  group("SeatMate", out => seat(out, 1, plan.seats))
  group("Outside", out => outside(parts, plan, out))
  group("SteeringWheel", wheelWith(wheel), wheel.at, tiltX(wheel.tilt))
  const taller = ([x, y, z]) => [x, y + (lever - 1) * .245 * clamp((y - .07) / .09), z]
  group("GearLever", out => { const own = new Proxy({}, { get: (all, k) => all[k] ??= new Soup() }); levers.factory(own); for (const k in own) out[k].join(own[k].place(taller)) }, gear)
  // A haste comprida do carro antigo, para a manopla da oficina ir na ponta dela.
  if (lever > 1) group("LeverRod", out => out.chrome.join(lathe([[.0055, .06], [.0055, (lever - 1) * .245 + .085]], 14).place(([x, y, z]) => [x, z, -y])), gear)
  group("Gaiter", plan.gaiter === "rubber" ? rubberBoot : levers.gaiter, gear)
  group("Handbrake", stock.handbrake, handbrake)
  group("Ribbon", stock.ribbon, add(inner, [0, -.028, -.022]))
  // As garrafas de nitro foram desenhadas para um assoalho a 26 cm do chão e um banco baixo.
  // `bottle` diz quanto elas andam neste carro.
  const stowed = !plan.bottle ? group : (name, fill, ...rest) => group(name, !name.startsWith("Bottle_") ? fill : out => {
    const own = new Proxy({}, { get: (all, k) => all[k] ??= new Soup() })
    fill(own)
    for (const k in own) out[k].join(own[k].place(p => add(p, plan.bottle)))
  }, ...rest)
  cockpit.fit(stowed, { WHEEL: wheel, GEAR: gear, HANDBRAKE: handbrake, spots: { eye, ...plan.spots } })
  group("Cluster", null, cluster.at, tiltX(cluster.tilt))
  group("Radio", null, radio.at, tiltX(radio.tilt))
  group("DriverEye", null, eye)

  group("MirrorInner", out => stock.plate(out.mirror, .11, .027, .012), inner, facing(stock.mirrorNormal(inner, stock.INNER_SIGHT)))
  const { at: [mx, my, mz], size: [w, h], round } = plan.mirror
  for (const [name, side] of [["MirrorLeft", -1], ["MirrorRight", 1]]) {
    const at = [side * mx, my, mz]
    group(name, out => stock.plate(out.mirror, w * .995, h * .99, h * round * .97), at, facing(stock.mirrorNormal(at, stock.sideSight(side))))
  }
  const { foot, up } = plan.extras
  const normal = unit(cross([1, 0, 0], up))
  for (const [name, [x, long]] of Object.entries(wipers)) {
    const base = plan.onScreen(x)
    group("Wiper" + name, out => stock.wiper(out, long), base, facing(normal))
  }
  const materials = Object.fromEntries(Object.entries(colors).map(([k, color]) => [k, { color, metalness: 0, roughness: .7 }]))
  const glb = toGLB({ parts: list, groups, materials })
  fs.writeFileSync(path.join(folder, `${id}-cabin.glb`), glb)
  console.log(`${id}-cabin.glb: ${list.length} meshes, ${list.reduce((s, p) => s + p.indices.length / 3, 0)} triangles, ${glb.length} bytes`)
}

/* O que os shaders de dentro perguntam sobre as janelas: o plano de cada vidro,
   a parte dele que é aberta e a base do para-brisa, para os limpadores. */
function windows(skin, { front, side, rear, screen, wipers }) {
  const plane = points => {
    const middle = scale(points.reduce(add), 1 / points.length)
    const n = unit(points.map(p => skin.normal(p)).reduce(add))
    return [...n, dot(n, middle)]
  }
  const box = (points, axis) => [Math.min(...points.map(p => p[axis])), Math.max(...points.map(p => p[axis]))]
  const flat = ([x, y, z, d]) => { const k = Math.hypot(y, z); return [0, y / k, z / k, d / k] }
  const foot = screen(0), up = unit(sub(screen(1), foot))
  const [ly, hy] = box(front, 1), [ry, gy] = box(rear, 1)
  return {
    windshield: flat(plane(front)), rear_glass: flat(plane(rear)), side_glass: plane(side.points),
    front_opening: [Math.max(...front.map(p => p[0])) - .03, ly, hy], rear_opening: [Math.max(...rear.map(p => p[0])) - .03, ry, gy],
    side_opening: side.opening, side_slopes: side.slopes, side_post: side.post, roof: skin.at("top", [0, -.3])[1],
    foot, up, wiper_left: [wipers.L[0], 0, wipers.L[1] * .2, wipers.L[1]], wiper_right: [wipers.R[0], 0, wipers.R[1] * .2, wipers.R[1]],
  }
}

module.exports = { save, windows, fascia, binnacle, roundVent, boxVent, knob, tunnel, both, soupOf }
