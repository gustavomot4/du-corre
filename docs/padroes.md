# Padrões

> Regras de escrita para qualquer agente ou pessoa. Uma coisa tem um nome só, em todo o projeto. Na dúvida, siga o que já existe; se não existir, siga este arquivo; se este arquivo não cobrir, decida, aplique e acrescente aqui (D-031).

## Idioma

| O quê | Idioma |
|---|---|
| Código, identificadores, nomes de arquivo de código, commits, ramos | inglês |
| Documentação (`docs/`, `README`, comentários de design), textos do jogo | português do Brasil |
| Nomes próprios do jogo (marcas e modelos fictícios, bairros, personagens) | como são, em português, também no código quando viram ID |

Os conceitos do jogo têm tradução fixa no [glossário](glossario.md#domínio-do-jogo-português--código). Não invente sinônimo: se `part` é peça, nunca use `piece`, `component` ou `item` para peça.

## Commits

Formato [Conventional Commits](https://www.conventionalcommits.org/), em inglês:

```
tipo(escopo): resumo no imperativo, minúsculo, sem ponto final

Corpo opcional: o porquê da mudança, não o que o diff já mostra.

Co-Authored-By: ...   (quando um agente escreveu)
```

- Resumo com até 72 caracteres, no imperativo: `add`, `fix`, `remove`, não `added` nem `adds`.
- Um commit, uma intenção. Se o resumo precisa de "and", são dois commits.
- Mudança que quebra compatibilidade (save, formato de TOML, API da ponte): `!` depois do escopo e `BREAKING CHANGE:` no corpo.
- O hook [`.githooks/commit-msg`](../.githooks/commit-msg) recusa mensagem fora do padrão. Ative uma vez por clone: `git config core.hooksPath .githooks`.

### Tipos

| Tipo | Quando |
|---|---|
| `feat` | Comportamento novo no jogo ou numa ferramenta |
| `fix` | Correção de defeito |
| `refactor` | Muda a estrutura sem mudar o comportamento |
| `perf` | Melhora de desempenho, com a medição no corpo |
| `test` | Só testes |
| `docs` | Só documentação |
| `data` | Conteúdo em dados: TOML de carros, peças, missões, textos |
| `art` | Modelos, geradores de modelo, shaders, materiais, marca |
| `build` | Cargo, dependências, exportação, empacotamento |
| `ci` | Integração contínua |
| `chore` | Manutenção que não cabe acima (`.gitignore`, renomear pasta) |
| `revert` | Desfaz um commit anterior |

### Escopos

Um escopo por commit, da lista abaixo. Crate ou área nova: acrescente aqui e no hook, no mesmo commit.

| Escopo | Área |
|---|---|
| `core` | `game/crates/dc-core`: tempo, eventos, salvamento, matemática |
| `vehicle` | `game/crates/dc-vehicle`: física do carro |
| `audio` | `game/crates/dc-audio`: síntese dos sons |
| `tuning` | peças e encaixes |
| `career` | dinheiro, reputação, missões |
| `traffic` | trânsito |
| `police` | `game/crates/dc-police`: regras da perseguição e motorista da viatura |
| `world` | mapa, blocos, carregamento |
| `bridge` | `game/crates/dc-bridge`: ponte gdext |
| `godot` | projeto Godot: cenas, interface, shaders |
| `tools` | ferramentas de pipeline (`tools/`) |
| `data` | `dados/` |
| `art` | `art/`: marca, carros, laboratório visual e Blender |
| `docs` | `docs/`: o jogo (visão, arquitetura, decisões, roadmap) |
| `ag` | `ag/` e as instruções de agente (`AGENTS.md`, `.claude/`, `.agents/`) |
| `repo` | arquivos da raiz: `README`, `.gitignore`, `.gitattributes`, `LICENSE`, hooks |
| `deps` | atualização de dependências |
| `ci` | `.github/` |

Exemplos:

```
feat(vehicle): add five-speed gearbox with clutch slip
fix(bridge): apply wheel forces in physics step, not in process
data(tuning): add sport exhaust for the hatch
art(godot): add wet asphalt material
docs(docs): record decision D-031 on naming
refactor(core)!: store money as integer cents
```

## Integração direta na main (D-038)

1. Leia os [recados](../ag/coordenacao.md) e confira `git status -sb`, `git diff --cached` e `git fetch origin main`. Confirme que está na `main` deste repositório. Quando estiver só atrás e for seguro, avance com `git merge --ff-only origin/main`.
2. Trabalhe em entregas pequenas. Um responsável por arquivo durante a edição. Se Claude e Codex dividirem o checkout, releia os arquivos comuns e o índice antes de cada commit. Combine a vez de publicar. Não use `git add .`, stash geral ou reset para lidar com alterações do outro.
3. Execute os testes pertinentes e confira o diff e os caminhos. Selecione apenas os arquivos prontos com `git add -- <caminhos>` e revise `git diff --cached --check -- <caminhos>`. Para arquivos inteiros sob seu controle, `git commit --only -m "tipo(escopo): resumo" -- <caminhos>` evita incluir arquivos já preparados por outra pessoa. Essa opção usa a cópia de trabalho inteira de cada caminho. Não a use para misturar trechos de autores diferentes no mesmo arquivo.
4. Confira todos os commits em `git log --oneline origin/main..HEAD`. Envie cada entrega validada com `git push origin main` sem pedir confirmação. Confirme com `git fetch origin main` e `git merge-base --is-ancestor <commit> origin/main`. Registre o que o outro agente precisa saber.
5. Se o remoto avançar, busque as mudanças e integre sem perder trabalho. Se houver divergência, coordene acesso exclusivo ao checkout, preserve edições locais e reaplique somente commits próprios ainda não publicados sobre `origin/main` quando seguro. Revalide antes do novo push. Não sobrescreva o remoto. Para desfazer algo publicado, faça um novo commit de correção ou reversão.

- Versões do jogo: [SemVer](https://semver.org/lang/pt-BR/) a partir de `v0.1.0`, com tag no `main`. O registro de mudanças sai dos commits.

## Nomes no código

### Rust

| O quê | Padrão | Exemplo |
|---|---|---|
| Crate (pacote) | `dc-<área>`, kebab-case | `dc-core`, `dc-vehicle`, `dc-bridge` |
| Módulo e arquivo | snake_case | `gearbox.rs`, `tire_model.rs` |
| Tipo, trait, enum | PascalCase | `Gearbox`, `TireModel`, `SurfaceKind` |
| Função, variável, campo | snake_case | `shift_up`, `wheel_load_n` |
| Constante | SCREAMING_SNAKE_CASE | `PHYSICS_HZ` |
| Evento | PascalCase, no passado | `PartInstalled`, `RaceFinished` |
| Erro | `<Área>Error`, com `thiserror` | `TuningError::SlotOccupied` |

`dc-` é de Du Corre e evita colisão: uma crate chamada só `core` conflita com a `core` do próprio Rust.

### Godot

| O quê | Padrão | Exemplo |
|---|---|---|
| Arquivo de cena, script, recurso | snake_case | `title_screen.tscn`, `menu_button.gd`, `night.tres` |
| Nó na árvore | PascalCase | `Body`, `WheelFrontLeft`, `MenuList` |
| Classe registrada pela ponte | `Dc` + PascalCase | `DcCar`, `DcWorldStreamer` |
| Sinal | snake_case, no passado | `part_installed`, `menu_confirmed` |
| Propriedade exportada | snake_case | `paint_color`, `max_speed_mps` |
| Grupo | snake_case, plural | `cars`, `police_units` |

Pastas por **funcionalidade**, não por tipo: `game/godot/garage/` guarda a cena, o script e os recursos da garagem juntos, como pasta de componente no frontend. Só o que é de todos vai para `game/godot/shared/`.

### Dados (TOML)

- Arquivo em `dados/<tipo>/<id>.toml`; o `id` é o nome do arquivo.
- `id`: ASCII, snake_case, sem acento, **estável**. Os saves guardam o `id`; trocar um `id` exige migração.
- Chaves em inglês snake_case; textos para o jogador em português, no campo `name` ou no arquivo de textos.
- Referência a outro item sempre pelo `id`: `slot = "exhaust"`, `part = "escape_esportivo"`.

### Textos do jogo

- Todo texto que o jogador lê fica num arquivo de textos, nunca solto em cena ou código: assim a voz da marca é revisada num lugar só.
- Chave: `<tela>.<contexto>.<item>`, em inglês: `garage.empty.title`, `shop.error.no_money`.

## Unidades e valores

- SI dentro do núcleo: metros, quilogramas, segundos, newtons, radianos. Eixo Y para cima.
- Sufixo de unidade no nome quando não for óbvio: `_m`, `_mps`, `_kg`, `_n`, `_nm`, `_rad`, `_s`, `_hz`. Exceção aceita: `_rpm` para rotação de motor.
- km/h, graus e cavalos só na interface, convertidos na hora de mostrar.
- Dinheiro em **centavos inteiros** (`i64`, sufixo `_cents`), nunca em número com vírgula: soma de float erra centavo.

## Siglas

Só as siglas do [glossário](glossario.md#siglas-permitidas). Qualquer outra vai por extenso. No código, sigla se escreve como palavra: `HudPanel`, `OsmImport`, `AbsAssist`, nunca `HUDPanel`.

## Reaproveitamento

Antes de criar algo, procure no [catálogo de componentes](componentes.md). Regras completas em [arquitetura.md](arquitetura.md#reaproveitamento-e-composição) (D-030):

1. Composição em vez de herança.
2. Dados em vez de código.
3. Na terceira repetição, vira componente e entra no catálogo.

## Decisões e correções

- Decisão: `D-NNN` em [decisoes.md](decisoes.md), com data e motivo. Mudar uma decisão é uma decisão nova que cita a antiga.
- Reprovação ou escolha do dono sobre visual: [correcoes.md](../art/correcoes.md), nas palavras dele.
