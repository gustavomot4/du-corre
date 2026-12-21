# AGENTS.md

Instruções para qualquer agente de IA (Claude, Codex, Cursor, Copilot...) que trabalhe neste repositório.

## O projeto em uma frase

Jogo original de carros em mundo aberto, ambientado em São Paulo, com carros de marcas fictícias inspiradas nos carros brasileiros de 1980 a 2010, modificáveis peça a peça. Feito em **Godot 4 + Rust**, para Windows, Linux e macOS, 100% gratuito e escrito por LLMs. O nome do jogo é **Du Corre** (D-027); a mensagem e a voz estão em [MARCA.md](art/brand/MARCA.md), e a identidade visual (direção Vão, D-029) em [DESIGN.md](art/brand/DESIGN.md) e [manual.html](art/brand/manual.html).

## Antes de qualquer tarefa

1. Leia [handoff.md](ag/handoff.md): estado atual, próximo passo, perguntas em aberto.
2. Use o [ROUTER.md](ag/ROUTER.md) para achar o documento certo para a tarefa. Não leia o cérebro inteiro sem necessidade.
3. Confira [decisoes.md](docs/decisoes.md) antes de propor algo que contrarie uma decisão já tomada. Mudar uma decisão é permitido, mas precisa ser explícito e registrado.
4. **Divisão de trabalho:** geração e revisão de modelos 3D, renders e referências visuais ficam com o Codex (pedido do dono em 2026-12-20). D-035 amplia a frente do Codex para materiais, shaders e código da [bancada visual](art/lab/README.md). O Claude cuida de arquitetura, código de produção, pipeline, documentação técnica, pesquisa e [medição](ag/claude-demo.md).
5. Siga [padroes.md](docs/padroes.md) (commits, nomes, siglas, unidades) e procure em [componentes.md](docs/componentes.md) antes de criar qualquer coisa: reaproveitar vem antes de escrever (D-030).
6. Para modelagem e revisão de veículos, leia [carros.md](docs/carros.md). Preserve o Hatch 03 como referência visual (D-028) e compare mudanças com câmera e luz fixas.
7. **Swarm (D-036 e D-037).** Use a [skill do projeto](.agents/skills/swarm/SKILL.md) como padrão para coordenar trabalho com frentes independentes. O orquestrador escolhe especialidade, modelo e esforço de raciocínio por tarefa entre as opções disponíveis. Se a plataforma não descobrir `$swarm`, leia o arquivo diretamente. Preserve o trabalho do Claude e deixe uma pessoa ou agente responsável pela GPU. Avise antes de abrir uma sequência de janelas de teste.

## Coordenação e publicação (D-038)

