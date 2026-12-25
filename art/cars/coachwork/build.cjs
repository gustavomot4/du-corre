// Desenha os carros desta pasta. Na raiz do projeto:
//   node art/cars/coachwork/build.cjs [carro...] [--out=<pasta>]
// Sem nomes, faz todos. Cada um sai em <carro>-road.glb, por fora,
// <carro>-cabin.glb, por dentro, e <carro>-kit.glb, com as peças da oficina.
const fs = require("node:fs")
const path = require("node:path")
const kit = require("../hatch-v3/kit.cjs")
const { toGLB } = require("../hatch-v3/hatch.js")

const CARS = ["corca", "seta", "gole", "saideira", "charrete"]
const args = process.argv.slice(2)
const out = args.find(a => a.startsWith("--out="))?.slice(6)
const folder = out ? path.resolve(out) : path.resolve(__dirname, "../../../generated/lab")
const chosen = args.filter(a => !a.startsWith("--"))
const unknown = chosen.filter(id => !CARS.includes(id))
if (unknown.length) throw Error(`Unknown car: ${unknown.join(", ")}`)
for (const id of chosen.length ? chosen : CARS) {
  const outer = require(`./${id}.cjs`)
  outer.parts = outer.car.save(folder)
  require(`./${id}-cabin.cjs`)(folder)
  const extras = kit.build(outer.parts, require(`./${id}-kit.cjs`)), glb = toGLB(extras)
  fs.writeFileSync(path.join(folder, `${id}-kit.glb`), glb)
  console.log(`${id}-kit.glb: ${extras.parts.length} meshes, ${extras.parts.reduce((s, p) => s + p.indices.length / 3, 0)} triangles, ${glb.length} bytes`)
}
