// Hatch 03 para a pista. Metros, +X à direita, +Y para cima, frente em -Z.
const fs = require("node:fs")
const path = require("node:path")
const hatch = require("./hatch.js")
const cabin = require("./cabin.cjs")
const kit = require("./kit.cjs")

const pivots = {
  Body: [0, 0, 0],
  WheelFL: [-.732, .29, -1.245],
  WheelFR: [ .732, .29, -1.245],
  WheelRL: [-.732, .29,  1.245],
  WheelRR: [ .732, .29,  1.245],
}

// Separar as lentes antes de juntar as superfícies por material.
const lamps = {
  lanterna: "Taillight",
  lanternaBranca: "ReverseLight",
  brake: "Brake",
  pisca: "Indicator",
}
function group(material, points) {
  // A ponteira sai quando o jogador troca o escape.
  if (material === "cromado" && points.every(([x, y]) => x < -1.7 && y < .33)) return "cromado_Pipe"
  if (!lamps[material]) return material
  const side = Math.abs(points[0][2]) < .25 ? "Center" : points[0][2] < 0 ? "L" : "R"
  return material + "_" + lamps[material] + side
}

function bodyPoint(material, [x, y, z]) {
  // O centro dos eixos do estudo fica em x = -0,095 m.
  const longitudinal = -x - .095
  // Levantar até 32 mm no alto da caixa e no friso, preservando a soleira.
  if (["pintura", "pinturaDet", "caixaRoda"].includes(material) && Math.abs(z) >= .46) {
    const distance = Math.hypot(Math.abs(longitudinal) - 1.245, y - .29)
    const weight = Math.max(0, Math.min(1, (.48 - distance) / .12))
    y += .032 * weight * Math.max(0, Math.min(1, (y - .29) / .21))
  }
  return [z, y, longitudinal]
}

// Na revolução, o anel de raio zero gera faces sem área. Descartá-las
// antes das normais e conservar apenas os vértices realmente usados.
function compact({pos, idx}) {
  const mapping = new Map()
  const points = [], indices = []
  for (let i = 0; i < idx.length; i += 3) {
    const a = pos[idx[i]], b = pos[idx[i + 1]], c = pos[idx[i + 2]]
    if (a.every((v, k) => v === b[k]) || a.every((v, k) => v === c[k]) ||
        b.every((v, k) => v === c[k])) continue
    for (let j = i; j < i + 3; j++) {
      const old = idx[j]
      if (!mapping.has(old)) mapping.set(old, points.push(pos[old]) - 1)
      indices.push(mapping.get(old))
    }
  }
  return {pos: points, idx: indices}
}

let inside
const model = hatch.build("esportivo", undefined, {
  group, bodyPoint, compact, inside: (...shell) => { inside = shell },
})
model.groups = Object.entries(pivots).map(([name, translation]) => ({name, translation, children: []}))
let triangles = 0
for (const [i, part] of model.parts.entries()) {
  const [material, tag] = part.name.split("_")
  // A pinça acompanha esterço e suspensão, mas não gira junto com o disco.
  const caliper = material === "caliper"
  const parentName = !caliper && tag?.startsWith("Wheel") ? tag : "Body"
  const parent = model.groups.find(g => g.name === parentName)
  parent.children.push(i)
  part.material = material
  if (caliper) {
    part.node = "Caliper" + tag.slice(-2)
    part.translation = pivots[tag]
  }
  if (lamps[material]) part.node = tag
  const count = part.positions.length / 3
  if (!model.materials[material] || count >= 65535 ||
      !part.positions.every(Number.isFinite) || !part.normals.every(Number.isFinite) ||
      !part.indices.every(j => j < count)) throw Error(part.name)
  part.indices = new Uint16Array(part.indices)
  triangles += part.indices.length / 3
}
if (model.groups.some(g => !g.children.length)) throw Error("Empty pivot")
if (new Set(model.parts.map(p => p.node || p.name)).size !== model.parts.length) throw Error("Duplicate node")

const folder = path.resolve(__dirname, "../../../generated/lab")
fs.mkdirSync(folder, {recursive: true})
function write(name, content, count) {
  const glb = hatch.toGLB(content)
  fs.writeFileSync(path.join(folder, name), glb)
  console.log(`${name}: ${content.parts.length} meshes, ${count} triangles, ${glb.length} bytes`)
}
const count = content => content.parts.reduce((sum, p) => sum + p.indices.length / 3, 0)
write("hatch-road.glb", model, triangles)

// O interior, para a câmera de dentro.
const interior = cabin.build(...inside, model.parts)
write("hatch-cabin.glb", interior, count(interior))

// As peças de lataria da oficina, medidas sobre a carroceria pronta.
const extras = kit.build(model.parts)
write("hatch-kit.glb", extras, count(extras))
