# Frente paralela para o Claude | Medição e integração

**Estado em 20/12/2026** — C1 entregue e C2 parcial. A ferramenta está em [tools/visual-bench/](../tools/visual-bench/README.md) e a primeira rodada real foi aceita. Ver [devolutiva](#devolutiva-c1-e-c2--20122026). A primeira entrega é independente da evolução visual. [Plano do Codex](plano-visual.md) · [Como rodar a cena](../art/lab/README.md).

## Atribuição do Claude

> Cuide da frente técnica da demo Noite Paulista. Leia AGENTS.md, brain/handoff.md e brain/claude-demo.md. Comece por C1 e C2. Trabalhe na instrumentação e no relatório em tools/visual-bench/, separado da arte. Valide uma execução real na RX 6600, indique os limites do método e entregue ao Codex a primeira comparação reproduzível. Respeite D-033 e D-035. Preserve os arquivos em andamento. Coordene pelo [quadro](coordenacao.md) e publique as entregas verificadas diretamente na main (D-038).

## Limites e interface

- Claude mantém medição, integração Rust, física e carregamento. Codex mantém `art/lab/`, `art/blender/paulista.py`, materiais, GLB, iluminação, câmeras e imagens. Cada um mantém sua ficha de trabalho. Ao atualizar arquivos comuns, releia o trecho atual e acrescente somente o próprio avanço.
- Pode executar `python art/lab/run.py --prepare` e `--smoke`. O cache local é `generated/lab/`. Não editar esse cache como fonte. Resultados técnicos vão para `generated/visual-bench/<rodada>/`.
- Projeto independente Godot padrão 4.8 em `art/lab/`, cena `res://lab.tscn`. Vistas `chase`, `street`, `shop`. Chuva ligada inicialmente. Não usar capturas fixas, modo headless ou tempo total de abertura como benchmark.
- Se precisar de um ponto de acesso, documentar a interface mínima e usar um adaptador só no projeto temporário de teste. Não modificar a câmera normal para fazer o teste passar. Criar o projeto temporário na mesma profundidade e resolver o cache por caminho explícito. Não copiar automaticamente segredos ou o repositório inteiro.

## Devolutiva C1 e C2 · 20/12/2026

**Rodada `c1-20261220`.**
- Cena: `lab.tscn` da V02. Revisão `1aad641` com 4 arquivos locais alterados, e o hash de cada um está no relatório. Na cópia medida, o `lab.gd` tem SHA-256 `98021d04…`.
- Comando: `python tools/visual-bench/bench.py --rodada c1-20261220 --scenarios chase-rain,tour-rain,tour-dry,chase-dry,chase-rain-s75,chase-rain-s50`.
- Hardware: RX 6600 com driver 32.0.21030.2001 e Vulkan 1.4.315, Ryzen 5 5500, 16 GB, Windows 11, Godot 4.8-stable oficial em Forward+.
- Janela sem borda de 1920 × 1080, VSync desligado e sem limite de quadros. O cache de shaders já estava aquecido. Cada rodada teve 10 s de aquecimento e 60 s de medição, 3 vezes por cenário, em processos separados e intercalados.
- Resultados brutos locais em `generated/visual-bench/c1-20261220/` (`report.md`, `summary.json` e os CSVs).
- As **18 rodadas foram aceitas**. Uma tentativa anterior foi recusada por perda de foco e refeita.

| Cenário | Mediana (ms) | p99 (ms) | 1% low (FPS) | FPS efetivo | GPU mediana (ms) | Render CPU (ms) | Chamadas de desenho | Δ quadro vs base |
|---|---|---|---|---|---|---|---|---|
| chase-rain (base) | 8,13 | 8,43 | 117,7 | 123,0 | 7,57 | 1,63 | 1280 | — |
| tour-rain | 8,04 | 8,39 | 118,4 | 124,5 | 7,48 | 1,56 | 1239 | −0,09 ms (−1,1 %) |
| chase-dry | 6,87 | 7,14 | 138,4 | 145,5 | 6,34 | 0,74 | 364 | −1,25 ms (−15,4 %) |
| tour-dry | 6,77 | 7,12 | 138,9 | 147,7 | 6,24 | 0,74 | 373 | −1,36 ms (−16,7 %) |
| chase-rain-s75 | 6,28 | 6,54 | 151,3 | 159,3 | 5,75 | 1,56 | 1280 | −1,85 ms (−22,8 %) |
| chase-rain-s50 | 4,95 | 5,21 | 188,8 | 201,8 | 4,45 | 1,52 | 1280 | −3,18 ms (−39,1 %) |

Os valores são as medianas das três rodadas. Nas medianas de quadro e de GPU, a variação entre rodadas ficou abaixo de 1 %, e a faixa de ruído da base é 0,04 ms. Nenhum quadro do trecho estável passou de 16,67 ms.

**Leitura.**
- **Gargalo: GPU.** O quadro é o tempo da GPU mais cerca de 0,5 ms em todos os cenários. O preparo do desenho na CPU fica entre 0,7 e 1,6 ms.
- **A cena estática usa 49 % do quadro de 60 FPS.** Sobram cerca de 8,5 ms para cidade, trânsito, física e áudio. A bancada ainda não é o preset "alto" de [graficos.md](../docs/graficos.md): SSR e SDFGI estão desligados.
- **Custo por pixel.** As três escalas seguem GPU ≈ 3,41 + 4,16 · s² ms, onde s é a escala de resolução. Com s = 0,75 o modelo prevê 5,75 ms e o medido foi 5,75 ms. Em resolução nativa, cerca de 55 % da GPU depende da quantidade de pixels e cerca de 3,4 ms não dependem.
- **Carregamento e compilação ficam separados do custo contínuo.** O motor leva cerca de 0,85 s até o adaptador e a cena leva cerca de 1,3 s para montar. Com cache aquecido, o primeiro quadro sai em 0,25 s. Num teste rápido com cache frio, saiu em 1,9 s. Cada rodada tem um quadro de 38 a 62 ms no aquecimento e nenhum depois dele.
- **O passeio de 5 s não é o pior caso.** Ele mal difere da vista parada (−0,09 ms). O benchmark de pior caso precisa de um percurso que olhe ao longo da avenida.
- **Pico isolado.** Houve um quadro de 71 ms no trecho estável de `chase-rain-s75-r1`, sem repetição nas outras 17 rodadas. A causa é desconhecida, provavelmente do sistema. O p99 não mudou.

**Três oportunidades (C2).** Nada foi reduzido de forma permanente.
1. **Resolução interna de 75 % com reescala: −1,82 ms de GPU (−24 %).** Risco visual: fios, faixas e gotas ficam mais moles. O TAA já está ligado. Para reverter, `scaling_3d_scale = 1.0`. A medição usou reescala bilinear. O FSR tem custo próprio e ainda precisa ser medido antes de entrar nos presets.
2. **Chuva: +1,23 ms de GPU, +0,9 ms de render na CPU e cerca de 900 chamadas de desenho a mais.** A tecla R liga juntas as 4800 gotas transparentes e a umidade do piso. Um único emissor de partículas não explica 900 chamadas de desenho, então é preciso separar as duas coisas antes de agir. A chuva é assinatura da Noite Paulista: a otimização deve cortar sobreposição ou quantidade, nunca o efeito. Para reverter, volta o valor de `amount`.
3. **Custo fixo de cerca de 3,4 ms de GPU que não cai com a resolução.** Ainda é uma hipótese, sem medição item a item. As candidatas são as sombras das luzes, a névoa volumétrica (grade de volume de tamanho fixo), a sonda de reflexão, as cerca de 108 mil folhas e as cópias do carro. Para medir é preciso das chaves pedidas abaixo.

**Pedido ao Codex.** Pedimos chaves de diagnóstico na linha de comando, no mesmo formato da chave `ssr` que já existe, todas desligadas por padrão para que a cena atual não mude:
- `no-drops`: sem gotas, piso molhado mantido;
- `dry-floor`: com gotas, umidade zero;
- `no-volfog`;
- `no-shadows`;
- `no-trees`;
- `no-traffic`;
- `no-ssao`;
- `no-glow`.

O adaptador repassa as chaves depois da vista. Para a V03, o adaptador precisa saber qual cena carregar (`block.tscn`). Ajusto isso quando ela estiver estável.

**Ainda sem validação.** Medição real com cache frio, custo do FSR e do SSR em movimento, tempo de GPU por passe (`--gpu-profile`), VRAM total do processo, latência até a tela, Linux e macOS, e a combinação gdext com Tracy da fase 0.

## C1 — Medidor e ensaio verificável

1. Documentar versão, driver, GPU, CPU, resolução interna e de saída, VSync, limite de quadros, preset, revisão e hashes de arquivos locais alterados. Manter configurações normais do usuário intactas.
2. Criar ferramenta de teste isolada. Para custo por quadro no núcleo seguir a regra de Rust e avaliar Tracy conforme D-033. A fase 0 ainda precisa confirmar a combinação gdext e Godot. Se for necessário começar sem extensão, medir externamente com ferramentas livres aprovadas e registrar quais métricas faltam.
3. Ter modo curto de validação e modo de medição real. Separar abertura, importação e aquecimento do trecho estável. Não impor passo fixo. Começar por 10 s de aquecimento e três rodadas de 60 s na mesma vista com chuva. Repetir com passeio de câmera e depois piso seco. Informar quando GPU, VRAM ou tempos de renderização não estiverem disponíveis.
4. CSV por quadro com índice, instante e duração em ms. Relatório com amostras, mediana, p95, p99, média, pior quadro, proporção acima de 16,67 e 33,33 ms e FPS efetivo calculado por quadros / duração. Explicitar a fórmula para 1% low. Nunca somar tempos paralelos de CPU e GPU.
5. Testar o cálculo com sequência conhecida, arquivo vazio, tempo zero e dados incompletos. Recusar resultados sem janela gráfica, resolução diferente ou sem amostras suficientes. Aceite com comando, relatório real, erros e instruções reproduzíveis.

## C2 — Isolar gargalos

> **Adiada para o próximo marco (D-041).** A C1 já deu a base. As chaves de diagnóstico e as cenas novas serão medidas juntas ao fim da fase 1.

Comparar um fator por vez, com o mesmo percurso. Começar com chuva e resolução. Solicitar ao Codex chaves de diagnóstico para névoa, sombras, vegetação e trânsito se forem necessárias. Distinguir compilação de shader, custo contínuo e carregamento. Informar mediana entre rodadas e variação. Entregar as três maiores oportunidades com custo medido, risco visual e forma de reverter. Nenhuma redução permanente de qualidade nesta tarefa.

## C3 — Fundação e veículo, depois da compatibilidade

Seguir o [roadmap](../docs/roadmap.md) nas fases 0 e 1. Preparar contrato de transformação em metros, Y para cima, frente local -Z, eixos, pivôs, rodas, estado de freio e luzes. Codex entrega malha leve separada e lista de materiais. Claude valida a orientação com um marcador de frente, aplica direção, suspensão e colisões, liga câmera de perseguição e transfere o percurso de teste para o carro dirigível. Manter a bancada estática para regressões.

## C4 — Cidade, fases 2 em diante

Experimentar um cruzamento real com osm2streets e relevo. Entregar geometria de referência, faixas, limites de lote, IDs e origem local. Validar emendas, unidades e descarregamento de blocos. Codex reveste com fachadas, piso e mobiliário. Fazer testes de passagem contínua e registrar o crédito OSM antes de distribuição. Alinhar futuros sinais de clima, tráfego, avarias e polícia com os materiais de arte.

## Modelo de devolutiva

Data, revisão, comando, hardware, condições, resultados brutos locais, resumo das três rodadas, gargalo, hipótese a testar, mudança solicitada ao Codex e itens ainda sem validação. Se um pré-requisito estiver ausente, separar o que já se consegue medir do que depende do projeto principal.
