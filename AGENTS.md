# AGENTS.md

Instruções para qualquer agente de IA (Claude, Codex, Cursor, Copilot...) que trabalhe neste repositório.

## O projeto em uma frase

Jogo original de carros em mundo aberto, ambientado em São Paulo, com carros de marcas fictícias inspiradas nos carros que marcaram as ruas do Brasil, dos anos 1960 até hoje (D-106), modificáveis peça a peça. Feito em **Godot 4 + Rust**, para Windows, Linux e macOS, 100% gratuito e escrito por LLMs. O nome do jogo é **Du Corre** (D-027); a mensagem e a voz estão em [MARCA.md](art/brand/MARCA.md), e a identidade visual (direção Vão, D-029) em [DESIGN.md](art/brand/DESIGN.md) e [manual.html](art/brand/manual.html).

## Antes de qualquer tarefa

1. Leia [handoff.md](ag/handoff.md): estado atual, próximo passo, perguntas em aberto.
2. Use o [ROUTER.md](ag/ROUTER.md) para achar o documento certo para a tarefa. Não leia o cérebro inteiro sem necessidade.
3. Confira [decisoes.md](docs/decisoes.md) antes de propor algo que contrarie uma decisão já tomada. Mudar uma decisão é permitido, mas precisa ser explícito e registrado.
4. **Divisão de trabalho:** geração e revisão de modelos 3D, renders e referências visuais ficam com o Codex (pedido do dono em 2026-12-20). D-035 amplia a frente do Codex para materiais, shaders e código da [bancada visual](art/lab/README.md). O Claude cuida de arquitetura, código de produção, pipeline, documentação técnica, pesquisa e [medição](ag/claude-demo.md).
5. Siga [padroes.md](docs/padroes.md). **Antes de criar ou reimplementar algo**, Claude, Codex e cada especialista consultam os [componentes](docs/componentes.md), os [repositórios avaliados](docs/repositorios.md) e o [guia de referências](ag/references/README.md). Leia o código pertinente antes de decidir. Registre na ficha ou no handoff a fonte, revisão, arquivo, licença, decisão de reaproveitamento ou lacuna e como verificou. Se não houver referência aplicável, registre o motivo. Respeite os vereditos e os termos de cada arquivo (D-030, D-033 e D-042).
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
| `game/` | Workspace Rust (`game/crates/`), [projeto Godot 4.8](game/godot/README.md) com a tela inicial, a cidade, a carreira, a garagem e as pistas, [ficha do hatch](game/data/cars/hatch.toml), [peças](game/data/parts/), [corres e rivais](game/data/career/) e [músicas](game/data/music/) | fases 1 e 2 prontas, fases 3 a 6 em teste, fase 7 em andamento |
| `art/` | Frente visual do Codex (D-035): propostas de HUD (`hud/`, do Claude), marca (`brand/`, com `MARCA.md`, `DESIGN.md`, logos, fontes e o gerador), carros (`cars/`: hatches e protótipo web), laboratório Godot (`lab/`), cenas do Blender (`blender/`) e as correções do dono (`correcoes.md`) | existe |
| `tools/` | Iniciador local (`launcher/`), bancada de medição (`visual-bench/`), avenida dirigível (`avenue-drive/`), biblioteca de consulta (`references/`), gerador do mapa (`osm-import/`), preparo da trilha (`music/`) e filme do carregamento (`loading/`) | existe |
| `docs/` | O jogo em texto: visão, arquitetura, decisões, roadmap, padrões, componentes, glossário | existe |
| `ag/` | Operação dos agentes: handoff, roteador, quadro de coordenação, fichas de tarefa e planos | existe |
| `generated/` | Saídas locais e clones em `references/`, ignorados pelo Git | existe |
| `.agents/skills/` | Skills compartilhadas, como o swarm | existe |
| `.claude/` | Instruções do Claude (`CLAUDE.md`) | existe |
| `.githooks/` | Hook que confere a mensagem de commit | existe |

