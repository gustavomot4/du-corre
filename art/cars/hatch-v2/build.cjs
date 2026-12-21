const fs = require("node:fs")
const path = require("node:path")
const hatch = require("./hatch.js")
const model = hatch.build("esportivo")
for (const part of model.parts) {
  if (!part.positions.every(Number.isFinite) || !part.normals.every(Number.isFinite) ||
      !part.indices.every(i => i < part.positions.length / 3)) throw Error(part.name)
}
console.log(model.parts.length, model.parts.reduce((sum,p)=>sum+p.indices.length/3,0))
fs.writeFileSync(path.join(__dirname, "hatch.glb"), hatch.toGLB(model))
