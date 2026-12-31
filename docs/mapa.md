# O mapa do jogo

> Estado: os lugares foram escolhidos pelo dono em 22/12/2026 (D-071 a D-074), com 16 bairros, um tema em cada. Em 23/12 ele pediu bairros menores: **tamanho real só no que é muito importante** (D-092). A Paulista, a Augusta, o Centro e a Liberdade já existem. O resto espera a aprovação dele. O recorte do primeiro protótipo está em [mapa-prototipo.md](mapa-prototipo.md).

## A regra da redução

1. **Rua, calçada, prédio e carro nunca encolhem.** Faixa estreita e curva fechada demais estragam a direção.
2. **O que é muito importante fica 1 para 1:** Paulista, Augusta, o miolo da Sé e da Liberdade, a pista de Interlagos e a ponte estaiada.
3. **Cada bairro traz só o que dá a cara dele:** as ruas mais conhecidas, os prédios famosos e o que se faz ali. Quarteirão comum entre dois lugares sai do mapa, e o resto se aproxima.
4. **A cidade continua na vista.** Onde o mapa acaba, a rua fecha com obra ou tapume, e os prédios seguem atrás, só como paisagem.

O alvo do mapa inteiro é de **cerca de 30 km²**. Hoje são 13. O desenho anterior, com os bairros quase inteiros, somava 93.

O gerador já faz isso (`shrink.rs`): [plan.rs](../tools/osm-import/src/plan.rs) diz os retângulos que ficam em tamanho real, quanto cada um andou e quais ruas ligam um ao outro. As ruas de ligação encurtam sem estreitar.

| Parte | Tamanho | Estado |
|---|---|---|
| Paulista e Augusta | 9,4 km² | pronta |
| Centro e Liberdade | 3,8 km² | pronta, falta o dono avaliar |
| Ibirapuera e Moema | 5,8 km² | pronta, falta o dono avaliar |
| Marginal Tietê, sambódromo e Cebolão | 46 km² | pronta, falta o dono avaliar |
| Marginal Pinheiros e ponte estaiada | 2 km² | proposta |
| Interlagos | 2 km² | proposta |
| Brás e Mooca | 1,5 km² | proposta |
| Radial Leste, até o Tatuapé | 8,6 km² | pronta, falta o dono avaliar |
| Radial Leste, do Tatuapé a Itaquera, com o estádio | 14,7 km² | pronta, falta o dono avaliar |
| Congonhas | 14 km² | pronta, falta o dono avaliar ([congonhas.md](congonhas.md)) |
| Vila Madalena, Pinheiros e Rebouças | 8,3 km² | pronta, falta o dono avaliar |
| Pico do Jaraguá e Rodovia dos Bandeirantes | 22 km² | pronta, falta o dono avaliar |
| Brasilândia e Freguesia do Ó | 18 km² | pronta, falta o dono avaliar |

## Os lugares

| Recorte | O que entra | Distância real do MASP | No jogo, antes da D-092 |
|---|---|---|---|
| Paulista e Augusta | O recorte de hoje, com mais detalhe | 0 | 0 |
| Sé e Liberdade | Praça e catedral, prédios antigos, lanternas e portal | 2 a 3 km | sem redução |
| Ibirapuera | Lago, marquise, obelisco e as avenidas em volta | 2,9 km | sem redução |
| Radial Leste | Pistas, metrô e trem correndo ao lado, estações | 3 a 19 km | 4 km de avenida |
| Estádio e quebrada | O estádio da zona leste e a quebrada em volta, com ladeira, viela e casa de laje | 19 km | 9 km |
| Rio Tietê | Um trecho da marginal, com o rio e as pontes | 5 km | 7 km de marginal |
| Marginal Pinheiros | O rio, a ponte estaiada e a avenida que chega nela | 7 km | 8 km |
| Autódromo de Interlagos | A pista no traçado e no relevo reais, 4,3 km | 16 km | 10 km |
| Aeroporto de Congonhas | Pista de 1,9 km, terminal com doze pontes, avião pousando por cima da avenida, entrega no terminal | 7 km | no lugar real |
| Pico do Jaraguá | A subida em serra, o lugar do drift, com a cidade embaixo | 16 km | 10 km até o pé da serra |
| Sambódromo | Reta de 530 m para arrancada, ao lado do Tietê | 5 km | 5 km |
| Minhocão | A via elevada entre os prédios, perto do fim da Augusta | 2 km | sem redução |
| Rua do som e acessório | Duque de Caxias, no Centro, com as lojas de peça do jogo | 3 km | sem redução |

Com a D-092 os caminhos encurtam mais. A coluna da direita é o teto, e a medida nova sai junto com cada bairro.

Detalhes de um ou dois quarteirões, no caminho dos outros: Mercadão, Estação da Luz, o beco dos grafites da Vila Madalena e os galpões da Mooca e do Brás.

**Guarulhos, de fora por agora.** Em tamanho real ocupa uns 11 km², mais que o mapa de hoje, com pistas de 3,7 e 3 km. Ficaria a nordeste, depois da Marginal Tietê, a uns 12 km de avenida do MASP.

O parque é o Ibirapuera, porque quase encosta no mapa de hoje. O Villa-Lobos fica a 7 km, para o outro lado.

## Os bairros e o clima de cada um

O dono pediu que cada bairro tenha um tema, como zona industrial e zona de morros altos, e fechou esta lista em 22/12/2026 (D-074). Vale com ruas e ladeiras reais em todos. A quebrada aparece como lugar de morar e de correr, sem virar cenário de perigo ([MARCA.md](../art/brand/MARCA.md)).

| Nº | Bairro | Tema | O que se vê e o que se faz |
|---|---|---|---|
| 1 | Paulista | Cartão-postal | Torre de banco, antena, museu suspenso e ciclovia. Avenida reta, farol e polícia. |
| 2 | Augusta e Bixiga | Noite acesa | Neon, bar, cantina e fila na porta. Trânsito lento e ponto de encontro. |
| 3 | Jardins e Vila Madalena | Muro alto e grafite | Rua arborizada, casarão e o beco dos grafites. Ladeira e entrega de luxo. |
| 4 | Centro Velho | Cidade antiga | Prédio antigo, viaduto, Minhocão, Luz e as lojas de peça da Duque de Caxias. |
| 5 | Liberdade | Lanternas | Portal, lanterna vermelha, letreiro oriental e feira. Rua estreita. |
| 6 | Brás e Mooca | Zona industrial | Galpão de tijolo, chaminé, ferro-velho e trilho. Drift no pátio. |
| 7 | Radial Leste | Trilhos | Metrô e trem colados na pista. Corrida contra o trem. |
| 8 | Itaquera | Quebrada e estádio | Casa de laje, campinho, escadão e dia de jogo. Rua apertada e ladeira. |
| 9 | Marginal Tietê | Rio e concreto | Ponte, transportadora, caminhão e sambódromo. Velocidade e arrancada. |
| 10 | Brasilândia | Morros altos | Casa subindo o morro, rua íngreme e vista da cidade. Subida contra o relógio. |
| 11 | Pico do Jaraguá | Serra | Mata, neblina e antenas no topo. Curva fechada, o lugar do drift. |
| 12 | Rodovia dos Bandeirantes | Pé embaixo | Pista larga, pedágio, posto e mato na beira. Velocidade máxima. |
| 13 | Marginal Pinheiros | Vidro e negócio | Torre espelhada, ponte estaiada e o rio. Pista rápida à noite. |
| 14 | Ibirapuera e Moema | Verde | Lago, marquise e obelisco. Avenida larga e curva aberta. |
| 15 | Congonhas | Aeroporto | Avião baixo sobre a avenida, hangar e hotel. Entrega com hora marcada. |
| 16 | Interlagos | Autódromo | A pista de verdade, oficina em volta e a represa. Dia de pista. |

A **Brasilândia** entrou por sugestão nossa. Entre os lugares medidos no relevo real, ela só perde para o Jaraguá: ladeira média de 23 %, contra 13 % na Paulista e 11 % em Itaquera, e chão de 749 a 876 m. Os números anteriores (21 %, de 743 a 975 m) eram de Pirituba e Taipas, medidos por engano no lugar dela, e foram refeitos. O relevo Copernicus inclui o topo dos prédios, então os números servem para comparar, não como medida exata da rua.

## Os recortes

Coordenadas do desenho de 22/12, que ainda servem para saber de onde sai cada bairro. **Os deslocamentos serão refeitos com a redução.** Cada recorte é um pedaço do OpenStreetMap levado para outro lugar, sem girar nem mudar de escala. O deslocamento é em km, com x para leste e z para o sul, a partir do MASP. As divisas exatas estão no desenho, em `generated/world/preview/mapa-oficial/`, e as ruas baixadas, em `generated/world/raw/bairros/`. As duas pastas ficam só no computador do dono.

