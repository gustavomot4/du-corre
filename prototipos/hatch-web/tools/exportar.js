// Gera os arquivos dos modelos: node tools/exportar.js
const fs = require('fs'), path = require('path');
const C = require('../car.js');
const dir = path.join(__dirname, '..', 'modelos');
fs.mkdirSync(dir, { recursive: true });
for (const v of Object.keys(C.VARIANTS)) {
  const res = C.build(v), base = 'hatch-' + v + '-' + C.VARIANTS[v].cor;
  fs.writeFileSync(path.join(dir, base + '.glb'), C.toGLB(res));
  const { obj, mtl } = C.toOBJ(res, base);
  fs.writeFileSync(path.join(dir, base + '.obj'), obj);
  fs.writeFileSync(path.join(dir, base + '.mtl'), mtl);
  fs.writeFileSync(path.join(dir, base + '-mm.stl'), C.toSTL(res, 1000));
  let tri = 0; for (const p of res.parts) tri += p.indices.length / 3;
  console.log(base, tri, 'triângulos');
}
