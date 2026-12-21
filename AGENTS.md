# AGENTS.md

Instruções para qualquer agente de IA (Claude, Codex, Cursor, Copilot...) que trabalhe neste repositório.

## O projeto em uma frase

Jogo original de carros em mundo aberto, ambientado em São Paulo, com carros de marcas fictícias inspiradas nos carros brasileiros de 1980 a 2010, modificáveis peça a peça. Feito em **Godot 4 + Rust**, para Windows, Linux e macOS, 100% gratuito e escrito por LLMs. O nome do jogo é **Du Corre** (D-027); a mensagem e a voz estão em [MARCA.md](MARCA.md), e a identidade visual (direção Vão, D-029) em [DESIGN.md](DESIGN.md) e [design/marca/](design/marca/manual.html).

## Antes de qualquer tarefa

1. Leia [brain/handoff.md](brain/handoff.md): estado atual, próximo passo, perguntas em aberto.
2. Use o [brain/ROUTER.md](brain/ROUTER.md) para achar o documento certo para a tarefa. Não leia o cérebro inteiro sem necessidade.
3. Confira [brain/decisoes.md](brain/decisoes.md) antes de propor algo que contrarie uma decisão já tomada. Mudar uma decisão é permitido, mas precisa ser explícito e registrado.
4. **Divisão de trabalho:** geração e revisão de modelos 3D, renders e referências visuais ficam com o Codex (pedido do dono em 2026-12-20). D-035 amplia a frente do Codex para materiais, shaders e código da [bancada visual](design/visual/lab/README.md). O Claude cuida de arquitetura, código de produção, pipeline, documentação técnica, pesquisa e [medição](brain/claude-demo.md).
5. Siga [brain/padroes.md](brain/padroes.md) (commits, nomes, siglas, unidades) e procure em [brain/componentes.md](brain/componentes.md) antes de criar qualquer coisa: reaproveitar vem antes de escrever (D-030).
6. Para modelagem e revisão de veículos, leia [brain/carros.md](brain/carros.md). Preserve o Hatch 03 como referência visual (D-028) e compare mudanças com câmera e luz fixas.
7. **Swarm (D-036 e D-037).** Use a [skill do projeto](.agents/skills/swarm/SKILL.md) como padrão para coordenar trabalho com frentes independentes. O orquestrador escolhe especialidade, modelo e esforço de raciocínio por tarefa entre as opções disponíveis. Se a plataforma não descobrir `$swarm`, leia o arquivo diretamente. Preserve o trabalho do Claude e deixe uma pessoa ou agente responsável pela GPU. Avise antes de abrir uma sequência de janelas de teste.

## Coordenação e publicação (D-038)