| Recorte | Bairros | Latitude real | Longitude real | Deslocamento (x, z) |
|---|---|---|---|---|
| Miolo | Paulista, Augusta, Jardins, Centro, Liberdade, Brás, Ibirapuera | −23,5957 a −23,5343 | −46,6710 a −46,5981 | 0; 0 |
| Tietê | Marginal Tietê, meio | −23,5251 a −23,5125 | −46,6633 a −46,6044 | −0,15; 1,30 |
| Leste | Radial Leste e fim da Marginal Tietê | −23,5497 a −23,5203 | −46,5932 a −46,5618 | −1,30; 0,30 |
| Itaquera | Itaquera | −23,5535 a −23,5339 | −46,4893 a −46,4609 | −9,40; 0,65 |
| Oeste | Marginal Tietê até o Cebolão | −23,5420 a −23,5023 | −46,7554 a −46,7029 | 3,90; 2,15 |
| Pinheiros | Vila Madalena e Marginal Pinheiros | −23,5845 a −23,5543 | −46,7098 a −46,6749 | 0,40; −0,31 |
| Berrini | Marginal Pinheiros e ponte estaiada | −23,6273 a −23,5993 | −46,7173 a −46,6875 | 0,82; −1,95 |
| Sul | Congonhas | −23,6363 a −23,6133 | −46,6701 a −46,6471 | 0,50; −1,95 |
| Interlagos | Interlagos | −23,7090 a −23,6697 | −46,7181 a −46,6894 | 0,35; −6,65 |
| Norte | Jaraguá e Rodovia dos Bandeirantes | −23,4801 a −23,4359 | −46,7730 a −46,7323 | 5,20; 4,60 |
| Morros | Brasilândia | −23,4684 a −23,4422 | −46,7034 a −46,6784 | 0,40; 5,25 |

Cinco ligações não existem assim na vida real e serão trechos curtos de avenida: Itaquera com a Marginal Tietê, pela Jacu-Pêssego; Brasilândia com a Marginal Tietê; ponte estaiada com Congonhas, pela Roberto Marinho; a emenda da Marginal Tietê entre o Cebolão e o meio; e a da Marginal Pinheiros com Interlagos.

**Emendas testadas no desenho.** Cada pedaço só é deslocado, nunca girado nem encolhido. Em km, para leste e para sul: Tietê central (-0,15; 1,3), Tatuapé e Tietê leste (-1,3; 0,3), Itaquera (-9,4; 0,65), Lapa e Cebolão (3,9; 2,15). Com isso o rio, a Tiradentes, a avenida do Estado, a Radial e os trilhos continuam de um pedaço para o outro quase sem degrau. Pinheiros, Berrini, Congonhas, Interlagos e Jaraguá ainda estão em esboço.

## As ligações

- **Volta do leste:** Paulista, 23 de Maio, Sé, Radial Leste, estádio, Jacu-Pêssego, Marginal Tietê, Tiradentes e de volta. A Salim Farah Maluf corta a volta no meio.
- **Volta do oeste:** Paulista, Rebouças, Marginal Pinheiros, ponte estaiada, Roberto Marinho, Ibirapuera, 23 de Maio e de volta. O autódromo fica na ponta sul da marginal.
- **Vias rápidas:** Marginal Tietê (11,5 km) e Marginal Pinheiros (9 km) se encontram no Cebolão e fazem um corredor só, do autódromo até perto do estádio. A 23 de Maio corta a cidade pelo meio.
- **Rodovia:** a dos Bandeirantes sai da Marginal Tietê, passa pelo Jaraguá e vai até um retorno, com 5,6 km. É o lugar da velocidade máxima. Aceita pelo dono em 22/12/2026 (D-073).
- **Trilhos:** o metrô e o trem correm juntos ao lado da Radial, do estádio ao Brás. Dali o metrô entra debaixo da terra até a Sé, e o trem segue por cima até a Estação da Luz e a Barra Funda. O dono apontou o erro: o primeiro desenho levava os dois para a Sé.
- **As bordas são coisas da cidade:** rio, muro de trilho, barranco e prédio. Ninguém cai do mapa.

## Paulista e Augusta

A Paulista já está inteira, 2,7 km da Consolação ao Paraíso, com 240 prédios na beira. Endereço e altura vêm do OpenStreetMap. Estes prédios ganharam forma própria em 22/12/2026, com o MASP, que já tinha:

| Prédio | Número | Altura no mapa |
|---|---|---|
| Casa das Rosas | 37 | 9 m |
| Prédio da Gazeta, com a escadaria | 900 | 85 m |
| Pirâmide da indústria | 1313 | a conferir |
| Casarão da lanchonete | 1811 | 9 m |
| Casarão Franco de Melo | 1919 | 8 m |
| Conjunto Nacional | 2073 | 25 andares |
| Prédio do banco na esquina da Augusta | 2100 | 90 m |

Entraram também o museu de vidro leitoso, o centro cultural de vidro, o banco central e a igreja de colunas, as entradas das três estações do metrô, as bancas de jornal e a ciclovia do canteiro central.

A Augusta à noite é a rua mais acesa do mapa, só na descida para o Centro: três em cada quatro lojas viram bar, com neon, mesa na calçada e mais gente em volta. Do lado dos Jardins ela é de dia, com galerias, moda, salão e café (`galerias` em [shops.toml](../game/data/shops.toml)). Nas paredes cegas dos prédios da descida há doze murais de cima a baixo, com cinco desenhos originais do jogo, em [gable_looks.gdshaderinc](../game/godot/world/gable_looks.gdshaderinc). Os murais de verdade são obra de artistas e não foram copiados. `pictures`, em [adverts.rs](../tools/osm-import/src/adverts.rs), escolhe as paredes que mais se veem da rua, e as calçadas têm palmeiras finas.

Em 23/12/2026 as duas ruas ganharam vida: ciclistas na ciclovia, fila e mesa nos bares, músico, vendedor e segurança na calçada, gente no vão do museu, o posto da Augusta com os carros dos rivais (D-083 e D-085) e o **Parque Trianon como mata fechada**, com portões, caminhos e a passarela sobre a Alameda Santos (D-088).

## Centro e Liberdade

Prontos em 23/12/2026, no mesmo mapa da Paulista. Ficam em tamanho real o miolo da Sé e da Liberdade e a faixa do Minhocão ao São Bento. A Luz chegou 400 m mais perto, e o Mercadão, 230 m.

- **Prédios com desenho próprio:** Catedral da Sé, Theatro Municipal, Copan, Edifício Itália, Altino Arantes, Martinelli, Pinacoteca, Mosteiro de São Bento, Mercado Municipal, Estação Júlio Prestes, Estação Pinacoteca e Estação da Luz, com o relógio.
- **Praças de pedra:** Sé, Pátio do Colégio, São Bento, Roosevelt e Liberdade. A da República é jardim, com os lagos.
- **Liberdade:** o portal vermelho no começo do viaduto, lanternas de papel em poste vermelho em cinco ruas e lojas orientais.
- **Minhocão** por cima da Amaral Gurgel, com o mundo de baixo na sombra, e as lojas de som e peça da Duque de Caxias.
- **Calçadões** sem carro no triângulo velho.

**Falta nas duas partes:** entrar nas lojas e descer ao metrô. As duas coisas pedem andar a pé, que o jogo não tem.

## Prédios históricos do Centro

Cada prédio é refeito a partir de medidas e de fotos só consultadas (D-137). Nenhuma foto ou desenho entra no repositório nem no jogo.

**Copan, pronto em 27/12/2026.** Código em [copan.rs](../tools/osm-import/src/landmarks/copan.rs) e [copan_looks.gdshaderinc](../game/godot/world/copan_looks.gdshaderinc).

| Parte | No jogo | De onde vem |
|---|---|---|
| Curva e largura | A do mapa, com 18 m de largura constante e 133 graus de giro | OpenStreetMap, conferido a menos de 0,4 m |
| Altura | 32 andares de 3,25 m sobre uma base de 14,4 m, com a laje a 118,4 m | Dissertação de Oukawa sobre o Copan (USP, 2010), Skyscraper Center e OpenStreetMap |
| Brises | Três por andar, menos no 15º e no 23º | A mesma dissertação e fotos |
| Fundos | Quitinetes de vidro, grelha com cobogó, torre cega dos elevadores e três escadas em caracol, uma volta por andar | Fotos, com o lugar e o raio tirados do OpenStreetMap |
| Base | Faixa branca, terraço recuado com pilares, colunata e lojas | Fotos |

**Simplificado ou estimado:** a profundidade do brise (1,35 m) e o vão entre as aletas (4,4 m) saíram de fotos. Ficaram de fora a tela azul de proteção, a galeria por dentro, a rampa do cinema e a escada externa do térreo. O prédio baixo dos fundos continua genérico.

**Peso:** o bloco do Copan tem 128 mil triângulos (o limite é 150 mil). De longe, o prédio inteiro usa poucos milhares.

**Catedral da Sé, pronta em 27/12/2026.** Código em [cathedral.rs](../tools/osm-import/src/landmarks/cathedral.rs) e [church_looks.gdshaderinc](../game/godot/world/church_looks.gdshaderinc).

| Parte | No jogo | De onde vem |
|---|---|---|
| Tamanho | 111 m de comprimento, 46 m de largura e torres de 92 m | Wikidata e OpenStreetMap |
| Frente | Portal de arcos em degraus, três portas de madeira, galeria, rosácea de doze pétalas e empena entre as torres | Proporções medidas em fotos de frente, com a altura de 92 m como régua |
| Torres | Base quadrada com estátuas em nichos, campanário de oito lados, pináculos e agulha de cobre verde com cruz | Fotos |
| Lados e fundos | Cinco arcobotantes de cada lado do cruzeiro, janelas em ponta, braços do cruzeiro e fundo redondo | Fotos e as partes do OpenStreetMap |
| Cúpula | Oito gomos de cobre com nervuras, tambor com arcada, lanterna e quatro torreões | Fotos e o círculo do OpenStreetMap |
| Noite | Luz dourada de baixo para cima e vitral aceso | Fotos |