O que foi descartado antes da reorganização (rodadas de marca, logos e fontes antigos, direções Plantão e Lastro) está no histórico, na etiqueta `pre-reorg` (D-040).

## Comandos

### Iniciador Windows

Na máquina de desenvolvimento preparada, `./tools/launcher/install.ps1` instala o [iniciador local](tools/launcher/README.md) e aponta o atalho para ele. A abertura consulta a main em clone separado. Testes sem rede com `python tools/launcher/test_launcher.py`. Mantenha o preparo de conteúdo novo em `build.py` junto da mudança que o exige.

### Referências locais (V05.1)

Na raiz, com Git e Python 3.11+, use `python tools/references/sync.py --list` para localizar grupos, arquivos e avisos de licença. Filtre por grupo ou projeto. Por exemplo, `python tools/references/sync.py --check vehicles` confere os clones de veículos sem rede. Só o responsável pela biblioteca baixa os ausentes com `python tools/references/sync.py vehicles`. Sem filtro, a sincronização inclui todos os projetos do [manifesto](tools/references/sources.toml). Preserve alterações locais e não execute projetos de terceiros durante a consulta. [Comandos, testes e recuperação](tools/references/README.md).

### Jogo e testes sem janela

Na raiz, ative o hook uma vez por clone com `git config core.hooksPath .githooks`. Execute os comandos abaixo **dentro de `game/`** com Godot 4.8. No Windows, use o PowerShell e a carga “Desenvolvimento para desktop com C++” do Visual Studio para evitar o conflito do Git Bash com o `link.exe` do MSVC.

```sh
cargo fmt --all --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
cargo build -p dc-bridge
godot --headless --path godot --import
godot --headless --path godot --script res://tests/smoke.gd
godot --headless --path godot --fixed-fps 120 --script res://tests/drive.gd
godot --headless --path godot --fixed-fps 120 --script res://tests/lap.gd
godot --headless --path godot --fixed-fps 120 --script res://tests/camera.gd
godot --headless --path godot --fixed-fps 120 --script res://tests/hud.gd
godot --headless --path godot --fixed-fps 120 --script res://tests/car_model.gd
godot --headless --path godot --fixed-fps 120 --script res://tests/cabin.gd
godot --headless --path godot --fixed-fps 120 --script res://tests/feedback.gd
godot --headless --path godot --fixed-fps 120 --script res://tests/garage.gd
godot --headless --path godot --fixed-fps 120 --script res://tests/booth.gd
godot --headless --path godot --fixed-fps 120 --script res://tests/title.gd
godot --headless --path godot --fixed-fps 120 --script res://tests/party.gd
godot --headless --path godot --fixed-fps 120 --script res://tests/damage.gd
godot --headless --path godot --fixed-fps 120 --script res://tests/music.gd
godot --headless --path godot --fixed-fps 120 --script res://tests/loading.gd
```

Com a cidade completa, rode também `godot --headless --path godot --fixed-fps 120 --script res://tests/urban_party.gd` dentro de `game/`. Acrescente `-- drive` para o piloto completar uma volta em cada um dos seis circuitos. Para testar outro mapa, acrescente `map=<pasta absoluta da cidade>` após o mesmo `--`.

O mapa da cidade sai de `tools/osm-import` ([comandos](tools/osm-import/README.md)). Com ele em `generated/world/paulista`, rode também `res://tests/city.gd`, `res://tests/traffic.gd`, `res://tests/career.gd`, `res://tests/sidewalk.gd`, `res://tests/police.gd`, `res://tests/meet.gd`, `res://tests/racers.gd` e `res://tests/map.gd`, os oito com `-- map=<pasta absoluta>`. O `res://tests/queue.gd` usa só o mapa inventado do CI (`cargo run -p dc-world --example toy_map`). A cena é `res://world/paulista.tscn`.

