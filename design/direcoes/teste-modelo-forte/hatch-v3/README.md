# Du Corre · hatch 03

[Antes e depois](dianteira.png) · [Estúdio](estudio.png) · [Três menus](comparacao.png)

O exterior é a base visual aceita em 20/12/2026 (D-028). Veja [como evoluir e comparar os carros](../../../../brain/carros.md). O arquivo local `revisao-03.html` permite sobrepor a versão anterior a esta.

Referência principal de acabamento, Corsa Hatch Maxx brasileiro de cinco portas. Estudo de exterior por comparação visual, com emblemas omitidos conforme D-014. As fotos foram consultadas no navegador e não integram o modelo.

- [Vista frontal](https://img.olx.com.br/thumbs700x500/13/132549571648882.webp) e [AutoCar 2009](https://www.autocarpoa.com/product-page/chevrolet-corsa-maxx-1-4-2009) orientaram o contorno ascendente das lentes, a largura da grade e o para-choque pintado.
- [iCarros 2010](https://www.icarros.com.br/catalogo-zero-km/marcas/chevrolet/corsa-hatch/maxx-1.4-flex-2010-2010) orientou as janelas, os frisos e a altura. Rodas de seis raios são uma interpretação.
- [Dalbosco 2010](https://www.dalboscoveiculos.com.br/veiculo/chevrolet/chevrolet-corsa-hatch-maxx-14-flex-2010-57890) orientou a tampa, a posição da placa e o limpador. O tom das lanternas varia entre os exemplares.

## Reprodução

Na pasta atual, com Node, Blender 5.3 no PATH, Chrome e dependências Python da rodada anterior, execute na ordem abaixo. A comparação precisa do GLB preservado em ../hatch-v2. A fonte Vão é usada no estúdio para a placa. Os scripts em drafts são rascunhos descartáveis fora do fluxo.

```
node build.cjs
blender -b -P studio.py
blender -b -P studio.py -- street
blender -b -P baseline.py -- front
python boards.py
python compose.py
python show.py
```

O GLB saído de hatch.js usa a variante de trabalho esportivo e a pintura base. A tela aplica tinta, iluminação e letreiro da placa no Blender. A malha tem 440.566 triângulos em 24 grupos. Verificados dados finitos, limites dos índices, reprodução binária e importação no Blender. Interior, colisão, simplificação de malha e integração Godot ficam fora do estudo.