**Simplificado ou estimado:** as estátuas são todas iguais, o relevo sobre as portas virou uma cruz e os vitrais são manchas de cor, não cenas. Ficaram de fora os ornamentos miúdos dos beirais, o interior, a cripta e as palmeiras da praça. As alturas dos andares da frente têm erro de até um metro.

**Peso:** o bloco dela tem 131 mil triângulos. De longe, o bloco inteiro usa 5.872 (o limite é 6 mil).

**Theatro Municipal, pronto em 27/12/2026.** Código em [theatre.rs](../tools/osm-import/src/landmarks/theatre.rs), sobre as peças de [walls.rs](../tools/osm-import/src/landmarks/walls.rs).

| Parte | No jogo | De onde vem |
|---|---|---|
| Planta | Frente, varandas das carruagens, lados, sala redonda e caixa do palco | As partes do OpenStreetMap |
| Alturas | Varanda a 9,4 m, beiral a 20,4 m, anel da sala a 27,2 m e palco a 38 m | Proporções medidas em fotos, com a largura do mapa como régua |
| Frente | Pórtico com gigantes de pedra, sacada, cinco janelas de vitral, colunas de granito vermelho e os letreiros THEATRO MVNICIPAL, MVSICA e DRAMA | Fotos |
| Telhado | Grupos de bronze com a tocha e a lira, atlantes sentados, claraboia e anel da sala | Fotos |
| Lados | Galeria de cinco arcos com escada até a rua, três filas de janelas e urnas no beiral | Fotos |
| Escadaria | Desce até a calçada de verdade, que cai dois metros de um lado para o outro | OpenStreetMap e o relevo |
| Noite | Fachada iluminada de baixo para cima, vitrais e candelabros acesos | Fotos |

**Simplificado ou estimado:** as estátuas têm a pose certa e pouco rosto. As guirlandas são um relevo repetido, e os vitrais são desenho de cor, não as cenas. O interior ficou de fora. Os fundos têm menos detalhe que a frente.

**Peso:** o bloco dele tem 138 mil triângulos, o mais pesado do mapa agora (o limite é 150 mil). De longe, usa menos de 5.600 (o limite é 6 mil).

**Quarteirão do Theatro, pronto em 27/12/2026.** O dono pediu o quarteirão inteiro de cada prédio histórico, não só o prédio: calçada, luz, árvores e vizinhos. O jardim está em [ramos.rs](../tools/osm-import/src/landmarks/ramos.rs), os vizinhos em [neighbours.rs](../tools/osm-import/src/landmarks/neighbours.rs), e o chão, os postes e as palmeiras em [old_town.rs](../tools/osm-import/src/old_town.rs).

| Parte | No jogo | De onde vem |
|---|---|---|
| Jardim da Praça Ramos | Fica uns quatro metros abaixo da rua, com muro de pedra, balaustrada e duas escadas | Contorno do OpenStreetMap e fotos |
| Fonte dos Desejos | Carlos Gomes sentado no alto, duas figuras de mármore, cavalos e a Glória na água, dois candelabros e seis bronzes em volta | Fotos |
| Árvores e luz | Palmeiras imperiais do lado do vale, postes pretos de ferro com um globo no calçadão e com três onde passa carro | Fotos |
| Piso | Pedrinhas escuras em leque no jardim e ondas nas calçadas | Fotos |
| Vizinhos | Alexandre Mackenzie (Light), João Brícola, Esplanada e a ala dele, CBI, prédio de vidro da Barão de Itapetininga, Glória e Palácio do Comércio | Contorno e altura do OpenStreetMap, desenho das fotos |

**Simplificado ou estimado:** a altura do Mackenzie (44 m) e do Esplanada (34,5 m) foi contada em andares nas fotos. As estátuas têm a pose e pouco rosto. O relógio quadrado da esquina do João Brícola está lá, com a altura contada nas fotos e parado em onze e vinte, como na foto consultada, sem nome de loja. Faltam os canteiros miúdos. O jardim não tem escada para o Anhangabaú.

**Peso:** o bloco do teatro, com o quarteirão, tem 137 mil triângulos, e 5.780 de longe.

**Praça da Sé, pronta em 30/12/2026.** O dono avisou que o Marco Zero e os arredores são a parte mais importante. O desenho da praça está em [se_square.rs](../tools/osm-import/src/se_square.rs), o Marco Zero em [zero_mark.rs](../tools/osm-import/src/landmarks/zero_mark.rs), o resto em [se.rs](../tools/osm-import/src/landmarks/se.rs) e o piso em [se_floor.gdshaderinc](../game/godot/world/se_floor.gdshaderinc).

| Parte | No jogo | De onde vem |
|---|---|---|
| Marco Zero | Seis lados de mármore sobre dois degraus de granito, com os nomes em relevo sobre fundo escuro, um desenho por lado e o mapa das ruas no tampo de bronze | Posição do OpenStreetMap, medidas contadas nas fotos |
| Piso | Lajes de granito cinza, a rosa dos ventos de mármore branco com veios em disco escuro, pedra rosada embaixo das palmeiras e painéis vermelhos com faixas claras no resto | Fotos |
| Jardins | Nove canteiros de concreto frisado em degraus, dois espelhos d'água e a passarela | Contorno do OpenStreetMap e fotos |
| Árvores e luz | Duas fileiras de treze palmeiras imperiais, postes pretos de três globos, dois mastros de refletores e três de bandeira | Fotos |
| Estátuas | Anchieta e o apóstolo Paulo | Fotos |
| Vizinhos | Palacete São Paulo, Bahia, o prédio ocre dos arcos, Gazeau, Santa Henriqueta, Caixa, Rolim com o lanternim, Palácio da Justiça e mais oito | Contorno e altura do OpenStreetMap, desenho das fotos |

**Simplificado ou estimado:** os desenhos do Marco Zero mostram as mesmas coisas do original (lampião e picareta, bateia, gibão, araucária, navio, Pão de Açúcar), refeitos por nós. As esculturas de 1979 têm autor, então no lugar delas há formas nossas. As árvores são menos fechadas que as de verdade. A cascata do espelho d'água não corre, e a estação do metrô é só a entrada.

**Peso:** o bloco da praça tem uns 131 mil triângulos, e uns 5.700 de longe.

**Pátio do Colégio, pronto em 30/12/2026.** Antes havia ali um galpão de tijolo com tapume. O desenho do largo está em [college.rs](../tools/osm-import/src/college.rs), os prédios e a coluna em [landmarks/college.rs](../tools/osm-import/src/landmarks/college.rs) e o piso em [college_floor.gdshaderinc](../game/godot/world/college_floor.gdshaderinc).

| Parte | No jogo | De onde vem |
|---|---|---|
| Igreja | Frente caiada de 14,7 m com frontão, óculo, janelas de moldura de granito, porta de madeira entalhada e embasamento de pedra marrom | Contorno do OpenStreetMap e fotos |
| Torre | Quadrada, com arcos e venezianas azuis no sino, telhado de quatro águas e catavento, uns 25 m | Fotos |
| Museu Anchieta | Dez janelas no alto com caixilho azul, portas azuis, telha de barro e o pátio de dentro | Fotos |
| Glória Imortal | Base de granito claro, friso de bronze, grupos de bronze em volta, coluna rosada polida e a mulher de braços erguidos, uns 25,5 m | Fotos. O autor, Amadeu Zani, morreu em 1944 |
| Secretarias da Justiça | Os dois prédios rosados com pórtico de colunas, balaustrada e frontão | Contorno e altura do OpenStreetMap, desenho das fotos |
| Vizinhos | O antigo tribunal de cantos redondos, o prédio escuro da esquina com a cúpula e mais um | Contorno e altura do OpenStreetMap, desenho das fotos |
| Rua | Lajes claras com faixas de pedra escura, postes pretos de três globos, três mastros, e nenhum fio no alto em todo o Centro velho | Fotos |

**Simplificado ou estimado:** o friso e os grupos de bronze têm as poses, não os rostos nem cada cena do original. A porta tem almofadas no lugar do entalhe. O jardim e a cripta atrás do museu não têm nada dentro.

**Peso:** o bloco tem uns 130 mil triângulos, e uns 5.900 de longe.

**Quarteirão do Copan e Edifício Itália, prontos em 30/12/2026.** Os prédios estão em [towers.rs](../tools/osm-import/src/landmarks/towers.rs) e [italia.rs](../tools/osm-import/src/landmarks/italia.rs), e o vidro e o concreto deles em [tower_looks.gdshaderinc](../game/godot/world/tower_looks.gdshaderinc).

| Parte | No jogo | De onde vem |
|---|---|---|
| Frente do Copan | Escada branca em três lances até o terraço, ladrilho com o mapa do estado, postes antigos | Fotos |
| Antigo Hilton | Torre redonda de 32 m com vinte gomos de concreto creme, coluna de janelas entre eles, olho redondo no alto, sobre a base triangular de lâminas | Contorno e altura do OpenStreetMap, gomos contados nas fotos |
| Prédio branco ao lado | Lâminas brancas de cima a baixo, pontas cegas e base arredondada com faixas de vidro | Contorno e altura do OpenStreetMap, desenho das fotos |
| Edifício Itália | Lente de 158 m com uma nervura a cada 1,25 m, venezianas claras e escuras, torre cega da escada, vão com colunas, base de ponta redonda, ala dos quadrados e o restaurante com antena no topo | Contorno e altura do OpenStreetMap, faixas e vãos das fotos |
| Edifício Renata Sampaio Ferreira | Grelha de concreto na frente | Contorno e altura do OpenStreetMap |
| Calçada | Lotes abertos, sem muro, e ondas pretas e brancas na esquina do Itália | Fotos |

