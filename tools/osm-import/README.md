# Importador do mapa (`osm-import`)

Transforma o OpenStreetMap e o relevo do Copernicus nos blocos de mapa do jogo, nas ruas para o trânsito (`streets.bin`), nos caminhos de pedestre (`walks.bin`) e em quem fica na rua (`life.bin`). A cidade é feita de áreas, cada uma na sua pasta: a Paulista com o centro, que veio primeiro, e as de [areas/](areas). Todas usam a mesma grade de blocos de 256 m, com origem perto do MASP. O [mapa.md](../../docs/mapa.md#para-quem-abre-uma-área-nova) explica como abrir uma. O formato de saída é o de [`dc-world`](../../game/crates/dc-world/src/block.rs).

## Comandos

Na raiz do repositório. No Windows, use o PowerShell: o `link.exe` do Git Bash conflita com o do MSVC.

```sh
cargo build --release --manifest-path tools/osm-import/Cargo.toml
tools/osm-import/target/release/osm-import areas            # lista as áreas, os blocos e as vizinhas
tools/osm-import/target/release/osm-import build            # escreve todas as áreas prontas em generated/world (uns 3 min)
tools/osm-import/target/release/osm-import build --area ibirapuera   # só uma
tools/osm-import/target/release/osm-import build --check    # refaz na memória e compara byte a byte com o disco
tools/osm-import/target/release/osm-import verify           # relê a saída como o jogo faria e procura defeitos
tools/osm-import/target/release/osm-import preview --at 0,0 --size 400 --png generated/world/preview/masp.png
```

- `build` aceita `--dem ARQUIVO`, `--world PASTA` e `--without ÁREA,ÁREA`, que faz como se elas não estivessem prontas. `--osm ARQUIVO,ARQUIVO` troca os extratos da Paulista. Com `--blocks X0,X1,Z0,Z1 --out PASTA` sai só um pedaço, fechado em volta, para olhar algo depressa. No fim escreve `generated/world/city.toml`, a lista de áreas que o jogo abre. O programa usa metade dos núcleos, no máximo seis.
- `build --missing` faz só as áreas que ainda não estão na pasta do mapa. `inputs` diz, em TOML, de que arquivos cada área é feita e o que ela usa das vizinhas. O [iniciador](../launcher/README.md) junta os dois para refazer só o que mudou. Se uma área passar a ler um tipo novo de arquivo, ponha-o em `Atlas::files`, em [area.rs](src/area.rs).
- `preview` desenha na CPU, sem janela nem GPU. `--kind top` mostra a planta, `height` mostra as alturas com curvas de nível e `eye` a vista de uma pessoa (`--yaw`, `--pitch`, `--up`). `--far` usa os blocos distantes.
- `seam --area A --with B` escreve em `areas/seams/` as alturas da divisa entre duas áreas. Só se faz uma vez.
- `verify` confere cada área de `city.toml` e depois as divisas entre elas: chão no mesmo nível, ruas que continuam e nada fechado no meio. Com `--out PASTA` confere uma só. Ele sai com erro quando encontra buraco no chão, borda que não casa entre blocos, parede na pista, objeto fora do lugar ou orçamento estourado. Também percorre todas as ruas e lista ondulações, rampas e viadutos baixos. Essas listas informam, não reprovam.

Testes e estilo, dentro de `tools/osm-import/`: `cargo test`, `cargo fmt --check` e `cargo clippy --all-targets -- -D warnings`. Os testes montam um bairro inventado de quatro blocos e não precisam dos dados reais.

## Entrada

As áreas de `areas/` trazem o próprio pedaço do OpenStreetMap, `map.osm.gz`, recortado por [extract.py](areas/extract.py). A Paulista usa `paulista.osm` e `centro.osm`. Eles e o relevo, que serve a todas, ficam em `generated/world/raw/`, fora do Git. Eles são grandes: baixe uma vez e guarde. O mapa muda todo dia, então um extrato novo gera uma saída diferente. A saída atual vem do extrato de 22/12/2026, 02:44 UTC.

Uma área pode trazer o próprio chão, `relief.tif` (GeoTIFF de um canal em graus, WGS84, com a altitude em metros, como o do Copernicus), e as copas das árvores, `crowns.png` (um ponto a cada 4 m a partir do canto noroeste dos blocos, com um bloco de folga; valor em quartos de metro, mais 128 na mata fechada).

```sh
mkdir -p generated/world/raw
curl --fail --user-agent "osm-import" --output generated/world/raw/paulista.osm \
  --data-urlencode 'data=[out:xml][timeout:180][bbox:-23.5775,-46.6720,-23.5485,-46.6380];
(
  way["highway"]; way["building"]; way["building:part"]; way["leisure"]; way["landuse"];
  way["natural"]; way["amenity"]; way["barrier"];
  relation["building"]; relation["leisure"]["type"="multipolygon"];
  node["highway"]; node["public_transport"="platform"]; node["natural"="tree"];
);
out body; >; out skel qt;' https://overpass-api.de/api/interpreter
curl --fail --user-agent "osm-import" --output generated/world/raw/copernicus_s24_w047.tif \
  https://copernicus-dem-30m.s3.amazonaws.com/Copernicus_DSM_COG_10_S24_00_W047_00_DEM/Copernicus_DSM_COG_10_S24_00_W047_00_DEM.tif
```

A consulta acima foi reconstruída a partir do conteúdo do extrato em uso e ainda não foi executada nesta forma. O servidor do Overpass é gratuito e compartilhado: não repita o download sem necessidade.

## Saída

| Arquivo | Conteúdo |
|---|---|
| `world.toml` | nome, créditos, origem, altitude de referência (817 m), lista de blocos e pontos de partida |
| `streets.bin` | grafo das ruas: nome, classe, largura, mão e pontos com altura |
| `walks.bin` | linhas por onde as pessoas andam, nas calçadas e nos parques, e as travessias |
| `names.bin` | o que está escrito nas placas de rua |
| `places.toml` | o que o mapa grande mostra: bairros, lugares conhecidos, metrô, parques e os contornos de verde, água e prédios famosos |
| `fixtures.bin` | postes de luz, semáforos e pontos de ônibus da área inteira, o que o jogo precisa saber de longe antes de o carro chegar |
| `life.bin` | quem fica parado e fazendo o quê, bicicletas, postos da polícia, carros do encontro e fontes de som |
| `blocks/<x>_<z>.dcb` | bloco completo: malhas, colisores e objetos |
| `far/<x>_<z>.dcb` | bloco distante: chão e prédios simplificados, sem colisor, com os postes e semáforos do completo |

Os blocos são comprimidos: posições em passos de 1/1024 m, UV em 1/4096 e normais em 1/16384, cada coordenada guardada como a diferença para a anterior e o resultado em zlib. O mapa de hoje caiu de 892 para 144 MB assim (D-142). `Block::snap` leva um bloco da memória para as posições que o arquivo vai ter, e o `tidy` confere depois disso.

Eixos do Godot: X para leste, Y para cima, Z para sul, em metros. As posições de um bloco contam a partir do canto dele.

### Cores e UV

| Superfície | UV | Cor do vértice |
|---|---|---|
| Asfalto, paralelepípedo, calçada, lote, grama (g = 1 na mata), água | metros ao longo da rua; metros a partir do eixo, na pista, ou da guia, na calçada | r = semente, g = faixas ou tipo de calçada, b = distância até a esquina (255 = 25,5 m), a = meia pista em 1/8 m ou largura da calçada em 1/16 m. Com a = 0 não há rua por perto |
| Faixas pintadas | (x, z) do mundo | a cor da tinta: branca (235, 235, 228) ou amarela (230, 170, 40) |
| Guia | metros ao longo da guia; altura sobre o asfalto | branco |
| Fachada comum | metros ao longo do contorno; altura sobre a calçada do lado da rua | r = semente, g = tipo e sinais, b = andares, a = vão que cabe na parede |
| Frente de loja | 200·K até 200·K + largura; altura sobre a calçada no meio daquela frente | igual, com a = largura em 1/16 m |
| Telhado | (x, z) do mundo | os mesmos dados da fachada, a = 0 |
| `Trim` (sacada, marquise, toldo, muro, telhado antigo, letreiro) | metros na peça, ou 0 a 1 na placa | r = semente, g = material (`enum Trim`, em `dressing.rs`), b = número próprio, a = tipo do prédio |
| `Bars` (grade, balaústre, treliça, lampadinhas) | metros ao longo e acima do pé | igual, com b = desenho, de 0 a 6 |
| `Wire` (cabos) | v = raio do cabo, com o sinal da borda. A normal leva a direção | branco |

Os sinais de `g` na fachada: 32 dá para a rua, 64 é frente de loja, 128 é loja que vive à noite. O shader decide o estilo do prédio pelo mesmo byte que o gerador. `style.rs` e [building_style.gdshaderinc](../../game/godot/world/building_style.gdshaderinc) mudam juntos.

Tipos de prédio (`g`): 0 casa, 1 comércio, 2 apartamentos, 3 escritório, 4 público, 5 galpão, 6 concreto pintado (a cor do mapa fica em `r`), 7 museu suspenso (`b` e `a` guardam a altura do pé e a do volume, em oitavos de metro), 8 prédio famoso (`r` é o número dele em `landmarks.rs`, `b` a altura em meios metros), 9 a 11 um dos 24 tipos de `typology.rs`: o tipo é `(g − 9) · 8` mais os três primeiros bits de `r`, e os outros cinco são a variação.

**Lojas.** Cada frente é um quadro próprio, com 4 m de altura (menos se o prédio for mais baixo). A largura-alvo, sorteada por prédio, vai de 4,2 a 7,5 m. A parede é dividida em partes iguais, então a largura real varia mais, até uns 11 m. K conta as frentes do prédio, então `floor(u / 200)` serve de semente e `u − 200·K` é a posição dentro da frente. O quadro desce até a fundação: abaixo de `v = 0` ele está enterrado. Onde a ladeira cobriria mais de 1,5 m da frente, a parede fica comum.

### Objetos

A posição é a base do objeto. Com `yaw` 0, a frente é −Z.

- **Poste de luz**: na calçada, a 0,5 m da guia, com a frente para a pista. Um a cada 32 m, alternando os lados. Pistas com 10,5 m ou mais têm postes dos dois lados. Nos viadutos, fica na faixa lateral.
- **Semáforo**: na calçada direita, junto à linha de retenção, de frente para quem chega. Vias de mão única com 9 m ou mais têm um de cada lado.
- **Árvore**: as mapeadas, mais as sorteadas em calçadas largas, canteiros, praças e parques. Escala de 0,8 a 1,4 e pelo menos 1,2 m da guia.
- **Poste de fiação e ponto de ônibus**: na calçada.
- **Mata (`Grove`) e folhagem (`Bush`)**: só no verde. A primeira também é a árvore de gramado, sem o quadrado de terra das calçadas.
- **Banco e lâmpada de praça**: ao longo dos caminhos dos parques, virados para eles.
- **Lanterna e portal**: só na Liberdade. A lanterna fica no lugar do poste de luz. O portal tem a origem no meio da rua e uma coluna de cada lado.
- **Placas**: nome das ruas na esquina e placas de trânsito. Dois rótulos por objeto dizem o que está escrito.
- **Objetos leves**: lixeira, sacos de lixo, placa, orelhão e cone, longe de esquina, faixa de pedestre e dos outros objetos. Cada tipo tem um hábito em `HABITS` (`props.rs`), com a distância da guia, o espaçamento e a chance em rua movimentada ou calma. São sorteados, não vêm do mapa. No recorte atual são uns 7.500, com as mesas de bar.
- **Mesa de bar**: só nas ruas da noite, com três bancos e garrafa.
- **Neon**: não tem forma. É a luz que a frente de bar joga na calçada, e `scale` guarda a cor.

Quem segura o carro e quem voa está em `PropKind::posts` e `PropKind::loose`, na `dc-world`. O que quebra e voa em velocidade está em `PropKind::breaks`. O formato do bloco está na versão 9, o de pedestres na 3 e o de quem fica na rua na 3: um mapa de versão anterior precisa ser gerado de novo.

### Prédios famosos, bancas, metrô e a noite

- **Prédios famosos** (`landmarks.rs`). A tabela `PLACES` liga o identificador do OSM a um dos 20 desenhos: o conjunto de loja embaixo e lâmina em cima, o banco, a pirâmide com painel de luz, a emissora com antena e relógio, a igreja, os três casarões e outros. Cada um tem paredes próprias em [landmark_looks.gdshaderinc](../../game/godot/world/landmark_looks.gdshaderinc). Marca de empresa é inventada, arquitetura e nome de rua são reais ([regra](../../docs/mapa.md#nomes)). Para acrescentar um: um número em `Landmark`, uma linha em `PLACES`, o desenho em `dress` e a parede no shader.
- **Bancas e entradas do metrô** (`kiosks.rs`). Ficam nas calçadas largas da Paulista e da Augusta, só onde sobra passagem de 1,7 m, longe de esquina, faixa, ciclovia e casarão. As estações são Consolação, Trianon-Masp e Brigadeiro.
- **Parques** (`woods.rs`). Todo parque acima de 5 mil m² recebe os caminhos que o OSM traz, com 1,8 a 5 m de largura. Acima de 20 mil m² vira mata, ganha o chão que sobra até a calçada e uma grade em toda a volta, aberta entre dois pilares onde cada caminho passa. `bridge=yes` em um caminho vira passarela com escada.
- **Semáforos** (`signals.rs`). Cada cruzamento tem ciclo, duração e atraso próprios. Nas avenidas os atrasos formam onda verde.
- **Quem fica na rua** (`life.rs`, `station.rs`). Os lugares são testados contra as mesmas paredes e objetos da calçada.
- **Ruas da noite** (`NIGHT_STREETS`, em `buildings.rs`). Diz a parte das lojas que vira bar: 75 % na Augusta, 30 % na Frei Caneca, 15 % na Bela Cintra. O bar abre a frente toda, ganha neon, placa vertical, varal de lampadinhas, mesas na calçada e mais gente em volta.

## Como funciona

Antes de tudo, `plan` e `shrink` aproximam os lugares: cada retângulo da lista fica em tamanho real, e o caminho entre eles encurta ([regra](../../docs/mapa.md#a-regra-da-redução)). Todas as posições abaixo já são as do mapa reduzido.

1. **Relevo** (`dem`, `field`). O Copernicus GLO-30 é um modelo de superfície: no centro ele acompanha os telhados. O programa estima quanto os prédios mapeados levantam cada pixel, desconta e ajusta uma superfície rígida por baixo.
2. **Ruas** (`streets`, `terrain`). As vias viram um grafo com largura e mão. Uma única função de altura, em malha de 4 m, vale para tudo o que toca o chão. Ela é ajustada para a pista ficar plana na transversal e suave no comprimento.
3. **Viadutos** (`decks`, `trench`, `iron`). O tabuleiro é uma superfície própria, apoiada no chão nas duas pontas, com 5,4 m de vão livre desejado. Onde o relevo não mostra o corte da avenida de baixo, o programa rebaixa a rua. Rebaixar deixa ondas nas ruas vizinhas, e por fim o programa passa a ferro só esses trechos. O conserto que baixaria um viaduto é desfeito.
4. **Divisão do chão** (`poly`, `ground`). Pista, calçada, lote e verde são recortados sem sobra nem sobreposição e fatiados nos triângulos da malha de altura. Por isso não há fresta entre superfícies nem entre blocos.
5. **Desenho da rua** (`paving`, `markings`). Cada ponto do chão sabe a que distância está da guia e da esquina. Disso saem sarjeta, trilha de roda, remendo, bueiro e o piso de cada calçada.
6. **Prédios** (`buildings`, `style`, `dressing`, `landmarks`). Um byte por prédio decide família, cor, vão, sacada, marquise e o que há no telhado.
7. **Lotes, parques e fios** (`yards`, `woods`, `wires`). Muro, portão, grade e jardim fecham a frente de casas e apartamentos. Os parques recebem caminhos e mata. Os cabos ligam um poste ao outro.
8. **Rio, trilhos e via expressa** (`river`, `rails`, `power`, `barriers`, `boards`, `banks`, `stayed`). O rio escava o leito e as margens. Trem, monotrilho e linha de alta tensão seguem as linhas do OpenStreetMap. `highway=motorway` perde a calçada e ganha mureta, e cada caminho com `destination` ganha uma placa verde antes da saída. Os nomes das placas ficam em [road_boards.gd](../../game/godot/world/road_boards.gd), que o gerador também lê. `embankment=yes` com `embankment:height=a;b`, em metros, sobe a rua até a cabeceira da ponte. A ponte com estais é um desenho próprio, com as medidas em [marginal-pinheiros.md](../../docs/marginal-pinheiros.md).
9. **Bancas e objetos** (`kiosks`, `props`), depois os blocos distantes (`far`), quem fica na rua (`life`), os caminhos (`walks`) e o grafo (`graph`).

A mesma entrada sempre dá os mesmos bytes: os sorteios vêm do identificador do OSM e as contas de polígono usam números inteiros.

## Limites

- **O relevo é aproximado.** O dado tem 30 m por pixel. Cortes, muros de arrimo e escadarias não aparecem. As ruas sob viadutos foram rebaixadas por cálculo, não por medição.
- **Túnel só existe onde o `area.toml` pede** (`tunnels` e `[[sunk]]`). Nos outros a rua termina no emboque.
- **Dois viadutos curtos demais viraram cruzamentos em nível**: o Okuhara Koei e uma das pistas da Bernardino de Campos sobre a 23 de Maio.
- **Uma alça ficou de fora**: a que cruzava a 23 de Maio para a Rua Jaceguaí, porque pousava na guia da avenida. A lista do que sai está em `plan.rs`.
- **Alguns trechos ásperos** continuam perto dos viadutos da 23 de Maio, da Treze de Maio e da Nove de Julho. O `verify` lista os piores.
- **Alturas estimadas** em 446 prédios sem altura nem número de andares. O tipo do prédio e as lojas também são deduzidos quando o mapa não informa.
- **A borda é fechada** com tapume, cone e muro. Os prédios de trás são só paisagem.
- **15 das 791 esquinas** ficam sem o nome de uma das ruas, por falta de lugar para o poste.
- Prédios que invadiam a pista foram recortados (551) ou descartados (6).
- Cada prédio pertence inteiro ao bloco do centro dele e pode passar da borda.
- **Os prédios famosos foram desenhados de memória e de fotos públicas**, sem planta. Proporção e número de vãos são aproximados.
- **O interior de loja e bar é pintado na parede**, com profundidade calculada. Não dá para entrar, e quem está dentro é silhueta.
- **A escada do metrô não desce**: o fundo é desenhado, e a mureta em volta segura o carro.

## Créditos dos dados

- Mapa: © colaboradores do OpenStreetMap, sob a [ODbL](https://www.openstreetmap.org/copyright).
- Relevo: Copernicus DEM GLO-30. © DLR e.V. 2010-2014 e © Airbus Defence and Space GmbH 2014-2018, fornecido no âmbito do Copernicus pela União Europeia e pela ESA; todos os direitos reservados.

O `world.toml` leva os dois textos. O jogo precisa mostrá-los.

## Dependências

Todas gratuitas e compatíveis com a GPL-3.0: `i_overlay`, `i_triangle`, `png`, `rayon`, `roxmltree` e `thiserror` (MIT ou Apache-2.0) e `tiff` (MIT). As indiretas usam MIT, Apache-2.0, BSD-2-Clause, 0BSD, Zlib, Unlicense ou Unicode-3.0.

## Referências consultadas em 22/12/2026

Lidas nos clones de `generated/references/`. Nenhum código foi copiado.

| Projeto | Revisão e licença | Arquivos | Decisão |
|---|---|---|---|
| streets-gl | `2412c8ea85ea`, MIT | `GeometryGroundProjector.ts`, `WallsBuilder.ts`, `getBuildingParamsFromOSMTags.ts`, `VectorAreaHandler.ts` | Aproveitadas as ideias de recortar o chão pelos triângulos do relevo, de UV contínuo nas paredes, das regras de altura e da fundação. Implementação própria |
| streets-gl | a mesma | `roofs/HippedRoofBuilder.ts` | Não usado: basta telhado de quatro águas em planta simples |
| OSM2World | `8a1c17e6a25f`, MIT | `RoadModule.java`, `BuildingDefaults.java` | Consultados para larguras de faixa e alturas padrão |
| OSM2World | a mesma | `BridgeTunnelEleCalculator.java` | Não usado: o relevo daqui não mostra os cortes sob os viadutos |
| osm2streets | `fc119c47dac5`, Apache-2.0 | `geometry/mod.rs`, `pretrimmed.rs` | Não usado: os cruzamentos saem da união das pistas |
| building-generator | `c6e662360dbd`, MIT | `house_opening_layout.gd` | Aproveitada a ideia de ajustar as colunas de janelas ao comprimento da parede. Implementação própria |
| streets-gl | a mesma | `getFacadeParamsFromTags.ts` | Aproveitada a ideia de família de material e cor saindo das etiquetas do mapa |
| OSM2World | a mesma | `TreeModule.java` | Consultado em 23/12 para a altura das árvores de mata e o quanto variam. A distribuição daqui segue os caminhos, que ele não considera |
| ProtonScatter | `7198cc00078e`, MIT | `create_inside_poisson.gd` | Não usado: a grade com sorteio e distância mínima, que já existia, dá o mesmo resultado e repete sempre igual |
| ez-tree | `dcf309bd86bd`, MIT | `tree.js` | Aproveitada a ideia de galho que abre para o lado e depois sobe para a luz, em `grove_meshes.gd`. Implementação própria |
| OSM2World | a mesma | `PowerModule.java` | Só localizado: os cabos partem de `art/lab/power_grid.gd`, do próprio projeto |

Para bar, banca, metrô e prédio famoso não há referência no catálogo. O desenho é próprio. A calçada parte de `art/lab/walk.gdshader`.
