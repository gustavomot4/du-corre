# Du Corre · hatch 03

[Antes e depois](dianteira.html) · [Estúdio](estudio.html) · [Menu Vão](a-vao.html)

O exterior é a base visual aceita em 20/12/2026 (D-028). Veja [como evoluir e comparar os carros](../../../docs/carros.md). O arquivo local `revisao-03.html` permite sobrepor a versão anterior a esta.

Referência principal de acabamento, Corsa Hatch Maxx brasileiro de cinco portas. Estudo de exterior por comparação visual, com emblemas omitidos conforme D-014. As fotos foram consultadas no navegador e não integram o modelo.

- [Vista frontal](https://img.olx.com.br/thumbs700x500/13/132549571648882.webp) e [AutoCar 2009](https://www.autocarpoa.com/product-page/chevrolet-corsa-maxx-1-4-2009) orientaram o contorno ascendente das lentes, a largura da grade e o para-choque pintado.
- [iCarros 2010](https://www.icarros.com.br/catalogo-zero-km/marcas/chevrolet/corsa-hatch/maxx-1.4-flex-2010-2010) orientou as janelas, os frisos e a altura. Rodas de seis raios são uma interpretação.
- [Dalbosco 2010](https://www.dalboscoveiculos.com.br/veiculo/chevrolet/chevrolet-corsa-hatch-maxx-14-flex-2010-57890) orientou a tampa, a posição da placa e o limpador. O tom das lanternas varia entre os exemplares.

## Peças e interior do jogo

`node art/cars/hatch-v3/road.cjs` grava em `generated/lab/` as três malhas que o jogo lê:

| Malha | Gerador | O que tem |
|---|---|---|
| `hatch-road.glb` | `road.cjs` | O carro de pista, com as rodas soltas |
| `hatch-cabin.glb` | `cabin.cjs` e `cockpit.cjs` | O interior, com os relógios, o freio de mão e as garrafas que se trocam. Volantes, manoplas e bancos da oficina saem de [coachwork/common.cjs](../coachwork/common.cjs) |
| `hatch-kit.glb` | `kit.cjs` e `wings.cjs` | Para-choques, saias, para-lamas, capôs, aerofólios e teto |

`shapes.cjs` guarda as formas usadas pelos dois. Cada opção é um grupo chamado `<encaixe>_<estilo>`, o mesmo nome do `style` em [data/parts](../../../game/data/parts/). O jogo mostra só o grupo que está no carro (D-104).

## Reprodução

Use Node.js, Blender 5.3, Chrome e Python com fontTools, Brotli, Shapely, Pillow, NumPy e Playwright. Execute os comandos a partir da raiz do repositório. Para gerar apenas o GLB do Hatch 03, basta o primeiro comando. O [Hatch 02](../hatch-v2/README.md) fornece a malha usada na comparação.

```sh
node art/cars/hatch-v3/build.cjs
node art/cars/hatch-v2/build.cjs
python art/brand/gerar.py
blender -b -P art/cars/hatch-v3/studio.py
blender -b -P art/cars/hatch-v3/baseline.py -- front
python art/cars/hatch-v3/boards.py
blender -b -P art/cars/hatch-v3/studio.py -- street
python art/cars/hatch-v3/compose.py
python art/cars/hatch-v3/show.py
```

As pranchas `dianteira.html` e `estudio.html` dependem das imagens geradas pelo Blender. O script `boards.py` também salva as duas em PNG. Os três últimos comandos produzem o render `vao/raw.png`, montam o fundo `vao/street.webp` e capturam o menu em `vao/tela.png`. A [composição compartilhada](../vao.py) mantém o cenário do Hatch 02 e ajusta as sombras e os reflexos à posição dos pneus e das lanternas do Hatch 03.

O GLB saído de hatch.js usa a variante de trabalho esportivo e a pintura base. A tela aplica tinta, iluminação e letreiro da placa no Blender. A malha tem 440.566 triângulos em 24 grupos. Verificados dados finitos, limites dos índices, reprodução binária e importação no Blender. Interior, colisão, simplificação de malha e integração Godot ficam fora do estudo.
