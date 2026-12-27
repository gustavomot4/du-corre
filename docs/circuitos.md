# Corridas em circuito, com tela dividida

> **A etapa 1 está pronta:** na tela inicial, o cartão TELA DIVIDIDA abre a corrida na pista fechada, de duas a quatro pessoas. Falta jogar com controles de verdade.
>
> Estado em 27/12/2026 (D-132): o dono pediu a tela dividida **agora**, e os circuitos pensados **depois do mapa**. Os três traçados abaixo são só de teste. O mapa não precisa reservar nada para eles.

## O que se joga

Até quatro pessoas no mesmo computador, uma tela para cada, cada uma com o próprio controle. O teclado vale como um dos quatro.

1. Na tela inicial, o cartão **TELA DIVIDIDA**.
2. Quem vai jogar aperta A. Ganha uma cor e um canto da tela.
3. Cada um escolhe o carro no próprio canto. Quem entrou primeiro escolhe as voltas. Pista, hora e clima entram com os outros circuitos.
4. Largada com contagem. Cada tela tem o próprio minimapa, o próprio velocímetro e a placa com posição, volta e tempo. O dono pediu assim, como nos jogos de rua do começo dos anos 2000.
5. Chegada com a ordem, os tempos e a revanche.

Com três pessoas, o quarto canto mostra a pista inteira de cima. Com duas, uma tela em cima da outra: a pista é larga e o carro fica centrado. Nada disso mexe no dinheiro nem no carro da carreira.

## Os circuitos de teste

A tela dividida começa pela pista fechada, a mais leve. Os outros dois servem para experimentar. Os circuitos definitivos serão desenhados com o dono quando o mapa terminar.

| Circuito | Volta | Por onde passa | Ambiente |
|---|---|---|---|
| **1. Pista fechada** | 1,6 km | O traçado do circuito de teste, em uma cena nova. Sem as lombadas e com muro no lugar do gramado aberto. O circuito de teste continua para os testes | Fim de tarde. Boxes, arquibancada, muro de pneu, torre de luz, placas de marcas do jogo e a cidade ao fundo |
| **2. Paulista de noite** | 2,1 km | Paulista, da Augusta à Pamplona, sentido Paraíso; Pamplona; Alameda Santos; Augusta. Só curvas à direita | Noite com chuva opcional. Rua fechada com barreira e cavalete, sem trânsito, farol piscando amarelo e gente na calçada |
| **3. Volta do Ibirapuera** | 5 km | Pedro Álvares Cabral, República do Líbano, Quarto Centenário e a volta pela Pedro Álvares Cabral | Manhã. Lago, árvore alta e obelisco. A mais rápida |

Interlagos (4,3 km) já está no [plano do mapa](mapa.md) e entra nesta lista quando o bairro existir. A volta do Ibirapuera leva mais de dois minutos: uma ou duas voltas bastam.

Os traçados das ruas saíram do OpenStreetMap, por busca de caminho nas ruas do carro. São medida de mapa. Largura, ladeira e raio de curva se conferem dirigindo.

### Medidas dos dois traçados de rua

Metros a partir da origem, x para leste e z para o sul. Para quem for experimentar, não para o mapa se adaptar.

- **Paulista:** só a pista do lado da Alameda Santos, entre a Augusta (−445; −357) e a Pamplona (212; 261). Nunca cruza a ciclovia.
- **Ibirapuera:** x de −913 a 443 e z de 2.086 a 3.742.

## O que o código tinha antes

Lido e testado na `main` de 27/12, antes da etapa 1. Controles, câmera, painel, garagem, regras, som e gráficos já mudaram como a tabela diz. Chão da cidade, chuva e postes ficam para a etapa 3. Os componentes estão em [componentes.md](componentes.md).

