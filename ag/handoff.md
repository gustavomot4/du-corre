# Handoff

> Atualize ao fim de cada sessão. O próximo agente começa por aqui.

## Estado atual (2026-12-21)

- **Fase 0.** Fundação Rust e Godot validada em Windows, Linux e macOS pelo CI. O laboratório visual segue em paralelo, com a arquitetura V05 para avaliação.
- **Repositório:** público no GitHub (D-025). Imagens de estudo dos carros em `art/cars/` ficam fora do git: são saída de script.
- **Pasta:** `C:\Users\gusta\Desktop\game`, local, fora do OneDrive (D-024). Repositório git ligado a https://github.com/gustavomot4/du-corre (público, ramo `main`).
- **Existe:** o cérebro (`docs/`), `AGENTS.md`, `.claude/CLAUDE.md`, `README.md`, `LICENSE` (GPL-3.0), `.gitignore`, o protótipo web do hatch em `art/cars/hatch-web/`, a fundação em `game/crates/` e `game/godot/`, a bancada em `tools/visual-bench/` e o laboratório em `art/lab/`.

## Última sessão

- **Codex · Arte migrada, 21/12.** Laboratório e marca em `da6d270`. A regeneração com o mesmo Chrome sem GPU deu os mesmos 16 arquivos de marca antes e depois da mudança. Quatro rasterizações diferem do cache histórico também com o código antigo. Cache preservado. GLBs 02 e 03, recortes, fundos e 12 exportações web reproduzidos por hash. Menus Vão e pranchas verificados. O Blender 5.3.1 renderizou os dois carros e a comparação frontal em cópia de teste. Saídas em `generated/fonts/`, `generated/brand/`, `generated/visual/raw/` e `art/cars/hatch-web/models/`. O estudo 02 está em `generated/night-studies/02-giroflex.png`.

- **Codex · Caminhos da bancada visual, 21/12.** `python art/lab/run.py --prepare` e `--smoke` passam. Conferidas as quatro cenas da V02 à V05 e as oito chaves da V05. A revisão em uma janela gerou 30 imagens e 360 quadros em `generated/lab/rounds/V05/`. O vídeo reabriu a 30 fps em 1920 × 1080. Mesmas medidas da avenida, diferença média absoluta de 0,37 em 255 nos canais RGB das 30 imagens. A cópia anterior está em `generated/archive/pre-reorg/V05/`. GPU livre. Sem medição de desempenho nesta rodada (D-041).