Na primeira importação, confira se `godot/.godot/extension_list.cfg` contém `res://dc.gdextension`. Se o editor sair com erro, examine o log e repita a importação. Os quinze scripts devem imprimir `OK:` e sair com código zero, como no [CI](.github/workflows/ci.yml). O primeiro verifica a ponte com o cubo e provoca uma única rejeição de intervalo negativo (`-1 s`) de propósito. Os outros testam o hatch na pista plana, uma volta no circuito, a câmera, o HUD com o menu de ajustes, a carroceria, o interior, os efeitos dos pneus, a garagem, as fotos dos cartões, a tela inicial, a corrida em tela dividida, as batidas, a trilha e o filme do carregamento. Os testes usam arquivos próprios e não tocam na garagem, na carreira nem nos pontos do jogador (`user://garage.toml`, `user://career.toml` e `user://points.json`). As malhas dos carros, por fora, por dentro e nas peças da oficina, são geradas na raiz com `node art/cars/coachwork/build.cjs`. Depois de mexer em peça da oficina, `node art/cars/coachwork/encaixe.cjs` confere se alguma ficou solta. O laboratório usa também `node art/cars/hatch-v3/road.cjs`. Sem elas, o carro abre com caixas provisórias e sem a câmera de dentro. Para jogar, abra `game/godot/` no editor e rode a [cena principal](game/godot/menu/title.tscn), que é a tela inicial.

Para dirigir na avenida do laboratório, na raiz, rode `python tools/avenue-drive/run.py`. Com `--smoke`, a prova roda sem janela. [Controles e opções](tools/avenue-drive/README.md).

### Trilha sonora

As músicas são gravações do dono e ficam fora do Git (D-094). `python tools/music/prepare.py <pasta dos originais>` corta, fecha o loop, iguala o volume e grava em `generated/music/`. O momento de cada uma está em `game/data/music/songs.toml`. Sem os arquivos, o jogo roda sem música. [Detalhes e direitos](tools/music/README.md).

### Filme do carregamento

`python tools/loading/make.py` grava em `generated/loading/` os carros tunados que cobrem o carregamento, com a música deles (D-139). Precisa de placa de vídeo e das malhas prontas. Sem os arquivos, a cortina fica simples. Confira imagem e som com `python tools/loading/test_loading.py`. [Como mudar](tools/loading/README.md).

### Arte e laboratório

Volte à raiz. O comando `python art/brand/gerar.py` gera a fonte Du Corre Vão, os logos e o ícone em `generated/`. Os [comandos do estudo do hatch](art/cars/hatch-v3/README.md) reproduzem a malha e as imagens. Para comparar duas rodadas, veja [carros.md](docs/carros.md).

A bancada mede desempenho apenas nos marcos definidos na D-041. Entre marcos, faça os testes funcionais e as revisões visuais necessárias.

A [prévia da Noite Paulista](art/blender/README.md) usa `blender -b --factory-startup -P art/blender/paulista.py`.

O [plano visual](ag/plano-visual.md) acompanha a frente paralela. Para dirigir o Hatch 03 na [bancada V08](art/lab/README.md#hatch-03-na-avenida-v08), use `python art/lab/motor/run.py`. O comando `--smoke` verifica a montagem sem janela. A [prova de folga](art/cars/hatch-v3/fit.py) usa NumPy. A ficha de produção continua separada.

Execute `python art/lab/run.py --night` para abrir a [V07](art/lab/README.md#noite-paulista-v07). N alterna as vistas, L muda a iluminação e H fixa o giroflex. Use `python art/lab/run.py --streetscape` para abrir a [V06](art/lab/README.md#mobiliário-e-vegetação-v06). A tecla M percorre as dez vistas novas. Sem a opção, `python art/lab/run.py` abre a avenida V05. Use `--view bar` para começar no boteco, `--day --surface dry` para conferir de dia, `--smoke` para testar sem janela ou `--review` para capturar em uma única janela. Para as cenas anteriores use `--bakery` (V04), `--block` (V03, com planta ao acrescentar `--smoke`) ou `--baseline` (V02). A [bancada](art/lab/README.md) documenta as vistas, os controles e a codificação do vídeo. Confira [coordenação](ag/coordenacao.md) antes de usar a GPU. Cache e imagens em `generated/lab/`.