**Simplificado ou estimado:** a posição exata da escada do Copan e o número de andares da base do Hilton foram tirados no olho. A grelha do Renata Sampaio e o piso do Itália não foram conferidos em foto. As bandeiras e o letreiro do Itália ficaram de fora, e faltam os fios dos ônibus elétricos.

**Peso:** o bloco mais pesado dali tem uns 135 mil triângulos, e uns 5.800 de longe.

**Martinelli, Altino Arantes e Praça Antônio Prado, prontos em 30/12/2026.** Os prédios estão em [martinelli.rs](../tools/osm-import/src/landmarks/martinelli.rs) e [altino.rs](../tools/osm-import/src/landmarks/altino.rs), os quiosques em [prado.rs](../tools/osm-import/src/landmarks/prado.rs) e o piso em [prado_floor.gdshaderinc](../game/godot/world/prado_floor.gdshaderinc).

| Parte | No jogo | De onde vem |
|---|---|---|
| Martinelli | Base de quatro andares com pilastras, marquises e balaustrada, quatro corpos cor de rosa separados acima dela, cornijas, telhado de ardósia com janelas brancas, terraço de ladrilho amarelo e a casa do Comendador no topo. As lojas descem com a Avenida São João | Contorno do OpenStreetMap, andares e faixas das fotos |
| Altino Arantes | Base de pedra clara com portas altas, recuos a 47, 59, 99, 107 e 123 m, nove colunas de janelas no meio, colunas altas no último trecho, coroa de frestas, lanterna redonda e a bandeira do estado a 161 m. Aceso à noite | Contorno e alturas do OpenStreetMap, vãos das fotos |
| Praça Antônio Prado | Três quiosques de madeira escura com telhado em dois andares, relógio de coluna, postes de três globos, pedra portuguesa clara com grade de granito | Lugar dos quiosques do OpenStreetMap, desenho das fotos |
| Banco do Brasil da São João | Lâminas cor de areia do chão ao topo | Contorno e altura do OpenStreetMap, lâminas das fotos |
| Banco de São Paulo, B3, esquina da São Bento e esquina da Quinze | Parede, vão e molduras da época | Contorno e altura do OpenStreetMap, tons das fotos |

**Simplificado ou estimado:** o lugar do relógio, dos postes e das árvores da praça e o passo da grade do piso foram tirados no olho. As ondas pretas e brancas da São João não foram conferidas em foto. O granito verde e as portas de bronze do Banco de São Paulo ficaram de fora, os prédios menores de trás seguem um desenho comum da época, e letreiros de banco não entram.

**Estação da Luz e Pinacoteca, prontas em 30/12/2026.** A estação está em [luz.rs](../tools/osm-import/src/landmarks/luz.rs), a Pinacoteca em [pinacoteca.rs](../tools/osm-import/src/landmarks/pinacoteca.rs), o terreno e as praças em [luz.rs](../tools/osm-import/src/luz.rs), os materiais em [station_looks.gdshaderinc](../game/godot/world/station_looks.gdshaderinc) e o piso em [luz_floor.gdshaderinc](../game/godot/world/luz_floor.gdshaderinc).

| Parte | No jogo | De onde vem |
|---|---|---|
| Frente da estação | Pedra amarela com painéis de tijolo, térreo de arcos com marquise de ferro, balaustradas, três pavilhões com telhado francês e a torre do relógio | Contorno e altura do OpenStreetMap, andares e vãos das fotos |
| Gare | Galpão de ferro e vidro com arcos, forro de madeira, lanternim, passarelas e as quatro torres de canto | Contorno do OpenStreetMap, desenho das fotos |
| Trilhos | Vala de tijolo 5,6 m abaixo da rua, quatro linhas, três plataformas, postes, cobertura e dois trens parados | Lugar das linhas do OpenStreetMap; fundura estimada pelas fotos |
| Pinacoteca | Tijolo sem reboco, varandas de colunas nos dois andares, frontão com o nome, escadaria de dois lados com vasos, beiral de pedra escura, telha e vidro no meio do telhado | Contorno e altura do OpenStreetMap, vãos das fotos |
| Entorno | Prédios antigos da Rua Mauá, praça do metrô com as três cúpulas de vidro, pátio de carros da Pinacoteca, palmeiras, postes de três globos e lampiões | Contornos do OpenStreetMap |

**Simplificado ou estimado:** nenhum trem anda, e a vala acaba num muro em cada ponta, porque as linhas não continuam na cidade. A altura das cúpulas, o lugar das árvores e dos lampiões da praça do metrô e o lado da Rua Mauá não foram conferidos em foto. O salão da estação e as salas da Pinacoteca não têm interior.

**Estação Júlio Prestes e Estação Pinacoteca, prontas em 30/12/2026.** Os prédios estão em [julio.rs](../tools/osm-import/src/landmarks/julio.rs) e [osorio.rs](../tools/osm-import/src/landmarks/osorio.rs), a praça em [julio.rs](../tools/osm-import/src/julio.rs), os materiais em [julio_looks.gdshaderinc](../game/godot/world/julio_looks.gdshaderinc) e o piso em [julio_floor.gdshaderinc](../game/godot/world/julio_floor.gdshaderinc).

| Parte | No jogo | De onde vem |
|---|---|---|
| Colunata da praça | Onze vãos entre dois pavilhões de arco grande, colunas caneladas de capitel com folhas, "ESTRADA DE FERRO SOROCABANA" no friso, marquise sobre sete portas, térreo de pedra em faixas com grades em arco | Contorno e altura do OpenStreetMap, vãos das fotos |
| Torre do relógio | Pé arredondado com sacada, cinco fileiras de janelas, relógio num arco que levanta a cornija nos quatro lados, dois andares de cantos cortados, cúpula, lanterna e a bandeira do estado a 65 m | Lugar do OpenStreetMap; alturas medidas nas fotos contra a do prédio |
| Frente da Rua Mauá | Pavilhão de arco entre duas varandas curvas de colunas | Contorno do OpenStreetMap, desenho das fotos |
| Estação Pinacoteca | Tijolo vermelho e pedra clara, 4, 5 e 4 vãos entre duas torres que atravessam o prédio, marquise branca, janelas largas de caixilho branco | Contorno e altura do OpenStreetMap, vãos das fotos |
| Entorno | Piso de placas avermelhadas com faixas cinza, postes de três globos, pátio dos carros com as ruas de serviço | Ruas do OpenStreetMap, piso e postes das fotos |

**Simplificado ou estimado:** a torre deu 61 m até a lanterna pela conta das fotos, não por medida publicada. O telhado da sala de concertos, os fundos e o galpão das plataformas seguem um desenho comum, porque não há foto deles aqui. Os brasões e as urnas são formas simples no lugar das esculturas. A parede branca que o museu montou na frente da Estação Pinacoteca e as faixas de propaganda ficaram de fora.

**Mercado Municipal, pronto em 30/12/2026.** O prédio e as duas casas ao lado estão em [market.rs](../tools/osm-import/src/landmarks/market.rs), o terreno em [market.rs](../tools/osm-import/src/market.rs) e os materiais em [market_looks.gdshaderinc](../game/godot/world/market_looks.gdshaderinc).

| Parte | No jogo | De onde vem |
|---|---|---|
| Fachada da Rua da Cantareira | Arcos de pedra em cunha entre pilares em faixas, vidro em caixilho pequeno, porta com frontão, consolos, dentes sob a cornija e platibanda com blocos | Contorno do OpenStreetMap, vãos das fotos |
| Pavilhões e cúpulas | Dois pavilhões de janela alta sob uma cornija em curva, e atrás de cada um a cúpula de ardósia com nervuras de cobre verde, lanterna e bandeira | Altura de 30 m do OpenStreetMap, lugar tirado das fotos |
| Vitrais | De dia o vidro é escuro. À noite acende em cores, sem copiar os desenhos dos vitrais | Desenho próprio |
| Casas ao lado | Dois andares, arcos com grade em cima e janelas largas embaixo | Contorno do OpenStreetMap, fachada das fotos |

**Simplificado ou estimado:** a altura da cornija (15,4 m) saiu das fotos. Os lados e os fundos repetem os arcos da frente, porque não há foto deles aqui. O telhado segue um desenho comum de galpões com vidro na cumeeira. Não há interior. Os relevos de frutas e folhas viraram rosetas simples.

**Mosteiro de São Bento, pronto em 30/12/2026.** O largo está em [bento.rs](../tools/osm-import/src/bento.rs), o colégio e o mosteiro em [landmarks/bento.rs](../tools/osm-import/src/landmarks/bento.rs), a igreja em [abbey.rs](../tools/osm-import/src/landmarks/abbey.rs), os materiais em [bento_looks.gdshaderinc](../game/godot/world/bento_looks.gdshaderinc) e o piso em [bento_floor.gdshaderinc](../game/godot/world/bento_floor.gdshaderinc).

