# Du Corre no Windows

O atalho da Área de Trabalho chama `%LOCALAPPDATA%\Du Corre\Du Corre.exe`. O iniciador consulta a main pública do projeto ao abrir. A janela mostra a etapa atual. Sem uma atualização utilizável, abre a última instalação disponível.

## Instalação na máquina de desenvolvimento

Rode `./tools/launcher/install.ps1` na raiz com PowerShell. Repita se mudar o local do projeto ou do Python, ou para atualizar o próprio iniciador (`Launcher.cs` e `update.py`). O preparo do jogo em `build.py` acompanha a main automaticamente.

O instalador usa Git, Node, Python 3.11+ com as dependências de `art/brand/gerar.py`, Rust com MSVC, .NET Framework 4.x com compilador C# e o ícone de `generated/brand`. Mantenha os dados locais na pasta `generated` indicada pelo instalador.

- O Godot 4.8 estável x64 e seu console ficam em `lab/tools`. O modelo oficial de exportação fica em `lab/tools/templates/windows_release_x86_64.exe`.
- Os [extratos e o relevo](../osm-import/README.md) ficam em `world/raw`. As texturas ficam em `lab/materials`. A [trilha preparada](../music/README.md) é opcional. O iniciador copia o índice e as gravações desse índice. Novos originais precisam passar pelo preparo da trilha.
- `source` é um clone privado de trabalho do iniciador na pasta local da instalação. Só aceita avanço direto da main do repositório configurado. Abrir o jogo autoriza executar ferramentas e código dessa main com os privilégios do usuário. Use apenas com o repositório de confiança.

## Atualização e recuperação

O iniciador compara as árvores Git relevantes, o preparo de exportação e os tamanhos e datas das entradas locais. Confere também a presença e o tamanho das saídas. Documentação fora dessas árvores dispensa a reconstrução. Na primeira vez, uma janela com carros fica aberta por alguns minutos: é a gravação do [filme do carregamento](../loading/README.md). Não a minimize. As próximas atualizações copiam o filme, e só gravam outro se ele mudar. Se a gravação falhar, o jogo é instalado com a cortina simples. O Cargo reaproveita a compilação, e as áreas do mapa que não mudaram são copiadas. A montagem regenera as malhas com `coachwork/build.cjs` e confere as partes de cada carro do catálogo. O jogo usa `corca` para as malhas de `hatch`.

As pastas `A` e `B` se alternam. O arquivo `current.txt` só muda depois da importação, do teste de ida e volta à garagem, da exportação e de uma abertura sem janela. Os testes usam perfil descartável. A cópia inicial em `runtime/bin` serve de reserva antes da primeira atualização. Não mova o executável do jogo isoladamente. A DLL, o pacote, a marca e os dados têm caminhos relativos.

Se a atualização falhar, consulte `update.log` e os arquivos `.log` da pasta em preparo. O importador abre as paredes que atravessam a pista e tira o que ficou encostado em parede ou guia ([tidy.rs](../osm-import/src/tidy.rs)), e o mapa de dezembro passa no verificador. Quando a verificação falha, só se admite o conteúdo já instalado e conferido byte a byte. Um mapa alterado precisa passar no verificador. O mapa é conferido área por área: uma área nova com defeito fica de fora, o mapa é refeito sem ela e o jogo abre. A Paulista não pode faltar.

**Só se refaz a área do mapa que mudou (D-161).** Cada área tem uma marca, guardada em `version.json`, feita de tudo o que entra nela. Quem diz o que entra é o próprio gerador, com `osm-import inputs`:

| O que mudou | O que é refeito |
|---|---|
| Texto (`.md`), script (`.py`) ou arquivo só de teste (`tests.rs`) | nada |
| `area.toml` de uma área | essa área; as vizinhas só se mudou `rows`, `shut` ou `ready` |
| `map.osm.gz` ou `own.osm` de uma área | essa área e as vizinhas, que leem o recorte dela |
| Arquivo de uma divisa, em `areas/seams/` | as duas áreas |
| Código do gerador, `dc-world`, `shops.toml`, `road_boards.gd` ou `mixes.toml` | todas |
| Arquivo que o gerador não declara | todas, por segurança |

O verificador passa em todas as áreas e em todas as divisas, inclusive nas copiadas. Cada área refeita leva uns 2 a 3 minutos.

Uma falha não se repete a cada abertura (D-160). O iniciador a guarda em `failed.json`, na pasta da instalação, e abre logo a versão instalada até a main trazer algo novo:

- **Mapa reprovado:** espera um gerador, um formato, dados ou um `build.py` diferentes. Com os mesmos, o mapa sairia igual.
- **Qualquer outra falha:** tenta mais uma vez e depois espera a próxima versão. Fechar o Windows no meio do preparo não conta.
- **Mapa pronto fica guardado** na pasta em preparo (`map.json`). Se algo falhar depois dele, a tentativa seguinte aproveita as áreas que ainda servem.

Para forçar outra tentativa, apague `failed.json`. Só há um preparo por vez: se um anterior ainda estiver rodando, a versão instalada abre. Fechar a janela do iniciador não interrompe o preparo.

Para testar a lógica sem rede, rode `python tools/launcher/test_launcher.py`. Para verificar o fluxo instalado, execute `Du Corre.exe --smoke` pelo iniciador. A janela mostra o andamento e o jogo usa um perfil de teste sem abrir a cena na tela. Uma segunda abertura é bloqueada enquanto o iniciador acompanha a partida.
