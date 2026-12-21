# Du Corre · segundo estudo do hatch

[Menu Vão](a-vao.html) · [Hatch 03](../hatch-v3/README.md)

O hatch de cinco portas usa como referência de proporções o Corsa brasileiro 2009/2010. A carroceria é uma interpretação original, com suspensão mais baixa, rodas de dez raios, lanternas junto ao vidro traseiro e faróis de dois refletores. O [gerador](hatch.js) deriva do [protótipo web](../hatch-web/car.js).

## Reprodução

Use Node.js, Blender 5.3, Chrome e Python com fontTools, Brotli, Shapely, Pillow, NumPy e Playwright. Execute os comandos a partir da raiz do repositório. Para gerar apenas o GLB, basta o comando do Node.js.

```sh
node art/cars/hatch-v2/build.cjs
python art/brand/gerar.py
blender -b -t 9 -P art/cars/hatch-v2/studio.py
python art/cars/hatch-v2/compose.py
python art/cars/hatch-v2/show.py
```

O GLB de estudo tem 342.996 triângulos e 22 grupos por material. O Blender aplica a placa com a letra Vão, a pintura e as luzes. O arquivo GLB usa a pintura base. Não há interior funcional, colisões ou níveis de detalhe. A malha requer otimização para o jogo. A renderização pode variar com o hardware.

A [composição compartilhada](../vao.py) usa as mesmas sementes do Hatch 03 para montar `vao/street.webp` a partir de `vao/raw.png`. O último comando captura o menu em `vao/tela.png` e testa a troca de foco de Bora para Garagem.
