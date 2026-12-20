# Registro de decisões

Uma linha por decisão. Para mudar uma decisão, adicione uma nova que substitui a antiga e marque a antiga como "substituída por D-xxx". Nunca apague.

| ID | Data | Decisão | Motivo | Situação |
|---|---|---|---|---|
| D-001 | 2026-12-20 | Jogo desktop, não de navegador | Mundo aberto grande e física pesada | ativa |
| D-002 | 2026-12-20 | Motor: **Godot 4 + Rust** (gdext) | Arquivos em texto que LLM edita, licença MIT, sem royalty, Rust no que é crítico | ativa |
| D-003 | 2026-12-20 | Unreal Engine 5 descartado | Assets binários que LLM não edita e repositório pesado no GitHub | ativa |
| D-004 | 2026-12-20 | Custo zero em ferramentas, serviços e assets | Exigência do usuário | ativa |
| D-005 | 2026-12-20 | Jogo inteiro (código e conteúdo) escrito e gerado por LLM | Exigência do usuário | ativa |
| D-006 | 2026-12-20 | Versionamento no GitHub; conteúdo gerado fora do git | Repositório leve; geradores determinísticos recriam tudo | ativa |
| D-007 | 2026-12-20 | Plataformas: Windows, Linux e macOS | Exigência do usuário | ativa |
| D-008 | 2026-12-20 | Mundo aberto em São Paulo, mapa a partir do OpenStreetMap, crescendo aos poucos | Cidade real sem modelagem manual | ativa |
| D-009 | 2026-12-20 | Protótipo: Av. Paulista e arredores | Escolha do usuário | ativa |
| D-010 | 2026-12-20 | Carreira de piloto (corridas legais e ilegais) + mecânico + entregas + economia | Modificação no centro do jogo | ativa |
| D-011 | 2026-12-20 | Sem andar a pé | Quase dobraria o projeto, sem ganho para os pilares | ativa |
| D-012 | 2026-12-20 | Um jogador; multiplayer só num futuro distante | Simplicidade; núcleo serializável deixa a porta aberta | ativa |
| D-013 | 2026-12-20 | Física simcade; sensação de direção dos jogos de mundo aberto em 3ª pessoa como referência | Gosto do usuário | ativa |
| D-014 | 2026-12-20 | Marcas e modelos fictícios inspirados em carros brasileiros de 1980 a 2010 | Marcas reais exigem licença | ativa |
| D-015 | 2026-12-20 | Dano visual e mecânico | Alimenta o ciclo de consertar e preparar | ativa |
| D-016 | 2026-12-20 | Dia e noite, garoa e chuva afetando a aderência | Pilar "o mundo reage" | ativa |
| D-017 | 2026-12-20 | Câmeras 3ª pessoa e capô; interior dos carros logo em seguida | O usuário quer o interior sem demora | ativa |
| D-018 | 2026-12-20 | Trânsito desde a primeira versão jogável; polícia numa segunda fase | Cidade vazia mata o clima | ativa |
| D-019 | 2026-12-20 | Projeto em `C:\dev\game`, fora do OneDrive | OneDrive trava e corrompe repositórios git grandes | substituída por D-024 |
| D-020 | 2026-12-20 | Código e commits em inglês; documentação e textos do jogo em pt-BR | Ecossistema Rust/Godot é em inglês; o jogo e o time falam português | ativa (confirmada pelo usuário) |
| D-021 | 2026-12-20 | Física: Jolt para colisões + modelo próprio de carro em Rust | Controle total da direção sem reinventar colisão | ativa (confirmada pelo usuário) |
| D-022 | 2026-12-20 | Origem flutuante em vez de compilar o Godot com precisão dupla | Mapa grande sem motor customizado nas três plataformas | ativa (confirmada pelo usuário) |
| D-023 | 2026-12-20 | Dados de carros e peças em TOML | Texto legível, comentável, bom suporte em Rust (serde) | ativa (confirmada pelo usuário) |
| D-024 | 2026-12-20 | Área de Trabalho tirada do backup do OneDrive; projeto em `C:\Users\gusta\Desktop\game` | O usuário quer o projeto na Área de Trabalho, agora local e fora do OneDrive | ativa |
| D-025 | 2026-12-20 | Repositório público no GitHub | Escolha do usuário; integração contínua gratuita sem limite nas 3 plataformas | ativa |
| D-026 | 2026-12-20 | Código sob **GPL-3.0-or-later**; nome do jogo, marcas, logotipos fictícios e a fonte própria Du Corre Vão reservados (fora da GPL): tudo em `design/marca/` e o que `design/marca/gerar.py` gera. A fonte foi incluída em 2026-12-20, ao fechar a marca (D-029) | Quem distribuir uma versão modificada tem que abrir o código; ninguém lança cópia com a mesma identidade | ativa |
| D-027 | 2026-12-20 | Nome do jogo: **Du Corre**; promessa, personalidade e voz em `MARCA.md` | Escolha do usuário pelo método de marca do kit-frontend | ativa |
| D-028 | 2026-12-20 | Usar o exterior do [Hatch 03](carros.md) como base visual e evoluir os carros aos poucos | O dono gostou da revisão guiada por fotos e pediu evolução gradual. Preservar uma base para comparar cada mudança. A escolha da marca e a validação no motor continuam separadas. | ativa |
| D-029 | 2026-12-20 | Identidade visual: direção **Vão** (fonte própria Du Corre Vão, contraluz vermelho e azul de giroflex, azul `#418aff` como semente), consolidada em `design/marca/` | Escolha do dono depois de três rodadas e do teste em outro modelo. Continua o Giroflex de que ele gostou. A avaliação cega preferia Lastro | ativa |

## Em aberto

- Ao distribuir o mapa gerado: oferecer os dados derivados do OpenStreetMap sob a ODbL.
- Versão do Godot 4 a fixar na fase 0 (a estável mais recente na época).
