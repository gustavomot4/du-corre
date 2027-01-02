# Jaraguá, Bandeirantes e Brasilândia

Notas das áreas `jaragua` e `brasilandia`, feitas em 30/12/2026. Tudo fica na escala e no lugar reais. Coordenadas do mundo, em metros (x para leste, z para o sul, a partir do MASP).

## O que tem

| Área | Tamanho | O que entra |
|---|---|---|
| `jaragua` | 337 blocos, 22 km² | Rodovia dos Bandeirantes da Marginal Tietê até depois do Rodoanel, Anhanguera, Pirituba, bairro do Jaraguá, a Estrada Turística e o topo do pico |
| `brasilandia` | 276 blocos, 18 km² | Largo da Matriz da Freguesia do Ó, Itaberaba, avenidas Inajar de Souza e João Paulo I, Vila Penteado, Brasilândia e Jardim Damasceno |

As duas não se tocam. Chega-se a cada uma pela Marginal Tietê: ao Jaraguá pela Bandeirantes e pela Anhanguera, à Brasilândia pela Edgard Facó, pela Inajar de Souza e pelas ruas da Freguesia. Vai-se sem tela de carregamento, com o relevo real: o topo do pico fica a 1.134 m de altitude, 410 m acima do rio.

## De onde vem cada coisa

| Parte | Fonte |
|---|---|
| Ruas, passagens, escadões e praças | OpenStreetMap |
| Chão | Levantamento a laser da Prefeitura, 2017 (GeoSampa). Fora da cidade, Copernicus |
| Prédios que faltam no OpenStreetMap | Google e Microsoft, pela Overture |
| Altura de prédio, copa e torre | O mesmo levantamento a laser |
| Largura das ruas pequenas | O vão medido entre as casas, menos 1,45 m de calçada de cada lado, entre 3,2 m e a largura usual. São 311 km mais estreitos que o usual |
| Acostamento de 3 m | O mapa diz que há acostamento; a largura é estimada |

Os arquivos `map.osm.gz` têm três ajustes nossos: a mata fechada é a do laser, as pistas dos pedágios ganharam a largura real, e semáforo de faixa de pedestre a menos de 48 m de um cruzamento passou a ser do cruzamento.

## O que o gerador aprendeu

- **Chão medido** (`relief.tif`): substitui o Copernicus na área que o trouxer. Barranco com mais de 30 % de rampa vira grama.
- **Mata fechada** (`crowns.png`, [canopy.rs](../tools/osm-import/src/canopy.rs)): vista de fora, a mata é uma superfície só por cima das copas, na altura medida, desenhada por [forest_looks.gdshaderinc](../game/godot/world/forest_looks.gdshaderinc). Árvore de verdade só aparece onde dá para distinguir: perto da rua e na borda, 8 m para dentro quando há rua a menos de 110 m. É isso que deixa ver a serra inteira do topo sem pesar.
- **Beira da estrada** (`roadside = true`, [roadside.rs](../tools/osm-import/src/roadside.rs)): escadão com corrimão, passarela sobre a rodovia com rampa ou escada, posto aberto para os carros, praça de pedágio (`barrier=toll_booth`), canteiro (`man_made=planter`) e as torres do pico.
- **Ponte sobre chão medido** (`meet`, em [banks.rs](../tools/osm-import/src/banks.rs)): o levantamento não tem pontes e afunda onde elas pousam. O aterro volta à altura da pista nas duas pontas, a rodovia segue reta e a rua de baixo é que desce.
- **Chão sob ponte curta** ([decks.rs](../tools/osm-import/src/decks.rs), `clear`): ponte de menos de uns 40 m deixava um buraco embaixo. Vale para o mapa todo.
- **Acostamento** (`shoulder:width` na via): linha de borda, tachas e defensa metálica. O trânsito não usa.
- **Pedestre e torre de energia** ([walks.rs](../tools/osm-import/src/walks.rs)): ninguém mais anda por dentro das pernas da torre. Vale para o mapa todo, e o `verify` diz onde alguém atravessa parede.
- **Semáforos que se cruzam** ([markings.rs](../tools/osm-import/src/markings.rs), `agree`): onde dois faróis em ângulo abriam juntos, a rua menor passa a esperar a maior. Vale para o mapa todo.

