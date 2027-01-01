// Mede se o retrovisor e as placas caem inteiros na batida, nos arquivos já gerados.
//
//   node art/cars/coachwork/soltas.cjs [carro...] [--from=<pasta>]
//
// O jogo solta o que cabe inteiro nas caixas de `[body]` da ficha do carro (find_loose,
// em dc-vehicle/src/bodywork.rs). Pedaço que fica meio centímetro para fora continua preso
// no ar. Aqui sai erro para cada um desses, com a caixa que o conteria.
const fs = require("node:fs")
const path = require("node:path")
const { read, pieces } = require("./encaixe.cjs")
const { CARS, chosen } = require("./cars.cjs")

const SHEETS = { corca: "hatch" }, PARTS = ["mirror", "front_plate", "rear_plate"], NUMBER = "(-?[\\d.]+)"
// Um pedaço é do retrovisor quando o meio dele está na caixa, com esta folga, em metros, e
// ele não é bem maior que ela. O pé, que sai da caixa para o lado da porta, pode ficar nela.
const AROUND = .02, LARGER = 1.5
// A placa se conhece pelo nome da malha. Parafuso, moldura e luz em volta são do carro.
const PLATE = /_Plate[FR]/

function box(sheet, name) {
  const corner = side => `${side}\\s*=\\s*\\[\\s*${NUMBER}\\s*,\\s*${NUMBER}\\s*,\\s*${NUMBER}\\s*\\]`
  const found = sheet.match(new RegExp(`^${name}\\s*=\\s*\\{\\s*${corner("low")}\\s*,\\s*${corner("high")}\\s*\\}`, "m"))
  if (!found) throw Error(`no ${name} in the sheet`)
  const n = found.slice(1).map(Number)
  return { low: n.slice(0, 3), high: n.slice(3) }
}

function measure(car, folder) {
  const sheet = fs.readFileSync(path.join(__dirname, `../../../game/data/cars/${SHEETS[car] ?? car}.toml`), "utf8")
  const { groups } = read(path.join(folder, `${car}-road.glb`)), all = groups.Body.flatMap(mesh => pieces(mesh.triangles).map(piece => {
    const along = k => piece.points.map(p => p[k])
    return { name: mesh.name, low: [0, 1, 2].map(k => Math.min(...along(k))), high: [0, 1, 2].map(k => Math.max(...along(k))) }
  }))
  return PARTS.map(part => {
    const { low, high } = box(sheet, part), axes = [0, 1, 2]
    const own = all.filter(p => part === "mirror" || PLATE.test(p.name)).filter(p => axes.every(k => {
      const middle = (p.low[k] + p.high[k]) / 2
      return middle > low[k] - AROUND && middle < high[k] + AROUND && p.high[k] - p.low[k] < Math.max(.06, (high[k] - low[k]) * LARGER)
    }))
    const foot = p => part === "mirror" && p.low[0] < low[0] && p.name !== "espelho"
    const out = own.filter(p => !foot(p) && axes.some(k => p.low[k] < low[k] || p.high[k] > high[k]))
    const needs = ["low", "high"].map((end, i) => axes.map(k => (i ? Math.max : Math.min)(...own.map(p => p[end][k])).toFixed(3)))
    return { car, part, own: own.filter(p => !foot(p)).length, out, needs }
  })
}

const args = process.argv.slice(2), from = args.find(a => a.startsWith("--from="))?.slice(7)
const rows = chosen(args.filter(a => !a.startsWith("--")), CARS).flatMap(car => measure(car, path.resolve(from ?? path.resolve(__dirname, "../../../generated/lab"))))
const bad = rows.filter(r => r.out.length || !r.own)
for (const { car, part, own, out, needs } of bad)
  console.log(`${car} ${part}: ${own ? `${out.length} de ${own} pedaços ficam presos (${[...new Set(out.map(p => p.name))].join(", ")}). Precisa de ${needs.map(n => `[${n.join(", ")}]`).join(" a ")}` : "nada dentro da caixa"}`)
console.log(bad.length ? `${bad.length} de ${rows.length} caixas pequenas ou vazias` : `OK: ${rows.length} caixas soltam a peça inteira`)
process.exitCode = bad.length ? 1 : 0
