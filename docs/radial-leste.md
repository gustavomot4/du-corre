# Radial Leste

Notas da área que vai do Parque Dom Pedro ao Tatuapé, começadas em 27/12/2026. Tudo aqui fica na escala e no lugar reais. Coordenadas do mundo, em metros (x para leste, z para o sul, a partir do MASP).

## O que tem

131 blocos, 8,6 km², 90 MB. A avenida muda de nome no caminho: Viaduto do Glicério, Viaduto e Avenida Alcântara Machado, Rua Melo Freire. O recorte acompanha a avenida e a linha do trem, com Brás, Mooca e Belém dos dois lados. A avenida continua até o estádio na área seguinte: [itaquera.md](itaquera.md). Templo de Salomão e Vila Maria Zélia ficaram de fora, ao norte.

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

## Metrô e trem

`[rails]` no `area.toml` liga os trilhos do OpenStreetMap ([tracks.rs](../tools/osm-import/src/tracks.rs)). São 52,8 km no chão e 5,3 km em viaduto, na posição real:

- **Metrô (Linha 3):** sai do túnel perto da Rangel Pestana, corre em viaduto até o Brás e desce para o lado do trem. Terceiro trilho com capa amarela, sem fios.
- **Trem:** dormentes, brita, pórticos a cada 52 m e dois fios por via. O trecho em túnel no Belém não é feito.
- **Muro:** o contorno do leito tem muro de 2,6 m com oito painéis pintados, desenhados no shader ([railway_looks.gdshaderinc](../game/godot/world/railway_looks.gdshaderinc)). Os desenhos são nossos: nenhum mural real foi copiado.
- **Estações:** plataformas do mapa com faixa amarela e cobertura ([platforms.rs](../tools/osm-import/src/platforms.rs)). Prédio que fica em cima dos trilhos vira telhado de concreto sobre pilares, pela lista `halls`: Tatuapé, Belém, Bresser-Mooca, Brás, Pedro II, Juventus-Mooca e os pátios do metrô.

O terreno é moldado para rua e trilho juntos, então a rua que passa por baixo ou por cima do trem ganha o vão certo. A Marginal tem o trem dela em [rails.rs](../tools/osm-import/src/rails.rs), mais simples, ligado por `works`. Área com `[rails]` não usa aquele.

## Prédios históricos

Os números de `Landmark` desta frente vão de 160 a 167, e os de `Stone`, de 32 a 51. Os próximos são 168 e 52.

- **Palácio das Indústrias** ([industrias.rs](../tools/osm-import/src/landmarks/industrias.rs)): torre com o dragão e o mastro, torre oeste com o beiral, cinco arcos na entrada, salão com friso e relógio, casa leste com os bois e a galeria, alas baixas de tijolo com ameias, claustro e o borboletário. Contorno e lugar do OpenStreetMap; alturas estimadas por fotos (a torre com 38 m, o salão com 22 m).
- **Bom Jesus do Brás** ([matriz.rs](../tools/osm-import/src/landmarks/matriz.rs)): as duas torres com relógio (43 m até a cruz), o pórtico de colunas pareadas, os nichos e o Cristo no alto. O contorno do mapa junta a casa de telhado vermelho da esquerda, feita no mesmo arquivo, e o ponto de táxi do largo.
- **Hospedaria dos Imigrantes** ([imigrantes.rs](../tools/osm-import/src/landmarks/imigrantes.rs)): o U com a arcada, o corpo do meio com a janela em leque, a fonte, as estátuas, as palmeiras e a grade da Rua Visconde de Parnaíba.
- **Cotonifício Crespi e estádio da Rua Javari** ([crespi.rs](../tools/osm-import/src/landmarks/crespi.rs)): o bloco de tijolo da esquina da Taquari e a arquibancada coberta com o campo. O mercado que funciona no cotonifício não aparece com o nome, e o escudo do clube também não.
- **São José do Belém** ([belem.rs](../tools/osm-import/src/landmarks/belem.rs)): as torres com agulha, os arcos listrados, as naves baixas e o São José na pedra, no meio do largo.
- **Vizinhos conhecidos:** `[[building]]` no `area.toml` diz o tipo e a cor (`variant`, de 0 a 31) de um prédio comum pelo número dele no mapa. Serve para acertar o que fica ao lado de um monumento.
- **Em volta do palácio:** a praça de pedra, os gramados, as árvores e o caminho de tijolo vêm de [own.py](../tools/osm-import/areas/radial/own.py), porque o mapa aberto não os tem. Ele escreve `own.osm`, que o gerador lê junto com o `map.osm.gz` de qualquer área.
- **Estimado:** as esculturas são volumes simplificados, e o friso tem figuras nossas.