| Parte | No jogo | De onde vem |
|---|---|---|
| Igreja | Duas torres de granito com trios de arcos, pirâmides de pedra com cruz e santos nos cantos. No meio, o janelão, o relógio dourado, o balcão curvo e São Bento em bronze, de cajado e barba longa, entre as duas portas | Contorno do OpenStreetMap, resto das fotos |
| Colégio e Faculdade | Frontões curvos com medalhão, varandas de três arcos, relevos de terracota e o portal com o nome | Contorno do OpenStreetMap, vãos das fotos |
| Mosteiro | Seis vãos com janelas em par, o corpo de pedra com a torrinha, a sacada e a balaustrada. Atrás, pátios e telhados de telha | Contorno do OpenStreetMap, fotos aéreas |
| Largo | Piso vermelho junto às fachadas, lajes cinza no resto, gradil, postes de três luzes, árvores e o vão do metrô, com muro de concreto e escada | Contorno do OpenStreetMap, fotos |

**Simplificado ou estimado:** as alturas (cornija das torres a 34 m, ponta a 42 m) saíram das proporções das fotos, porque o OpenStreetMap só dá a altura do conjunto. O vão do metrô tem 4,6 m de fundo por estimativa, contorno mais reto que o real e portas só desenhadas. O lado da Rua Florêncio de Abreu e os fundos não foram conferidos em foto. As árvores do largo não estão no lugar exato. Não há interior.

## Prédios históricos da Paulista

Mesmo método do Centro (D-137): medida do OpenStreetMap, fotos só consultadas, nada copiado. Desde 27/12/2026, a pedido do dono, cada um vem com o quarteirão em volta.

**Museu suspenso e a torre preta.** Código em [museum.rs](../tools/osm-import/src/landmarks/museum.rs).

| Parte | No jogo | De onde vem |
|---|---|---|
| Caixa | 71 x 30 m, suspensa entre 8,4 e 22 m. Vidro inteiriço com montantes a cada 1,48 m e uma travessa | OpenStreetMap e fotos |
| Vigas e pilares | Quatro pilares fora das pontas e duas vigas vermelhas por cima da laje, com as lâminas de concreto entre elas | Fotos |
| Vão | Escada de dois lances, elevador de vidro e os dois espelhos d'água | Fotos |
| Torre | 70 m, chapa preta plissada em 11 faixas, fenda de vidro na quina, lado liso com janelas pequenas e térreo de vidro recuado | OpenStreetMap (`70;3.006`) e fotos |

**Casa das Rosas e casarão Franco de Melo.** Código em [houses.rs](../tools/osm-import/src/landmarks/houses.rs), sobre as peças de [masonry.rs](../tools/osm-import/src/landmarks/masonry.rs), e [masonry_looks.gdshaderinc](../game/godot/world/masonry_looks.gdshaderinc).

| Casa | No jogo | De onde vem |
|---|---|---|
| Casa das Rosas (1935) | Torre com telhado de ardósia e coroa de ferro, varanda de canto com terraço, frontão curvo na entrada, parapeito de anéis e losangos, mansarda com janelas redondas e venezianas vermelhas | Planta do OpenStreetMap, alturas e ornamentos medidos em fotos |
| Jardim dela | Os canteiros de rosas um por um, com cerca viva baixa, chão de pedra entre eles, mureta, lanças de ferro e portões de pedra | Os jardins desenhados no OpenStreetMap ([beds.rs](../tools/osm-import/src/beds.rs)) |
| Franco de Melo (1905) | Pavilhão com frontão redondo, varanda de três arcos, torreão com cúpula de escamas e agulha, porão com respiros e reboco caindo | Planta do OpenStreetMap e fotos |
| Terreno dele | Grade com pilares na frente do parque e muro do lado do prédio vizinho | As cercas do OpenStreetMap |

**Escola Rodrigues Alves, Instituto Pasteur e igreja São Luís Gonzaga.** Código em [civic.rs](../tools/osm-import/src/landmarks/civic.rs), com as mesmas peças.

| Prédio | No jogo | De onde vem |
|---|---|---|
| Escola (1919) | Amarela em fiadas, miolo de seis janelas com pilastras e frontões curvos, pares de janelas nas alas, varandas com porta em arco nas pontas, urnas no telhado e grade de ferro na calçada | Planta do OpenStreetMap e fotos |
| Instituto Pasteur (1903) | Cinco vãos com moldura branca, balcão sobre a porta, medalhões, beiral largo e telhado de barro | Planta do OpenStreetMap e fotos |
| Igreja (1935) | Pórtico recuado com duas colunas de capitel dourado, letreiro em latim, frontão com o sol, cruz, vitrais e pilastras nos lados, grade preta | Planta do OpenStreetMap e fotos |

**Prédio da Gazeta, Conjunto Nacional, pirâmide da indústria e casarão da lanchonete.** Código em [modern.rs](../tools/osm-import/src/landmarks/modern.rs) e, o casarão, em [civic.rs](../tools/osm-import/src/landmarks/civic.rs).

| Prédio | No jogo | De onde vem |
|---|---|---|
| Gazeta (vira Rádio e TV Garoa) | Escadaria aberta sob a marquise, parede de concreto inclinada com as letras em relevo em três fileiras, cortina de vidro cinza, corpo da direita mais baixo e torre de TV de 90 m com plataformas | Planta do OpenStreetMap, 85 m da frente, 50 e 47 m dos outros corpos pela base da prefeitura, o resto em fotos |
| Conjunto Nacional | Doze lâminas brancas em volta do quarteirão, marquise que abre para fora, pilares azulados, terraço com os dois pavilhões, cúpula, bandeira, arbustos e grade; lâmina de 25 andares com aparelhos de ar e o relógio na treliça | Planta do OpenStreetMap e fotos |
| Pirâmide | Malha quadrada de alumínio, filete de aço nas quinas, bandeja de concreto sobre cinco braços e andar aberto embaixo, holofotes na borda | Partes do OpenStreetMap e fotos |
| Torre marrom atrás dela | Ponta de granito e andares com faixa clara, mais larga que a pirâmide do lado esquerdo | 104 m do OpenStreetMap; a largura, de fotos |
| Casarão da lanchonete | Branco, pórtico curvo de quatro colunas altas, varandas redondas dos lados e letreiro no telhado | Planta do OpenStreetMap e fotos |

**Shopping e torre azul.** Código em [glass.rs](../tools/osm-import/src/landmarks/glass.rs). O mapa avisa que os dois desenhos "não são precisos".

| Prédio | No jogo | De onde vem |
|---|---|---|
| Shopping (vira Pauliceia) | Caixa de lâminas de aço em moldura de pedra branca, vidro curvo até a torre, marquise com o letreiro e vasos | Planta do OpenStreetMap; 29 m de altura contados em fotos |
| Torre | Vidro azul espelhado que dobra as quinas, 80 m, térreo transparente e pérgula de aço | Planta do OpenStreetMap e fotos |

**Nações Unidas, Itaú Cultural e Japan House.** Código em [culture.rs](../tools/osm-import/src/landmarks/culture.rs). Sem nome nem marca na fachada.

