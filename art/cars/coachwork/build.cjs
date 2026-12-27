// Desenha os carros desta pasta. Na raiz do projeto:
//   node art/cars/coachwork/build.cjs [carro...] [--out=<pasta>]
// Sem nomes, faz todos, vários ao mesmo tempo. Cada um sai em <carro>-road.glb, por fora,
// <carro>-street.glb, o mesmo com poucos triângulos para o trânsito, <carro>-cabin.glb, por
// dentro, e <carro>-kit.glb, com as peças da oficina. A viatura só aparece por fora: sem os
// arquivos de interior e de kit, saem só os dois primeiros.
const { spawn } = require("node:child_process")
const fs = require("node:fs")
const os = require("node:os")
const path = require("node:path")
const kit = require("../hatch-v3/kit.cjs")
const { toGLB } = require("../hatch-v3/hatch.js")
const { PALETTE } = require("./details.cjs")
const street = require("./street.cjs")

const CARS = ["corca", "seta", "gole", "saideira", "charrete", "topazio", "unico", "fuzue", "bolota", "pareo", "firula", "giro"]
const args = process.argv.slice(2)
const out = args.find(a => a.startsWith("--out="))?.slice(6)
const folder = out ? path.resolve(out) : path.resolve(__dirname, "../../../generated/lab")
const chosen = args.filter(a => !a.startsWith("--"))
const unknown = chosen.filter(id => !CARS.includes(id))
if (unknown.length) throw Error(`Unknown car: ${unknown.join(", ")}`)

function draw(id) {
  const outer = require(`./${id}.cjs`)
  outer.parts = outer.car.save(folder)
  street.save(outer.car, PALETTE, folder)
  if (!fs.existsSync(path.join(__dirname, `${id}-kit.cjs`))) return
  require(`./${id}-cabin.cjs`)(folder)
  const extras = kit.build(outer.parts, require(`./${id}-kit.cjs`)), glb = toGLB(extras)
  fs.writeFileSync(path.join(folder, `${id}-kit.glb`), glb)
  console.log(`${id}-kit.glb: ${extras.parts.length} meshes, ${extras.parts.reduce((s, p) => s + p.indices.length / 3, 0)} triangles, ${glb.length} bytes`)
}
// Um processo por carro, ocupando no máximo metade da máquina.
async function drawAll(cars) {
  const queue = [...cars], failed = []
  const work = async () => {
    for (let id; (id = queue.shift());) {
      const code = await new Promise(done =>
        spawn(process.execPath, [__filename, id, `--out=${folder}`], { stdio: "inherit" }).on("error", done).on("exit", done))
      if (code !== 0) failed.push(id)
    }
  }
  await Promise.all(Array.from({ length: Math.max(1, os.cpus().length >> 1) }, work))
  if (failed.length) throw Error(`Failed: ${failed.join(", ")}`)
}
const cars = chosen.length ? chosen : CARS
if (cars.length === 1) draw(cars[0])
else drawAll(cars).catch(error => { console.error(error.message); process.exitCode = 1 })
