# Roteador do cérebro

Leia só o que a tarefa pede. Comece sempre pelo [handoff.md](handoff.md).

| Se a tarefa é... | Leia |
|---|---|
| Coordenar Claude e Codex, reservar GPU e publicar na main | [Recados](coordenacao.md) e [integração](../docs/padroes.md#integração-direta-na-main-d-038) |
| Orquestrar agentes e escolher modelos e esforço | [Skill Swarm](../.agents/skills/swarm/SKILL.md) e D-037 |
| Evoluir a demo, medir ou dividir o trabalho | [Plano visual](plano-visual.md), [Claude](claude-demo.md) e [execução](../art/lab/README.md) |
| Retomar o trabalho, saber o que fazer agora | [handoff.md](handoff.md) |
| Entender o que é o jogo, o que o jogador faz, o tom | [visao.md](../docs/visao.md) |
| História da carreira, personagens e cenas (proposta em conversa) | [historia.md](../docs/historia.md) |
| Escrever ou mudar código, criar crate, decidir onde algo mora | [arquitetura.md](../docs/arquitetura.md) |
| Saber se algo já foi decidido, ou registrar decisão nova | [decisoes.md](../docs/decisoes.md) |
| Escolher a próxima fase ou ver o tamanho do trabalho | [roadmap.md](../docs/roadmap.md) |
| Criar ou revisar um carro, comparar versões e preparar o modelo para o jogo | [carros.md](../docs/carros.md) e [D-028](../docs/decisoes.md) |
| Fazer um dos vinte carros novos (ficha, nomes e aceite) | [carros-novos.md](carros-novos.md) |
| Nome, marca, voz dos textos, tom dos menus | [MARCA.md](../art/brand/MARCA.md) (feita com o kit-frontend, em `C:\Users\gusta\Desktop\kit-frontend`) |
| Biblioteca, plugin ou repositório para usar ou estudar | [repositorios.md](../docs/repositorios.md) |
| Antes de implementar, sozinho ou em Swarm | [Componentes](../docs/componentes.md), [vereditos](../docs/repositorios.md), [guia de leitura](references/README.md) e [sincronizador](../tools/references/README.md) |
| Exemplos para a fase 1 e a V06 | [Roda, contato e pista](references/carro.md) e [avenida, fiação e árvores](references/avenida.md) |
| Visual do jogo, luz, clima, opções gráficas, desempenho, requisito mínimo | [graficos.md](../docs/graficos.md) |
| Padrão de commit, nomes, siglas, unidades | [padroes.md](../docs/padroes.md) |
| O que já existe para reaproveitar | [componentes.md](../docs/componentes.md) |
| Nome de um conceito no código (português → inglês) | [glossario.md](../docs/glossario.md) |
| Logo, ícone, cores, letra, regras de interface | [DESIGN.md](../art/brand/DESIGN.md) e [manual.html](../art/brand/manual.html) |
| Que peças e estilos cada carro ganha (proposta em conversa) | [customizacao.md](../docs/customizacao.md) |
| Lugares do jogo, mapa reduzido e ordem de construção | [mapa.md](../docs/mapa.md) |
| Filme da tela de carregamento (carros, cenas e música) | [tools/loading](../tools/loading/README.md) |
| Corridas em circuito com tela dividida (modo, circuitos de teste e peso medido) | [circuitos.md](../docs/circuitos.md) |
| Mexer no mapa do protótipo (Paulista e arredores) | [mapa-prototipo.md](../docs/mapa-prototipo.md) |
| Explicar um termo técnico ao usuário | [glossario.md](../docs/glossario.md) |

## Protocolo de sessão

**Ao começar:** leia o handoff, depois só os documentos que o roteador indicar para a tarefa.

**Durante:** se uma tarefa contrariar algo em `decisoes.md`, pare e pergunte ao usuário antes de seguir.

**Ao terminar:** atualize o `handoff.md` (feito, pela metade, próximo passo, perguntas em aberto) e registre decisões novas em `decisoes.md`.

## Sobre o usuário

- Decide o rumo do jogo; não conhece arquitetura de jogos, mas conhece arquitetura de sistemas (MVVM, BFF). Explique conceitos de jogos fazendo ponte com esses padrões e use o [glossario.md](../docs/glossario.md).
- Máquina de referência: Ryzen 5 5500 (6 núcleos / 12 threads), Radeon RX 6600 com 8 GB, 16 GB de RAM, Windows 11. Alvo: 1080p a 60 fps.
- Conversa em português do Brasil.
