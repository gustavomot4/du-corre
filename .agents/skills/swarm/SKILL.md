---
name: swarm
description: Coordena especialistas em paralelo, escolhe modelo e esforço de raciocínio por tarefa e valida a integração. Use quando o usuário pedir Swarm, delegação ou quando o projeto adotar o padrão para trabalho com frentes independentes.
---

# Swarm

Quem recebe o pedido principal é o orquestrador. Use a coordenação nativa disponível. A skill orienta a escolha dos subagentes e não altera o modelo nem o esforço da sessão principal. Se você recebeu apenas uma frente, entregue-a ao orquestrador sem iniciar uma nova equipe, salvo atribuição explícita.

## Planejar pelo resultado

- Leia as instruções locais e identifique o pedido atual. Separe entregas independentes, dependências, restrições, trabalho externo em curso e verificações. Preserve o escopo de uma pergunta de diagnóstico.
- Escolha os papéis a partir do problema. Reserve a integração, as decisões em conflito, os arquivos comuns e a resposta ao usuário ao orquestrador. Ele também pode executar a parte que bloqueia as demais.
- Paralelize quando houver ganho, inclusive uma revisão independente em modo leitura. Uma tarefa indivisível pode ficar com o orquestrador. Não multiplique agentes só para preencher vagas.
- Designe um responsável por arquivo mutável, janela, dispositivo ou saída compartilhada. Combine interfaces, unidades, nomes e uma condição de aceite antes de separar frentes acopladas.

## Escolher modelo e esforço em cada frente

Consulte o catálogo e a capacidade da sessão no início da rodada. Neste ambiente, use `functions.list_agent_models` e `collaboration.list_agents`. Respeite as instruções da plataforma sobre autorização e seleção. Decida conforme as opções reais disponíveis, sem fixar uma família de modelos na skill.

| Trabalho | Perfil a procurar | Esforço inicial se disponível |
|---|---|---|
| Inventário, conferência de logs ou teste com resposta objetiva | Rápido, bom em leitura e extração | low |
| Alteração delimitada com teste reproduzível | Código e uso de ferramentas | medium |
| Inspeção de capturas e geometria | Capacidade visual e espacial | medium, subindo para high em defeitos sutis |
| Shader complexo, arquitetura, concorrência ou regressão sem causa clara | Raciocínio técnico e integração | high |
| Defeito persistente com hipóteses conflitantes ou alto custo de erro | Melhor capacidade pertinente à dúvida restante | xhigh ou superior quando justificado |

O orquestrador escolhe o esforço para cada atribuição. Considere incerteza, impacto, reversibilidade e custo, inclusive limites indicados pelo usuário. A tabela é um ponto de partida. Escolha o nível suportado mais adequado. Se o ambiente só oferecer herança, informe a limitação e use o padrão disponível. Não prometa mudar o esforço de um agente ativo se a ferramenta não oferecer essa operação.

## Distribuir e corrigir

Em `collaboration.spawn_agent`, ao selecionar um modelo ou esforço explícito, use `fork_turns="none"` e passe `model` e `reasoning_effort` compatíveis com o catálogo e as permissões. Entregue contexto suficiente, pois o agente isolado não recebe o histórico. Ao herdar o histórico e a configuração, omita parâmetros incompatíveis. Adapte a chamada a outras plataformas sem simular ferramentas indisponíveis.

Para cada frente informe o objetivo, entradas e caminhos, limites de escrita, interfaces compartilhadas, testes permitidos, critério de aceite e evidência esperada. Diferencie observação, hipótese e resultado testado. Um revisor independente deve receber o problema e as evidências sem ser induzido à conclusão do autor.

Se a evidência falhar, identifique a dúvida restante. Corrija uma instrução incompleta antes de elevar esforço. Reutilize o agente se o contexto ajudar. Se for preciso mudar de modelo ou esforço, transfira a questão delimitada e os resultados já obtidos a uma nova atribuição, sem dois agentes escrevendo no mesmo lugar. Pare de repetir tentativas iguais.

## Integrar e conferir

- Confira os artefatos reais, concilie divergências com uma prova comum e execute os testes de integração pertinentes. Preserve as alterações externas. Registre limitações, inclusive quando uma tarefa foi apenas preparada para outra pessoa ou ferramenta.
- Para diagnóstico de janelas ou testes, comece pelos processos, argumentos, horários, códigos de saída e logs existentes. Evite relançar um aplicativo para explicar por que ele abriu. Não encerre trabalho de terceiros por conta própria.
- Em provas gráficas, centralize o uso da GPU. Reaproveite imagens compatíveis e agrupe capturas em uma sessão se o lançador permitir. Avise antes de uma sequência de janelas visíveis. Não execute capturas junto com um benchmark nem substitua uma medição gráfica por execução sem renderização.
- No Du Corre, siga AGENTS.md, a divisão da D-035 e o handoff. O coordenador consulta `brain/coordenacao.md` e publica as entregas verificadas na main conforme D-038. Subagentes entregam seus arquivos ao coordenador. O Claude externo mantém a medição e a integração de produção. Não conte essa frente como subagente lançado pela skill.
- Entregue o resultado e o que foi verificado. Ao registrar a rodada, diferencie os papéis, modelos e esforços realmente usados dos apenas sugeridos. Não atribua a um teste um resultado que ele não mede.
