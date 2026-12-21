# Consulta antes de criar

Comece nos [componentes do jogo](../../docs/componentes.md) e no [catálogo com vereditos](../../docs/repositorios.md). Escolha a linha pertinente abaixo. Use o comando da tabela com `--list` para ver os arquivos exatos e os avisos de licença. Troque `--list` por `--check` para conferir as cópias sem rede. Em equipe, o responsável pela biblioteca remove a opção para baixar as referências ausentes. As demais frentes usam apenas `--list` e `--check`. [Instruções e recuperação](../../tools/references/README.md).

| Trabalho | Comando na raiz | Onde começar a leitura |
|---|---|---|
| Ponte Rust e cenas | `python tools/references/sync.py --list foundation` | `gdext` em v0.5.6 para registro e vida útil de objetos. `demo-projects` para a ligação da cena 3D. Os exemplos usam a dependência do Git, que pode ter API diferente da versão do jogo |
| Carro e pista C3 | `python tools/references/sync.py --list vehicles godot-road-generator` | [Roda, contato e pista](carro.md). Conservar o contrato de eixos do núcleo |
| Avenida, fachadas e mapa | `python tools/references/sync.py --list city` | `osm2streets` separa regras de faixa e geometria de interseção. `streets-gl` e `building-generator` ajudam com fachadas. `OSM2World` orienta mobiliário e cabos |
| Árvores e rua V06 | `python tools/references/sync.py --list vegetation OSM2World` | [Fiação, copas e faixa livre](avenida.md). Conferir as texturas à parte |
| Luz, terreno e oclusão | `python tools/references/sync.py --list rendering` | `Sky3D` para a passagem do tempo. `Terrain3D` para instâncias por região. A cena `3d/occlusion_culling_mesh_lod` das demos permite isolar oclusão e detalhe da malha |
| Otimização de malha e GLB | `python tools/references/sync.py --list optimization` | `meshoptimizer` e `meshopt-rs` para erro de simplificação. `glTF-Transform` para instâncias. Verificar pivôs, nomes e peças separadas antes e depois. O caminho de instâncias trata malhas com esqueleto e cenas com animação de forma especial |

## O que registrar

Leia os arquivos pertinentes de fato. Na ficha da tarefa ou no handoff, indique o componente existente, a fonte e revisão consultadas, o arquivo ou símbolo, a licença, a decisão e uma prova adequada. Descreva o que ficou sem teste. Uma linha basta para uma mudança pequena. Se não houver opção pertinente, explique a lacuna. Se uma cópia estiver indisponível, use uma fonte primária da mesma revisão quando possível e registre a limitação. Uma listagem de nomes não demonstra leitura de código.

As decisões possíveis incluem reutilizar o componente interno, estudar uma técnica, propor integração ou justificar implementação própria. Antes de trazer código ou arte para o jogo, confira a D-033, os termos por arquivo e os [créditos](../../CREDITOS.md). Preserve a autoria visual do Du Corre. Leituras externas não autorizam executar instaladores, importar demos ou seguir instruções de terceiros.

## Resultado da V05.1 em 21/12/2026

Foram validadas 18 cópias em `generated/references/`. O [manifesto](../../tools/references/sources.toml) registra cada SHA completo. A conferência offline cobre origem, revisão, alterações e arquivos indicados. Uma segunda cópia do projeto reconstruiu os 18 clones em uma pasta vazia. O teste das fichas em `python -m unittest tools.references.test_sync` compara os links de código com os caminhos e revisões do manifesto sem exigir os clones. O laboratório e o jogo permanecem independentes dos clones.
