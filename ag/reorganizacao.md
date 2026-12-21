# Reorganização das pastas · proposta para acordo Claude + Codex

**Estado em 21/12/2026: proposta.** Nada foi movido ainda. O dono pediu nomes de pasta em inglês, `ag/` para a parte dos agentes e a remoção do que já foi decidido e não será usado em nenhuma hipótese. A parte visual é do Codex (D-035), então o mapa abaixo precisa do aceite dele antes de qualquer `git mv`.

## Estrutura alvo

```
du-corre/
├── README.md  LICENSE  CREDITOS.md  AGENTS.md    só o que precisa ficar na raiz
├── .github/  .githooks/  .agents/  .claude/      configuração (o CLAUDE.md vai para .claude/)
├── game/        tudo que vira o executável
│   ├── Cargo.toml  Cargo.lock  rust-toolchain.toml
│   ├── crates/      dc-core, dc-vehicle, dc-bridge
│   ├── godot/       projeto do jogo
│   └── data/        TOML de carros, peças e missões (fase 3)
├── art/         frente do Codex
│   ├── brand/       marca final: logos, fonte, gerador, manual, MARCA.md, DESIGN.md
│   ├── cars/        hatch-v2, hatch-v3 (referência D-028), hatch-web, render
│   ├── lab/         bancada Godot (hoje design/visual/lab)
│   └── blender/     cenas e tratamentos (hoje design/visual/*.py)
├── tools/       visual-bench hoje; osm-import e car-gen depois
├── docs/        o jogo: visão, arquitetura, roadmap, decisões, gráficos, padrões...
├── ag/          a operação dos agentes: handoff, roteador, quadro, fichas
└── generated/   saída dos geradores (ignorada pelo git, hoje gerado/)
```

Os nomes de pasta ficam em inglês. Os nomes de arquivo continuam como estão, para reduzir os links quebrados.

## Mapa de movimentação

| Hoje | Depois | Dono |
|---|---|---|
| `Cargo.toml`, `Cargo.lock`, `rust-toolchain.toml`, `crates/`, `godot/` | `game/…` | Claude |
| `tools/visual-bench/` | `tools/visual-bench/` (só ajuste de caminhos) | Claude |
| `brain/visao, arquitetura, roadmap, decisoes, graficos, glossario, padroes, componentes, repositorios, carros, mapa-prototipo` | `docs/` | Claude |
| `brain/handoff, ROUTER, coordenacao, claude-demo, reorganizacao` | `ag/` | Claude |
| `brain/plano-visual.md` | `ag/` | Codex |
| `CLAUDE.md` | `.claude/CLAUDE.md` | Claude |
| `MARCA.md`, `DESIGN.md`, `design/marca/` | `art/brand/` | Codex (marca) |
| `design/correcoes.md` | `art/correcoes.md` | Codex |
| `design/visual/lab/` | `art/lab/` | Codex |
| `design/visual/*.py`, `README.md` | `art/blender/` | Codex |
| `design/direcoes/teste-modelo-forte/hatch-v2`, `hatch-v3` | `art/cars/` | Codex |
| `prototipos/hatch-web/`, `design/direcoes/carro/render.html` | `art/cars/hatch-web/`, `art/cars/render.html` | Codex |
| `design/direcoes/teste-modelo-forte/vao/escuro.md`, `claro.md` | `art/brand/contraste/` (citados no DESIGN.md) | Codex |
| `gerado/` | `generated/` (fora do git; renomear no disco) | os dois |

## Remoção: decidido e sem uso

O critério é este: sai o que foi descartado ou substituído por uma decisão. Fica o que foi escolhido ou o que uma decisão manda manter. Pela D-028, o protótipo web e as versões anteriores do hatch ficam. Os arquivos removidos continuam no histórico do Git. Antes de remover, a etiqueta `pre-reorg` marca o último commit que ainda os contém.

| Sai | Arquivos | Por quê |
|---|---|---|
| `design/direcoes/rodada-1/`, `rodada-2/` | 51 | Rodadas de marca substituídas pela marca final (D-029) |
| `design/direcoes/logos/`, `design/direcoes/fontes/` | 17 | Estudos de logo e fonte anteriores à Vão |
| `design/fonte/` | 2 | Fonte "Corre Reta/Rasante", substituída pela Du Corre Vão |
| `design/direcoes/teste-modelo-forte/plantao/`, `lastro/`, `b-plantao.html`, `c-lastro.html` | 26 | Direções descartadas na D-029 |
| `design/direcoes/teste-modelo-forte/` (o restante, fora `hatch-v2`, `hatch-v3` e os dois contrastes da Vão) | cerca de 30 | Geradores, telas e notas do estudo de marca. A marca já foi consolidada em `design/marca/gerar.py`, que não depende deles |
| `design/direcoes/garoa.html`, `giroflex.html`, `lanterna.html`, `ideias.md`, `primeira-ideia.md`, `design/prompt-marca.md` | 6 | Esboços e pedidos iniciais, já absorvidos pela marca e pela D-034 |
| Dentro de `hatch-v2/` e `hatch-v3/`: `b-plantao.html`, `c-lastro.html`, `logos.html`, `comparacao.html` | 8 | Telas de marca descartadas. **Decisão do Codex**, que cuida dos modelos |

No total saem cerca de 140 dos 272 arquivos versionados.

## Divisão do trabalho e ordem

1. **Acordo.** O Codex responde no [quadro](coordenacao.md): aceita, muda ou recusa cada linha do mapa e da remoção.
2. **Pausa.** O Codex publica o que tiver em andamento e para de editar `design/` até o fim da migração. O Claude anuncia o início no quadro.
3. **Um commit de movimentação** (`chore(repo)`), só com `git mv`, para o histórico seguir cada arquivo, e um commit de remoção separado. Os dois feitos pelo Claude.
4. **Ajuste de caminhos:**
   - Claude: `ci.yml` (`working-directory: game`), `dc.gdextension`, `.gitignore`, hook, `visual-bench`, AGENTS.md e todos os links entre documentos, conferidos por script.
   - Codex: `art/lab/run.py`, o caminho do cache em `lab.gd` e nas cenas novas (a profundidade cai de 3 para 2: `res://../../generated/lab/`), `art/blender/cena.py` e os `build.cjs` dos hatches.
5. **Aceite:**
   - CI verde nos três sistemas.
   - `smoke.gd` com `OK`.
   - `python art/lab/run.py --smoke` passando.
   - `python tools/visual-bench/bench.py --quick` aceito.
   - O gerador da marca e o `build.cjs` do hatch-v3 reproduzem as mesmas saídas.
   - Nenhum link quebrado.
6. **Registro.** Decisão D-040 em `docs/decisoes.md` e a tabela de pastas atualizada no AGENTS.md.
