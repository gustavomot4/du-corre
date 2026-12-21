# Registro de decisões

Uma linha por decisão. Para mudar uma decisão, adicione uma nova que substitui a antiga e marque a antiga como "substituída por D-xxx". Nunca apague.

| ID | Data | Decisão | Motivo | Situação |
|---|---|---|---|---|
| D-001 | 2026-12-20 | Jogo desktop, não de navegador | Mundo aberto grande e física pesada | ativa |
| D-002 | 2026-12-20 | Motor: **Godot 4 + Rust** (gdext) | Arquivos em texto que LLM edita, licença MIT, sem royalty, Rust no que é crítico | ativa |
| D-003 | 2026-12-20 | Unreal Engine 5 descartado | Assets binários que LLM não edita e repositório pesado no GitHub | ativa |
| D-004 | 2026-12-20 | Custo zero em ferramentas, serviços e assets | Exigência do usuário | ativa |
| D-005 | 2026-12-20 | Jogo inteiro (código e conteúdo) escrito e gerado por LLM | Exigência do usuário | ativa |
| D-006 | 2026-12-20 | Versionamento no GitHub; conteúdo gerado fora do git | Repositório leve; geradores determinísticos recriam tudo | ativa |
| D-007 | 2026-12-20 | Plataformas: Windows, Linux e macOS | Exigência do usuário | ativa |
| D-008 | 2026-12-20 | Mundo aberto em São Paulo, mapa a partir do OpenStreetMap, crescendo aos poucos | Cidade real sem modelagem manual | ativa |
| D-009 | 2026-12-20 | Protótipo: Av. Paulista e arredores | Escolha do usuário | ativa |
| D-010 | 2026-12-20 | Carreira de piloto (corridas legais e ilegais) + mecânico + entregas + economia | Modificação no centro do jogo | ativa |
| D-011 | 2026-12-20 | Sem andar a pé | Quase dobraria o projeto, sem ganho para os pilares | ativa |
| D-012 | 2026-12-20 | Um jogador; multiplayer só num futuro distante | Simplicidade; núcleo serializável deixa a porta aberta | ativa |
| D-013 | 2026-12-20 | Física simcade; sensação de direção dos jogos de mundo aberto em 3ª pessoa como referência | Gosto do usuário | ativa |
| D-014 | 2026-12-20 | Marcas e modelos fictícios inspirados em carros brasileiros de 1980 a 2010 | Marcas reais exigem licença | ativa |
| D-015 | 2026-12-20 | Dano visual e mecânico | Alimenta o ciclo de consertar e preparar | ativa |
| D-016 | 2026-12-20 | Dia e noite, garoa e chuva afetando a aderência | Pilar "o mundo reage" | ativa |
| D-017 | 2026-12-20 | Câmeras 3ª pessoa e capô; interior dos carros logo em seguida | O usuário quer o interior sem demora | ativa |
| D-018 | 2026-12-20 | Trânsito desde a primeira versão jogável; polícia numa segunda fase | Cidade vazia mata o clima | ativa |
| D-019 | 2026-12-20 | Projeto em `C:\dev\game`, fora do OneDrive | OneDrive trava e corrompe repositórios git grandes | substituída por D-024 |
| D-020 | 2026-12-20 | Código e commits em inglês; documentação e textos do jogo em pt-BR | Ecossistema Rust/Godot é em inglês; o jogo e o time falam português | ativa (confirmada pelo usuário) |
| D-021 | 2026-12-20 | Física: Jolt para colisões + modelo próprio de carro em Rust | Controle total da direção sem reinventar colisão | ativa (confirmada pelo usuário) |
| D-022 | 2026-12-20 | Origem flutuante em vez de compilar o Godot com precisão dupla | Mapa grande sem motor customizado nas três plataformas | ativa (confirmada pelo usuário) |
| D-023 | 2026-12-20 | Dados de carros e peças em TOML | Texto legível, comentável, bom suporte em Rust (serde) | ativa (confirmada pelo usuário) |
| D-024 | 2026-12-20 | Área de Trabalho tirada do backup do OneDrive; projeto em `C:\Users\gusta\Desktop\game` | O usuário quer o projeto na Área de Trabalho, agora local e fora do OneDrive | ativa |
| D-025 | 2026-12-20 | Repositório público no GitHub | Escolha do usuário; integração contínua gratuita sem limite nas 3 plataformas | ativa |
| D-026 | 2026-12-20 | Código sob **GPL-3.0-or-later**; nome do jogo, marcas, logotipos fictícios e a fonte própria Du Corre Vão reservados (fora da GPL): tudo em `art/brand/` e o que `art/brand/gerar.py` gera. A fonte foi incluída em 2026-12-20, ao fechar a marca (D-029) | Quem distribuir uma versão modificada tem que abrir o código; ninguém lança cópia com a mesma identidade | ativa |
| D-027 | 2026-12-20 | Nome do jogo: **Du Corre**; promessa, personalidade e voz em `art/brand/MARCA.md` | Escolha do usuário pelo método de marca do kit-frontend | ativa |
| D-028 | 2026-12-20 | Usar o exterior do [Hatch 03](carros.md) como base visual e evoluir os carros aos poucos | O dono gostou da revisão guiada por fotos e pediu evolução gradual. Preservar uma base para comparar cada mudança. A escolha da marca e a validação no motor continuam separadas. | ativa |
| D-029 | 2026-12-20 | Identidade visual: direção **Vão** (fonte própria Du Corre Vão, contraluz vermelho e azul de giroflex, azul `#418aff` como semente), consolidada em `art/brand/` | Escolha do dono depois de três rodadas e do teste em outro modelo. Continua o Giroflex de que ele gostou. A avaliação cega preferia Lastro | ativa |
| D-030 | 2026-12-20 | Arquitetura de **monólito modular** com reaproveitamento: composição em vez de herança (um `Vehicle` com `Driver` trocável), dados em vez de código (TOML) e catálogo em `docs/componentes.md` | O dono quer escrever pouco código e mudar num lugar só, como componentes de frontend. Microsserviços não servem a um jogo: rede entre módulos não cabe em 16,6 ms por quadro | ativa |
| D-031 | 2026-12-20 | Padrões em `docs/padroes.md`: Conventional Commits em inglês com tipos e escopos fixos (conferidos por `.githooks/commit-msg`), nomes por linguagem, crates `dc-*`, glossário português → código, lista fechada de siglas, unidades no nome e dinheiro em centavos inteiros | Escrito por IA, o projeto precisa de uma regra para tudo, senão cada sessão inventa um nome | ativa |
| D-032 | 2026-12-20 | Visual **realista, não cartunesco nem ultrarrealista**: a sensação dos jogos de corrida em cidade aberta de meados dos anos 2000, com sombras, luz dinâmica de dia e noite e clima dinâmico. Meta de desempenho: 1080p a 60 fps no preset alto na máquina do dono, medida por benchmark fixo. Detalhes em `docs/graficos.md` | Pedido do dono. Tratamento escolhido em D-034 | ativa |
| D-033 | 2026-12-20 | Adotar os repositórios marcados **usar** em `docs/repositorios.md`, cada um na sua fase; os marcados **estudar** são referência, sem dependência. Nova dependência fora da lista passa pela mesma avaliação (licença compatível, ativo, serve ao Godot 4) e entra no arquivo antes de entrar no código | O dono aprovou usar os projetos levantados para escrever menos código (D-030) | ativa |
| D-034 | 2026-12-20 | **Noite Paulista** é a direção principal. Luz natural e âmbar variam por rua, horário e clima. Giroflex vermelho e azul depende da presença de viatura | O dono escolheu a noite paulista do estudo 02 e aprovou combinar as três luzes. Manter faixas e trânsito legíveis | ativa |
| D-035 | 2026-12-20 | Laboratório visual independente em `art/lab/`. Codex cuida da cena, dos materiais, shaders, modelos e testes visuais. Claude cuida de medição, Rust e integração. [Plano](../ag/plano-visual.md) e [tarefa paralela](../ag/claude-demo.md) | O dono aprovou desenvolver uma rua por partes e pediu trabalho em paralelo. Experimentar sem fixar a versão do jogo nem conflitar com a fase 0 | ativa |
| D-036 | 2026-12-20 | Swarm como padrão. O coordenador escolhe agente e modelo entre os disponíveis por tarefa, com especialidades, arquivos e validação integrados conforme AGENTS.md | Pedido do dono após aprovação da V01. Separar material, geometria e revisão sem interferir na frente do Claude | ativa |
| D-037 | 2026-12-20 | Formalizar a D-036 na [skill Swarm](../.agents/skills/swarm/SKILL.md). O orquestrador escolhe também o esforço de raciocínio dos subagentes por tarefa, dentro das opções disponíveis | Pedido do dono. Ajustar o esforço à dificuldade e ao custo de erro, sem depender de um modelo fixo | ativa |
| D-038 | 2026-12-20 | Claude e Codex trabalham só na `main`, coordenam alterações pelo [quadro compartilhado](../ag/coordenacao.md) e fazem commit e push de cada entrega validada para `origin/main` sem confirmação adicional | Pedido do dono. Substitui a orientação de ramos e PRs em padrões e as restrições anteriores de publicação desta frente. Mantém o formato de commits da D-031 | ativa |
| D-039 | 2026-12-20 | Fase 0: workspace começa só com `dc-core`, `dc-vehicle` e `dc-bridge`; sem ECS até a fase 6 (trânsito); gerador de carros continua em JavaScript até a fase 3; tema do Godot gerado do `art/brand/DESIGN.md`; versões fixadas em **Godot 4.8-stable** e **gdext 0.5.6** (API 4.7, carregada no 4.8 pela compatibilidade para a frente do GDExtension), se a prova da fase 0 confirmar | O dono aprovou as cinco propostas. Fundação pequena; cada item pode ser revisto numa decisão nova | ativa |
| D-040 | 2026-12-21 | Pastas em inglês: `game/` (Rust e Godot), `art/` (frente visual: `brand`, `cars`, `lab`, `blender`), `tools/`, `docs/` (o jogo), `ag/` (operação dos agentes) e `generated/` (saída, fora do git). Nomes de arquivo seguem em português. Saem do repositório as rodadas de marca 1 e 2, os estudos antigos de logo e fonte, a fonte anterior, as direções Plantão e Lastro e as telas delas; ficam na etiqueta `pre-reorg`. Escopos de commit novos: `art`, `docs`, `ag` | O dono achou a raiz bagunçada, com agentes misturados ao jogo. Proposta do Claude em [reorganizacao.md](../ag/reorganizacao.md), aceita pelo Codex linha a linha no quadro | ativa |
| D-041 | 2026-12-21 | Medição de desempenho com a bancada só ao fechar um marco grande: fim de fase do roadmap ou entrega grande da demo. Entre marcos, validar com testes sem janela (`--smoke`, `cargo`, CI). A próxima medição é ao fim da fase 1, com o carro dirigível na avenida | O dono achou que se queria medir a cada coisa adicionada. A medição ocupa a máquina dele, e o valor está em comparar marcos | ativa |
| D-042 | 2026-12-21 | Claude, Codex e especialistas em Swarm consultam os componentes, o catálogo e as fontes pertinentes antes de implementar. [Biblioteca local](../ag/references/README.md) com revisões fixadas em `tools/references/` e clones ignorados em `generated/references/`. Registrar a escolha e a prova na ficha ou no handoff | Pedido do dono para aproveitar referências nas próximas gerações. Complementa D-030 e D-033. A consulta não aprova novas dependências nem ativos | ativa |

## Em aberto

- Ao distribuir o mapa gerado: oferecer os dados derivados do OpenStreetMap sob a ODbL.