- Claude e Codex leem [o quadro de coordenação](brain/coordenacao.md) no início, antes de mexer em arquivos comuns ou usar a GPU e antes de publicar. Confirmem os recados dirigidos à própria frente. Registrem dependências, mudanças de interface e liberação de recursos.
- O dono autorizou os dois agentes a trabalhar somente na `main`, fazer commits pequenos de entregas verificadas e enviar a `origin/main` sem pedir confirmação. Sigam o [fluxo de integração](brain/padroes.md#integração-direta-na-main-d-038). Não criar ramos de trabalho, abrir PRs, forçar push nem incluir trabalho alheio em curso.
- Cada coordenador integra os arquivos da sua equipe. Subagentes não publicam por conta própria. A autorização se aplica ao código e à documentação deste repositório. Distribuir builds, criar releases ou mudar as permissões do repositório exige instrução própria.

## Ao terminar uma sessão de trabalho

- Atualize [brain/handoff.md](brain/handoff.md): o que foi feito, o que ficou pela metade e qual é o próximo passo.
- Toda decisão nova vai para [brain/decisoes.md](brain/decisoes.md), com data e motivo.
- Se mudou a estrutura de pastas ou um comando, atualize este arquivo.

## Regras do projeto

- **Custo zero.** Nenhuma ferramenta, serviço, biblioteca ou asset pago.
- **Licença do projeto: GPL-3.0-or-later** (D-026). Toda dependência tem que ser compatível com a GPL-3.0: MIT, Apache-2.0, BSD, zlib, MPL-2.0, LGPL, GPL-3.0, CC0 e CC-BY (com crédito em `CREDITOS.md`). Proibidas: licenças "sem uso comercial" (CC-BY-NC), "sem derivados" (CC-BY-ND), GPL-2.0-only e qualquer licença proprietária.
- **Identidade reservada.** O nome do jogo, as marcas, os logotipos fictícios e a fonte própria (tudo em `design/marca/`) não estão sob a GPL. Quem fizer uma versão própria precisa trocar nome e marcas.
- **Tudo em texto.** Código, cenas (`.tscn`), recursos (`.tres`) e dados (TOML) precisam ser legíveis e editáveis por uma LLM. Evite formatos binários versionados.
- **Conteúdo gerado fica fora do git.** Modelos, blocos do mapa e texturas processadas são saída de geradores determinísticos (mesma semente, mesmo resultado). Versionamos o gerador, não a saída. A pasta `gerado/` é ignorada.
- **Jogo original.** Nome, marcas, carros, personagens, arte, música e textos são próprios. Inspiração em jogos de mundo aberto é só de gênero e de sensação de direção, nunca cópia de conteúdo. Nenhuma marca ou logotipo real de montadora.
- **Dados reais com crédito.** O mapa vem do OpenStreetMap (licença ODbL, exige "© colaboradores do OpenStreetMap"). O relevo vem de modelos de elevação gratuitos (SRTM/Copernicus), também com crédito.
- **Desempenho.** O que roda a cada quadro ou a cada passo de física fica em Rust. GDScript só como cola (menus, ligações). Meça com profiler antes de otimizar.
- **Multiplataforma.** Nada de API exclusiva de um sistema sem alternativa nos outros dois. Caminhos de arquivo sempre pela API do Godot ou por `std::path`.

## Convenções

As regras completas estão em [brain/padroes.md](brain/padroes.md) e os nomes dos conceitos no [glossário](brain/glossario.md). Resumo:

- **Código, identificadores e commits em inglês.** Commits no formato `tipo(escopo): resumo`, conferidos pelo hook (ative com `git config core.hooksPath .githooks`). Documentação, textos do jogo e comentários de design em português do Brasil.
- Rust: edição 2021 ou mais nova, `cargo fmt` e `cargo clippy` sem avisos. Sem `unwrap()` em código do jogo; use erros tipados.
- O núcleo de simulação não depende do Godot. Só a crate da ponte conhece o `godot` (gdext).
- Unidades no SI: metros, quilogramas, segundos, newtons. Eixo Y para cima, como no Godot.
- Comentários explicam o porquê, não o quê.
- Ao criar algo reutilizável, registre em [brain/componentes.md](brain/componentes.md) no mesmo commit.

## Estrutura de pastas

| Pasta | Conteúdo | Estado |
|---|---|---|
| `.agents/skills/swarm/` | Coordenação multiagente e seleção de modelo e esforço por tarefa | existe |
| `MARCA.md` | Brief de marca: nome, promessa, personas, personalidade, voz (método do kit-frontend) | mensagem aprovada |
| `DESIGN.md` | Cores, letra e regras de interface da marca, com contraste calculado | aprovado (D-029) |
| `design/` | Correções e escolhas do dono (`correcoes.md`), identidade visual final (`marca/`: logos, ícone, manual e o gerador) e as rodadas de estudo (`direcoes/`) | existe |
| `design/visual/` | Referência visual do jogo: cena de teste no Blender (EEVEE) e tratamentos de cor | existe |
| `brain/` | Cérebro do projeto: visão, arquitetura, decisões, roadmap, handoff | existe |
| `prototipos/` | Experimentos que não entram no jogo | existe |
| `crates/` | Workspace Rust, crates `dc-*`: `dc-core`, `dc-vehicle` e `dc-bridge` (ponte gdext) | existe (fase 0) |
| `tools/` | Ferramentas de pipeline em Rust (OpenStreetMap → mapa, gerador de carros) | planejado |
| `godot/` | Projeto Godot 4.8: cenas, shaders, interface; hoje o cubo da fase 0 e o teste `tests/smoke.gd` | existe (fase 0) |
| `dados/` | Definições de carros, peças, missões (TOML) | planejado |
| `gerado/` | Saída dos geradores (ignorada pelo git) | existe para fontes |
| `.githooks/` | Hook que confere a mensagem de commit | existe |

## Comandos

Fase 0 (no Windows, rode no PowerShell, porque o Git Bash troca o `link.exe` do MSVC pelo `link` do coreutils; exige a carga "Desenvolvimento para desktop com C++" do Visual Studio): `cargo fmt --all --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace`, `cargo build -p dc-bridge`, depois `godot --headless --path godot --import` e `godot --headless --path godot --script res://tests/smoke.gd` (imprime `OK: ...`). Para ver o cubo, abra `godot/` no Godot 4.8 e rode a cena principal; as setas dirigem. O [ci.yml](.github/workflows/ci.yml) repete esses passos em Windows, Linux e macOS. Uma vez por clone: `git config core.hooksPath .githooks`. `python design/marca/gerar.py` gera a fonte Du Corre Vão, os logos e o ícone (PNG e ICO em `gerado/marca/`). Os [comandos do estudo do hatch](design/direcoes/teste-modelo-forte/hatch-v3/README.md) reproduzem a malha e as imagens. Para comparar duas rodadas, veja [brain/carros.md](brain/carros.md).

A [prévia da Noite Paulista](design/visual/README.md) usa `blender -b --factory-startup -P design/visual/paulista.py`.

O [plano visual](brain/plano-visual.md) acompanha a frente paralela. Execute `python design/visual/lab/run.py` para abrir a avenida V05. Use `--view bar` para começar no boteco, `--day --surface dry` para conferir de dia, `--smoke` para testar sem janela ou `--review` para capturar em uma única janela. Para as cenas anteriores use `--bakery` (V04), `--block` (V03, com planta ao acrescentar `--smoke`) ou `--baseline` (V02). A [bancada](design/visual/lab/README.md) documenta as vistas, os controles e a codificação do vídeo. Confira [coordenação](brain/coordenacao.md) antes de usar a GPU. Cache e imagens em `gerado/lab/`.
