# Congonhas

Área `congonhas`, em tamanho e lugar reais (D-157): 216 blocos, uns 14 km², do sul do Ibirapuera e da Marginal até o fim da pista, com Campo Belo, Planalto Paulista e o começo do Jabaquara. Dá para sair do Ibirapuera pela Rubem Berta e chegar ao terminal pela Moreira Guimarães, pela Washington Luís e pelo Túnel Paulo Autran, como de verdade, ou vir da Marginal pela Bandeirantes.

## Divisas

| Vizinha | Onde | Cuidado |
|---|---|---|
| `ibirapuera` | z = 4096 m, e o bloco (1, 16), que passou para Congonhas | A divisa antiga corria ao longo da Rubem Berta |
| `marginal` | a escada de blocos entre x = −3072 m e x = −1536 m | Ela só tem o que está em `area.toml` |

## O aeroporto

O gerador reconhece um `aeroway=aerodrome` com pista e o refaz inteiro ([airport.rs](../tools/osm-import/src/airport.rs)). A cidade para no muro dele, como no autódromo ([venue.rs](../tools/osm-import/src/venue.rs)). Tudo sai do OpenStreetMap: contorno, pistas, taxiways, pátios, portões, hangares e terminal.

| Parte | O que existe | De onde vem a medida |
|---|---|---|
| Planalto | As pistas ficam 15 a 20 m acima das avenidas do norte e do leste, com barranco de grama | Relevo do Copernicus, só sem o ruído. A pista sobe uns 14 m do norte para o sul |
| Pistas | 17R/35L com 1.932 m e 17L/35R com 1.490 m, as duas com 45 m, contando o trecho antes de cada cabeceira | OpenStreetMap |
| Pintura | Cabeceiras, números, setas do trecho recuado, zona de toque, eixo e bordas; linhas amarelas das taxiways, paradas antes da pista e número dos portões | Desenho padrão de aeroporto, em proporção |
| Áreas de escape | O leito de blocos com setas amarelas nas duas pontas da pista principal, sobre a estrutura de aço azul que passa por cima do barranco | 72 m no norte e 64 m no sul, com 47,4 m de largura. A estrutura é por [fotos](https://commons.wikimedia.org/wiki/Category:Congonhas_Airport) |
| Terminal | A ala comprida da avenida, o saguão de canto redondo com a marquise branca de nervuras, e o corredor de concreto do lado dos aviões | Contorno do OpenStreetMap. Alturas estimadas por fotos |
| Pontes | As doze, com a galeria fixa de concreto, o tambor e o tubo que encosta na porta | Lugar e comprimento do OpenStreetMap |
| Torre | Branca, de oito lados, com a cabine que abre no alto | Lugar do OpenStreetMap. A altura (uns 44 m) é estimada |
| Hangares e prédios | Todos os do mapa, com portas de correr voltadas para o pátio | Contorno do OpenStreetMap e altura do Open Buildings |
| Passarela | A laranja da Washington Luís, com a rampa redonda e o elevador | Traçado do OpenStreetMap. O resto por fotos |
| Túnel Paulo Autran | Desce ao lado da Washington Luís, passa por baixo dela e sai na praça do terminal | Traçado do OpenStreetMap. A fundura é a que a rua de cima pede |
| Muro | Branco, com arame em cima, onde não há prédio | Contorno do OpenStreetMap |

## Os aviões

Sete aviões pousam, taxiam até o portão, esperam, são empurrados e decolam, num rodízio de 13 minutos que não acaba: um pouso a cada 112 segundos e uma decolagem entre dois pousos ([flights.gd](../game/godot/world/flights.gd)). Eles chegam do norte, por cima da Washington Luís e de Moema, e saem para o sul. Os caminhos saem das taxiways do mapa ([routes.rs](../tools/osm-import/src/airport/routes.rs)) e vão para o jogo em `flights.json`, ao lado dos blocos da área. Mais uns 80 aviões ficam parados: os das companhias, turboélices e jatos pequenos.

O desenho dos três tipos é próprio ([plane_mesh.gd](../game/godot/world/plane_mesh.gd)). **As companhias são inventadas:** Garoa, Vaivém, Pipa, Jabuti Aéreo, Bem-te-vi e Sereno.

Peso: todos os aviões em movimento saem em dois desenhos, e cada tipo parado em mais dois. Avião a mais de 190 m usa uma malha com um décimo dos triângulos. Longe do aeroporto nada disso é desenhado.

## Onde o jogo se afasta do real

- Não há como entrar no pátio: o aeroporto é fechado, como o de verdade. O chão, o muro e os prédios têm colisão.
- O aeroporto real fecha das 23h às 6h. No jogo os aviões voam a noite toda.
- Só a pista principal é usada, sempre do norte para o sul. O vento real às vezes inverte.
- O terminal não tem interior, e o nome aparece sem o logotipo da concessionária.
- A garagem subterrânea não existe. Em cima dela fica o gramado.
- O leito de escape não segura quem passa por cima.
- A praça do Memorial 17 de Julho é só a praça, sem as frases.

## De onde veio

- Ruas, aeroporto e contornos: OpenStreetMap. No sudoeste da área faltavam quase todos os prédios. Entraram uns 70 mil contornos do Google Open Buildings e do Microsoft Building Footprints, pela Overture, com a altura do Open Buildings 2.5D.
- Relevo: Copernicus GLO-30, como no resto da cidade.
- Fotos do Wikimedia Commons e vistas aéreas serviram só de referência. Nada foi copiado.
