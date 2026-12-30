# Interlagos

O Autódromo José Carlos Pace no lugar, no tamanho e na altura reais, feito para rodar na cidade e para corrida. Começado em 27/12/2026. Coordenadas do mundo em metros, como em [mapa.md](mapa.md).

O pedido do dono é fidelidade máxima: boxes, arquibancadas, sinalização e tudo o que está em volta. As corridas entram depois que o mapa acabar.

## Medidas

| O quê | Valor | De onde |
|---|---|---|
| Volta | 4.296 m na linha do meio (a oficial tem 4.309 m) | OpenStreetMap, corrigido pelas bordas pintadas vistas de cima |
| Desnível | 43 m, da freada do S do Senna ao fim da Descida do Lago | telemetria pública da Fórmula 1, 2025 e 2026, com 3 cm de diferença entre voltas |
| Largura | de 12 a 18 m, a maior na reta dos boxes | racetrack-database da TUM e foto aérea |
| Largada e chegada | a linha de largada fica 60 m à frente da de chegada | foto aérea |
| Grid | 22 vagas, uma a cada 8 m, com a pole à direita | foto aérea |
| Muros, prédios, lagos e mato | contornos reais | OpenStreetMap, pela Overture de 16/12/2026 |

A distância `s` começa perto da linha de largada e cresce no sentido da corrida, que é o anti-horário. `lat` é a distância para a direita da linha do meio.

## Como é feito

- **Dados:** [autodrome/data](../tools/osm-import/src/autodrome/data) tem a pista a cada 3 m, os boxes, a pintura e o terreno em volta. São texto e vão no Git.
- **Gerador:** [autodrome.rs](../tools/osm-import/src/autodrome.rs). O relevo da cidade é dobrado até as alturas da pista, com 1 cm de diferença no pior ponto, e tudo é apoiado nele.
- **Aparência:** [track_looks.gdshaderinc](../game/godot/world/track_looks.gdshaderinc) desenha a borracha na linha dos pilotos, e [venue.gdshader](../game/godot/world/venue.gdshader) faz concreto, metal, lona, alambrado, pneus e assentos.
- **Ver rápido:** `osm-import autodrome` faz só o autódromo, em uns 6 segundos, em `generated/world/autodrome`. A pista de corrida, [interlagos.tscn](../game/godot/tracks/interlagos.tscn), usa a área inteira, feita por `osm-import build --area interlagos` em uns 3 minutos.

## Pronto para corrida

O gerador escreve `race.json` ao lado do mapa. [interlagos_track.gd](../game/godot/tracks/interlagos_track.gd) lê esse arquivo e responde as mesmas perguntas de `circuit_builder.gd`, então a tela dividida e os rivais já sabem usar. Traz também:

- as 22 vagas do grid (`grid()`) e as paradas dos boxes (`pit_boxes()`);
- a pista dos boxes, com entrada e saída (`pit_points()`), e o limite de 60 km/h;
- a linha dos pilotos (`racing_points()`) e a dos rivais, um pouco mais longe da borda (`route_points()`);
- o fim de cada setor (`sectors()`) e o nome de cada curva (`place_name()`).

[interlagos.tscn](../game/godot/tracks/interlagos.tscn) é a pista fechada: sem trânsito nem gente, com hora e tempo à escolha. O teste [interlagos.gd](../game/godot/tests/interlagos.gd) confere o grid e o chão, e o piloto automático dá uma volta inteira.

## A cidade em volta

A área `interlagos` ([area.toml](../tools/osm-import/areas/interlagos/area.toml)) vai da divisa com a Marginal, em z = 7168, até o sul do autódromo: 216 blocos e uns 120 MB. São as pistas da Marginal dos dois lados do rio, a Linha 9 com fios e trilhos, a Av. das Nações Unidas, a Av. Interlagos, a Sen. Teotônio Vilela e os bairros em volta.

- **Pontos de partida:** Marginal na Granja Julieta, Av. Interlagos e Autódromo de Interlagos (na pole).
- **Entrada na pista:** pelo portão da praça da rua, em (−4634, 15480), e depois pelas vias internas até a reta dos boxes. O mesmo teste percorre esse caminho. Os outros portões ficam fechados, e o muro fecha o resto da volta.
- **Contornos de prédio que faltavam:** Google Open Buildings e Microsoft, pela Overture. As alturas são do Open Buildings 2.5D.
- **Longe da origem:** a vista de dentro do carro treme 0,1 pixel em 720p, medido na pista. Não dá para ver, então a origem fica onde está.
- **Divisa com a Marginal:** z = 7168, com as alturas casadas em `areas/seams/interlagos-marginal.txt`. O rio está em −97 m dos dois lados, então dá para vir da Berrini ao autódromo sem parar.

## Onde o jogo se afasta da realidade

- Anunciantes, equipes e nomes de setor da arquibancada são inventados. Curvas e retas usam o nome real.
- A inclinação de cada curva é estimada, porque nenhuma fonte aberta publica a medida. A altura de cada muro e telhado foi tirada de fotos.
- O fim dos setores 1 e 2 é aproximado.
- A estação Autódromo, da Linha 9, fica fora da área, 700 m a leste. As de Granja Julieta, João Dias e Santo Amaro existem, com plataforma e cobertura, sem trem.
- O muro de arrimo do Laranjinha tem a altura que a telemetria pede entre a curva e a entrada dos boxes, uns 7 m, e fica 3 m mais perto da pista que o real.
- Os contêineres atrás do S do Senna mudam de lugar o ano todo: a posição é a de uma foto de satélite, as cores são sorteadas.
- Um portão entre duas vias internas, perto da Junção, ficou de fora, porque nenhum carro conseguiria virar atrás dele.
- Os túneis de acesso por baixo da pista não existem.
- De noite só há luz nas vias internas e nas arquibancadas, como na vida real, onde não se corre à noite.

## Fontes

OpenStreetMap (ODbL), Overture Maps, Google Open Buildings (CC BY 4.0), Copernicus GLO-30, [TracingInsights](https://github.com/TracingInsights) (Apache-2.0) e [racetrack-database](https://github.com/TUMFTM/racetrack-database) (LGPL-3.0). Fotos aéreas e de rua serviram só para conferir. Nenhuma entra no jogo nem no repositório.
