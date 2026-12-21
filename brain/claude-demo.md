# Frente paralela para o Claude | Medição e integração

**Estado em 20/12/2026** — ferramenta em [tools/visual-bench/](../tools/visual-bench/README.md), medição iniciada. A primeira entrega é independente da evolução visual. [Plano do Codex](plano-visual.md) · [Como rodar a cena](../design/visual/lab/README.md).

## Atribuição do Claude

> Cuide da frente técnica da demo Noite Paulista. Leia AGENTS.md, brain/handoff.md e brain/claude-demo.md. Comece por C1 e C2. Trabalhe na instrumentação e no relatório em tools/visual-bench/, separado da arte. Valide uma execução real na RX 6600, indique os limites do método e entregue ao Codex a primeira comparação reproduzível. Respeite D-033 e D-035. Preserve os arquivos em andamento. Coordene pelo [quadro](coordenacao.md) e publique as entregas verificadas diretamente na main (D-038).

## Limites e interface

- Claude mantém medição, integração Rust, física e carregamento. Codex mantém `design/visual/lab/`, `design/visual/paulista.py`, materiais, GLB, iluminação, câmeras e imagens. Cada um mantém sua ficha de trabalho. Ao atualizar arquivos comuns, releia o trecho atual e acrescente somente o próprio avanço.
- Pode executar `python design/visual/lab/run.py --prepare` e `--smoke`. O cache local é `gerado/lab/`. Não editar esse cache como fonte. Resultados técnicos vão para `gerado/visual-bench/<rodada>/`.
- Projeto independente Godot padrão 4.8 em `design/visual/lab/`, cena `res://lab.tscn`. Vistas `chase`, `street`, `shop`. Chuva ligada inicialmente. Não usar capturas fixas, modo headless ou tempo total de abertura como benchmark.
- Se precisar de um ponto de acesso, documentar a interface mínima e usar um adaptador só no projeto temporário de teste. Não modificar a câmera normal para fazer o teste passar. Criar o projeto temporário na mesma profundidade e resolver o cache por caminho explícito. Não copiar automaticamente segredos ou o repositório inteiro.

## C1 — Medidor e ensaio verificável

1. Documentar versão, driver, GPU, CPU, resolução interna e de saída, VSync, limite de quadros, preset, revisão e hashes de arquivos locais alterados. Manter configurações normais do usuário intactas.
2. Criar ferramenta de teste isolada. Para custo por quadro no núcleo seguir a regra de Rust e avaliar Tracy conforme D-033. A fase 0 ainda precisa confirmar a combinação gdext e Godot. Se for necessário começar sem extensão, medir externamente com ferramentas livres aprovadas e registrar quais métricas faltam.
3. Ter modo curto de validação e modo de medição real. Separar abertura, importação e aquecimento do trecho estável. Não impor passo fixo. Começar por 10 s de aquecimento e três rodadas de 60 s na mesma vista com chuva. Repetir com passeio de câmera e depois piso seco. Informar quando GPU, VRAM ou tempos de renderização não estiverem disponíveis.
4. CSV por quadro com índice, instante e duração em ms. Relatório com amostras, mediana, p95, p99, média, pior quadro, proporção acima de 16,67 e 33,33 ms e FPS efetivo calculado por quadros / duração. Explicitar a fórmula para 1% low. Nunca somar tempos paralelos de CPU e GPU.
5. Testar o cálculo com sequência conhecida, arquivo vazio, tempo zero e dados incompletos. Recusar resultados sem janela gráfica, resolução diferente ou sem amostras suficientes. Aceite com comando, relatório real, erros e instruções reproduzíveis.

## C2 — Isolar gargalos

Comparar um fator por vez, com o mesmo percurso. Começar com chuva e resolução. Solicitar ao Codex chaves de diagnóstico para névoa, sombras, vegetação e trânsito se forem necessárias. Distinguir compilação de shader, custo contínuo e carregamento. Informar mediana entre rodadas e variação. Entregar as três maiores oportunidades com custo medido, risco visual e forma de reverter. Nenhuma redução permanente de qualidade nesta tarefa.

## C3 — Fundação e veículo, depois da compatibilidade

Seguir o [roadmap](roadmap.md) nas fases 0 e 1. Preparar contrato de transformação em metros, Y para cima, frente local -Z, eixos, pivôs, rodas, estado de freio e luzes. Codex entrega malha leve separada e lista de materiais. Claude valida a orientação com um marcador de frente, aplica direção, suspensão e colisões, liga câmera de perseguição e transfere o percurso de teste para o carro dirigível. Manter a bancada estática para regressões.

## C4 — Cidade, fases 2 em diante

Experimentar um cruzamento real com osm2streets e relevo. Entregar geometria de referência, faixas, limites de lote, IDs e origem local. Validar emendas, unidades e descarregamento de blocos. Codex reveste com fachadas, piso e mobiliário. Fazer testes de passagem contínua e registrar o crédito OSM antes de distribuição. Alinhar futuros sinais de clima, tráfego, avarias e polícia com os materiais de arte.

## Modelo de devolutiva

Data, revisão, comando, hardware, condições, resultados brutos locais, resumo das três rodadas, gargalo, hipótese a testar, mudança solicitada ao Codex e itens ainda sem validação. Se um pré-requisito estiver ausente, separar o que já se consegue medir do que depende do projeto principal.