- Claude e Codex leem [o quadro de coordenação](ag/coordenacao.md) no início, antes de mexer em arquivos comuns ou usar a GPU e antes de publicar. Confirmem os recados dirigidos à própria frente. Registrem dependências, mudanças de interface e liberação de recursos.
- O dono autorizou os dois agentes a trabalhar somente na `main`, fazer commits pequenos de entregas verificadas e enviar a `origin/main` sem pedir confirmação. Sigam o [fluxo de integração](docs/padroes.md#integração-direta-na-main-d-038). Não criar ramos de trabalho, abrir PRs, forçar push nem incluir trabalho alheio em curso.
- Cada coordenador integra os arquivos da sua equipe. Subagentes não publicam por conta própria. A autorização se aplica ao código e à documentação deste repositório. Distribuir builds, criar releases ou mudar as permissões do repositório exige instrução própria.

## Ao terminar uma sessão de trabalho

- Atualize [handoff.md](ag/handoff.md): o que foi feito, o que ficou pela metade e qual é o próximo passo.
- Toda decisão nova vai para [decisoes.md](docs/decisoes.md), com data e motivo.
- Se mudou a estrutura de pastas ou um comando, atualize este arquivo.

## Regras do projeto

- **Custo zero.** Nenhuma ferramenta, serviço, biblioteca ou asset pago.
- **Licença do projeto: GPL-3.0-or-later** (D-026). Toda dependência tem que ser compatível com a GPL-3.0: MIT, Apache-2.0, BSD, zlib, MPL-2.0, LGPL, GPL-3.0, CC0 e CC-BY (com crédito em `CREDITOS.md`). Proibidas: licenças "sem uso comercial" (CC-BY-NC), "sem derivados" (CC-BY-ND), GPL-2.0-only e qualquer licença proprietária.
- **Identidade reservada.** O nome do jogo, as marcas, os logotipos fictícios e a fonte própria (tudo em `art/brand/`) não estão sob a GPL. Quem fizer uma versão própria precisa trocar nome e marcas.
- **Tudo em texto.** Código, cenas (`.tscn`), recursos (`.tres`) e dados (TOML) precisam ser legíveis e editáveis por uma LLM. Evite formatos binários versionados.
- **Conteúdo gerado fica fora do git.** Modelos, blocos do mapa e texturas processadas são saída de geradores determinísticos (mesma semente, mesmo resultado). Versionamos o gerador, não a saída. A pasta `generated/` é ignorada.
- **Jogo original.** Nome, marcas, carros, personagens, arte, música e textos são próprios. Inspiração em jogos de mundo aberto é só de gênero e de sensação de direção, nunca cópia de conteúdo. Nenhuma marca ou logotipo real de montadora.
- **Dados reais com crédito.** O mapa vem do OpenStreetMap (licença ODbL, exige "© colaboradores do OpenStreetMap"). O relevo vem de modelos de elevação gratuitos (SRTM/Copernicus), também com crédito.
- **Desempenho.** O que roda a cada quadro ou a cada passo de física fica em Rust. GDScript só como cola (menus, ligações). Meça com profiler antes de otimizar.
- **Multiplataforma.** Nada de API exclusiva de um sistema sem alternativa nos outros dois. Caminhos de arquivo sempre pela API do Godot ou por `std::path`.

## Convenções

As regras completas estão em [padroes.md](docs/padroes.md) e os nomes dos conceitos no [glossário](docs/glossario.md). Resumo:

- **Código, identificadores e commits em inglês.** Commits no formato `tipo(escopo): resumo`, conferidos pelo hook (ative com `git config core.hooksPath .githooks`). Documentação, textos do jogo e comentários de design em português do Brasil.
- Rust: edição 2021 ou mais nova, `cargo fmt` e `cargo clippy` sem avisos. Sem `unwrap()` em código do jogo; use erros tipados.
- O núcleo de simulação não depende do Godot. Só a crate da ponte conhece o `godot` (gdext).
- Unidades no SI: metros, quilogramas, segundos, newtons. Eixo Y para cima, como no Godot.
- Comentários explicam o porquê, não o quê.
- Ao criar algo reutilizável, registre em [componentes.md](docs/componentes.md) no mesmo commit.

## Estrutura de pastas

| Pasta | Conteúdo | Estado |
|---|---|---|
| `game/` | O jogo: workspace Rust (`Cargo.toml`, `crates/dc-core`, `dc-vehicle`, `dc-bridge`), projeto Godot 4.8 (`godot/`, hoje o cubo da fase 0 e o teste `tests/smoke.gd`) e, no futuro, `data/` com carros, peças e missões em TOML | existe (fase 0) |
| `art/` | Frente visual do Codex (D-035): marca (`brand/`, com `MARCA.md`, `DESIGN.md`, logos, fontes e o gerador), carros (`cars/`: hatches e protótipo web), laboratório Godot (`lab/`), cenas do Blender (`blender/`) e as correções do dono (`correcoes.md`) | existe |
| `tools/` | Ferramentas: bancada de medição (`visual-bench/`); futuras ferramentas de pipeline (OpenStreetMap → mapa, gerador de carros) | existe |
| `docs/` | O jogo em texto: visão, arquitetura, decisões, roadmap, padrões, componentes, glossário | existe |
| `ag/` | Operação dos agentes: handoff, roteador, quadro de coordenação, fichas de tarefa e planos | existe |
| `generated/` | Saída dos geradores e das medições (ignorada pelo git) | existe |
| `.agents/skills/` | Skills compartilhadas, como o swarm | existe |
| `.claude/` | Instruções do Claude (`CLAUDE.md`) | existe |
| `.githooks/` | Hook que confere a mensagem de commit | existe |

O que foi descartado antes da reorganização (rodadas de marca, logos e fontes antigos, direções Plantão e Lastro) está no histórico, na etiqueta `pre-reorg` (D-040).

## Comandos

Fase 0 (no Windows, rode no PowerShell, porque o Git Bash troca o `link.exe` do MSVC pelo `link` do coreutils; exige a carga "Desenvolvimento para desktop com C++" do Visual Studio): `cargo fmt --all --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace`, `cargo build -p dc-bridge`, depois `godot --headless --path godot --import` e `godot --headless --path godot --script res://tests/smoke.gd`, todos dentro de `game/` (imprime `OK: ...`). Para ver o cubo, abra `game/godot/` no Godot 4.8 e rode a cena principal; as setas dirigem. O [ci.yml](.github/workflows/ci.yml) repete esses passos em Windows, Linux e macOS. Uma vez por clone: `git config core.hooksPath .githooks`. `python art/brand/gerar.py` gera a fonte Du Corre Vão, os logos e o ícone (saídas em `generated/`). Os [comandos do estudo do hatch](art/cars/hatch-v3/README.md) reproduzem a malha e as imagens. Para comparar duas rodadas, veja [carros.md](docs/carros.md).

A [prévia da Noite Paulista](art/blender/README.md) usa `blender -b --factory-startup -P art/blender/paulista.py`.

O [plano visual](ag/plano-visual.md) acompanha a frente paralela. Execute `python art/lab/run.py` para abrir a avenida V05. Use `--view bar` para começar no boteco, `--day --surface dry` para conferir de dia, `--smoke` para testar sem janela ou `--review` para capturar em uma única janela. Para as cenas anteriores use `--bakery` (V04), `--block` (V03, com planta ao acrescentar `--smoke`) ou `--baseline` (V02). A [bancada](art/lab/README.md) documenta as vistas, os controles e a codificação do vídeo. Confira [coordenação](ag/coordenacao.md) antes de usar a GPU. Cache e imagens em `generated/lab/`.
