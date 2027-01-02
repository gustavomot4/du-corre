// O que a oficina vende para dentro e é igual em todo carro: volantes, manoplas e bancos.
// Sai uma vez só, em common-cabin.glb, com cada peça na origem. O jogo copia a escolhida
// para o lugar da de fábrica (game/godot/cars/cabin/cabin.gd), e assim o arquivo de cada
// carro fica com o que é dele.

const fs = require("node:fs")
const path = require("node:path")
const { Soup } = require("../hatch-v3/shapes.cjs")
const { toGLB } = require("../hatch-v3/hatch.js")
const { WHEELS } = require("./steering.cjs")
const { LEVERS } = require("./levers.cjs")
const { SEATS } = require("./seats.cjs")

// A cor de cada material. O que também existe no carro fica com a cor dele, menos estas:
// a peça da oficina não muda de cor por causa do carro em que entra.
const MATERIALS = {
  leather: "#1a1b1d", suede: "#1d1d1f", panel: "#26282c", vinyl: "#232529", fabric: "#33363b", insert: "#33363b",
  black: "#131416", gloss: "#101114", lacquer: "#08090b", chrome: "#d3d6da", steel: "#a9adb2", brushed: "#b9bcc0", satin: "#25272b", brass: "#c79a45",
  wood: "#7a3b17", inlay: "#1d0f07", carbon: "#33363b", shell: "#303338", ivory: "#d8d1c0", bone: "#bfb28e", cream: "#d9ceb4", sand: "#c9a66b",
  stitch: "#b3141c", harness: "#b0161c", piping: "#b3141c", strap: "#1e1f22",
  red: "#a81820", alert: "#c22019", yellow: "#e2b21a", blue: "#1f4fc4", lime: "#39c24a", mark: "#e8ecf2", crab: "#b5351b", burnt: "#8f95a0", resin: "#e7b45a",
}

const FILE = "common-cabin.glb"
function save(folder) {
  const list = [], groups = []
  const bring = (kind, styles) => {
    for (const [style, make] of Object.entries(styles)) {
      const bin = Object.fromEntries(Object.keys(MATERIALS).map(k => [k, new Soup()])), children = [], name = `${kind}_${style}`
      make(bin)
      for (const [material, soup] of Object.entries(bin)) {
        if (!soup.triangles.length) continue
        children.push(list.length)
        const part = { name: `${name}_${material}`, material, ...soup.bake() }
        if (!part.positions.every(Number.isFinite) || !part.normals.every(Number.isFinite)) throw Error(part.name)
        list.push(part)
      }
      groups.push({ name, translation: [0, 0, 0], children })
    }
  }
  bring("SteeringWheel", WHEELS)
  bring("GearLever", LEVERS)
  bring("Seat", SEATS)
  const materials = Object.fromEntries(Object.entries(MATERIALS).map(([k, color]) => [k, { color, metalness: 0, roughness: .7 }]))
  const glb = toGLB({ parts: list, groups, materials })
  fs.writeFileSync(path.join(folder, FILE), glb)
  console.log(`${FILE}: ${list.length} meshes, ${list.reduce((s, p) => s + p.indices.length / 3, 0)} triangles, ${glb.length} bytes`)
}

module.exports = { save, FILE, MATERIALS }