| Parte | Hoje | O que muda |
|---|---|---|
| Carros | `DcCar` não tem limite. Quatro rodam juntos e batem | Nada no modelo |
| Controles | `input.rs` cria as ações sem dizer de qual controle, e o Godot entende **só o primeiro**. Os outros não dirigem. Com quatro `DcCar` de jogador, o primeiro move todos | O carro recebe o número do controle dele. Câmera, vibração (`rumble.gd` treme todos), buzina, óxido, farol e pausa também |
| Câmera e HUD | Já servem: dentro de uma `SubViewport`, cada um usa a própria tela | HUD com posição, volta e os outros carros. Esconder o menu de pausa de cada tela e ter um só |
| Carro por dentro | `cabin.gd` esconde a lataria do carro para todas as telas quando alguém senta nele | Separar por camada. Até lá, câmera de fora e do capô |
| Garagem | Um `PlayerGarage` para o jogo todo | `PlayerGarage.of()` já monta outro carro. Uma garagem em memória por pessoa |
| Regras | `TrackDay` conta voltas de um carro. `RaceRun` é um contra um, de ponto a ponto | Uma regra nova em `dc-career`, com vários carros, voltas, posição e contramão. Testável sem o Godot |
| Som | `DcCarSound` toca como se o ouvido estivesse dentro do carro. `rival.gd` já abaixa e desloca um motor | Um canal por pessoa, puxado para o lado da tela dela |
| Gráficos | `graphics.gd` ajusta só a tela principal | Aplicar o nível em cada tela |
| Chão da cidade | `DcWorld.follow` segue **um** carro, com chão firme até 260 m dele. Quem ficar para trás cai no vazio | Manter carregada a pista inteira durante a corrida |
| Chuva, postes e farol no chão | Seguem uma câmera ou um carro só | Uma chuva por tela. Postes e farol para quatro |

**Onde encosta em outras frentes de 27/12:** `chase_camera.gd` e o óxido (melhoria do nitro), `DcTraffic` (fica desligado na corrida), `world.rs` e a cena da cidade (obra do mapa) e a lista de carros da loja (populares). Por isso a obra começa depois delas, e quem pegar relê a `main` antes.

## Peso medido

Protótipo descartável na nuvem, com quatro carros, 1080p e nível NORMAL. **A nuvem não tem placa de vídeo:** o desenho sai do processador. Vale a comparação entre as linhas, não o tempo.

| Circuito de teste | Tempo de desenho | Preparo na CPU | Triângulos, com sombra |
|---|---|---|---|
| 1 tela | 1 | 1 | 0,32 milhão |
| 2 telas | 1,5 | 1,8 | 0,71 milhão |
| 4 telas | 2,6 | 3,2 | 1,89 milhão |

- **Paulista de noite, na chuva:** uma tela só já pede uns 3,6 milhões de triângulos, com sombra, onze vezes o circuito. Duas e quatro telas não foram medidas ali.
- **Física:** quatro carros, com efeitos e lógica, custam 3,8 ms por quadro de 60 por segundo no processador da nuvem, contra 0,9 ms de um carro.
- **Carros do computador:** com quatro pessoas, a física e a lógica do quadro vão de 4,6 ms para 9,0 ms com três rivais e 11,2 ms com quatro, na nuvem. O desenho pesa 1,25 vez com três. Por isso o jogo começa com três.
- **LEVE** custa metade do NORMAL com uma tela.
- **A conferir no computador do dono (D-041):** o tempo de quadro com quatro telas nos circuitos 1 e 2, nos níveis LEVE e NORMAL, e o uso de memória da placa. Alvo de 60 por segundo.
- **Se faltar:** o nível desce sozinho com quatro telas. Depois, nesta ordem: sombra do sol mais curta, sem neblina de volume, sem espelho da rua na pintura e resolução menor com FSR.

## Etapas

Cada uma termina com algo para jogar, fotos, testes e publicação na `main`.

1. **A corrida na pista fechada**, de duas a quatro pessoas: entrada, escolha de carro, voltas, posição, chegada e revanche. Pronta.
   - **Com carros do computador** (pedido do dono em 27/12). O nível é a média da nota da garagem dos carros de quem joga. Vem um igual, um acima e um abaixo, ou dois de cada, ou nenhum: quem entrou primeiro escolhe com cima e baixo. No máximo oito carros. O jogo pega o modelo mais perto e troca peças até a nota chegar. Eles largam na frente, do mais fraco ao mais forte.
2. **Acerto com quatro telas** no computador do dono: peso, som, painel e câmera.
3. **Um traçado de rua de teste**, com a pista inteira carregada, chuva e postes para quatro telas.
4. **Depois do mapa:** os circuitos definitivos, desenhados com o dono.

**Aprendido no protótipo:** com um carro colado atrás, a câmera de perseguição fica dentro dele. Agora ele some só da tela de quem ele tapa, e a sombra fica.

## Referências consultadas

- Do próprio jogo: `circuit_builder.gd`, `rival.gd`, `chase_camera.gd`, `driving_hud.gd`, `graphics.gd`, `track_day.rs`, `race.rs` e `world.rs`. A disposição do painel foi vista no vídeo de [NFSU2-SplitScreen](https://github.com/mihaits/NFSU2-SplitScreen) (MIT). Nenhum código, arte ou fonte de lá entrou. O catálogo de [repositórios](repositorios.md) não tem tela dividida, e o `SubViewport` do Godot resolve.
- Ruas, parque e lago: © colaboradores do OpenStreetMap (ODbL), extratos de dezembro de 2026.
