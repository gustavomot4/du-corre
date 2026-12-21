# Protótipo: hatch procedural (web)

Primeiro experimento do projeto, anterior à decisão por Godot + Rust. Não faz parte do jogo.

- `car.js` gera por código um hatch compacto de 5 portas, sem marcas: carroceria em seções, cabine, vidros, faróis, rodas, três versões e sete cores. Exporta GLB, OBJ+MTL e STL.
- `index.html` é um visualizador em Three.js.
- `tools/exportar.js` grava os arquivos em `models/` (fora do git, pois são gerados).

Na raiz do repositório, execute

```sh
node art/cars/hatch-web/tools/exportar.js
```

Serve de referência de proporções e de técnica (seções interpoladas, decalques projetados, caixas de roda) para o gerador de carros do jogo.
