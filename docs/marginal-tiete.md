# Marginal Tietê, sambódromo e Cebolão

Notas das cinco áreas que fecham a volta Centro, Tietê, Cebolão, Marginal Pinheiros, começadas em 30/12/2026. Coordenadas do mundo, em metros (x para leste, z para o sul, a partir do MASP). Tudo fica no lugar e no tamanho reais, menos o trecho de ligação com o Centro.

## As cinco áreas

| Área | O que tem |
|---|---|
| `tiete` | Sambódromo e Anhembi, pontes do Limão, da Casa Verde, das Bandeiras e do Cruzeiro do Sul, Estaiadinha, Barra Funda, Bom Retiro e a ligação com o Centro |
| `freguesia` | pontes da Freguesia do Ó e Júlio de Mesquita Neto, Água Branca |
| `cebolao` | pontes do Piqueri, Atílio Fontana e dos Remédios, começo da Bandeirantes, da Anhanguera e da Castelo Branco, e o encontro dos dois rios |
| `jaguare` | Marginal Pinheiros do Cebolão à Ponte Cidade Universitária, Villa-Lobos, CEAGESP e Linha 9 |
| `tiete-leste` | pontes da Vila Guilherme, da Vila Maria e do Tatuapé, começo da Dutra e Salim Farah Maluf |

Somam 708 blocos (46 km²), 77 mil prédios, 176 viadutos e pontes, e 349 MB no disco depois de geradas: `tiete` 110, `cebolao` 89, `tiete-leste` 61, `jaguare` 53 e `freguesia` 36. O jogo só carrega o que está em volta do carro.

## Saídas para as áreas ao norte

Na linha **z = -6144** (o norte da linha de blocos -24):

| x | O que é |
|---|---|
| -6950 | Rodovia dos Bandeirantes, as duas pistas |
| -5080 | Avenida General Edgard Facó |
| -3180 | Avenida Inajar de Souza |

A Avenida Engenheiro Caetano Álvares sai no alto da área `tiete`.

## A ligação com o Centro

O Centro do jogo é encolhido, e a Luz está 400 m mais ao norte do que na vida real. O Tietê fica no lugar certo. Entre os dois, `[slide]` no `area.toml` estica o chão: na divisa as ruas batem com as do Centro e, 880 m reais depois, cada coisa está onde é de verdade. A Tiradentes e a Rio Branco ficam uns 400 m e 300 m mais compridas. A largura das ruas não muda.

## O rio

| Medida | Valor | De onde vem |
|---|---|---|
| Água | 715 m em todo o Tietê, -102 no jogo. O Pinheiros está a 716 m | Copernicus |
| Largura da água | de 56 a 62 m | OpenStreetMap |
| Margem | pedras soltas no pé, placas de concreto inclinadas e uma faixa de grama no alto | fotos do Wikimedia Commons |
| Inclinação das placas | 0,85 de altura por metro | estimada pelas fotos |

O Tamanduateí corre entre paredes, 5,6 m abaixo da rua, e desce até o nível do Tietê nos últimos 38 m.

## Sambódromo do Anhembi

De Oscar Niemeyer, aberto em 1991. Fica em [sambadrome.rs](../tools/osm-import/src/sambadrome.rs), com as peças do autódromo ([kit.rs](../tools/osm-import/src/autodrome/kit.rs)). O contorno das dez arquibancadas é o do OpenStreetMap, com erro de menos de 50 cm.

| Medida | Valor |
|---|---|
| Pista | 530 × 14 m, com as cercas a 8,1 m do meio |
| Setores ao lado da pista | 78 × 12,6 m ao norte e 78 × 9,9 m ao sul; os dois mais curtos têm 66 m |
| Monumental | 128 m de frente e dois lances, o de cima sobre dez costelas de concreto |
| Setor curvo | em frente à Monumental, em volta do recuo da bateria |
| Arcos de luz | oito pares, com 24,5 m |

O que é estimado, pelas fotos: a altura dos degraus (o topo dos setores fica a 8,8 m e o da Monumental a 19 m), o lugar exato dos arcos e das cabines dos jurados, e a letra de cada portão. O nome do setor B é certo; os outros seguem uma ordem provável.

A pista é aberta: dá para entrar de carro pelos portões largos, a leste, a oeste e pela Olavo Fontoura.

## Pontes com desenho próprio

| Ponte | O que tem | O que é estimado |
|---|---|---|
| Governador Orestes Quércia (Estaiadinha) | uma pista em curva, mastro de duas pernas inclinadas, 80 estais amarelos ([quercia.rs](../tools/osm-import/src/quercia.rs)) | a altura do mastro (66 m), o lugar dele entre a Marginal e a Avenida do Estado, e o número de estais |
| Bandeiras | as duas torres brancas de 1942, na cabeceira sul ([watch_towers.rs](../tools/osm-import/src/watch_towers.rs)) | a altura (26 m) e as janelas |

## Pavilhão do Anhembi

Vizinho do sambódromo, em [anhembi.rs](../tools/osm-import/src/anhembi.rs). Contorno do OpenStreetMap, com 320 × 223 m, e a marquise de 259 × 29 m na frente. A faixa branca (de 8,8 a 14 m), a treliça e as colunas que se abrem em quatro seguem as imagens do projeto da reforma. O pé-direito de 10 m é da administração do lugar. As lojas e marcas não aparecem.

## As outras pontes

Elas têm traçado, faixas e mão do OpenStreetMap, com altura e pilares calculados.

## De onde vem o mapa

- Ruas, trilhos e parte dos prédios: OpenStreetMap de 21/12/2026 (ODbL).
- 32 mil prédios que faltam no OpenStreetMap: Google Open Buildings e Microsoft, pela Overture de 16/12/2026 (ODbL).
- Altura dos prédios sem altura no mapa: Google Open Buildings 2.5D Temporal, de 2023 (CC BY 4.0).
- Os programas que montam o extrato ficam na pasta do projeto, em `mapa-expansao/tiete/dados`.
- Fatos do sambódromo: Prefeitura de São Paulo e Wikipédia. As fotos do Wikimedia Commons serviram só de consulta e não estão no repositório.

## Teste

[loop.gd](../game/godot/tests/loop.gd) passa o carro do piloto automático pela volta inteira a 130 km/h, com o mapa todo gerado. Em 30/12/2026, os trajetos passaram sem parar, com o carro a no máximo 2,1 m do meio da rua:

| Trajeto | Distância |
|---|---|
| Luz até a Tietê, e a volta | 3,6 e 7,6 km |
| Tietê até o Cebolão | 14 km |
| Cebolão até a Marginal Pinheiros, e a volta | 15,2 e 7,6 km |
| Cebolão até o Tatuapé | 19,9 km |
| Tatuapé até a Radial | 8,4 km |
| Bandeirantes até a Tietê | 2,6 km |

Trazer um bloco custou no pior caso 11 ms num quadro, da Tietê até o Cebolão, medido na nuvem. Com outros quatro programas rodando na mesma máquina, foram 28 ms.

## Onde o jogo se afasta da realidade

- O trecho entre a Luz e a Marginal é mais comprido do que o de verdade.
- O gramado entre as pistas é uma faixa contínua.
- A Rua José Antônio Muniz, colada no começo do Viaduto Pacaembu, ficou de fora: as duas pistas se atravessavam.
