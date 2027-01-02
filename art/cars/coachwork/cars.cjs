// Os carros prontos desta pasta. O que ainda está no meio do caminho não entra aqui, mas dá
// para gerar e medir pelo nome.
const fs = require("node:fs")
const path = require("node:path")

const CARS = ["corca", "seta", "gole", "saideira", "charrete", "topazio", "unico", "fuzue", "bolota", "pareo", "firula", "galope", "civico", "moleza", "lanca", "comboio", "devinte", "dobro", "hilario", "coroa", "giro"]
const has = file => fs.existsSync(path.join(__dirname, file))
// A viatura só existe por fora: não tem peça para a oficina.
const FITTED = CARS.filter(id => has(`${id}-kit.cjs`))

// Os nomes pedidos na linha de comando ou, sem nenhum, `all`.
function chosen(names, all) {
  const unknown = names.filter(id => !/^[a-z0-9]+$/.test(id) || !has(`${id}.cjs`))
  if (unknown.length) throw Error(`Unknown car: ${unknown.join(", ")}`)
  return names.length ? names : all
}

module.exports = { CARS, FITTED, chosen }