## Pico do Jaraguá

As seis torres estão no lugar, na altura e no formato que o laser mediu ([masts.rs](../tools/osm-import/src/roadside/masts.rs)). A mais alta tem uns 101 m e é presa por cabos. À noite acendem as luzes vermelhas de aviso.

## Pedágios

O recorte tem duas praças de pedágio reais, nas alças do Rodoanel com a Bandeirantes: uma de cinco cabines e outra de quatro. A concessionária não aparece. As cancelas ficam abertas.

## Matriz de Nossa Senhora do Ó

[freguesia.rs](../tools/osm-import/src/landmarks/freguesia.rs). Planta e alturas são do laser: torre de 35 m, nave de 18 m, cúpula com 28 m. O desenho da frente vem de fotos só consultadas. O largo tem as lajes de concreto, as palmeiras nos canteiros, o gramado ao norte e a grade da igreja.

**Estimado:** as laterais e os fundos, que as fotos não mostram, a cor das telhas e a posição exata de cada canteiro.

## Divisas

`cebolao` em z = -6144 e -5888 e `freguesia` em z = -6144. Os quatro recortes do OpenStreetMap se sobrepõem uns 700 m, e cada quarteirão vale pela área dona dele: a rua, o prédio e o semáforo são iguais nos dois arquivos. **Retoque num `map.osm.gz` perto da divisa vai também no vizinho.** Se um lado tiver uma versão velha, o gerador faz as duas ruas, uma por cima da outra. O acostamento segue pela Bandeirantes e pela Anhanguera até o Cebolão.

## Limites conhecidos

- A trilha do Pai Zé e os caminhos dentro da mata não são feitos.
- Postos de gasolina usam uma marca inventada só.

## Testes

`tests/city.gd` com o carro no piloto automático, de ponta a ponta: Rodovia dos Bandeirantes (9,9 km, limite de 180 km/h), Estrada Turística até o topo (8,5 km), Rodoanel, Raimundo Pereira de Magalhães, Parapuã, Deputado Cantídio Sampaio e Itaberaba. `tests/loop.gd` sai da Marginal Tietê e vai, sem parar, ao topo do pico (15,8 km), ao Rodoanel (12,4 km), de volta à Marginal (12,1 km), ao Largo da Matriz (4,3 km) e à Brasilândia (6,7 km). Com a máquina livre, trazer um bloco custou no pior caso 6,4 ms de um quadro, da Marginal ao Rodoanel com limite de 180 km/h. Com um gerador rodando ao lado chegou a 38 ms.

### Quadros por segundo na Estrada Turística

Medido em 01/01 na RX 6600, em 1080p, às 12h30, no nível MÁXIMO, com o carro parado em oito a doze pontos da estrada (D-170):

| | Trecho de mata fechada | Resto da estrada |
|---|---|---|
| Antes | 25 a 33 | 40 a 50 |
| Com a sombra simples e as árvores em pedaços | 41 a 48 | 57 a 59 |
| Com o alívio automático | 57 a 66 | 70 a 74 |

O pior ponto era a 2,5 km do começo: 41 ms por quadro, dos quais 17 ms eram só a sombra das árvores. Hoje ela custa 1 ms.

| Vista | Triângulos | Chamadas de desenho |
|---|---|---|
| Do topo do pico | 551 mil | 732 |
| Rodovia, com o pico ao fundo | 859 mil | 817 |
| Rodovia, na passarela, com mata dos dois lados | 1.288 mil | 1.227 |
| Rua do Jaraguá | 1.006 mil | 1.156 |
| Avenida Faria Lima, para comparar | 847 mil | 1.352 |
| Avenida Paulista, para comparar | 3.300 mil | 1.255 |
