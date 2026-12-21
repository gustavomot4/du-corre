# Avenida · leitura da V05 e aplicação na V06

Consulta local de 21/12/2026. Caminhos relativos a `generated/references/`. [Revisões completas](../../tools/references/sources.toml). Todos os arquivos de código estudados nesta ficha têm licença MIT. Os [resultados da V06](../plano-visual.md#v06--mobiliário-e-vegetação) registram as provas feitas em 21/12.

## O que conservar da V05

A avenida já distribui 32 lotes em [district.gd](../../art/lab/district.gd), com `_build_plot` e `backdrop_window`. O último teste conferiu 718 vãos. A prioridade é preservar os usos de cada térreo e reduzir a repetição no fundo.

- Em [WallsBuilder.ts](https://github.com/StrandedKitty/streets-gl/blob/2412c8ea85ea221356f0fe103e7a412743224120/src/lib/tile-processing/tile3d/builders/WallsBuilder.ts), `getWalls` arredonda a quantidade de janelas da parede e ajusta o passo real. Aplicação possível em paredes longas sem cortar a última janela. Conservar a largura e a posição de portas de comércio.
- Em [house_lod_policy.gd](https://github.com/Oli4k/building-generator/blob/c6e662360dbd8d51fb1e62e0d9ce03190ee5fa79/addons/house_generator/house_lod_policy.gd), a cobertura pode permanecer no nível distante enquanto os vãos detalhados ficam perto. No arquivo vizinho `house_opening_layout.gd`, `shop_front` trata a loja em separado. Usar esse critério ao rever toldos, sacadas e silhuetas, com a mesma câmera nas vistas `townhouses` e `residential`, incluindo cinza. Manter a geometria própria e as dimensões paulistanas.

## V06.1 · Fechar os cabos nos apoios

Na V05, [lab.gd](../../art/lab/lab.gd) usa `power_line` para criar dez postes por lado. Cada um inicia seis cabos em direção a `pole_z(s, n+1)`, inclusive o último. A posição seguinte existe no cálculo, mas o poste correspondente não é criado. Em [PowerModule.java](https://github.com/tordanik/OSM2World/blob/8a1c17e6a25f5238ca532c9460f69401151b4fd7/core/src/main/java/org/osm2world/world/modules/PowerModule.java), o OSM2World usa pontos de ligação e soma uma curva de flecha à diferença de altura entre as pontas.

Gerar os isoladores primeiro e ligar pares de pontos reais. Conservar o desvio junto ao comércio em `district.gd:pole_z`. Para dez postes por lado e seis fios, esperar 2 × 9 × 6 = 108 vãos internos. Conferir as duas pontas de cada vão com tolerância proposta de 1 mm. Uma continuação fora da área visível precisa de apoio explícito. Isolar essa alteração na nova cena para conservar a base das comparações do Claude.

## V06.2 · Duas podas, seis canteiros

Na V05, `lab.gd:trees` usa seis copas de 18 mil instâncias de folha. A prova sem janela identifica cada copa pelo número exato de instâncias. Ao variar a densidade, identificar a copa por grupo ou marcador estável e manter as provas de seis copas e zero com `no-trees`.

- [Cosmo Tree Gen](https://github.com/FrogCosmonaut/cosmo_tree_gen/blob/33d6dc819ae79d5fff21d8b98407857cc2fc4d99/addons/cosmo_tree_gen/core/branch_gen.gd) deriva a semente do filho em `grow_branches`. Dar uma semente estável a cada canteiro. Alterar a poda de uma árvore e conferir que as outras cinco mantêm coordenadas. Verificar galhos contra fiação e faixa de veículos.
- [EZ-Tree](https://github.com/dgreenheck/ez-tree/blob/dcf309bd86bd521083d9c70f01f2de45fdc7c457/src/lib/tree.js) reaproveita a estrutura de galhos em `generateLODs`. Preservar a silhueta com menos folhas à distância. Inspecionar de baixo, sob poste e na troca de nível. Folhas maiores podem cobrir mais pixels e aumentar o custo.
- No [ProtonScatter](https://github.com/HungryProton/scatter/blob/7198cc00078ebde61307578137c3f35223c6e438/addons/proton_scatter/src/modifiers/create_inside_poisson.gd), `_is_valid` procura vizinhos próximos. Aplicar a ideia a placas e lixeiras depois de reservar canteiros, rampas, travessias, entrada do bar e box da borracharia. Testar repetibilidade e interseções das bases com essas áreas em [check_block.gd](../../art/lab/check_block.gd).

Em `65badf4`, [power_grid.gd](../../art/lab/power_grid.gd) liga os pontos da rede. [canopy.gd](../../art/lab/canopy.gd) guarda as árvores no grupo `v06_canopy`. [furniture.gd](../../art/lab/furniture.gd) mede os volumes no referencial de `frontage.gd` e verifica interseções antes da revisão visual. Para o abrigo e a lixeira, a leitura de `StreetFurnitureModule.java` do OSM2World orientou a separação das peças. A geometria e as dimensões são próprias.

Usar recortes próprios. As texturas de demonstração do ProtonScatter têm restrições de redistribuição. Cosmo Tree Gen relaciona créditos distintos para casca, folhas e shader. Nenhuma textura, malha ou extensão desses projetos foi incorporada. Medir custo na bancada apenas no marco combinado em D-041.
