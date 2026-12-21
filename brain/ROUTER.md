# Roteador do cérebro

Leia só o que a tarefa pede. Comece sempre pelo [handoff.md](handoff.md).

| Se a tarefa é... | Leia |
|---|---|
| Coordenar Claude e Codex, reservar GPU e publicar na main | [Recados](coordenacao.md) e [integração](padroes.md#integração-direta-na-main-d-038) |
| Orquestrar agentes e escolher modelos e esforço | [Skill Swarm](../.agents/skills/swarm/SKILL.md) e D-037 |
| Evoluir a demo, medir ou dividir o trabalho | [Plano visual](plano-visual.md), [Claude](claude-demo.md) e [execução](../design/visual/lab/README.md) |
| Retomar o trabalho, saber o que fazer agora | [handoff.md](handoff.md) |
| Entender o que é o jogo, o que o jogador faz, o tom | [visao.md](visao.md) |
| Escrever ou mudar código, criar crate, decidir onde algo mora | [arquitetura.md](arquitetura.md) |
| Saber se algo já foi decidido, ou registrar decisão nova | [decisoes.md](decisoes.md) |
| Escolher a próxima fase ou ver o tamanho do trabalho | [roadmap.md](roadmap.md) |
| Criar ou revisar um carro, comparar versões e preparar o modelo para o jogo | [carros.md](carros.md) e [D-028](decisoes.md) |
| Nome, marca, voz dos textos, tom dos menus | [../MARCA.md](../MARCA.md) (feita com o kit-frontend, em `C:\Users\gusta\Desktop\kit-frontend`) |
| Biblioteca, plugin ou repositório para usar ou estudar | [repositorios.md](repositorios.md) |
| Visual do jogo, luz, clima, opções gráficas, desempenho, requisito mínimo | [graficos.md](graficos.md) |
| Padrão de commit, nomes, siglas, unidades | [padroes.md](padroes.md) |
| O que já existe para reaproveitar | [componentes.md](componentes.md) |
| Nome de um conceito no código (português → inglês) | [glossario.md](glossario.md) |
| Logo, ícone, cores, letra, regras de interface | [../DESIGN.md](../DESIGN.md) e [../design/marca/manual.html](../design/marca/manual.html) |
| Mexer no mapa do protótipo (Paulista e arredores) | [mapa-prototipo.md](mapa-prototipo.md) |
| Explicar um termo técnico ao usuário | [glossario.md](glossario.md) |

## Protocolo de sessão

**Ao começar:** leia o handoff, depois só os documentos que o roteador indicar para a tarefa.

**Durante:** se uma tarefa contrariar algo em `decisoes.md`, pare e pergunte ao usuário antes de seguir.

**Ao terminar:** atualize o `handoff.md` (feito, pela metade, próximo passo, perguntas em aberto) e registre decisões novas em `decisoes.md`.

## Sobre o usuário

- Decide o rumo do jogo; não conhece arquitetura de jogos, mas conhece arquitetura de sistemas (MVVM, BFF). Explique conceitos de jogos fazendo ponte com esses padrões e use o [glossario.md](glossario.md).
- Máquina de referência: Ryzen 5 5500 (6 núcleos / 12 threads), Radeon RX 6600 com 8 GB, 16 GB de RAM, Windows 11. Alvo: 1080p a 60 fps.
- Conversa em português do Brasil.