## Rio, placas e prédios de hoje

- **Tamanduateí** ([canal.rs](../tools/osm-import/src/canal.rs)): canal de paredes de concreto, com a água 5,6 m abaixo da rua e mureta nas margens. Pedido por `[[canal]]` no `area.toml`, com o nome do rio no mapa e a profundidade. O contorno é o do OpenStreetMap; a profundidade é estimada por fotos. Onde o rio passa por baixo da rua, ele some, como na vida real.
- **Placas verdes:** `boards = true` liga as placas de destino ([boards.rs](../tools/osm-import/src/boards.rs)) sem o resto de `works`. Os destinos são os que o OpenStreetMap registra nas placas reais. São 17 na área e nas saídas dela.
- **Platina 220** ([platina.rs](../tools/osm-import/src/landmarks/platina.rs)): o mais alto da cidade, com 172 m. Lâmina branca de janelas soltas, faces escuras dos escritórios, bloco cinza na frente e a caixa de vidro no pé. Altura do mapa; as medidas dos volumes vêm de fotos.
- **Os dois shoppings do metrô Tatuapé** ([tatuape.rs](../tools/osm-import/src/landmarks/tatuape.rs)): listras creme e rosa, cantos de terracota e venezianas redondas. Sem nome na fachada, porque é marca.

- **Cemitério da Quarta Parada** ([graves.rs](../tools/osm-import/src/graves.rs)): fileiras de túmulos de granito, cruzes e capelas entre alamedas, atrás do muro. Vale para qualquer cemitério que o mapa aberto marque. As fileiras são inventadas e nenhum túmulo real foi copiado; perto da rua há mais detalhe do que no meio.

Os acabamentos desta frente (`detail` de `Trim::Ashlar`) vão de 80 a 90, em [east_looks.gdshaderinc](../game/godot/world/east_looks.gdshaderinc). Os do centro ficam abaixo de 80. Dois prédios com o mesmo número saem com a mesma parede.

## Trens andando

O gerador junta as vias principais de ponta a ponta e escreve `trains.json` ao lado do mapa ([trains.rs](../tools/osm-import/src/trains.rs)): o caminho, o sentido (o do mapa: metrô pela direita, trem pela esquerda) e onde cada trem para, pelo meio das plataformas. No jogo, [trains.gd](../game/godot/world/trains.gd) põe os trens num horário que se repete: metrô a cada 98 s com seis carros, trem a cada 170 s com oito. Eles aceleram, freiam, abrem as portas e somem onde a via entra no túnel. Só os que estão a menos de 1.100 m são desenhados, em quatro desenhos por quadro. A mão e o intervalo são escolha nossa. As cores lembram as reais; não há logotipo.

## Onde o jogo se afasta da realidade

- As obras do corredor de ônibus de 2026 não aparecem. A avenida está livre.
- As estações não têm escada nem catraca, e ninguém sobe nos trens.
- Carro não bate em trem: a via é cercada dos dois lados.
- O Viaduto Carlos Ferraci sobe 15 % nas pontas, por ter pouco espaço entre as ruas de baixo.

## De onde vem o mapa

OpenStreetMap de 21/12/2026 (ODbL) e o relevo do Copernicus. Fotos e o Street View foram vistos só para conferir forma e proporção. Nenhuma foto entra no jogo nem no repositório.
