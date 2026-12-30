# Marginal Pinheiros, Faria Lima e Berrini

Notas da área que vai de Pinheiros ao Morumbi, começadas em 27/12/2026. Tudo aqui fica na escala e no lugar reais: nada foi encolhido nem deslocado. Coordenadas do mundo, em metros (x para leste, z para o sul, a partir do MASP).

## Divisas

| Com | Onde | O que passa |
|---|---|---|
| Interlagos | **z = 7168** (o norte da linha de blocos 28). A última linha desta área é a 27 | as quatro pistas da Marginal, o rio, a Linha 9, as ciclovias e a Chucri Zaidan |
| Paulista | coluna de blocos -7 e a leste dela | Rebouças, Nove de Julho, Brasil |
| Ibirapuera | leste das colunas -7 a -13, pela linha de cada bloco em `marginal.rs` | Juscelino Kubitschek, Santo Amaro, Bandeirantes |

Na divisa com Interlagos, em z = 7168, de oeste para leste:

| x | O que é | Faixas | Sentido | Limite real |
|---|---|---|---|---|
| -5846,6 | Marginal, pista local oeste | 3 | sul | 60 km/h |
| -5823,9 | Marginal, pista expressa oeste | 5 | sul | 90 km/h |
| -5807 | Ciclovia Parque Bruno Covas | | | |
| -5675 | eixo do rio, com uns 90 m de água | | | |
| -5590 | Ciclovia do Rio Pinheiros | | | |
| -5577 e -5568 | Linha 9, dois trilhos | | | |
| -5545,2 | Marginal, pista expressa leste | 4 | norte | 70 km/h |
| -5494,7 | Avenida das Nações Unidas (pista local leste) | 3 | norte | 60 km/h |
| -4741,9 e -4709,3 | Avenida Doutor Chucri Zaidan | 4 e 4 | sul e norte | 50 km/h |

**Alturas.** A água fica a **716 m ao norte da Usina de Traição (z = 3738) e a 720 m ao sul dela, até depois de Interlagos**, medido no Copernicus. No mundo do jogo, com a base em 817 m, isso dá -101 e -97. As pistas na divisa ficam entre 726 e 729 m. O monotrilho da Linha 17 acaba antes, em z = 7162.

**Largura.** A pista expressa tem `lanes` × 3,4 m, com 0,95 m de cada lado para a mureta. Não tem calçada.

## Medidas da Ponte Octávio Frias de Oliveira

| Medida | Valor |
|---|---|
| Mastro | 138 m, 76 m de largura no pé e 35,4 m na ponta, ao longo do rio; 12,9 m de fundo no pé |
| Lugar | (-4401, 5692), onde os dois tabuleiros se cruzam. A ciclovia passa por dentro dos dois pés |
| Tabuleiros | caminhos 96097835 (o de baixo, 12 m) e 126052480 (o de cima, uns 24 m) do OpenStreetMap |
| Estais | 144 amarelos: 18 de cada lado de cada borda, a cada 7 m sobre o rio e 6,5 m do outro lado |

Fontes: Wikipédia, Portal São Francisco e fotos do Wikimedia Commons, vistas só para conferir forma e proporção. Nenhuma foto entra no jogo nem no repositório.

## Prédios conhecidos

Ficam em [offices.rs](../tools/osm-import/src/landmarks/offices.rs) e [office_looks.gdshaderinc](../game/godot/world/office_looks.gdshaderinc). A planta é a do mapa.

| Prédio | Medida publicada | O que é estimado |
|---|---|---|
| Pátio Victor Malzoni | 19 andares, vão de mais de 40 m por 30 m, 11 andares por cima, casa bandeirista do século 18 dentro | 80 m de altura, lugar do vão no meio e tamanho da casa (22 × 16 m) |
| B32 | 125 m, seis lados embaixo e quatro em cima | quanto as duas pontas dobram (6,5 m) |
| Plaza Centenário | 139 m, 32 a 34 andares, painéis de alumínio | o topo e o heliponto. O OpenStreetMap diz 194 m, e está errado |
| CENU | Torre Norte 158 m, Oeste e Leste 120 m | a fachada é a de um escritório comum |

A baleia da praça do B32 ficou de fora, porque é obra de um artista.

Fontes: Wikipédia, CTBUH (Skyscraper Center), Architizer e São Paulo Secreto.

## De onde vem o mapa

- Ruas, trilhos e parte dos prédios: OpenStreetMap de 21/12/2026 (ODbL).
- Contorno dos prédios que faltam no OpenStreetMap, uns 30 mil: Google Open Buildings e Microsoft, pela Overture de 16/12/2026 (ODbL).
- Cabeceiras das pontes: a etiqueta `bridge` do OpenStreetMap acaba em cima da pista que a ponte cruza. O extrato estica a ponte até 32 m depois da última pista e põe um aterro que desce a 5,5 %.
- Os programas que montam o extrato ficam na pasta do projeto, em `mapa-expansao/marginal/extrato`.
- Altura dos prédios sem altura no mapa: Google Open Buildings 2.5D Temporal, de 2023 (CC BY 4.0). Comparada com 19 mil prédios de altura conhecida, a mediana erra 1 m nas casas e uns 7 m nas torres. Ela para em 100 m.

## Onde o jogo se afasta da realidade

- Os túneis (Jânio Quadros, Sebastião Camargo, Max Feffer, Ayrton Senna) ainda não existem.
- O gramado entre as pistas e na margem é uma faixa contínua. O mapa não traz essa parte.
- As pontes Eusébio Matoso, Cidade Jardim e Bernardo Goldfarb têm rampa e aterro calculados, não medidos.
- Prédio alto sem uso no mapa, ao lado da Faria Lima, da Berrini, da JK e da Marginal, vira escritório, e a maioria ganha fachada de vidro.
