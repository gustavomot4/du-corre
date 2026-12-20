# AGENTS.md

Instruções para qualquer agente de IA (Claude, Codex, Cursor, Copilot...) que trabalhe neste repositório.

## O projeto em uma frase

Jogo original de carros em mundo aberto, ambientado em São Paulo, com carros de marcas fictícias inspiradas nos carros brasileiros de 1980 a 2010, modificáveis peça a peça. Feito em **Godot 4 + Rust**, para Windows, Linux e macOS, 100% gratuito e escrito por LLMs. O nome do jogo é **Du Corre** (D-027); a mensagem e a voz estão em [MARCA.md](MARCA.md), e a identidade visual (direção Vão, D-029) em [DESIGN.md](DESIGN.md) e [design/marca/](design/marca/manual.html).

## Antes de qualquer tarefa

1. Leia [brain/handoff.md](brain/handoff.md): estado atual, próximo passo, perguntas em aberto.
2. Use o [brain/ROUTER.md](brain/ROUTER.md) para achar o documento certo para a tarefa. Não leia o cérebro inteiro sem necessidade.
3. Confira [brain/decisoes.md](brain/decisoes.md) antes de propor algo que contrarie uma decisão já tomada. Mudar uma decisão é permitido, mas precisa ser explícito e registrado.
4. Para modelagem e revisão de veículos, leia [brain/carros.md](brain/carros.md). Preserve o Hatch 03 como referência visual (D-028) e compare mudanças com câmera e luz fixas.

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

- **Código, identificadores e commits em inglês.** Documentação, textos do jogo e comentários de design em português do Brasil.
- Rust: edição 2021 ou mais nova, `cargo fmt` e `cargo clippy` sem avisos. Sem `unwrap()` em código do jogo; use erros tipados.
- O núcleo de simulação não depende do Godot. Só a crate da ponte conhece o `godot` (gdext).
- Unidades no SI: metros, quilogramas, segundos, newtons. Eixo Y para cima, como no Godot.
- Comentários explicam o porquê, não o quê.

## Estrutura de pastas

| Pasta | Conteúdo | Estado |
|---|---|---|
| `MARCA.md` | Brief de marca: nome, promessa, personas, personalidade, voz (método do kit-frontend) | mensagem aprovada |
| `DESIGN.md` | Cores, letra e regras de interface da marca, com contraste calculado | aprovado (D-029) |
| `design/` | Correções e escolhas do dono (`correcoes.md`), identidade visual final (`marca/`: logos, ícone, manual e o gerador) e as rodadas de estudo (`direcoes/`) | existe |
| `brain/` | Cérebro do projeto: visão, arquitetura, decisões, roadmap, handoff | existe |
| `prototipos/` | Experimentos que não entram no jogo | existe |
| `crates/` | Workspace Rust: núcleo, veículo, mundo, ponte com o Godot | planejado |
| `tools/` | Ferramentas de pipeline em Rust (OpenStreetMap → mapa, gerador de carros) | planejado |
| `godot/` | Projeto Godot: cenas, shaders, interface | planejado |
| `dados/` | Definições de carros, peças, missões (TOML) | planejado |
| `gerado/` | Saída dos geradores (ignorada pelo git) | existe para fontes |

## Comandos

Ainda não há comando para executar o jogo. `python design/marca/gerar.py` gera a fonte Du Corre Vão, os logos e o ícone (PNG e ICO em `gerado/marca/`). Os [comandos do estudo do hatch](design/direcoes/teste-modelo-forte/hatch-v3/README.md) reproduzem a malha e as imagens. Para comparar duas rodadas, veja [brain/carros.md](brain/carros.md).
