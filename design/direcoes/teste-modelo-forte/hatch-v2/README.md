# Du Corre · segundo estudo do hatch

[Logos](logos.png) · [Antes e agora](comparacao.png) · [Vão](a-vao.html) · [Plantão](b-plantao.html) · [Lastro](c-lastro.html)

O hatch de cinco portas usa como referência de proporções o Corsa brasileiro 2009/2010. A carroceria é uma interpretação original, com suspensão mais baixa, rodas de dez raios, lanternas junto ao vidro traseiro e faróis de dois refletores. O protótipo anterior e os logos continuam intactos. O cenário usa as mesmas sementes de antes.

O gerador final é hatch.js, derivado de prototipos/hatch-web/car.js. Rodar nesta pasta com Node, Blender 5.3 e as bibliotecas Python descritas na pasta superior.

```
node build.cjs
blender -b -t 9 -P studio.py
python compose.py
python show.py
```

O GLB de estudo tem 342.996 triângulos e 22 grupos por material. A placa com a letra Vão, a pintura, as luzes e as câmeras das três cenas são acabamentos de estúdio aplicados pelo Blender. O arquivo GLB usa a pintura base. Não há interior funcional, colisões ou níveis de detalhe. A malha requer otimização para o jogo. A renderização pode variar com o hardware. O teste cobre o exterior em três ângulos e a troca de foco de Bora para Garagem.

O script de rascunho da primeira passagem não faz parte do processo final.
