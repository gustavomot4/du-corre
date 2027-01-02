# Carroceria por código

Carros novos do jogo, um arquivo por carro, desenhados com a mesma biblioteca. A regra do dono (D-108): quem olha sabe na hora qual carro é. Silhueta, faróis, grade, vidros e painel seguem o carro de verdade. Só o emblema e o nome são inventados (D-014).

| Carro | No jogo | Referência |
|---|---|---|
| `seta` | Rolê Seta 1.0 | Celta 1.0 duas portas, o de 2000 a 2006 |
| `gole` | Folga Gole GTI | Gol quadrado GTI, 1989 |
| `saideira` | Folga Saideira Verão | Saveiro Summer 1.8, 1995 |
| `charrete` | Rolê Charrete 1.6/S | Chevette sedã de duas portas, 1988 |
| `topazio` | Rolê Topázio Seis | Opala SS cupê de seis cilindros, 1978 |
| `corca` | Rolê Corça Maxi 1.4, que no código e nos jogos salvos se chama `hatch` (D-110) | Corsa Hatch Maxx 1.4, com a frente de 2008 a 2012 |
| `unico` | Xodó Único Mil | Uno Mille de duas portas, 1990 a 1994 |
| `fuzue` | Folga Fuzuê 1600 | Fusca 1600 de duas portas, 1975 |
| `bolota` | Folga Gole Bolota 1.6 | Gol de segunda geração, duas portas, 1997 |
| `pareo` | Xodó Páreo Fogo 1.3 | Palio de quatro portas, 2002 |
| `firula` | Firula 26 16V | 206 de duas portas, 2004 |
| `galope` | Folga Galope GTI Turbo | Golf Mk4 GTI 1.8 Turbo de quatro portas, 2002 |
| `civico` | Marra Cívico Sim 2.0 | Civic Si sedã de quatro portas, oitava geração, 2007 |
| `moleza` | Rolê Moleza 2.0 | Monza SL/E 2.0 de duas portas, com a frente de 1988 a 1990 |
| `lanca` | Treta Lança Dez | Lancer Evolution X GSR, sedã de quatro portas, 2009 |
| `comboio` | Folga Comboio 1600 | Kombi Clipper 1.6 standard, perua de nove lugares, 1994 |
| `devinte` | Rolê De Vinte 4.0 | D20 Custom cabine simples, diesel 4.0, 1994 |
| `dobro` | Xodó Dobro Trilha 1.8 | Doblò Adventure 1.8, cinco portas, 2007 |
| `hilario` | Toca Hilário 3.0 | Hilux SRV 3.0 cabine dupla 4x4, 2012 |
| `coroa` | Toca Coroa 2.0 | Corolla XEi 2.0 sedã de quatro portas, décima primeira geração, 2015 |
| `giro` | Rolê Giro 1.8, a viatura comum. Não está à venda e só existe por fora | Spin LT 1.8, 2013 |

## Gerar

Na raiz do projeto, só com Node.js:

```sh
node art/cars/coachwork/build.cjs
node art/cars/coachwork/build.cjs gole --out=generated/prova
```

Sem nomes, ele faz todos, um processo por carro, em metade dos núcleos da máquina.

