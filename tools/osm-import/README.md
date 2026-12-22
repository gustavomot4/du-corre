# Importador do mapa (`osm-import`)

Transforma o OpenStreetMap e o relevo do Copernicus nos blocos de mapa do jogo, nas ruas para o trânsito (`streets.bin`) e nos caminhos de pedestre (`walks.bin`). Hoje cobre a Avenida Paulista e o entorno: 143 blocos de 256 m (x de −6 a 6, z de −5 a 5), com origem perto do MASP. O formato de saída é o de [`dc-world`](../../game/crates/dc-world/src/block.rs).

## Comandos

Na raiz do repositório. No Windows, use o PowerShell: o `link.exe` do Git Bash conflita com o do MSVC.

```sh
cargo build --release --manifest-path tools/osm-import/Cargo.toml
tools/osm-import/target/release/osm-import build            # escreve generated/world/paulista (uns 25 s)
tools/osm-import/target/release/osm-import build --check    # refaz na memória e compara byte a byte com o disco
tools/osm-import/target/release/osm-import verify           # relê a saída como o jogo faria e procura defeitos
tools/osm-import/target/release/osm-import preview --at 0,0 --size 400 --png generated/world/preview/masp.png
```

- `build` aceita `--osm ARQUIVO`, `--dem ARQUIVO` e `--out PASTA`. O programa usa metade dos núcleos, no máximo seis.
- `preview` desenha na CPU, sem janela nem GPU. `--kind top` mostra a planta, `height` mostra as alturas com curvas de nível e `eye` a vista de uma pessoa (`--yaw`, `--pitch`, `--up`). `--far` usa os blocos distantes.
- `verify` sai com erro quando encontra buraco no chão, borda que não casa entre blocos, parede na pista, objeto fora do lugar ou orçamento estourado. Também percorre todas as ruas e lista ondulações, rampas e viadutos baixos. Essas listas informam, não reprovam.

Testes e estilo, dentro de `tools/osm-import/`: `cargo test`, `cargo fmt --check` e `cargo clippy --all-targets -- -D warnings`. Os testes montam um bairro inventado de quatro blocos e não precisam dos dados reais.

## Entrada

Dois arquivos em `generated/world/raw/`, fora do Git. Eles são grandes: baixe uma vez e guarde. O mapa muda todo dia, então um extrato novo gera uma saída diferente. A saída atual vem do extrato de 22/12/2026, 02:44 UTC.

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
| `blocks/<x>_<z>.dcb` | bloco completo: malhas, colisores e objetos |
| `far/<x>_<z>.dcb` | bloco distante: chão e prédios simplificados, sem colisor, com os postes e semáforos do completo |

Eixos do Godot: X para leste, Y para cima, Z para sul, em metros. As posições de um bloco contam a partir do canto dele.

### Cores e UV

| Superfície | UV | Cor do vértice |
|---|---|---|
| Asfalto, paralelepípedo, calçada, lote, grama, água | (x, z) do mundo | branco |
| Faixas pintadas | (x, z) do mundo | a cor da tinta: branca (235, 235, 228) ou amarela (230, 170, 40) |
| Guia | metros ao longo da guia; altura sobre o asfalto | branco |
| Fachada comum | metros ao longo do contorno; altura sobre a calçada do lado da rua | r = semente, g = tipo, b = andares, a = 0 |
| Frente de loja | 200·K até 200·K + largura; altura sobre a calçada no meio daquela frente | igual, com a = largura em 1/16 m |
| Telhado | (x, z) do mundo | os mesmos dados da fachada, a = 0 |

Tipos de prédio (`g`): 0 casa, 1 comércio, 2 apartamentos, 3 escritório, 4 público, 5 galpão, 6 concreto pintado (a cor do mapa fica em `r`), 7 museu suspenso (`b` e `a` guardam a altura do pé e a do volume, em oitavos de metro).