| Prédio | No jogo | De onde vem |
|---|---|---|
| Nações Unidas (1959) | Duas lâminas de 64 m com faixas brancas e janelas escuras corridas, uma empena cinza e outra rosada, treliça amarela na esquina da Brigadeiro e pernas inclinadas no térreo | Planta e altura do OpenStreetMap, o resto de fotos |
| Itaú Cultural | Vidro azul, trama de hexágonos de aço branco na frente e numa faixa de cada lado, base com escoras, tambor preto e laranja sobre pernas e antena | Planta e 58 m do OpenStreetMap, o resto de fotos |
| Japan House | Cortina de ripas de cedro de tamanhos diferentes em 36 m de frente, vidro iluminado em dois andares atrás dela e parede de peças brancas vazadas do lado da praça | Planta do OpenStreetMap; 36 m e três andares de [Kengo Kuma](https://kkaa.co.jp/en/project/japan-house-sao-paulo/); a altura de 14,4 m é estimada em foto, porque os 24 m do mapa não combinam com três andares |

**Banco Central, Sesc e o banco da esquina da Augusta.** Código em [hung.rs](../tools/osm-import/src/landmarks/hung.rs).

| Prédio | No jogo | De onde vem |
|---|---|---|
| Banco Central | Quatro lâminas de metal escuro em volta de um miolo, cortadas no nono andar, com quatro torres de concreto entre elas, lâminas verticais nas janelas e coroa aberta no topo | Planta e 82 m do OpenStreetMap, o resto de fotos |
| Sesc | Chapas cinza com rasgos escuros de tamanhos diferentes, lado de vidro com as escadas, dois tubos redondos de concreto, varandas na quina e bandeira | Planta e 58,9 m do OpenStreetMap, o resto de fotos. O lugar de cada rasgo é sorteado |
| Banco da esquina | Pilares de granito marrom da largura dos vidros, galeria no térreo, jardim com guarda-corpo de vidro e a ala baixa descendo a Augusta | Planta e 90 m do OpenStreetMap, o resto de fotos. A marca é inventada |
| Instituto Moreira Salles | Caixa de vidro leitoso de 35,7 m sobre uma praça aberta de 5 m, com as escadas à esquerda, o volume vermelho, a biblioteca e a varanda a 17 m do chão. O que se vê por trás do vidro é desenho no shader, desfocado, e muda com o ângulo | Planta e 45 m do OpenStreetMap, o resto de fotos |

**Placas marrons de turismo.** Postes na esquina, com um nome por lâmina e a seta para o lado certo, em [guides.rs](../tools/osm-import/src/guides.rs). Na avenida e em sete ruas do Centro, 80 no total. A avenida tem 125 desde 2014 (SPTuris); o lugar de cada uma é estimado. Para pôr em outra rua ou mostrar outro ponto, aumente `STREETS` ou `SIGHTS`, e escreva o nome no fim de `road_boards.gd`.

**Terreno em ladeira:** a Gazeta e o Conjunto Nacional têm os fundos numa rua até 7,5 m mais baixa. `above_the_avenue`, em [landmarks.rs](../tools/osm-import/src/landmarks.rs), diz a altura a partir da calçada da Paulista. **Chão da frente:** o que sobra dos lotes a até 24 m da calçada da avenida é piso de placas (`pave_fronts` em [ground.rs](../tools/osm-import/src/ground.rs)); só o terreno do casarão de 1905 continua de terra.

**Simplificado ou estimado:** as alturas saíram de fotos, com erro de até meio metro. O brasão da Casa das Rosas virou uma concha, os relevos são desenho no shader e as pichações do casarão ficaram de fora. O lugar dos portões é estimado. Não há interior.

## Paulista e Augusta mais perto do real

Plano aceito pelo dono em 27/12/2026 (D-127). Cada etapa termina com fotos, testes e publicação na `main`.

| Etapa | O que entra |
|---|---|
| 1. A rua da Paulista | **Pronta em 27/12/2026 (D-138).** As medidas estão [abaixo](#a-rua-da-paulista-medida) |
| 2. Os prédios da Paulista | **Pronta em 30/12/2026.** A torre nova do museu, preta, de alumínio perfurado. O shopping no tamanho certo. Uns dez prédios marcantes. A Professor Otávio Mendes sem carros |
| 3. A Augusta | **Pronta em 30/12/2026.** No lado do Centro, sobrado, toldo, palmeira, grafite e neon. No lado dos Jardins, galeria e vitrine no lugar da balada |
| 4. O Ibirapuera | Lago, marquise, obelisco e as avenidas em volta. **Passou para outra tarefa em 27/12/2026**, junto com as áreas novas |

**Prédios históricos e monumentos com fidelidade máxima.** Pedido do dono em 27/12/2026: são os pontos onde o jogador vai parar para fotografar, quando houver modo foto. Para duas tarefas não desenharem o mesmo prédio, a divisão é esta:

- **Desta frente, nas etapas 2 e 3:** todos os da beira da Paulista (o museu suspenso e a torre nova, Conjunto Nacional, Casa das Rosas, prédio da Gazeta, pirâmide da indústria, casarões da lanchonete e Franco de Melo, prédio do banco na esquina da Augusta, os dois museus e o centro cultural de vidro, banco central, igreja de colunas e shopping), e os que houver na Augusta.
- **Da obra do Ibirapuera:** Obelisco, Monumento às Bandeiras, marquise e os pavilhões do parque.
- **De outra tarefa:** os do Centro e da Liberdade, a começar pelo Copan. O andamento está em [Prédios históricos do Centro](#prédios-históricos-do-centro).

**O que estava errado e foi consertado em 27/12:** o Shopping Cidade São Paulo sem altura no OpenStreetMap, agora com desenho próprio, e a balada no lado dos Jardins da Augusta. Em 30/12, as oficinas dos Jardins deram lugar a lojas e cafés: `trades.rs` usa o mercado `galerias` além da avenida. `is_nightlife`, em [buildings.rs](../tools/osm-import/src/buildings.rs), separa os dois lados pela Paulista.

**Custo:** o mapa vai de 13 para uns 16 km², com uns 170 MB a mais em disco, pela média de 65 MB por km². As três primeiras etapas têm teto de 1,5 ms por quadro no nível alto. São estimativas, a medir no computador do dono (D-041).

**Fontes consultadas em 27/12:** Boletim Técnico 48 da CET (larguras, de antes da ciclovia), páginas da Prefeitura de São Paulo (postes, luz e calçada), Dezeen (torre do museu), Gestão Urbana (rua ao lado do museu) e fotos da Wikimedia Commons, só para olhar. Nada copiado. Ruas e prédios vêm do OpenStreetMap (ODbL).

### A rua da Paulista, medida

Cada peça foi conferida em fotos de 2015 a 2025 da Wikimedia Commons, só para olhar, e nas medidas publicadas. Tudo fica em [avenue.rs](../tools/osm-import/src/avenue.rs) e [avenue_meshes.gd](../game/godot/world/avenue_meshes.gd).

| Peça | Como é de verdade | No jogo |
|---|---|---|
| Pistas | Duas, de quatro faixas cada (OpenStreetMap). 27,6 m de guia a guia (CET, BT 48) | Duas de 11,8 m. Antes eram 13,4 m |
| Canteiro | 4 m, todo de ciclovia, 18 cm acima da pista (Prefeitura, 30/06/2015) | 4 m, com 15 cm de altura, a de todas as guias do jogo |
| Pintura da ciclovia | Branco nas bordas, amarelo tracejado no meio, bicicleta e seta, losango zebrado em volta dos mastros | Igual |
| Gradil | Preto, só perto das travessias e dos mastros. **O plano dizia contínuo, e as fotos mostram que não é** | Trechos de até 14 m na travessia e de 10 m no mastro. Cai na batida acima de 25 km/h |
| Mastros | Uns 52, no meio da ciclovia, com oito luminárias no alto e duas baixas | 47, de 15,6 m. A altura é estimada nas fotos |
| Colunas pretas | Semáforo e nome da próxima rua, na vertical | Iguais, de 7,6 m, na guia e no canteiro. A altura é estimada |
| Postes da calçada | Aço, 7,5 m, LED (Prefeitura, 23/01/2024) | Iguais |
| Faixa de ônibus | À direita, linha grossa, tracejada perto da esquina. Vale das 6h às 22h | Igual. Nesse horário só ônibus andam nela, e carro só entra para desviar de batida |
| Calçada | 10 m de concreto escuro | 10 m |

**Onde o jogo ainda se afasta do real:** há cinco mastros a menos, porque nenhum fica a menos de 7 m de uma travessia. O ônibus é um só, de 12 m, sem o articulado. A CET dá 22 m de calçada no Trianon e 6 m entre a Bela Cintra e a Consolação. A foto aérea mostra uns 10 m no Trianon, então ficou 10 m em tudo. A faixa de ônibus não rende multa.

## Ibirapuera

Área `ibirapuera`, em tamanho real (D-142). O que cada lugar tem e de onde saiu a medida. Fotos servem só de referência e não entram no jogo.

| Lugar | O que existe | De onde vem a medida |
| --- | --- | --- |
| Monumento às Bandeiras | Dois cavalos com cavaleiros, duas filas de homens que puxam, um carregado, a canoa com um passageiro e quem empurra. Rocha em dois degraus, placa de pedra polida, piso de granito e holofotes nas gaiolas | Escultura de 40 × 7 × 8 m e pedestal de 43,8 × 8,4 m ([Wikidata](https://www.wikidata.org/wiki/Q2916105) e [Commons](https://commons.wikimedia.org/wiki/Category:Monumento_%C3%A0s_Bandeiras)). A praça é a do OpenStreetMap |
| Obelisco | Fuste de travertino, quatro figuras em relevo por face, porta de bronze, o monte com piso e espelho d'água, o muro do mausoléu com três arcos, guarda-corpo verde, palmeiras e mastros | 72,075 m e planta de 7,9 × 6,7 m no OpenStreetMap. Muro, arcos e relevos por proporção em fotos do [Commons](https://commons.wikimedia.org/wiki/Category:Obelisco_de_S%C3%A3o_Paulo) |
| Marquise | A laje branca inteira, com a borda gasta, as colunas redondas, o piso de concreto e as lâmpadas do teto. Dá para passar de carro por baixo | Contorno do OpenStreetMap. Vão livre de 3,6 m por proporção em fotos do [Commons](https://commons.wikimedia.org/wiki/Category:Marquise_do_Parque_do_Ibirapuera) |
| Oca | A cúpula branca, as 32 janelas redondas rentes à casca e a entrada coberta | 76 × 18 m, no OpenStreetMap e em [fotos](https://commons.wikimedia.org/wiki/Category:Oca_(Parque_do_Ibirapuera)) |
| Auditório | A cunha branca, a entrada recortada na ponta baixa, a Labareda vermelha e a porta do palco | Planta do OpenStreetMap e altura do lado do palco por fotos |
| Pavilhões | Bienal com quatro andares e brises, Museu Afro Brasil e Pavilhão das Culturas com os pilares inclinados | Contornos e alturas do OpenStreetMap: 22,4, 11,7 e 13,2 m |
| Planetário | A cúpula branca, o anel amarelo, a parede redonda e a marquise de metal que abre para quem chega | Contornos do OpenStreetMap. Alturas por proporção em [fotos](https://commons.wikimedia.org/wiki/Category:Planet%C3%A1rio_do_Ibirapuera) |
| Pavilhão Japonês | Painéis brancos entre pilares escuros, varanda de madeira e telhado de quatro águas. Na entrada, o jardim de pedra com arbustos podados e a lanterna | Contorno do OpenStreetMap. Beiral e inclinação por [fotos](https://commons.wikimedia.org/wiki/Category:Pavilh%C3%A3o_Japon%C3%AAs_(Ibirapuera_Park)) |
| Monumento a Pedro Álvares Cabral | A estátua de braços abertos, o pedestal com o escudo de Portugal, a vela e as ondas de concreto e o mastro | Lugar no OpenStreetMap, com 5 m de estátua. O resto por proporção em [fotos](https://commons.wikimedia.org/wiki/Category:Monumento_a_Pedro_%C3%81lvares_Cabral_(Parque_do_Ibirapuera)) |
| Túneis Ayrton Senna | Os dois túneis de verdade, um em cada sentido, por baixo do parque: 1,5 e 1,7 km, com rampa entre muros, boca, paredes e luz própria de dia e de noite | Traçado, faixas e altura máxima de 4 m do OpenStreetMap. A profundidade (6,4 m) e o acabamento são do jogo |
| Complexo João Jorge Saad | Os viadutos da 23 de Maio, com rampas compridas o bastante para passar por cima sem dobra | OpenStreetMap, com o começo das rampas em `raised` |
| Passarela Ciccillo Matarazzo | O caminho inteiro, do museu ao parque, com pilares só nos canteiros | Traçado do OpenStreetMap. Sem foto livre dela: pilares e guarda-corpo são do jogo |
| Palácio 9 de Julho | A caixa de elementos vazados da Assembleia, a entrada recortada com a escadaria, o pátio interno e o gramado em volta | Contorno e altura de 21,2 m do OpenStreetMap. Fachada por [fotos](https://commons.wikimedia.org/wiki/Category:Pal%C3%A1cio_9_de_Julho) |
| Placas verdes | Os destinos de verdade, antes de cada saída da 23 de Maio e das avenidas em volta | `destination` do OpenStreetMap |
| Ponte de metal do lago | O arco baixo com guarda-corpo, que dá para atravessar | Traçado do OpenStreetMap. Altura do arco estimada |

Onde o jogo se afasta do real:

- As frases gravadas não aparecem. O poema do Obelisco é de Guilherme de Almeida e pode ter direito autoral.
- A pose de cada homem segue as fotos do lado da praça. O outro lado das Bandeiras é uma variação, sem foto que o mostre inteiro.
- O relevo do Copernicus não vê o monte do Obelisco. Ele tem 4,6 m, contados pela altura dos arcos nas fotos.
- As figuras dos relevos têm o gesto e o lugar das reais, não o rosto nem a roupa.
- O MAM, embaixo da marquise, não está no OpenStreetMap e não aparece. Os pavilhões não têm interior.
- A quantidade e o lugar das colunas da marquise seguem uma malha regular, não o projeto.
- Os dois túneis curtos sob a 23 de Maio, no fim do parque, não existem: falta espaço para a rampa descer. A rua acaba ali.
- Os dois túneis longos quase se encostam no mapa aberto. No jogo o do sul fica até 5 m mais para o lado.
- O corredor de ônibus da Avenida Ibirapuera passa a 3,4 m da rua de baixo, menos que o real.
- A fonte do lago não aparece: a real só funciona em alguns horários.
- O jardim do Pavilhão Japonês segue uma foto da entrada, em tamanho estimado. O espelho d'água das carpas e a grade em volta não aparecem.
- O piso da praça do Planetário é o de calçada do jogo, não o de pedra do real.

As praças em volta do parque são abertas, sem grade e com poucas árvores, como na vida real. Só o parque tem gradil.

## Para quem abre uma área nova

A cidade é feita de áreas (D-142). Cada uma é gerada e guardada sozinha, e o jogo carrega os blocos em volta do carro sem saber de qual delas vieram. Ruas, trânsito, polícia, placas e mapa grande são juntados na abertura ([city.rs](../game/crates/dc-world/src/city.rs)).

**O que é de cada área**

| Arquivo | O que tem | Quem mexe |
|---|---|---|
| `tools/osm-import/areas/<área>/area.toml` | nome, blocos, pontos de partida, `gone` (caminhos e pontos do OpenStreetMap a ignorar, como um semáforo repetido), `shut` (pedaços da divisa onde ninguém passa), `[[raised]]` e `[[sunk]]` (rampa de viaduto e de túnel), `tunnels` (túneis para dirigir), `paved` (caminhos fechados que são o piso de uma praça), `[rails]` (metrô e trem, com os prédios que são só telhado, em `halls`, e os de telha vermelha, em `red`), `works` (constrói rio, trilhos, linha de alta tensão e placas verdes), `boards` (só as placas verdes), `pitches` (campinhos e escadões), `roadside` (escadões, passarelas, postos, pedágios, canteiros e torres, do que o mapa traz), `[[canal]]` (rio entre muros de concreto, pelo nome e pela profundidade), `railed` (parques com grade), `[[lawn]]` (gramado com árvores contadas; com `whole = true`, os lotes vazios dentro dele também viram gramado), `[[palms]]` (fila de palmeiras) e `ready` | a sessão da área |
| `tools/osm-import/areas/<área>/map.osm.gz` | o pedaço do OpenStreetMap, com 700 m em volta | a sessão da área |
| `tools/osm-import/areas/<área>/own.osm` | se existir, gramados, praças e árvores que o mapa aberto não tem; a Radial o escreve com `own.py` | a sessão da área |
| `tools/osm-import/areas/<área>/relief.tif` | se existir, o chão medido a laser, em GeoTIFF, no lugar do relevo do Copernicus | a sessão da área |
| `tools/osm-import/areas/<área>/crowns.png` | se existir, a altura das copas: um ponto a cada 4 m, valor em quartos de metro, mais 128 onde a mata é fechada | a sessão da área |
| `tools/osm-import/src/landmarks/<área>.rs` | monumentos e prédios famosos dela. O `landmarks.rs` só ganha a chamada | a sessão da área |
| `tools/osm-import/areas/seams/<a>-<b>.txt` | alturas da divisa entre duas áreas | quem abre a segunda, uma vez |
| `generated/world/<área>/` | o resultado, fora do Git | ninguém: sai do `build` |

O resto do gerador é de todos. Mudança ali vale para a cidade inteira, então vai em commit pequeno, com o `verify` de todas as áreas em dia. Listas e enums compartilhados (`Surface`, `PropKind`, `HEIGHTS`) só crescem no fim.

**Passo a passo**

1. Escreva o `area.toml` com `ready = false`. Uma linha de `rows` é `[z, primeiro x, último x]`, em blocos de 256 m. Um bloco só pode ser de uma área. **Ponha a divisa longe de viaduto, túnel e trevo**, pelo menos 40 m, e nunca ao longo de uma avenida. Se for preciso, dê um bloco a mais para um dos lados.
2. Baixe o OpenStreetMap da área com folga e rode `python3 tools/osm-import/areas/extract.py <área> arquivo.osm`. O arquivo recortado entra no Git: o computador do dono não tem outro jeito de recebê-lo. **O que você desenhar à mão precisa de números que nenhum outro recorte use.** Os recortes são lidos juntos, e um número repetido põe a rua de uma área no meio da outra. O teste `a_number_means_the_same_in_every_extract` confere.
3. `osm-import seam --area <vizinha pronta> --with <área>` para cada vizinha pronta. A vizinha manda na altura, e a área nova se ajeita em uns 110 m.
4. `osm-import build --area <área>` até ficar bom. A área já nasce aberta para as vizinhas prontas, e elas seguem fechadas para ela.
5. Mude para `ready = true`, rode `osm-import build` e `osm-import verify`. **Só publique com o `verify` em 0.** O atalho do Windows deixa de fora a área que não passar e abre as outras.

A área fica no lugar e no tamanho reais, sem encolher. Na divisa, os dois lados usam o mesmo extrato, então a rua é a mesma. Não gere o arquivo da divisa de novo sem refazer as duas áreas.

**De onde baixar.** A cópia oficial do OpenStreetMap na AWS (`planet-261221.osm.pbf`) pode ser lida por pedaços, sem baixar os 96 GB: primeiro se acha o bloco do arquivo, depois os nós, os caminhos e as relações. A lista de ids vem da Overture. **A Overture junta prédios repetidos e some com alguns ids:** cinco contornos famosos da Paulista faltaram e foram buscados pelo número. Confira os ids de `landmarks.rs` antes de gerar. O relevo é o mesmo GeoTIFF para todas.

**Bom saber**

- O formato dos blocos está em [block.rs](../game/crates/dc-world/src/block.rs) (versão 9). Tipo novo de objeto muda o que o jogo antigo consegue abrir. A faixa de ônibus é o bit 1 do byte de mão única em `streets.bin`.
- [tidy.rs](../tools/osm-import/src/tidy.rs) abre as paredes que atravessam a pista e tira o que ficou encostado em parede ou guia, e quem ficou dentro de uma parede.
- Prédio famoso sem altura no mapa entra em `HEIGHTS`, em [buildings.rs](../tools/osm-import/src/buildings.rs). Altura com dois valores (`70;3.006`) usa o primeiro.
- Túnel só existe se o `area.toml` pedir. Ponha o número dele em `tunnels` e, em `[[sunk]]`, o pedaço de rua que desce até a boca, com uns 130 m ou mais ([tunnels.rs](../tools/osm-import/src/decks/tunnels.rs)). Os outros somem.
- Rampa curta demais no mapa: em vez de `nodes`, use `metres = [de, até]` num `[[sunk]]` do próprio túnel, e ele fica a céu aberto por mais esses metros (número negativo conta do fim). Se a rampa encosta na rua de cima, `room = true` afasta as duas ([ramps.rs](../tools/osm-import/src/ramps.rs)). Dois tubos que se separam viram um só até o desvio.
- Viaduto com dobra ou rampa muito forte: o mapa costuma marcar a ponte só em cima da rua. Diga em `[[raised]]` de que nó até que nó o acesso já é rampa. O `verify` lista as piores dobras e rampas no fim.
- Com `greens`, que toda área nova tem, o canteiro entre duas pistas de avenida é grama, e lote a mais de 25 m de qualquer prédio também.
- As contas do jogo perdem precisão longe da origem. A 16 km, em Interlagos, um passo é de uns 2 mm, e a vista de dentro do carro treme 0,1 pixel em 720p: medido, não se vê.
- `lined = true` reveste as margens do rio com placas de concreto. Sem isso a margem é mato, como no Pinheiros.
- `[slide]` estica o chão entre um lugar encolhido e um no tamanho real: em `z` ele vai do pedaço que andou ao que está no lugar, e `by` diz quanto anda cada `[x, x andado, z andado]`. Meça com ruas que cruzam a divisa antes de escolher os números.
- `[[canal]]` com nome de rio e `deep` faz um córrego entre paredes, que desce até o rio na foz.
- **Publique o gerador antes do `area.toml` que usa um campo novo.** Um campo que o gerador da `main` não conhece quebra o mapa de todo mundo.
- Tela dividida: `DcWorld` carrega em volta de vários carros ao mesmo tempo (`follow` e `follow_too`), mesmo longe um do outro. Os circuitos de teste ainda não usam a cidade.

**Divisas de hoje**

| Área | Blocos | Vizinha e divisa |
|---|---|---|
| `paulista` | x de −6 a 9, z de −11 a 5, com os vazios de [plan.rs](../tools/osm-import/src/plan.rs), e mais o bloco (5, 6), dos viadutos do Paraíso | |
| `radial` | x de 9 a 34, z de −11 a −2, ao longo da avenida e do trem | `paulista`, em x = 2560 m, e em volta do bloco (9, −3). Fechada ao norte de z = −1302 m |
| `itaquera` | x de 35 a 78, z de −16 a −5, ao longo da avenida, e o bairro em volta do estádio | `radial`, em x = 8960 m |
| `marginal` | z de −1 a 27, a oeste do Ibirapuera, com as linhas em `area.toml` | `ibirapuera`, em x = −1536 m e −1280 m; Interlagos, em z = 7168 m |
| `madalena` | z de −8 a 5, entre a Paulista e a Marginal, com as linhas em `area.toml` | `paulista`, em x = −1536 m; `marginal`, ao sul e a oeste. Fechada ao norte |
| `ibirapuera` | z de 6 a 16, x de −6 a 4 no norte e de −3 a 0 no sul | `paulista`, em z = 1536 m e x = 1280 m |
| `congonhas` | z de 16 a 33, x de −12 a 4, com as linhas em `area.toml` | `ibirapuera`, em z = 4096 m e em volta do bloco (1, 16); `marginal`, na escada de blocos a oeste |
| `interlagos` | z de 28 a 63, da Marginal ao autódromo | `marginal`, em z = 7168 m |
| `tiete` | z de −24 a −12, x de −7 a 14, com as linhas em `area.toml` | `paulista`, em z = −2816 m e −2560 m |
| `freguesia` | z de −24 a −17, x de −17 a −8 | `tiete`, em x = −1792 m |
| `cebolao` | z de −24 a −13, x de −41 a −18 | `freguesia`, em x = −4352 m; `jaguare`, em z = −3072 m |
| `jaguare` | z de −12 a −2, x de −39 a −20 | `marginal`, em z = −256 m; `madalena`, em x = −4864 m |
| `tiete-leste` | z de −20 a −11, x de 15 a 32 | `tiete`, em x = 3840 m; `radial`, em z = −2560 m |
| `jaragua` | x de −47 a −25, z de −58 a −25, com as linhas em `area.toml` | `cebolao`, em z = −6144 m e −5888 m |
| `brasilandia` | z de −49 a −25, a leste do Jaraguá | `cebolao` e `freguesia`, em z = −6144 m |

O autódromo tem as suas em [interlagos.md](interlagos.md).

A Radial Leste tem notas próprias, com a divisa e os viadutos: [radial-leste.md](radial-leste.md). A continuação dela até o estádio também: [itaquera.md](itaquera.md). A Marginal Pinheiros, a Faria Lima e a Berrini também, com as divisas, as medidas e as fontes: [marginal-pinheiros.md](marginal-pinheiros.md). Congonhas e o aeroporto estão em [congonhas.md](congonhas.md). A Vila Madalena e a Rebouças, com o beco dos grafites, em [vila-madalena.md](vila-madalena.md). E a Marginal Tietê, com o sambódromo e o Cebolão: [marginal-tiete.md](marginal-tiete.md). O Jaraguá, a Bandeirantes e a Brasilândia estão em [noroeste.md](noroeste.md).

## Prédios comuns: escolher a mistura

O que não é monumento sai de 24 tipos de prédio (D-147), e cada bairro tem a sua proporção deles. O gerador olha para o que serve o prédio, quantos andares tem e a planta, sorteia um tipo que caiba e evita repetir o do vizinho. Quem abre uma área só escolhe a mistura.

**No `area.toml` da área:**

```toml
mix = "moema"            # vale para a área inteira; sem a linha, vale "bairro"

[[quarter]]              # um pedaço com outra mistura; o primeiro que contém o ponto vale
mix = "berrini"
x = [-3200.0, -2400.0]   # metros da cidade real, os mesmos das `rows` vezes 256
z = [5200.0, 7000.0]
```

Um prédio comum que alguém conferiu sai do sorteio, em qualquer área:

```toml
[[building]]
id = 437066596     # o número no OpenStreetMap
type = "band"      # um dos 24 tipos
variant = 8        # de 0 a 31: a cor e os detalhes
```

| Mistura | Onde serve | O que mais aparece |
|---|---|---|
| `bairro` | qualquer bairro que não escolheu | um pouco de tudo |
| `paulista` | avenida de escritórios | anos 50, brise, vidro |
| `augusta` | rua de bar e de estúdio | art déco, estúdios |
| `jardins` | bairro rico e baixo | casa moderna, loja de aço e vidro |
| `bixiga` | bairro de imigrante | palacete, geminada, loja antiga |
| `centro` | Centro velho e novo | torre dos anos 30, sobrado de loja, garagem de andares |
| `atacado` | 25 de Março, Santa Ifigênia, Brás | loja atrás de fachada de metal |
| `liberdade` | comércio dos anos 60 | predinho, fachada refeita |
| `vila` | Vila Madalena, Vila Mariana | sobrado de empena, geminada, ateliê |
| `moema` | bairro de torre com varanda | neoclássico, varanda larga |
| `berrini` | Berrini, Faria Lima, Marginal Pinheiros | espelho e aletas |
| `fabrica` | Brás, Mooca, Belém | fábrica de tijolo, vila operária |
| `leste` | Tatuapé e sobrados da zona leste | sobrado dos anos 70, neoclássico |
| `quebrada` | autoconstrução e conjunto habitacional | laje à espera do andar, conjunto |
| `oficinas` | Interlagos, beira de avenida | galpão, oficina, casa simples |

As proporções estão em [mixes.toml](../tools/osm-import/areas/mixes.toml). Mistura nova entra lá, com os nomes de tipo do começo do arquivo. O resumo do `build` diz quantos prédios de cada tipo saíram (`typologies:`), e `TYPOLOGIES=pasta cargo test one_of_each` faz um mapa com um de cada, lado a lado, para fotografar.

- Monumento, prédio com partes desenhadas no OpenStreetMap, igreja, escola e hospital não entram no sorteio.
- Rua conhecida pelo que vende (listas `atacado`, `eletronicos`, `autopecas`, `centro`, `liberdade` e `cantinas` do `shops.toml`) abre loja mesmo quando o mapa a marca como rua de moradia.
- Tipo novo entra no fim de `Typology`, em [typology.rs](../tools/osm-import/src/typology.rs), com o volume em `typology_dress.rs` e a parede em `typology_looks.gdshaderinc`. Um teste confere que o gerador e o shader têm a mesma lista.

## Nomes

Rua, bairro, praça, parque e estação usam o nome real. **Lanchonete, banco, clube de futebol e emissora são inventados**, com a mesma arquitetura e outro letreiro, como já é com as lojas.

## Ordem

0. ~~Melhorar os prédios e as ruas do recorte de hoje.~~ Feito em 22/12/2026. A lista de melhorias do dono para as duas ruas foi feita em 23/12/2026 e espera a revisão dele.
1. ~~Ensinar o gerador a encolher o caminho e aproximar lugares.~~ Feito em 23/12/2026.
2. ~~Centro, Liberdade e Minhocão.~~ Feito em 23/12/2026, à espera do dono.
3. A parte de melhorar o carro vem antes do carro novo (D-095). Os próximos bairros são combinados com o dono (D-070). O escolhido é o Ibirapuera, depois do [detalhe da Paulista e da Augusta](#paulista-e-augusta-mais-perto-do-real) (D-127).
4. Leste e norte: Radial, metrô e trem, estádio, quebrada, Tietê, sambódromo e Jaraguá.
5. Sul: Marginal Pinheiros, ponte estaiada e autódromo. O dia de pista da carreira passa para lá.

## O que o gerador ainda não faz

Barranco com grama, casa de laje e estrada de serra. Cada um entra com o primeiro recorte que precisa dele.