Cada carro grava quatro malhas em `generated/lab/`: `<carro>-road.glb` por fora, `<carro>-cabin.glb` por dentro, `<carro>-kit.glb` com as peças da oficina e `<carro>-street.glb`, a versão leve que enche o trânsito (D-144). Os nomes de nós e de materiais seguem o [contrato do hatch](../../../ag/references/carro.md#montagem-v08).

## Arquivos

| Arquivo | O que faz |
|---|---|
| `skin.cjs` | A pele do carro: superfície lisa a partir de seções, e painéis recortados nela por linhas vistas de lado, de frente ou de cima |
| `weave.cjs` | Malha de triângulos dentro de um contorno, com vincos |
| `details.cjs` | Rodas, faróis, limpadores, emblemas, placas e a gravação do arquivo |
| `interior.cjs` | O que todo interior tem: forros, bancos, portas, painel, volante e os dados dos vidros |
| `common.cjs` | Junta em `common-cabin.glb` o que a oficina vende para dentro de qualquer carro: `steering.cjs` (volantes), `levers.cjs` (manoplas, a coifa e a bola de fábrica) e `seats.cjs` (bancos). `build.cjs common` refaz só ele |
| `strip.cjs` | O que aparece quando a dieta tira o resto: assoalho de lata, teto nu, portas de fibra e gaiola, nas medidas de cada carro |
| `forms.cjs` | Formas pequenas: aro de volante, chapa furada, linha de costura, bola e massa esculpida |
| `folga.cjs` | O que o Gole e a Saideira dividem: perfil do lado, cabine, para-brisa e emblema |
| `xodo.cjs` | O emblema da Xodó: um coração dentro de um aro |
| `marra.cjs` | O emblema da Marra: a crista do galo de briga dentro de um aro |
| `treta.cjs` | O emblema da Treta: o estouro de briga de gibi, de nove pontas, dentro de um aro |
| `toca.cjs` | emblema da Toca: a boca de uma toca dentro de um aro |
| `<carro>.cjs` | O carro por fora |
| `<carro>-cabin.cjs` | O interior dele |
| `<carro>-kit.cjs` | As medidas para as [peças da oficina](../hatch-v3/kit.cjs) |
| `proprias.cjs` | Peças que só um carro tem, do paredão de som às seis bocas. O kit do carro escolhe em `own` (D-124) |
| `street.cjs` | O carro leve do trânsito, em três distâncias e um material só |
| `thin.cjs` | Simplifica malha pelo erro quadrático (Garland e Heckbert, 1997), sem o que ninguém vê de fora |
| `encaixe.cjs` | A régua: mede se as peças da oficina estão presas em cada carro e sai com erro se alguma voar (D-117) |
| `soltas.cjs` | A régua do que cai na batida: cada retrovisor e cada placa precisa caber inteiro na caixa da ficha do carro, ou um pedaço fica preso no ar |
| `pranchas.gd` | Fotografa as peças em cada carro, no Godot |
| `vistas.gd` | Fotografa um carro de lugares fixos, por fora e por dentro, para comparar com o de verdade enquanto ele é desenhado. Não precisa que esteja na vitrine |
| `cars.cjs` | Os carros prontos. Um que ainda não está aqui é gerado e medido pelo nome |

O aerofólio de fábrica, `_Wing`, sai do carro quando a oficina põe outro. O que um para-choque novo tapa está em `covered`. O arquivo leva em `extras` os números que os shaders e o jogo usam, escritos por `tell`, em `details.cjs`: caixa de colisão, roda, sombra, luz dos faróis, janelas e câmera do capô. Quem lê é `game/godot/cars/models.gd`.

## Medidas e fotos

As fotos só foram consultadas. Nenhuma entra no repositório nem no jogo.

### Rolê Seta

| | Medida | De onde |
|---|---|---|
| Comprimento, largura e altura | 3,748 × 1,608 × 1,429 m | ficha |
| Entre-eixos | 2,443 m | ficha |
| Bitolas | 1,387 e 1,388 m | ficha |
| Pneu 165/70 R13 | raio de 0,281 m | conta |
| Curvas da chapa, vidros e interior | | medidos nas fotos e no desenho em três vistas |

- Fichas: [Ficha Completa, 1.0 2001](https://www.fichacompleta.com.br/carros/chevrolet/celta-1-0-2001) e [Auto Data](https://www.auto-data.net/en/chevrolet-celta-1.0-i-16v-60hp-14366).
- Frente e traseira: "Chevrolet Celta 3dr Super pre-2006", Front e Rear, no Wikimedia Commons.
- Três vistas: Chevrolet Celta Hatchback 3-door 2011, em hum2d.com.
- Para-choque: fotos de peça de reposição de 2001 a 2006, em casteloautopecas.com.br.

### Folga Gole GTI

| | Medida | De onde |
|---|---|---|
| Comprimento, largura e altura | 3,849 × 1,601 × 1,36 m | ficha |
| Entre-eixos | 2,358 m | ficha |
| Bitolas | 1,364 e 1,384 m | ficha |
| Pneu 185/60 R14 | raio de 0,289 m | conta |
| Curvas da chapa, vidros e interior | | medidos no desenho em quatro vistas e nas fotos |

- Ficha: [Ficha Completa, GTI 2.0 1989](https://www.fichacompleta.com.br/carros/volkswagen/gol-gti-2-0-1989).
- Quatro vistas: "Volkswagen Gol GT 1984", de Bravo Design, CC BY-SA, usado só para medir.
- Fotos no Wikimedia Commons: "1989 Volkswagen Gol GTi, Autostadt (ZeitHaus)", "Volkswagen Gol 1.8 GTS 1990" e "Volkswagen Gol GTS 1.8 (1993)".
- Painel, volante e bancos: matérias de [Car.blog.br](https://www.car.blog.br) sobre o GTI, de 1990 e 2014.

### Folga Saideira Verão

| | Medida | De onde |
|---|---|---|
| Frente, portas e perfil | os do Gole, com faróis mais finos | mesma família do carro de verdade |
| Bitolas | 1,350 e 1,370 m | ficha |
| Motor e peso | 1.8 AP de 88 cv, 990 kg | ficha e estimativa |
| Caçamba, santantônio, ripas e pintura da série | | medidos nas fotos |

- Fichas: [Saveiro GL e CL 1.8 1995](https://www.fichacompleta.com.br/en/carros/comparativo/saveiro-gl-1-8-1995-vs-saveiro-cl-1-8-1995) e [GL 1.8 1993](https://www.fichacompleta.com.br/en/carros/volkswagen/saveiro-gl-1-8-1993).
- História e série Summer: [Autoentusiastas](https://autoentusiastas.com.br/2026/06/historia-da-vw-saveiro-a-primeira-fase-quadrada/), [Car.blog.br](https://www.car.blog.br/2007/04/saveiro-summer-1995-marcou-epoca-como.html) e [AutoPapo](https://autopapo.com.br/noticia/versoes-especiais-volkswagen-saveiro/).
- Fotos: Classic Car (classiccarbr.com.br), março de 2023, e Saveiro de 1990 e 1995 no Wikimedia Commons.

### Rolê Charrete

| | Medida | De onde |
|---|---|---|
| Entre-eixos | 2,396 m | ficha |
| Bitola | 1,300 m | ficha |
| Motor e peso | 1.6 de 82 cv, 945 kg, tração atrás | ficha e estimativa |
| Pneu 175/70 R13 | raio de 0,286 m | conta, com a carga |
| Curvas da chapa, vidros e interior | | medidos no desenho em vistas e nas fotos |

- Fichas: [Ficha Completa, SL/E 1.6 1988 e SL 1.6 1986](https://www.fichacompleta.com.br/carros/comparativo/chevette-sl-e-1-6-1988-alcool-vs-chevette-sl-1-6-1986-alcool) e [Carzin, sedã 1988](https://carzin.com.br/chevrolet/carros/chevette-sedan/1988/ficha-tecnica/).
- Vistas: [Chevrolet Chevette de duas portas](https://getoutlines.com/blueprints/23566/1981-chevrolet-br-chevette-2-door-tag-blueprints), em getoutlines.com.
- Fotos: [JK Carros](https://jkcarros.com.br/?p=9812) e a categoria Chevrolet Chevette (Brazil) no Wikimedia Commons.

### Rolê Topázio Seis

| | Medida | De onde |
|---|---|---|
| Comprimento, largura e altura | 4,575 × 1,758 × 1,365 m | ficha |
| Entre-eixos | 2,667 m | ficha |
| Bitola | 1,410 m | ficha |
| Motor e peso | 4.1 de seis cilindros, 171 cv brutos a 4.800 rpm, 1.205 kg, tração atrás | ficha e estimativa |
| Marchas | quatro, com relações estimadas | conta pela velocidade final |
| Pneu 195/70 R14 | raio de 0,314 m | conta |
| Curvas da chapa, faixas, vidros e interior | | medidos no desenho em vistas e nas fotos |

- Fichas: [Ficha Completa, SS 4.1 1976](https://www.fichacompleta.com.br/en/carros/chevrolet/opala-coupe-ss-4-1-1976), [SS 4.1 1980](https://www.fichacompleta.com.br/carros/comparativo/opala-coupe-ss-4-1-1980-vs-opala-coupe-especial-2-5-1972) e [JK Carros, SS6 1975](https://jkcarros.com.br/ficha-tecnica-carros-antigos-chevrolet-opala-ss6-de-plaqueta-ano-1975/).
- História: [AutoPapo](https://autopapo.com.br/noticia/chevrolet-opala/) e [Wikipédia](https://en.wikipedia.org/wiki/Chevrolet_Opala).
- Vistas: "Chevrolet Opala SS (1972)", em the-blueprints.com, usada só para medir.
- Fotos: [JK Carros](https://jkcarros.com.br/?p=11272) e, no Wikimedia Commons, "Chevrolet Opala SS - 1978" e "Chevrolet Opala SS 1976".

### Xodó Único Mil

| | Medida | De onde |
|---|---|---|
| Comprimento, largura e altura | 3,644 × 1,548 × 1,445 m | ficha |
| Entre-eixos | 2,361 m | ficha |
| Bitolas | 1,337 e 1,346 m | ficha |
| Motor e peso | 1.0 de 56 cv, 798 kg | ficha |
| Marchas | cinco, com relações estimadas | conta pela velocidade final e pelo 0 a 100 |
| Pneu 145/80 R13 | raio de 0,281 m | conta |
| Curvas da chapa, vidros e interior | | medidos no desenho em vistas e nas fotos |

- Ficha: Ficha Completa, comparativo entre Uno Mille 1.0 1991 e Uno S 1.3.
- Vistas: "1986 Fiat Uno 3-door 60", em getoutlines.com, com licença CC BY 4.0, usada só para medir. Conferido também em carsized.com, Fiat Uno 3 portas de 1989.
- Fotos por fora e do painel: Car.blog.br, Fiat Uno Mille de 1990 a 1994.

### Folga Fuzuê 1600

| | Medida | De onde |
|---|---|---|
| Comprimento, largura e altura | 4,03 × 1,55 × 1,49 m. O de verdade tem 4,026 × 1,540 × 1,500 m | ficha |
| Entre-eixos | 2,400 m | ficha |
| Bitolas | 1,305 e 1,355 m | ficha e reportagem |
| Motor e peso | 1.6 de 59 cv e 800 kg. A ficha achada é a do 1300, com 780 kg | estimado |
| Marchas | quatro, com relações estimadas | conta pela velocidade final e pelo 0 a 100 |
| Pneu 5.60-15 | raio de 0,315 m | conta |
| Curvas da chapa, para-lamas e vidros | | medidos no desenho em vistas e nas fotos |
| Mostradores | dois redondos, os de todo carro do jogo. O de verdade tem um grande no meio | escolha do jogo |

- Ficha: Ficha Completa, comparativo entre Fusca 1300 1975 e Fusca 1300 1979. A bitola de trás é de um texto do Autoentusiastas, de maio de 2025.
- Vistas: "1972 Volkswagen Beetle 1300", em getoutlines.com, com licença CC BY 4.0, usada só para medir.
- Fotos: um Fusca 1300 1976 em carrosp.com.br. Painel e bancos: descrição do Autoo.

### Folga Gole Bolota 1.6

| | Medida | De onde |
|---|---|---|
| Comprimento, largura e altura | 3,807 × 1,647 × 1,411 m | ficha |
| Entre-eixos | 2,470 m | ficha |
| Bitolas | 1,406 m na frente e atrás | estimado pelas rodas no desenho em vistas |
| Motor e peso | 1.6 de 88 cv e 935 kg. A ficha achada é a do 1.0, com 895 kg | estimado |
| Marchas | cinco, com relações estimadas | conta pela velocidade final e pelo 0 a 100 |
| Pneu 175/70 R13 | raio de 0,286 m | conta |
| Curvas da chapa, faróis, vidros e interior | | medidos no desenho em vistas e nas fotos |

- Ficha: [Ficha Completa, 1.0 1997](https://www.fichacompleta.com.br/carros/volkswagen/gol-1-0-1997-gasolina).
- Vistas: [1996 Volkswagen Gol G2 GTI 2-door](https://getoutlines.com/blueprints/6885), em getoutlines.com, com licença CC BY 4.0, usada só para medir. O GTI tem para-choques e rodas próprios. Os do jogo seguem as fotos do carro comum.
- Fotos: reportagens da Oficina Brasil, sobre o GTI 16V, e do NSC Total, sobre o Gol bolinha.

### Xodó Páreo Fogo 1.3

| | Medida | De onde |
|---|---|---|
| Comprimento, largura e altura | 3,763 × 1,614 × 1,445 m | ficha |
| Entre-eixos | 2,361 m | ficha |
| Bitolas | 1,384 m na frente e atrás | estimado pelas rodas no desenho |
| Motor e peso | 1.3 de 80 cv e 930 kg. A ficha achada é a dos 1.0, com 895 a 950 kg | estimado |
| Marchas | cinco, com relações estimadas | conta pela velocidade final e pelo 0 a 100 |
| Pneu 165/70 R13 | raio de 0,280 m | conta |
| Curvas da chapa, faróis, vidros e interior | | medidos no desenho em vistas e nas fotos |

- Ficha: [Ficha Completa, Palio de 2000 a 2005](https://www.fichacompleta.com.br/carros/comparativo/palio-ex-1-0-8v-2001-vs-palio-elx-1-0-8v-2000-vs-palio-fire-1-0-2005-gasolina-vs-palio-ex-1-0-16v-2003-gasolina).
- Vistas: [2001 Fiat Palio II](https://getoutlines.com/blueprints/4618/2001-fiat-palio-ii-hatchback-blueprints), em getoutlines.com, com licença CC BY 4.0, usada só para medir. São fotos de longe, então a frente e a traseira saem encolhidas. A conta de volta usa o entre-eixos e o comprimento da ficha.
- Fotos por fora e do painel: [Car.blog.br, Palio 2001](https://www.car.blog.br/2000/10/fiat-palio-siena-e-weekend-2001-fotos.html).

### Firula 26 16V

| | Medida | De onde |
|---|---|---|
| Comprimento, largura e altura | 3,835 × 1,652 × 1,432 m | ficha |
| Entre-eixos | 2,442 m | ficha |
| Bitolas | 1,420 m na frente e atrás | desenho de medidas, que traz de 1,416 a 1,428 m. A ficha traz de 1,434 a 1,443 m |
| Motor e peso | 1.6 de dezesseis válvulas, 110 cv e 1.025 kg | ficha |
| Marchas | cinco, com relações estimadas | conta pela velocidade final |
| Pneu 175/65 R14 | raio de 0,291 m | conta. A ficha traz 185/65 |
| Curvas da chapa, faróis, vidros e interior | | medidos no desenho em vistas e nas fotos |

- Ficha: [Ficha Completa, 206 Feline 1.6 16V de 2004](https://www.fichacompleta.com.br/carros/peugeot/206-feline-1-6-16v-2004).
- Vistas: [1998 Peugeot 206 Hatchback](https://getoutlines.com/blueprints/9129/1998-peugeot-206-hatchback-blueprints) e o desenho de medidas de número 1611, em getoutlines.com, com licença CC BY 4.0, usados só para medir. O teto sai uns 5 % baixo no desenho, e a altura foi corrigida pela ficha.
- Fotos por fora e do painel: galeria do 206 de três portas em km77.com.
- O emblema da Firula, um floreio, é invenção nossa. Não lembra o da marca de verdade.

### Marra Cívico Sim 2.0

| | Medida | De onde |
|---|---|---|
| Comprimento, largura e altura | 4,489 × 1,752 × 1,450 m | ficha. A malha tem 4,50 m, e o teto fica em 1,44 m |
| Entre-eixos | 2,700 m | ficha |
| Bitolas | 1,496 m na frente e 1,508 m atrás, na malha | a ficha traz 1,492 e 1,521 m |
| Motor e peso | 2.0 de dezesseis válvulas, 192 cv a 7.800 rpm, 19,2 kgfm a 6.100 rpm e 1.322 kg | ficha |
| Marchas | seis, com relações estimadas | a ficha traz só o número de marchas. As relações são de memória e deram certo na conta da máxima e do 0 a 100 |
| Curva de torque | dois pontos da ficha, e o resto estimado | ficha e o texto do Chaves na Mão, que põe a segunda fase acima de 5.800 rpm |
| Pneu 215/45 R17 | raio de 0,312 m | conta |
| Curvas da chapa, faróis, vidros e interior | | medidos no desenho em vistas e nas fotos |

- Ficha: [Ficha Completa, Civic Si 2.0 de 2007 e de 2008](https://www.fichacompleta.com.br/en/carros/comparativo/civic-si-2-0-2007-vs-civic-si-2-0-2008).
- Vistas: [2008 Honda Civic VIII LXS Flex Sedan](https://getoutlines.com/blueprints/7520/2008-honda-civic-viii-lxs-flex-sedan-blueprints) e [2006 Honda Civic Sedan](https://getoutlines.com/blueprints/4976/2006-honda-civic-sedan-blueprints), em getoutlines.com, usadas só para medir.
- Fotos por fora: [frente](https://commons.wikimedia.org/wiki/File:2007_Honda_Civic_Si_Sedan_in_Rallye_Red_Front.png) e [traseira](https://commons.wikimedia.org/wiki/File:2007_Honda_Civic_Si_Sedan_in_Rallye_Red_Rear.png) no Wikimedia Commons, [NaPista](https://napista.com.br/blog/honda-civic-si) e [Car Blog](https://www.car.blog.br/2010/07/teste-fotos-consumo-e-ficha-tecnica-do.html).
- Painel e motor: as mesmas galerias e [Chaves na Mão](https://www.chavesnamao.com.br/blog/avaliacao/honda-civic-si-2008/).
- O emblema da Marra, uma crista de galo de briga, é invenção nossa. Não lembra o da marca de verdade. A versão se escreve SIM na grade, na tampa e na porta de trás.

Peso por fora: 190 mil triângulos (189.518).

### Folga Galope GTI Turbo

| | Medida | De onde |
|---|---|---|
| Comprimento, largura e altura | 4,149 × 1,735 × 1,459 m | ficha. A malha tem 4,16 × 1,74 × 1,44 m, sem retrovisores e antena |
| Entre-eixos | 2,515 m | ficha. A malha usa 2,511 m |
| Bitolas | 1,513 m na frente e 1,494 m atrás | ficha |
| Motor | 1.8 turbo de 20 válvulas, 180 cv a 5.500 rpm e 235 N·m (24 kgfm) a 1.950 rpm | Car Blog BR |
| Peso, Cx e área | 1.282 kg, 0,31 e 2,10 m² | ficha, na página da versão de 150 cv |
| Marchas | cinco, com relações estimadas | as fontes só dão o número de marchas. A máxima fecha com a de verdade |
| Curva de torque | dois pontos das fontes, e o resto estimado | |
| Pneu 205/55 R16 | raio de 0,316 m | conta. A roda de 16 polegadas é a da versão de 180 cv |
| Curvas da chapa, faróis, vidros e interior | | medidos no desenho em vistas e nas fotos |

- Ficha: [Ficha Completa, GTI 1.8 Turbo 2002](https://www.fichacompleta.com.br/en/carros/comparativo/golf-gti-1-8-turbo-2002-vs-golf-gti-1-8-turbo-2003-vs-golf-gti-1-8-turbo-2004).
- Texto e fotos de imprensa do carro brasileiro de 180 cv, por fora e por dentro: [Car Blog BR](https://www.car.blog.br/2015/01/vw-golf-gti-2002-fotos-especificacoes-e.html).
- Vistas, usadas só para medir: [Golf IV de cinco portas](https://getoutlines.com/blueprints/6864/1997-volkswagen-golf-iv-(mk4-a4-1j)-5-door-blueprints).
- Fotos: [categoria do Golf IV GTI no Wikimedia Commons](https://commons.wikimedia.org/wiki/Category:Volkswagen_Golf_IV_GTI). As mais usadas foram "VW Golf GTI (IV) – Frontansicht" e "– Heckansicht, 13. Juni 2011, Wuppertal.jpg", e "20th Interior.jpg".
- Lidos só no resultado da busca, sem abrir a página: [Webmotors](https://www.webmotors.com.br/wm1/?p=666289), para a roda de 16, e [cars-data](https://cars-data.com/en/volkswagen/golf/mk4/1-8-5v-turbo-gti-180hp--26047/specs), com 7,9 s e 222 km/h.

Peso: 177 mil triângulos por fora, 177 mil por dentro e 308 mil nas peças da oficina.

### Rolê Moleza 2.0

| | Medida | De onde |
|---|---|---|
| Comprimento, largura e altura | 4,371 × 1,669 × 1,358 m. O de verdade tem 4,366 × 1,668 × 1,358 m | ficha |
| Entre-eixos | 2,574 m | ficha |
| Bitolas | 1,406 m na frente e atrás | ficha |
| Motor e peso | 2.0 de 110 cv a 5.600 rpm e 17,3 kgfm a 3.000 rpm, 1.100 kg, tração na frente | ficha |
| Marchas | cinco, com relações estimadas | conta pela velocidade final e pelo 0 a 100 |
| Pneu 185/70 R13 | raio de 0,290 m | conta, com a carga |
| Curvas da chapa, vidros e interior | | medidos no desenho em vistas e nas fotos |

- Fichas: [Ficha Completa, SL/E 2.0 1988 e SL/E 1.8 1988](https://www.fichacompleta.com.br/en/carros/comparativo/monza-sl-e-2-0-1988-vs-monza-sl-e-1-8-1988), [Carzin, Monza 1988](https://carzin.com.br/chevrolet/carros/monza/1988/ficha-tecnica/) e [JK Carros](https://jkcarros.com.br/?p=396), as duas últimas para pneu e câmbio.
- História: [AutoPapo, Monza de 1986 a 1996](https://autopapo.com.br/noticia/chevrolet-monza-historia-do-modelo-entre-1986-e-1996/).
- Vistas: [Chevrolet Monza SL/E de duas portas de 1984](https://getoutlines.com/blueprints/23575/1984-chevrolet-br-monza-sl-e-2-door-tag-blueprints), em getoutlines.com, com licença Creative Commons, usada só para medir. A frente do desenho é a antiga, e a de 1988 veio das fotos.
- Fotos por fora, do painel e das portas: [Car.blog.br, Monza SL/E 1989](https://www.car.blog.br/2013/12/monza-sle-1989-18-alcool-fotos-consumo.html) e a categoria Chevrolet Monza (Brazil, sedan) no Wikimedia Commons ("Chevrolet Monza 2.0 SLE 2-dr", "Chevrolet Monza 2.0 SLE 2dr", "Chevrolet Monza 2dr side" e "Chevrolet Monza 1.8 rv").

Tudo foi só olhado no navegador. Nenhum arquivo ou malha foi baixado.

### Treta Lança Dez

| | Medida | De onde |
|---|---|---|
| Comprimento, largura e altura | 4,495 a 4,505 × 1,810 × 1,480 m | fichas. A malha tem 4,50 × 1,81 × 1,475 m, sem retrovisores e antena |
| Entre-eixos | 2,650 m | ficha |
| Bitolas | 1,545 m nos dois eixos | ficha |
| Motor e peso | 2.0 turbo, 295 cv a 6.500 rpm, 366 N·m a 3.500 rpm e 1.565 kg | ficha |
| Marchas | cinco, com relações estimadas | as fichas lidas só dão o número de marchas. As relações são de memória e deram certo na conta da máxima |
| Curva de torque | dois pontos da ficha, e o resto estimado | ficha |
| Pneu 245/40 R18 | raio de 0,327 m | conta |
| Curvas da chapa, faróis, vidros e interior | | medidos no desenho em vistas e nas fotos |

- Ficha: [autoevolution](https://www.autoevolution.com/cars/mitsubishi-lancer-evolution-x-2008.html) e [Wikipedia](https://en.wikipedia.org/wiki/Mitsubishi_Lancer_Evolution).
- Vistas, usadas só para medir: [Lancer Evo X](https://getoutlines.com/blueprints/car/mitsubishi/mitsubishi-lancer-evo-x.png), e os desenhos 27392, 13338, 7711 e 27394 do mesmo site, getoutlines.com.
- Fotos por fora: [categoria do Evolution X no Wikimedia Commons](https://commons.wikimedia.org/wiki/Category:Mitsubishi_Lancer_Evolution_X). As mais usadas foram "Mitsubishi Lancer Evolution X front view (United States) (2).jpg", "Mitsubishi Evo X rear DSC08497 (cropped).jpg" e as duas "2011 Mitsubishi Lancer Evolution MR in Wicked White" (frente e traseira).
- Detalhes e painel: [galeria da evo](https://www.evo.co.uk/mitsubishi/evo/19381/mitsubishi-lancer-evolution-x-pictures).
- O emblema da Treta é invenção nossa e não lembra os três losangos da marca de verdade.

Peso: 192 mil triângulos por fora (191.993) e 186 mil por dentro (185.738).

### Folga Comboio 1600

| | Medida | De onde |
|---|---|---|
| Comprimento, largura e altura | 4,397 × 1,746 × 1,912 m | ficha. A malha tem 4,41 m, com a placa e a ponteira, 1,734 m de lata sem os retrovisores e 1,912 m |
| Entre-eixos | 2,400 m | ficha |
| Bitolas | 1,387 m na frente e 1,436 m atrás | ficha |
| Motor e peso | boxer 1.6 a ar atrás, 58 cv a 4.400 rpm, 110 N·m a 2.600 rpm e 1.166 kg | ficha |
| Curva de torque | dois pontos da ficha, e o resto estimado | ficha |
| Marchas | quatro, com relações estimadas | não achei fonte. São as do Fuzuê com diferencial mais curto |
| Roda e pneu | raio de 0,322 m, pneu de 185 mm | estimativa. Confira se a medida exata importar |
| Portas, vidros, faróis, lanternas e respiros | | medidos nas fotos de frente, lado e traseira |
| Painel, bancos e forros | | medidos nas fotos do interior |

- Ficha: [Ficha Completa, Kombi Standard 1.6 1994](https://www.fichacompleta.com.br/carros/volkswagen/kombi-standard-1-6-1994).
- Fotos por fora e por dentro: [Autoentusiastas, Kombi Clipper brasileira, parte 3](https://autoentusiastas.com.br/2016/09/kombi-clipper-brasileira-15-parte-3/).
- Painel, bancos e traseira: [Ateliê do Carro, Kombi Clipper 1994](https://ateliedocarro.com.br/carro/kombi-clipper-1994-otima-para-passeios-ou-trabalho/).
- Proporção da frente, só olhando: [getoutlines.com, T2](https://getoutlines.com/vector-drawings/670/1967-1979-volkswagen-t2-transporter-blueprints).
- Detalhes do para-choque preto, dos aros dos faróis e dos retrovisores: resultados de busca de imagem de carros brancos de 1995 e 1996.

Peso: 192 mil triângulos por fora (192.328), 160 mil por dentro (160.025) e 101 mil nas peças (100.768).

### Rolê De Vinte 4.0

| | Medida | De onde |
|---|---|---|
| Comprimento, largura e altura | 4,830 × 1,990 × 1,880 m | ficha. A malha tem 4,84 × 1,99 × 1,86 m, sem retrovisores, escape e grade da janela |
| Entre-eixos | 2,920 m | ficha |
| Bitolas | 1,610 m na frente e 1,640 m atrás | ficha |
| Motor | Maxion S4 de 3.990 cm³, 92 cv a 2.800 rpm e 269,8 N·m (27,5 kgfm) a 1.600 rpm | ficha |
| Peso | 2.189 kg | ficha |
| Marchas | 5,82, 3,31, 2,14, 1,41, 1,00 e ré 5,91 | fórum 4x4 Brasil. Outra mensagem do mesmo tópico dá 5,08 para a primeira |
| Diferencial | 3,73 | conta, a partir de 126 km/h a 3.200 rpm. Sem fonte |
| Pneu 255/75 R16 | raio de 0,390 m carregado | medida da ficha e conta |
| Cx e área | 1,56 m² juntos | estimativa, acertada pela máxima |
| Curva de torque | dois pontos da ficha, e o resto estimado | |
| Curvas da chapa, faróis, vidros e interior | | medidos no desenho em vistas e nas fotos |

- Ficha: [Ficha Completa, D-20 Custom De Luxe 4.0 CS 1994](https://www.fichacompleta.com.br/en/carros/comparativo/d-20-custom-de-luxe-4-0-cs-1994-vs-d-20-conquest-4-0-turbo-cs-1996).
- Marchas: [fórum 4x4 Brasil](https://www.4x4brasil.com.br/forum/archive/index.php/t-41400.html).
- Vistas, usadas só para medir: [D20 de 1993](https://getoutlines.com/blueprints/18382/1993-chevrolet-d20-pick-up-tag-blueprints).
- Fotos: dois anúncios de 1994, [4.0 cabine simples](https://carrosp.com.br/comprar/picape/chevrolet/d20/4.0-diesel-cabine-simples/1994/7776379/) e [S Luxe](https://carrosp.com.br/comprar/picape/chevrolet/d20/3.9-s-luxe-diesel-cabine-simples/1994/7775883/), e duas do Wikimedia Commons, [Conquest de 1992](https://commons.wikimedia.org/wiki/File:ChevroletD201992Conquest.jpg) e [D 20 no cerrado](https://commons.wikimedia.org/wiki/File:D_20_no_cerrado_-_panoramio.jpg).
- Painel e caçamba por dentro: miniaturas da busca de imagens do Google, sem abrir as páginas.

Peso: 189 mil triângulos por fora, 160 mil por dentro e 195 mil nas peças da oficina.

### Xodó Dobro Trilha 1.8

| | Medida | De onde |
|---|---|---|
| Comprimento, largura e altura | 4,478 × 1,768 × 1,957 m, com rack | ficha. A malha tem 4,48 m com o estepe, 1,77 m sem estribo e retrovisores, e 1,96 m com o rack |
| Entre-eixos | 2,583 m | ficha |
| Bitolas | 1,523 m na frente e 1,520 m atrás | ficha |
| Motor | 1.8 flex, 114 cv a 5.500 rpm e 181 N·m (18,5 kgfm) a 2.800 rpm, no álcool | ficha |
| Peso | 1.455 kg | ficha |
| Marchas | 4,273, 2,238, 1,520, 1,156 e 0,971, ré 3,909 e diferencial 4,067 | Car Blog BR |
| Curva de torque | dois pontos das fontes, e o resto estimado | |
| Cx × área | 1,11 m² | estimado |
| Pneu 205/70 R15 | raio de 0,332 m | conta pela medida do pneu, um pouco abaixo do diâmetro livre |
| Curvas da chapa, vidros e interior | | medidos no desenho em vistas do carro comum de 2001 e nas fotos da Adventure |

Peso: 194 mil triângulos por fora, 179 mil por dentro e 326 mil nas peças da oficina.

- Ficha: https://www.fichacompleta.com.br/carros/fiat/doblo-adventure-1-8-2007
- Texto, relações de marcha e fotos do carro de 2007: https://www.car.blog.br/2010/08/fiat-doblo-2007-adventure-tryon.html
- Vistas, usadas só para medir: https://getoutlines.com/blueprints/19830/2001-fiat-doblo-tag-blueprints
- Traseira, de um carro mais novo: https://autopapo.com.br/noticia/carro-usado-doblo/
- Wikimedia Commons: "Fiat Doblò Adventure 20150828-DSC 0167.JPG"

### Toca Hilário 3.0

| | Medida | De onde |
|---|---|---|
| Comprimento, largura e altura | 5,260 × 1,835 × 1,860 m | ficha. A malha tem 5,24 × 1,86 × 1,85 m, sem retrovisores |
| Entre-eixos | 3,085 m | ficha |
| Bitolas | 1,540 m nos dois eixos | de memória, sem fonte |
| Motor | 2.982 cm³, diesel turbo, 171 cv a 3.600 rpm e 343 N·m (35 kgfm) a 1.400 rpm | ficha |
| Peso | 1.935 kg | ficha |
| Marchas | 4,313, 2,330, 1,436, 1,000, 0,838 e ré 4,220 | teste da SR5 TDi australiana, mesma caixa de cinco marchas |
| Diferencial | 3,727 | mesmo teste |
| Pneu 265/65 R17 | raio de 0,386 m carregado | a medida é de memória (a ficha diz 265/70 R16), e o raio é conta |
| Cx e área | 1,10 m² juntos | estimativa, acertada pela máxima |
| Curva de torque | dois pontos da ficha, e o resto estimado | |
| Centro de peso | 0,53 m de altura | abaixado de propósito: o de verdade passa de 0,65 m, e a picape tombaria |
| Curvas da chapa, faróis, vidros e interior | | medidos no desenho em vistas e nas fotos |

- Ficha: [Ficha Completa, Hilux SRV 3.0 Turbo 4x4 CD 2012](https://www.fichacompleta.com.br/carros/toyota/hilux-srv-3-0-turbo-4x4-cd-2012).
- Marchas: teste da SR5 TDi no [GoAuto](https://www.goauto.com.au).
- Vistas, usadas só para medir: [Hilux cabine dupla de 2014](https://getoutlines.com/blueprints/19471) e [frente e traseira de 2011 a 2015](https://getoutlines.com/vector-drawings/642).
- Fotos: [Autoentusiastas, Hilux SRV cabine dupla no uso](https://autoentusiastas.com.br/2015/06/toyota-hilux-cabine-dupla-flex-srv-4x2-no-uso) e a categoria [Toyota HiLux (AN10/AN20/AN30, 2011)](https://commons.wikimedia.org/wiki/Category:Toyota_HiLux_(AN10/AN20/AN30,_2011)) do Wikimedia Commons.

Peso: 196 mil triângulos por fora, 175 mil por dentro e 342 mil nas peças da oficina.

### Toca Coroa 2.0

| | Medida | De onde |
|---|---|---|
| Comprimento, largura e altura | 4,620 × 1,775 × 1,475 m | ficha. A malha tem 4,62 × 1,77 m, e o teto fica em 1,46 m, entre a ficha brasileira e os 1,455 m da europeia |
| Entre-eixos | 2,700 m | ficha |
| Bitolas | 1,519 m na frente e 1,521 m atrás | ficha |
| Motor e peso | 2.0 de dezesseis válvulas, 154 cv a 5.600 rpm, 20,3 kgfm a 4.800 rpm (etanol) e 1.295 kg | ficha |
| Marchas | as sete simuladas do CVT, com relações estimadas | a ficha traz só o número de marchas. As relações são minhas, escolhidas para a quinta fechar a máxima |
| Curva de torque | dois pontos da ficha, e o resto estimado | ficha |
| Pneu 205/55 R16 | raio de 0,316 m | conta |
| Vão do solo | 0,155 m | ficha |
| Curvas da chapa, faróis, vidros e interior | | medidos no desenho em vistas e nas fotos |

- Ficha: [Ficha Completa, Corolla XEi 2.0 de 2014 e de 2015](https://www.fichacompleta.com.br/en/carros/comparativo/corolla-xei-2-0-2014-vs-corolla-xei-2-0-2015). Altura europeia: carsized.com, página do toyota-corolla-2013-sedan-eu.
- Vistas: [2015 Toyota Corolla](https://getoutlines.com/blueprints/19377/2015-toyota-corolla-tag-blueprints), em getoutlines.com, usadas só para medir. Nada foi baixado nem copiado para o projeto.
- Fotos por fora e por dentro: [Car Blog, Corolla XEi 2015 automático](https://www.car.blog.br/2014/03/toyota-corolla-xei-2015-automatico.html).
- Não havia vista de cima. A planta foi deduzida cruzando os mesmos pontos de frente, de trás e de lado.
- O emblema é o da Toca (`toca.cjs`). Na tampa há só um "2.0" com algarismos próprios. Nome, versão e letra de verdade não aparecem.

Peso por fora: 188 mil triângulos (188.366). Por dentro: 160 mil (160.414).

### Rolê Giro

| | Medida | De onde |
|---|---|---|
| Comprimento, largura e altura | 4,360 × 1,735 × 1,664 m | ficha |
| Entre-eixos | 2,620 m | ficha |
| Bitola | 1,504 m | medida no desenho. Nenhuma ficha achada traz o número |
| Peso | 1.255 kg | ficha |
| Motor | 1.8 com 178 N·m, para ter a mesma força por quilo da viatura de antes. O de verdade tem 108 cv | escolha do jogo |
| Pneu 195/65 R15 | raio de 0,312 m | conta |
| Curvas da chapa, faróis, grades e vidros | | medidos no desenho e nas fotos |

- Fichas: [Carro.blog.br, LT 1.8 2013](https://carro.blog.br/ficha-tecnica/chevrolet/chevrolet-spin/chevrolet-spin-2013/chevrolet-spin-lt-1-8-2013-preco-ficha-tecnica-consumo-equipamentos-e-fotos) e [Autoo, LT 1.8 2017](https://www.autoo.com.br/chevrolet/spin/2017/lt-18-8v-flex-manual-4p/).
- Vistas: [Chevrolet Spin 2014](https://getoutlines.com/blueprints/23936/2014-chevrolet-spin-tag-blueprints), em getoutlines.com, com licença CC BY 4.0, usada só para medir.
- Fotos: [Chevrolet Spin](https://commons.wikimedia.org/wiki/Category:Chevrolet_Spin) no Wikimedia Commons. As viaturas aparecem também em [Motor Show](https://motorshow.com.br/policia-de-sp-ganha-corolla-e-spin-para-patrulhamento) e [Gazeta de S.Paulo](https://www.gazetasp.com.br/cotidiano/54640-governo-de-sp-entrega-novas-viaturas-para-policia-milita/). Dali veio só o lugar do giroflex. A pintura é a do jogo, sem brasão nem faixa de polícia real.

### Rolê Corça Maxi

| | Medida | De onde |
|---|---|---|
| Comprimento, largura e altura | 3,79 × 1,65 × 1,43 m. O de verdade tem 3,822 × 1,646 × 1,432 m | ficha |
| Entre-eixos | 2,49 m | ficha |
| Bitolas | 1,417 e 1,408 m | ficha (D-111) |
| Pneu 175/65 R14 | raio de 0,290 m | conta |
| Curvas da chapa, vidros e interior | | medidos no desenho em várias vistas e nas fotos |

- Medidas: [Ficha Completa, Maxx](https://www.fichacompleta.com.br/carros/chevrolet/corsa-maxx-1-8-2008), da mesma carroceria.
- Vistas: [Chevrolet Corsa 5-door hatchback 2012](https://hum2d.com/clipart/chevrolet-corsa-5-door-hatchback-2012-blueprint/), em hum2d.com.
- Frente, traseira e painel: galeria do [Autoo](https://www.autoo.com.br/galeria/guia-do-carro-usado-chevrolet-corsa/), [Car.blog.br](https://www.car.blog.br/2012/01/corsa-hatch-2009-14-flex-maxx-usado.html) e [Carro.blog.br](https://carro.blog.br/chevrolet-corsa-maxx-1-4-2010-preco-ficha-tecnica-consumo-equipamentos-e-fotos-conforto-simples-com-bom-espaco-interno-e-direcao-leve.html).

## O que cada carro pode pedir

- **Carro só por fora:** sem os arquivos `-cabin.cjs` e `-kit.cjs`, o gerador faz só a carroceria. É o caso da viatura.
- **`covered`** diz o que some debaixo de um para-choque novo. No Topázio são as lâminas cromadas e as duas placas.
- **`halved: true`** num painel desenha a metade direita, e o espelho completa sem fresta no meio. Serve para o capô em concha e a tampa que dobram a esquina, como no Único.
- **Lataria redonda:** `lane` faz o perfil que sobe, vira e desce, e `dome` olha a chapa de um ponto de dentro, em leque. Com os dois, o para-lama e a cabine do Fuzuê são uma folha só, sem emenda.
- **`glide`** é a curva para poucos pontos mal espaçados, como o contorno de um vidro oval.
- **`slim`** no plano do interior estreita forros e assoalho. O Fuzuê é uns 8 cm mais estreito de cada lado que os quadrados.
- **Cobrir a fresta do teto:** no interior, o forro do lado pode passar um dedo da linha da tampa, como o `brim` do Bolota. Sem isso, o canto de trás mostra o céu.
- **Quatro portas:** o contorno da lateral passa pelas duas de uma vez, e a coluna preta do meio são duas chapas por cima das molduras, uma em cada porta. Veja `blind` no Páreo.
- **Vidro de trás até a beirada:** a borracha larga de `lidGlass` é a tarja preta. A lanterna e a tampa seguem a mesma linha.
- **Para-choque com cordão:** em `bead`, o cordão preto salta da parede pintada e some na esquina. A chapa de baixo segue a linha dele. Veja `guard` na Firula.
- **Lanterna com olhos:** a lente vermelha tem um furo para cada luz, e cada uma é um painel saltado. Veja `LIGHTS` na Firula.
- **`belt`** no interior pode subir com a janela: é uma função de `z`.
- **`pins`** no kit aproxima os pinos do capô, para o que afina na frente.
- **`plasticoEscuro`** é o para-choque sem pintura. O material `preto` é o forro, e a régua não aceita peça presa nele.
- **`cloth: "ribbed"`** troca o tecido de fábrica por vinil em gomos, e **`"hide"`**, por couro liso.
- **`drill`** no volante faz os raios de chapa, com furos.
- **`lid.from`** no kit diz de que altura a tampa traseira começa.

## Farol

- **Refletor:** `nested` encosta a tigela atrás da lente, e `bowl` desenha.
- **Fundo:** é o painel `cromado`, mais fundo que a tigela. A volta do farol vai também em `open`, no `lining`. Sem isso o forro escuro passa na frente do refletor.
- **Cromado de enfeite é `friso`.** O material `cromado` na frente do carro acende junto com o farol.

## Conferir

O gerador para com erro se uma linha de painel cruzar com ela mesma ou com um recorte. No jogo, `res://tests/car_model.gd` e `res://tests/cabin.gd` conferem rodas, folgas, luzes e nomes de cada carro. Por fora, são cerca de 150 mil triângulos no Seta, 155 mil no Bolota, 158 mil no Páreo, 159 mil na Firula, 165 mil no Gole, 167 mil no Único, 177 mil no Charrete, 178 mil no Corça, 179 mil na Saideira, 188 mil no Giro, 189 mil no Topázio e 191 mil no Fuzuê. Para as peças da oficina, rode `node art/cars/coachwork/encaixe.cjs`. O jogo troca por versões mais simples quando o carro está longe.