**Lojas.** Cada frente é um quadro próprio, com 4 m de altura (menos se o prédio for mais baixo). A largura-alvo, sorteada por prédio, vai de 4,2 a 7,5 m. A parede é dividida em partes iguais, então a largura real varia mais, até uns 11 m. K conta as frentes do prédio, então `floor(u / 200)` serve de semente e `u − 200·K` é a posição dentro da frente. O quadro desce até a fundação: abaixo de `v = 0` ele está enterrado. Onde a ladeira cobriria mais de 1,5 m da frente, a parede fica comum.

### Objetos

A posição é a base do objeto. Com `yaw` 0, a frente é −Z.

- **Poste de luz**: na calçada, a 0,5 m da guia, com a frente para a pista. Um a cada 32 m, alternando os lados. Pistas com 10,5 m ou mais têm postes dos dois lados. Nos viadutos, fica na faixa lateral.
- **Semáforo**: na calçada direita, junto à linha de retenção, de frente para quem chega. Vias de mão única com 9 m ou mais têm um de cada lado.
- **Árvore**: as mapeadas, mais as sorteadas em calçadas largas, canteiros, praças e parques. Escala de 0,8 a 1,4 e pelo menos 1,2 m da guia.
- **Poste de fiação e ponto de ônibus**: na calçada.
- **Objetos leves**: lixeira, sacos de lixo, placa, orelhão e cone, longe de esquina, faixa de pedestre e dos outros objetos. Cada tipo tem um hábito em `HABITS` (`props.rs`), com a distância da guia, o espaçamento e a chance em rua movimentada ou calma. São sorteados, não vêm do mapa. No recorte atual são uns 7.300.

Quem segura o carro e quem voa está em `PropKind::posts` e `PropKind::loose`, na `dc-world`. O formato do bloco está na versão 3: um mapa de versão anterior precisa ser gerado de novo.

## Como funciona

1. **Relevo** (`dem`, `field`). O Copernicus GLO-30 é um modelo de superfície: no centro ele acompanha os telhados. O programa estima quanto os prédios mapeados levantam cada pixel, desconta e ajusta uma superfície rígida por baixo.
2. **Ruas** (`streets`, `terrain`). As vias viram um grafo com largura e mão. Uma única função de altura, em malha de 4 m, vale para tudo o que toca o chão. Ela é ajustada para a pista ficar plana na transversal e suave no comprimento.
3. **Viadutos** (`decks`, `trench`). O tabuleiro é uma superfície própria, apoiada no chão nas duas pontas, com 5,4 m de vão livre desejado. Onde o relevo não mostra o corte da avenida de baixo, o programa rebaixa a rua.
4. **Divisão do chão** (`poly`, `ground`). Pista, calçada, lote e verde são recortados sem sobra nem sobreposição e fatiados nos triângulos da malha de altura. Por isso não há fresta entre superfícies nem entre blocos.
5. **Prédios, pintura e objetos** (`buildings`, `markings`, `props`), depois os blocos distantes (`far`) e o grafo (`graph`).

A mesma entrada sempre dá os mesmos bytes: os sorteios vêm do identificador do OSM e as contas de polígono usam números inteiros.

## Limites

- **O relevo é aproximado.** O dado tem 30 m por pixel. Cortes, muros de arrimo e escadarias não aparecem. As ruas sob viadutos foram rebaixadas por cálculo, não por medição.
- **Túneis não existem.** A rua termina no emboque.
- **Dois viadutos curtos demais viraram cruzamentos em nível**: o Okuhara Koei e uma das pistas da Bernardino de Campos sobre a 23 de Maio.
- **Trechos ásperos** perto dos viadutos da região da 23 de Maio, da Treze de Maio e da Martinho Prado. O `verify` lista os piores.
- **Alturas estimadas** em 446 prédios sem altura nem número de andares. O tipo do prédio e as lojas também são deduzidos quando o mapa não informa.
- **A borda do mapa é aberta**: nada impede o carro de sair.
- Prédios que invadiam a pista foram recortados (551) ou descartados (6).
- Cada prédio pertence inteiro ao bloco do centro dele e pode passar da borda.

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
| building-generator | `c6e662360dbd`, MIT | geral | Não usado: a fachada é desenhada no shader do jogo |