- **Claude · Reorganização das pastas, 21/12 (D-040).** Etiqueta `pre-reorg` no commit `081a4a2`. Movimentação em `c2fa057`, remoção em `093a4ee` e ajustes de caminho no commit seguinte. Raiz com `game/`, `art/`, `tools/`, `docs/`, `ag/` e `generated/`. `target/` virou `game/target/` e `gerado/` virou `generated/` no disco. As saídas ignoradas das pastas removidas foram para `generated/archive/pre-reorg/`. CI, hook (escopos `art`, `docs` e `ag`, aceitando os antigos), `.claude/CLAUDE.md`, a bancada (`generated/visual-bench/project/`) e os links foram corrigidos; `cargo` passa, o cubo imprime `OK` e não sobra link quebrado fora dos dois do `hatch-v2/README.md`.
- **Codex · Arquitetura V05 para avaliação, 21/12.** [Abrir a avenida](../art/lab/README.md#arquitetura-v05) em `3d9489c`. O comando `python art/lab/run.py` abre a câmera do hatch. A percorre 13 vistas, D alterna a luz de dia, G alterna a escala de cinza e T percorre três trechos. Em `generated/lab/rounds/V05/` há 30 imagens em `after/`, quatro pares no `comparar.html`, vídeo de 12 s em `passeio.mp4` e `medidas.json`. As imagens foram inspecionadas, assim como amostras das três tomadas. Os testes da V02 à V05 e os oito diagnósticos da V05 passaram sem janela. A sonda ampla gerou halos e superfícies pretas numa gravação. A versão revista usa o céu e a sonda da loja. Pendentes a avaliação do dono e o custo na bancada do Claude. A GPU está livre. Próximo passo visual previsto na V06, mobiliário e vegetação.
- **Swarm da V05.** GPT-6.3 Astra nos sobrados, torres e vitrines, outra frente com GPT-6.3 Astra no bar e GPT-6.2 Astra na borracharia. As três frentes usaram esforço alto. O coordenador montou os lotes, os térreos, o mural, os materiais, as luzes, as vistas e os testes. A segunda rodada tratou a repetição de portas, a falta de detalhes no interior e as obstruções nos letreiros.
- **CI da fase 0.** O Claude corrigiu a localização do Godot em `be93893`. [A fundação passou nos três sistemas](https://github.com/gustavomot4/du-corre/actions/runs/50790560984). A revisão gráfica da V05 foi feita no Windows.
- **Codex · Padaria V04 aprovada.** [Laboratório visual](../art/lab/README.md#padaria-v04) em `1789515`. Use `--bakery --view shop` para reproduzir a V04. P, B e V também funcionam na V05. As capturas da V04 continuam em `generated/lab/rounds/V04/`.

- **Swarm da V04.** GPT-6.3 Astra na vitrine e nos pães, GPT-6.2 Astra no balcão e em outra frente nos móveis externos. Esforço alto nas três tarefas. O coordenador construiu a loja e os materiais de fachada, integrou as partes, corrigiu a malha das xícaras e validou os estados, o acesso e o passeio no Godot.
- **Codex · V03.** O [quarteirão](../art/lab/README.md#quarteirão-v03) continua em `block.tscn` com `--block`. Teclas 7 a 9 e C para as esquinas e garagem. Vídeo de 12 s, comparador e planta em `generated/lab/rounds/V03/`. A V02 continua em `lab.tscn` com `--baseline`. Ver [recado](coordenacao.md) antes de medir cada cena.

- **Swarm da V03.** GPT-6.3 Astra em esforço alto para a geometria, GPT-6.2 Astra em esforço alto para o material e GPT-6.2 Sol em esforço médio para contato dos pneus. Os agentes atingiram limite de uso depois de deixar rascunhos. O coordenador integrou e validou no motor, substituindo a leitura preliminar do GLB por medições da cena montada.

- **Fase 0, fundação (Claude, D-039).** Pronta no Windows. Workspace Rust 1.100.1 com `dc-core` (contrato de eixos `frame` e `TestDrive`), `dc-vehicle` (vazio até a fase 1) e `dc-bridge` (gdext 0.5.6, nó `DcTestCube`). O projeto Godot em [godot/](../game/godot/README.md) tem a cena do cubo e o teste sem janela `tests/smoke.gd`. Resultados locais: fmt, clippy sem avisos e 8 testes passaram, a extensão carrega com `API v4.6, runtime v4.8`, o teste imprime `OK` e a imagem está em `generated/fase0/cube.png`. O [CI](../.github/workflows/ci.yml) roda os mesmos passos em Windows, Linux e macOS, com resultado por plataforma nas [execuções do GitHub](https://github.com/gustavomot4/du-corre/actions/workflows/ci.yml). Em 21/12 passou nos três sistemas (execução 50790560984): o cubo carrega e anda em Windows, Linux e macOS, e o critério da fase 0 no roadmap está cumprido. O `--import` sai com código 134 no Linux e no macOS. Isso é tolerado porque o teste do cubo é a prova real, mas vale investigar. O Visual Studio Community 2022 recebeu a carga C++ (MSVC 14.44 e SDK do Windows), exigida pelo Rust no Windows. Rode o cargo no PowerShell: no Git Bash, `/usr/bin/link` esconde o `link.exe`. **Próximo:** reorganizar as pastas (proposta em discussão com o dono) e depois iniciar a fase 1 (C3: `Vehicle`, rodas e câmera de perseguição) e medir as chaves de C2.
- **C1 entregue e C2 parcial (Claude).** [Bancada de medição](../tools/visual-bench/README.md) em `tools/visual-bench/`: adaptador num projeto temporário, sem tocar na cena do Codex, mais relatório com recusas e 25 testes. A rodada real `c1-20261220` na RX 6600 teve as 18 rodadas aceitas. Base `chase-rain`: 8,13 ms (123 FPS), p99 8,43 ms, GPU 7,57 ms. O gargalo é a GPU, e a cena estática usa 49 % do quadro de 60 FPS. A chuva custa +1,23 ms e a resolução a 75 % economiza 1,82 ms. Leitura completa e oportunidades na [devolutiva](claude-demo.md#devolutiva-c1-e-c2--20122026). **Próximo:** chaves de diagnóstico pedidas ao Codex no [quadro](coordenacao.md) para separar gotas, piso, névoa, sombras, árvores e trânsito. Depois, medir FSR, SSR e cache frio e montar um percurso de pior caso. **Atenção:** durante a medição ninguém pode usar o PC. Qualquer clique fora da janela recusa a rodada, e foi isso que invalidou a primeira tentativa.

- **D-038 · Consulte [coordenação](coordenacao.md) antes de trabalhar ou publicar.** O dono autorizou Claude e Codex a fazer commit e push das entregas verificadas direto na `main`. A rodada C1 começou sobre arquivos locais da V02. Evite outra execução gráfica enquanto o benchmark estiver em curso. O Claude registra os resultados técnicos e avisa quando terminar.

- **D-037 · [Skill Swarm](../.agents/skills/swarm/SKILL.md)** no repositório. Seleção dinâmica do esforço por tarefa. Na revisão da bancada, GPT-6.2 Sol com esforço médio conferiu os logs. GPT-6.3 Astra com esforço alto recebeu a simulação de planejamento. Preservar V02 e a medição do Claude.
- **Janelas do Godot.** Cada captura e cada cenário de medição abre uma instância gráfica e sai ao fim. As cinco execuções rápidas entre 22h24 e 22h26 terminaram com código 0, sem erros do motor. Avisar antes de novas sequências e não disputar a GPU com C1/C2.

- **D-036 · Swarm.** V01 aprovada. Claude iniciou a frente técnica segundo o dono. Codex concluiu a primeira rodada V02 para avaliação. [Execução e controles](../art/lab/README.md), [plano](plano-visual.md). Comparador local em `generated/lab/rounds/V02/comparar.html`. Conferir aprovação, custo dos reflexos e artefatos em movimento antes de generalizar. A primeira versão da V03 já está disponível.
- **Integração C1/C2.** O adaptador já inclui `drainage.gd` junto aos arquivos do laboratório. Mantidos nomes das três vistas iniciais e tecla R para piso seco. Identificar a versão da cena por hash e evitar misturar medições da V01 e V02.

- **D-035 · Primeiro trabalho para o Claude:** ler [claude-demo.md](claude-demo.md) e executar C1 e C2, medição externa e diagnóstico em pasta própria. Sem alterar a arte. Trabalho iniciado, conforme o dono.
- **Codex:** [plano V00 a V16](plano-visual.md). V01 executada na RX 6600 com Godot 4.8 Forward+. [Demo isolada](../art/lab/README.md) em `python art/lab/run.py`. Preparação, teste de controles e três capturas 1920 × 1080 passaram. SSR desligado por faixas visíveis. Trânsito estático, sem física ou medição de FPS. Imagens locais em `generated/lab/`. V01 aprovada como base da V02.

- **Noite Paulista (D-034)** é a direção principal. [Prévia em EEVEE](../art/blender/README.md) com o Hatch 03 e câmera de perseguição em `generated/visual/paulista.png`. A imagem é uma proposta para avaliação. A bancada do Godot já existe. O cenário integrado ao jogo e o benchmark ainda estão pendentes.

- **D-033:** o dono aprovou adotar os repositórios marcados **usar**. Cada biblioteca tem crate e fase na tabela [Bibliotecas de fora](../docs/arquitetura.md#bibliotecas-de-fora-d-033); `CREDITOS.md` criado com fontes e Three.js, e cada dependência nova entra lá no mesmo commit. Nada foi instalado ainda: entra na fase indicada.
- **Pesquisa de repositórios:** 42 projetos avaliados por tema, com licença e atividade conferidas, em [repositorios.md](../docs/repositorios.md). Destaques: gdext (ponte), Jolt já embutido no Godot, osm2streets (ruas do OSM em Rust), meshoptimizer (LOD), Sky3D (dia e noite), G.U.I.D.E (controle), Tracy (profiler). Versões do dia: Godot 4.8-stable e gdext v0.5.6. LOD, HLOD e oclusão já vêm no Godot 4 ([graficos.md](../docs/graficos.md#distância-de-desenho-o-que-está-longe-custa-menos)).
- **Divisão de trabalho:** a partir de agora, o Codex mantém a frente visual e o código da bancada. O Claude mantém a arquitetura, o código de produção, a medição e o pipeline de integração. As imagens de `art/blender/` ficam como primeira referência de luz e clima.
- Três estudos conceituais gerados por IA com o Hatch 03 como referência estão em `generated/night-studies/` (locais, fora do Git). O dono escolheu o estudo 02 como principal (D-034). Os enquadramentos variam e esses estudos são independentes da comparação A/B/C do Blender.
- **Gráficos (D-032):** o dono quer visual realista, não cartunesco nem ultrarrealista, com sombras, luz dinâmica e clima dinâmico. Meta, orçamento por quadro, presets, benchmark e requisito mínimo estão em [graficos.md](../docs/graficos.md). Cinco imagens de referência (noite em três tratamentos de cor, fim de tarde e garoa) foram geradas por `art/blender/cena.py` e `tratar.py`; ver [README.md](../art/blender/README.md).
- Arquitetura de reaproveitamento (D-030) e padrões de escrita (D-031): [padroes.md](../docs/padroes.md), [componentes.md](../docs/componentes.md) e o glossário português → código. O hook `.githooks/commit-msg` confere os commits; ative com `git config core.hooksPath .githooks`. O dono não se preocupa com a semelhança do Hatch 03 com o Corsa.
- O dono escolheu a direção **Vão** (D-029). A marca está consolidada em `art/brand/`: logos de noite, de dia e de uma cor, símbolo, ícone e [manual](../art/brand/manual.html). As cores, a letra e as regras de interface estão em [DESIGN.md](../art/brand/DESIGN.md). `art/brand/gerar.py` gera a fonte Du Corre Vão, os SVGs e o ícone em PNG e ICO. O kit conferiu: `conferir-marca` sem falha nem aviso, prancha de tamanhos revista, manual sem falha no `verificar`.
- O dono aceitou o exterior do [Hatch 03](../art/cars/hatch-v3/README.md) como base visual e quer evoluir os carros aos poucos (D-028). A [ficha de evolução](../docs/carros.md) orienta as próximas rodadas. Manter o protótipo web e as versões anteriores.
- O kit-frontend local 3.6.0 inclui revisão por referências e o comando `comparar-3d`. Na pasta do Hatch 03, `revisao-03.html` compara o 02 com o 03 sob a mesma câmera e luz, com duas vistas. Saída local regenerável. O modelo de estúdio ainda precisa de rodas independentes, colisões, importação e medição no Godot.
- O dono gostou das telas de Vão, Plantão e Lastro (estudo removido na reorganização; está na etiqueta `pre-reorg`). Escolheu o Vão (D-029); a avaliação cega das telas tinha favorecido Lastro.

## Histórico

- Protótipo web de um hatch compacto procedural (Three.js), com exportação GLB, OBJ e STL.
- Escolha do motor: Unreal descartado, **Godot 4 + Rust** escolhido (D-002).
- Definidos com o usuário: carreira de piloto e mecânico com entregas, sem andar a pé, um jogador, física simcade, marcas fictícias, dano, clima, câmeras e interior logo cedo, trânsito (D-010 a D-018).
- Plataformas Windows, Linux e macOS (D-007). Protótipo na Av. Paulista e arredores (D-009).
- Arquitetura em camadas proposta em `arquitetura.md`.

## Próximo passo

1. **Migração (D-040).** Arte e laboratório validados. Codex termina a biblioteca de referências da V05.1.
2. **Medição só em marcos (D-041).** O restante da C2 (oito chaves de diagnóstico, cenas V03 em diante) fica para a medição do fim da fase 1, com o carro na avenida.
3. **Fundação.** Fase 0 concluída e validada no CI. Pendências pequenas: código 134 do `--import` em Linux e macOS e o tema do Godot gerado do `DESIGN.md` (D-039).
4. **Carro (C3).** Na fase 1, testar o hatch na pista com rodas separadas e câmeras de perseguição e capô. Comparar com o exterior aceito antes de ampliar a frota. Ver [critérios da prova](../docs/carros.md).

## Em aberto

- Validar visibilidade das faixas e do tráfego em movimento quando houver uma cena no Godot.
- As cinco propostas da fase 0 foram aprovadas (D-039).
- As decisões D-020 a D-023 estão confirmadas. Repositório público (D-025), código GPL-3.0-or-later e identidade reservada (D-026).

## Atenção

- O macOS só pode ser testado de verdade pela integração contínua (GitHub Actions) ou numa máquina Mac; o usuário usa Windows.
- Distribuir no macOS sem a conta paga da Apple funciona, mas o jogador precisa liberar o app nas configurações.
