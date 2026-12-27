# Radial Leste

Notas da área que vai do Parque Dom Pedro ao Tatuapé, começadas em 27/12/2026. Tudo aqui fica na escala e no lugar reais. Coordenadas do mundo, em metros (x para leste, z para o sul, a partir do MASP).

## O que tem

129 blocos, 8,5 km², 84 MB. A avenida muda de nome no caminho: Viaduto do Glicério, Viaduto e Avenida Alcântara Machado, Rua Melo Freire. O recorte acompanha a avenida e a linha do trem, com Brás, Mooca e Belém dos dois lados. Templo de Salomão e Vila Maria Zélia ficaram de fora, ao norte.

## Divisa com o Centro

O Centro é encolhido e esta área não. As ruas só batem onde ele está no lugar real, de z = −1300 para o sul.

| Trecho | Como fica |
|---|---|
| x = 2560, z de −1300 a −768 | aberto: Rangel Pestana, Tabatinguera, Carolina Augusta, Conde de Sarzedas |
| x = 2304, z de −768 a −512 | aberto: as duas pistas da Radial Leste-Oeste, Estudantes, Praça Almeida Júnior. O bloco (9, −3) é desta área, porque o Viaduto do Glicério começa nele |
| x = 2560, z de −512 a −256 | aberto: São Paulo, Lins, Barão de Iguape |
| x = 2560, z de −2048 a −1302 | fechado dos dois lados (`shut` no `area.toml`). O Centro mostra ali um lugar que na vida real fica 230 m a leste |
| ao norte de z = −2048 | sem vizinho: a área começa em x = 2816, para o Mercadão não aparecer duas vezes |

## Viadutos

O Glicério, o 31 de Março, o 25 de Março e o Mercúrio se cruzam em até três andares. Para dar certo, o [decks.rs](../tools/osm-import/src/decks.rs) passou a tratar cada pista como um curso próprio:

- pistas gêmeas ficam no mesmo nível o tempo todo;
- a rampa acompanha o viaduto enquanto encosta nele e depois segue a própria altura, com mureta entre os dois;
- um viaduto pode passar por baixo de outro do mesmo nó;
- a subida para nos 6 %, ou começa a cavar a rua de baixo.

O Centro ganhou com isso: 481 m de rua com tranco, contra 644, e sete trechos com mais de 20 %, contra onze.

## Onde o jogo se afasta da realidade

- As obras do corredor de ônibus de 2026 não aparecem. A avenida está livre.
- Os trilhos do metrô e do trem, o Tamanduateí e as estações ainda não existem. O lugar deles está guardado.
- O Viaduto Carlos Ferraci sobe 15 % nas pontas, por ter pouco espaço entre as ruas de baixo.

## De onde vem o mapa

OpenStreetMap de 21/12/2026 (ODbL) e o relevo do Copernicus. Fotos e o Street View foram vistos só para conferir forma e proporção. Nenhuma foto entra no jogo nem no repositório.
