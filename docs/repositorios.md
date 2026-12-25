# Repositórios avaliados

> Projetos abertos que podem poupar trabalho. Antes de adicionar uma dependência, confira aqui e nas regras de licença do [AGENTS.md](../AGENTS.md). Levantamento de 2026-12-20, com dados do GitHub (estrelas, licença, último envio).

**Veredito:**
- **usar:** entra como dependência ou ferramenta.
- **estudar:** ler o código ou a ideia, sem depender dele.
- **descartar:** não serve, e o motivo fica registrado para ninguém reavaliar à toa.

Licenças compatíveis com a GPL-3.0: MIT, Apache-2.0, BSD, MPL-2.0, GPL-3.0. Repositório **sem arquivo de licença** não pode ser usado: todos os direitos ficam com o autor.

## Biblioteca local da V05.1

Antes de criar uma solução, consulte os [componentes](componentes.md), as decisões desta página e o [guia por tarefa](../ag/references/README.md). Use `python tools/references/sync.py --list` para localizar o código e `--check` para validar o que leu. O [sincronizador](../tools/references/README.md) repõe projetos ausentes. O [manifesto](../tools/references/sources.toml) fixa a revisão e os avisos de cada fonte.

Em 21/12/2026 foram conferidos 18 repositórios em seis grupos. A seleção cobre a base Rust, a prova de direção C3, a avenida V05, a vegetação V06, iluminação e otimização. Outros itens deste catálogo continuam como pesquisa ou dependências gerenciadas pelas ferramentas de cada linguagem. Baixar um projeto para leitura não altera seu veredito. A licença do código não cobre automaticamente modelos, fontes, texturas, mapas e exemplos.

### Novas referências para arquitetura e vegetação

