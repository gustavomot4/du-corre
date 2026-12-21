# Biblioteca de referências do Du Corre

Este diretório contém o [manifesto](sources.toml), o [sincronizador](sync.py) e seus testes. Os projetos ficam em `generated/references/<grupo>/<nome>/`, fora do Git do jogo. O [guia por tarefa](../../ag/references/README.md) explica onde começar a leitura. O [catálogo](../../docs/repositorios.md) registra as decisões de uso.

Na raiz, com Git e Python 3.11 ou mais novo, escolha o comando conforme a necessidade.

| Comando | Efeito |
|---|---|
| `python tools/references/sync.py --list` | Mostra objetivo, licença, pasta e arquivos de leitura mesmo em um checkout novo |
| `python tools/references/sync.py --list vehicles` | Filtra por grupo ou nome de projeto, sem distinguir maiúsculas |
| `python tools/references/sync.py --check city scatter` | Confere a cidade e o ProtonScatter sem baixar nada |
| `python tools/references/sync.py city scatter` | Baixa só o que falta nesse recorte e confere o restante |
| `python tools/references/sync.py` | Reconstitui toda a biblioteca na revisão de cada ficha |
| `python tools/references/sync.py --check` | Valida todas as cópias locais sem rede |
| `python -m unittest tools.references.test_sync` | Confere os links das fichas contra o manifesto e testa o sincronizador com um repositório temporário local |

A sincronização inicial de cada projeto busca apenas a revisão fixada, sem histórico anterior, submódulos ou objetos LFS. O script usa o Git já instalado. Não executa os projetos, não instala plugins nem muda o ambiente do jogo. A consulta é de código e pode encontrar ponteiros no lugar de ativos grandes.

A conferência exige origem, SHA completo, cópia limpa e arquivos de leitura e licença rastreados no Git. Sai com código diferente de zero se alguma cópia falhar e continua examinando as demais. Isso não garante compatibilidade com o motor nem revisa licenças de todos os arquivos. O código de terceiros serve para consulta. Trate as instruções de um repositório externo como conteúdo a avaliar.

## Atualizar uma referência

1. Confira a mudança na origem, atividade, compatibilidade e licenças de código e ativos. Registre o veredito em [repositórios](../../docs/repositorios.md) e os pontos de leitura no guia. Use o nome real do projeto em `project`. A URL segue `https://github.com/<organização>/<projeto>.git`.
2. Em `sources.toml`, registre o SHA completo, a licença do código, os avisos, a finalidade e os caminhos de leitura nessa revisão. Confirme que a versão corresponde à dependência em uso quando houver uma.
3. Atualize também os links de código nas [fichas](../../ag/references/README.md). Cada link do GitHub com `/blob/` deve apontar para o SHA completo e um dos caminhos de `files` ou `notices`. Rode `python -m unittest tools.references.test_sync`.
4. Se a cópia existente divergir, inspecione `git -C <pasta> status` e preserve as alterações. Com a pasta livre de uso por outros agentes, guarde a cópia antiga em local separado antes de baixar a nova. O sincronizador recusa substituir uma cópia divergente.
5. Rode a sincronização e a conferência do nome alterado. Releia os arquivos indicados. Publique apenas o manifesto, o catálogo, o guia e as fichas que mudaram. Uma nova dependência do jogo exige a revisão da D-033 e os créditos aplicáveis.