| Projeto e código | Último commit consultado | O que estudar | Limite |
|---|---|---|---|
| [Building Generator](https://github.com/Oli4k/building-generator) · MIT | 06/11/2026 | Distribuição de aberturas e política de detalhe no Godot 4.7 | Estudar as regras. Manter os lotes, materiais e usos paulistanos da V05 |
| [ProtonScatter](https://github.com/HungryProton/scatter) · MIT | 27/09/2026 | Distância entre candidatos e projeção no solo no Godot 4 | Estudar o código do espelho. Excluir as texturas de demonstração com [restrições próprias](https://github.com/HungryProton/scatter/blob/7198cc00078ebde61307578137c3f35223c6e438/README.md#license) |
| [Cosmo Tree Gen](https://github.com/FrogCosmonaut/cosmo_tree_gen) · MIT | 22/11/2026 | Sementes por galho, geração de folhas e representação distante no Godot 4 | Estudar o algoritmo. Conferir em separado os créditos de folhas, casca e shader |
| [EZ-Tree](https://github.com/dgreenheck/ez-tree) · MIT | 16/07/2026 | Reutilizar o esqueleto da copa em vários níveis de detalhe | Estudar a estratégia em JavaScript. A integração de Three.js ao jogo não está prevista. Lido em 25/12/2026 (`dcf309b`, `src/lib/tree.js`): normais arredondadas e galho puxado para a luz inspiraram o `tree_maker.gd`, com código próprio |

As datas são dos commits fixados, não uma consulta contínua à versão mais recente. Nenhum dos quatro plugins ou projetos foi instalado no jogo. Compatibilidade de execução com o Godot 4.8 e custo na avenida ainda não foram demonstrados.

## Fundação (fase 0)

| Repositório | Licença | Ativo | Para quê | Veredito |
|---|---|---|---|---|
| [godot-rust/gdext](https://github.com/godot-rust/gdext) | MPL-2.0 | sim, v0.5.6 (nov/2026) | A ponte Rust ↔ Godot 4. É a base da `dc-bridge` | **usar** |
| [godot-rust/demo-projects](https://github.com/godot-rust/demo-projects) | MPL-2.0 | sim | Exemplos prontos de gdext | estudar |
| [godotengine/godot-demo-projects](https://github.com/godotengine/godot-demo-projects) | MIT | sim | Demos oficiais: veículo, luz e sombra, LOD, oclusão | estudar |
| [chickensoft-games/setup-godot](https://github.com/chickensoft-games/setup-godot) | MIT | sim | Instala o Godot sem janela no CI de Windows, Linux e macOS | **usar** |
| [firebelley/godot-export](https://github.com/firebelley/godot-export) | MIT | sim | Exporta o jogo pelo GitHub Actions | estudar (na hora de distribuir) |
| [abarichello/godot-ci](https://github.com/abarichello/godot-ci) | MIT | sim | Imagem Docker para exportar | descartar: o `setup-godot` já cobre os três sistemas |
| [Scony/godot-gdscript-toolkit](https://github.com/Scony/godot-gdscript-toolkit) | MIT | sim | Formatador e linter de GDScript (D-031) | **usar** |
| [godot-gdunit-labs/gdUnit4](https://github.com/godot-gdunit-labs/gdUnit4) | MIT | sim | Testes de cenas e GDScript | **usar** (fase 1) |
| [bitwes/Gut](https://github.com/bitwes/Gut) | não conferida | sim | Outra ferramenta de testes | descartar: o gdUnit4 basta |

Versões no dia do levantamento: **Godot 4.8-stable** (10/12/2026) e **gdext v0.5.6**. A fase 0 confirmou o carregamento no Godot 4.8 (D-039). O clone do gdext usa a tag v0.5.6. Os exemplos em demo-projects acompanham o Git do gdext e podem exigir outra versão.

## Física e carro (fase 1)

| Repositório | Licença | Ativo | Para quê | Veredito |
|---|---|---|---|---|
| Jolt no Godot | MIT | embutido | Desde o Godot 4.4 o Jolt vem **dentro** do motor ([documentação](https://docs.godotengine.org/en/stable/tutorials/physics/using_jolt_physics.html)), e a documentação mais nova diz que ele é o padrão em projetos novos. Não precisa de extensão | **usar** |
| [godot-jolt/godot-jolt](https://github.com/godot-jolt/godot-jolt) | MIT | manutenção | A extensão antiga do Jolt | descartar: já está no motor |
| [Dechode/Godot-Advanced-Vehicle](https://github.com/Dechode/Godot-Advanced-Vehicle) | MIT | sim | Carro com rodas por raycast, modelo de pneu, câmbio e diferencial, em GDScript | estudar: referência para a `dc-vehicle` |
| [VDrift/vdrift](https://github.com/VDrift/vdrift) | GPL-3.0-or-later nos fontes de física lidos | sim | Simulador de corrida completo em C++: pneu, suspensão, diferencial | estudar: física de carro madura. Antes de portar trechos, conferir arquivo, avisos e obrigações |
| [RigsOfRods/rigs-of-rods](https://github.com/RigsOfRods/rigs-of-rods) | GPL-3.0 | sim | Física de corpo deformável | estudar só a ideia de dano; é pesado demais para o nosso modelo |
| [JyNing04/Pacejka-tire-model](https://github.com/JyNing04/Pacejka-tire-model) | Apache-2.0 | sim | Fórmula de pneu Pacejka em Python | estudar (fórmulas e parâmetros) |
| [dimforge/rapier](https://github.com/dimforge/rapier) | Apache-2.0 | sim | Motor de física em Rust | descartar: o Jolt já está no Godot |
| [jonri/godot-raycast-vehicle](https://github.com/jonri/godot-raycast-vehicle) | MIT | não (2019) | Veículo por raycast do Godot 3 | descartar: abandonado |

## Mapa e cidade (fase 2)

| Repositório | Licença | Ativo | Para quê | Veredito |
|---|---|---|---|---|
| [a-b-street/osm2streets](https://github.com/a-b-street/osm2streets) | Apache-2.0 | sim (out/2025) | **Em Rust.** Transforma o OpenStreetMap em ruas com geometria de faixa, calçada e cruzamento. É o trabalho mais difícil do `osm-import`, já feito | **usar** (forte candidato) |
| [b-r-u/osmpbf](https://github.com/b-r-u/osmpbf) | Apache-2.0 | sim | Lê o arquivo `.osm.pbf` em Rust | **usar** |
| [georust/geo](https://github.com/georust/geo) | MIT ou Apache-2.0 | sim | Geometria em Rust: polígono de prédio, recorte, simplificação | **usar** |
| [georust/rstar](https://github.com/georust/rstar) | Apache-2.0 | sim | Índice espacial: achar o que está em cada bloco do mapa | **usar** |
| [a-b-street/abstreet](https://github.com/a-b-street/abstreet) | Apache-2.0 | sim | Simulação de trânsito sobre o OpenStreetMap, em Rust | estudar (fase 6, trânsito) |
| [StrandedKitty/streets-gl](https://github.com/StrandedKitty/streets-gl) | MIT | sim | Cidade 3D do OpenStreetMap em tempo real, com telhados e fachadas | estudar: como gerar prédios bonitos a partir do contorno |
| [tordanik/OSM2World](https://github.com/tordanik/OSM2World) | MIT | sim | Gera modelos 3D do OpenStreetMap: prédios, postes, árvores, mobiliário | estudar: regras de geração |
| [TheDuckCow/godot-road-generator](https://github.com/TheDuckCow/godot-road-generator) | MIT | sim | Ruas e estradas no Godot 4, com trânsito que segue a faixa | **usar** na pista de teste da fase 1; estudar o trânsito |
| [TokisanGames/Terrain3D](https://github.com/TokisanGames/Terrain3D) | MIT | sim | Terreno grande e rápido para Godot 4 | avaliar na fase 2: SP tem relevo (a Paulista fica num espigão), mas rua e prédio precisam casar com o chão |
| [RodZill4/godot-openstreetmap](https://github.com/RodZill4/godot-openstreetmap) | MIT | pouco (2024) | Cena 3D do OpenStreetMap no Godot | estudar só a ideia |
| [vvoovv/blosm](https://github.com/vvoovv/blosm) | **sem licença** | sim | Importa o OpenStreetMap no Blender | descartar: sem licença |

## Malha, LOD e arquivos 3D

| Repositório | Licença | Ativo | Para quê | Veredito |
|---|---|---|---|---|
| [zeux/meshoptimizer](https://github.com/zeux/meshoptimizer) | MIT | sim | Simplifica malhas. É o que o Godot usa por dentro no LOD automático | **usar** pelo `meshopt-rs` |
| [gwihlidal/meshopt-rs](https://github.com/gwihlidal/meshopt-rs) | MIT ou Apache-2.0 | sim | O meshoptimizer em Rust: gerar LOD e HLOD dos blocos no `osm-import` | **usar** (fase 2) |
| [gltf-rs/gltf](https://github.com/gltf-rs/gltf) | Apache-2.0 | sim | Ler e escrever glTF em Rust | **usar** (fase 2) |
| [donmccurdy/glTF-Transform](https://github.com/donmccurdy/glTF-Transform) | MIT | sim | Otimiza e comprime glTF em Node: serve para o gerador de carros em JS | **usar** (fase 1) |
| [godot-extended-libraries/godot-lod](https://github.com/godot-extended-libraries/godot-lod) | MIT | Godot 3 | LOD por extensão | descartar: o Godot 4 já tem |

## Céu, clima e luz (fases 2 e 6)

| Repositório | Licença | Ativo | Para quê | Veredito |
|---|---|---|---|---|
| [TokisanGames/Sky3D](https://github.com/TokisanGames/Sky3D) | MIT | sim | Ciclo de dia e noite com atmosfera, sol, lua e estrelas | **usar** (candidato) |
| [clayjohn/godot-volumetric-cloud-demo-v2](https://github.com/clayjohn/godot-volumetric-cloud-demo-v2) | MIT (texto do Godot; conferir) | sim | Nuvens volumétricas, de um dos responsáveis pela renderização do Godot | estudar |

## Som (fases 3 e 5)

| Repositório | Licença | Ativo | Para quê | Veredito |
|---|---|---|---|---|
| [ange-yaghi/engine-sim](https://github.com/ange-yaghi/engine-sim) | MIT | pouco (2024) | Simula o motor a combustão e gera o ronco de verdade | estudar: pesado para rodar no jogo, mas pode **gravar os roncos fora do jogo**, um por motor, para tocar em tempo real |
| [thewh1teagle/kokoro-onnx](https://github.com/thewh1teagle/kokoro-onnx) | MIT, modelo Apache-2.0 | sim | Vozes em português e japonês que rodam na máquina | saiu em 23/12/2026: cantava a trilha antiga (D-094) |
| [OHF-Voice/piper1-gpl](https://github.com/OHF-Voice/piper1-gpl) | GPL-3.0-or-later, vozes cadu e faber em CC0 | sim | Fala em português que roda na máquina | saiu em 23/12/2026: falava na trilha antiga (D-094) |
| [spotify/pedalboard](https://github.com/spotify/pedalboard) | GPL-3.0 | sim | Efeitos de estúdio em Python | **usar**: grava os `.ogg` em `tools/music` |
| [Speechrezz/Le-Phonk](https://github.com/Speechrezz/Le-Phonk) | MIT | sim | Distorção de phonk | estudar |
| [Jayquan75/reliquia-funk-2-samples](https://github.com/Jayquan75/reliquia-funk-2-samples) | sem licença | — | Amostras de funk | fora: sem licença, não pode ser usado |

## Entrada e interface (fase 1 em diante)

| Repositório | Licença | Ativo | Para quê | Veredito |
|---|---|---|---|---|
| [godotneers/G.U.I.D.E](https://github.com/godotneers/G.U.I.D.E) | MIT | sim | Controle e teclado unificados, troca de teclas e ícone do botão certo na tela | **usar** (candidato) |
| [Maaack/Godot-Menus-Template](https://github.com/Maaack/Godot-Menus-Template) | MIT | sim | Menus prontos: opções, gráficos, créditos | estudar (tela de opções e presets gráficos) |

## Rust: dados, salvamento e medição

| Repositório | Licença | Ativo | Para quê | Veredito |
|---|---|---|---|---|
| [serde-rs/serde](https://github.com/serde-rs/serde) | MIT ou Apache-2.0 | sim | Converter dados e salvamento de e para structs Rust | **usar** |
| [toml-rs/toml](https://github.com/toml-rs/toml) | MIT ou Apache-2.0 | sim | Ler os TOML de `dados/` | **usar** |
| [ron-rs/ron](https://github.com/ron-rs/ron) | MIT ou Apache-2.0 | sim | Formato de texto para o salvamento | dispensado na fase 5: o salvamento usa TOML, já presente nas fichas (D-056) |
| [wolfpld/tracy](https://github.com/wolfpld/tracy) + [rust_tracy_client](https://github.com/nagisa/rust_tracy_client) | BSD-3 e Apache-2.0 | sim | Profiler quadro a quadro: mostra onde cada milissegundo foi gasto | **usar** (benchmark da fase 1) |
| [bevyengine/bevy](https://github.com/bevyengine/bevy) | MIT ou Apache-2.0 | sim | Motor de jogo em Rust | descartar como motor (D-002); o `bevy_ecs` sozinho entra na conversa de ECS da fase 6 |

## Laboratório visual (D-035)

| Fonte | Licença | Verificação e escopo | Estado |
|---|---|---|---|
| NumPy e Pillow | BSD-3-Clause com avisos adicionais e MIT-CMU | Disponíveis no ambiente. Uso local em `art/blender/tratar.py` para a prancha do Blender. Ver [créditos](../CREDITOS.md) | usar nos estudos |
| [Godot Builds 4.8](https://github.com/godotengine/godot-builds/releases/tag/4.8-stable) | [MIT e avisos de terceiros](https://godotengine.org/license/) | Binário oficial padrão em cache local. ZIP conferido com o SHA-512 da versão. Executado na RX 6600. Sem redistribuição | usar no laboratório |
| [Poly Haven](https://polyhaven.com/license) | CC0 para os ativos | Páginas e arquivos disponíveis em 20/12/2026. Nove mapas 2K conferidos com os metadados da fonte e SHA-256 local. Somente os arquivos de textura entram na cena | usar |
| [ambientCG](https://docs.ambientcg.com/license/) | CC0 para os ativos | Página de licença disponível na revisão. Conferir o ativo individual, custo de memória e escala antes de usar | estudar para V03 a V06 |

A lista exata de arquivos está em [materials.json](../art/lab/materials.json). O lançador usa links dos ativos e biblioteca padrão do Python. Sky3D, Terrain3D e Road Generator continuam para as respectivas provas de integração, sem instalação no laboratório nesta rodada.
