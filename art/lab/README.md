# Noite Paulista | Laboratório visual 08

Cena de inspeção em Godot 4.8, separada de `game/godot/`. A avenida é inventada. O carro de inspeção fica parado da V02 à V07. Chuva, giroflex e passeio usam recursos do motor. Na V07, o passeio anima a travessia de um pedestre de teste. Na [V08](#hatch-03-na-avenida-v08), o Hatch 03 usa a física do jogo em uma montagem descartável. [Plano de arte](../../ag/plano-visual.md) · [Frente do Claude](../../ag/claude-demo.md).

## Abrir

Na raiz, com Python 3.12 e Node disponível caso falte o GLB, execute um comando por vez.

```powershell
python art/lab/run.py --prepare
python art/lab/run.py
```

No Windows, também é possível abrir `iniciar.cmd` nesta pasta. O primeiro comando é opcional. No Windows x64 o programa baixa o Godot padrão portátil oficial 4.8 e verifica o ZIP por SHA-512 e os executáveis contra o ZIP. Em Linux e macOS use Godot 4.8 no PATH como `godot`, ou defina a variável `GODOT` com o caminho do executável. Só Windows foi testado. Use uma GPU compatível com Forward+. Não é preciso instalar plugins nem alterar o PATH do Windows.

O programa busca os nove mapas listados em [materials.json](materials.json) e verifica SHA-256 inclusive no reuso. Com o cache completo funciona sem internet. Se um hash mudar, preserve o arquivo divergente e confira a origem antes de aceitar outro. O GLB vem de [Hatch 03](../cars/hatch-v3/README.md). Se faltar, o lançador chama `node build.cjs`. Ferramentas, cópia do carro, materiais e imagens ficam em `generated/lab/`. Para abrir no editor, prepare primeiro e importe este `project.godot`. A geometria aparece ao executar. Esta demo depende do cache externo e não foi empacotada para distribuição.

| Tecla | Efeito |
|---|---|
| 1, 2, 3 | Traseira, lateral baixa, padaria |
| Espaço | Passeio de câmera de cinco segundos com retorno |
| 4, 5 | Alvos no chão a 3 e 30 m horizontais da mesma câmera |
| 6 | Vista elevada do cruzamento |
| 7, 8, 9 | Esquinas direita, esquerda e entrada da garagem direita (a partir da V03) |
| C | Percorre as duas esquinas a 68 cm da pista em 12 s e volta ao carro (a partir da V03) |
| A | Percorre as 13 vistas de arquitetura da V05 |
| D | Alterna a luz de inspeção diurna e a noite, preservando o estado da chuva |
| G | Alterna cores e escala de cinza |
| N | Percorre as oito vistas noturnas da V07 |
| L | Alterna LED, sódio e a combinação das duas luzes na V07 |
| I | Apaga ou religa só a iluminação da padaria na V07 |
| O | Oculta ou mostra a viatura com suas luzes e sombra de contato na V07 |
| H | Fixa a luz do giroflex ou retoma a pulsação lenta na V07 |
| M | Percorre as dez vistas de mobiliário, fiação e vegetação da V06 |
| T | Passeio de 12 s pelo bar, oficina e sobrados na V05, pelo abrigo, transformador e avenida na V06 ou pela travessia e viatura na V07 |
| B | Alterna entre aberta, encerrando e fechada. Interrompe o passeio e afasta a câmera do balcão antes de fechar a porta |
| P | Percorre fachada, vitrine em diagonal, café, pães e toldo |
| V | Abre a loja e visita a padaria em três tomadas de quatro segundos |
| R | Alterna chuva e seco. Quando úmido, retorna à chuva |
| U | Piso úmido sem chuva |
| S | Liga ou desliga SSR para comparação |
| F | Alterna tela cheia |
| F12 | Salva a vista atual em `generated/lab/<vista>-manual.png`, substituindo a anterior |
| Esc | Sai |

A vista numérica interrompe os passeios. O giroflex alterna luzes. Para ver sem pulsação, use as capturas. A chuva pode demorar um instante para sumir depois de desligada.

## Hatch 03 na avenida V08

Com os [pré-requisitos da avenida dirigível](../../tools/avenue-drive/README.md), Node, Python 3.11+ e Godot 4.8 Forward+, abra `iniciar-v08.cmd` ou rode `python art/lab/motor/run.py` na raiz. A ponte Rust precisa estar compilada. Use `--build` para recompilá-la após uma atualização. A montagem em `generated/lab-v08/project/` é descartável e separada da V07. A ficha `v08.toml` só existe nessa cópia. Ela usa bitola 1,464 m, entre-eixos 2,490 m, raio 0,290 m e compressão limitada a 48 mm.

Use WASD ou as setas, espaço para freio de mão, C para câmera e Home para reposição. J e L acionam as setas e K liga o pisca-alerta. Repita a tecla para cancelar. Q e E continuam reservadas às marchas. F1 muda o piso, F2 alterna dia e noite, F3 troca os postes e F4 retira a viatura. Para evitar a pulsação, abra com `--steady`. Esc sai.

```powershell
python art/lab/motor/run.py --smoke
python art/cars/hatch-v3/fit.py
python art/lab/motor/run.py --review --frames
blender -b --factory-startup --python-exit-code 1 -P art/lab/encode.py -- --motor
```

O primeiro comando gera `generated/lab/hatch-road.glb` e testa o desvio, a curva, o giro, o curso, o esterço e as pinças sem janela. O segundo requer NumPy e gera `encaixe.json` na [pasta de evidência](../../ag/plano-visual.md#v08--veículo-de-demonstração-e-materiais-automotivos). Consulte o [mapa de C3](../../ag/references/carro.md#montagem-v08) antes de tentar integrar ao jogo.

A revisão usa uma janela de 640 × 360 com render interno Full HD. Em `generated/lab/rounds/V08/`, `before/` traz quatro vistas do GLB de estúdio. Em `after/`, as mesmas vistas usam a versão de pista, com lente, luz, tinta e pose iguais. Há mais onze fotos na avenida. As quatro de sinalização forçam estados com o carro parado. No passeio, a física controla freio e ré e o roteiro aciona as setas. A visão do capô usa a câmera da instância.

Use `--studio-only` ou `--street-only` para repetir só uma parte. Sem `--frames` a revisão grava apenas imagens. Com a opção, o Godot grava 360 JPEGs a 30 quadros por segundo na pasta `frames/`. O último comando codifica o vídeo sem áudio com Blender 5.3. Nesta rodada usamos FFmpeg e montamos `comparar.html` à parte com os PNG e o MP4. Mantenha os arquivos juntos.

## Noite Paulista V07

Abra `iniciar-v07.cmd` ou use `python art/lab/run.py --night`. A luz mista é a inicial. Para evitar pulsação, abra com `--steady`. Durante o uso, H liga e desliga a alternância suave do giroflex e O retira a viatura inteira. Em `--diagnostic no-traffic` saem também os outros carros de teste. O pedestre cruza a rua nas duas primeiras tomadas de T e volta à pose inicial quando se sai do passeio. A opção de piso seco o retira da faixa.

```powershell
python art/lab/run.py --night --smoke
python art/lab/run.py --night --lamps led --no-patrol --unlit
python art/lab/run.py --night --capture --view driver --lamps sodium
python art/lab/run.py --night --review --frames
blender -b --factory-startup --python-exit-code 1 -P art/lab/encode.py -- --night
```

| Estudo | Valores de `--view` |
|---|---|
| Pista e visibilidade | `driver`, `graphite`, `turn` |
| Travessia, guarda-chuva e garoa | `walker`, `zebra`, `drizzle` |
| Vidro, carroceria, poças e luz na oficina | `patrol`, `reflection` |

A revisão começa com as três opções de `--lamps` (`led`, `sodium`, `mixed`) em exposição 1,08, padaria apagada e viatura ausente. A seguir acende a padaria e só então acrescenta a viatura. A perspectiva é sempre a de `chase`. A posição da porta e das mesas não muda. O par `driver-quiet` e `driver` repete o teste da viatura com a câmera baixa. Em `patrol-red` e `patrol-blue` cada cor chega ao máximo em uma foto separada. As amostras de luz têm vento e giroflex congelados. O vídeo usa alternância suave.

A pasta local `generated/lab/rounds/V07/` guarda `medidas.json`, as fotos avulsas e a revisão de 32 originais Full HD em `after/`. Omita `--frames` para gravar só as imagens. Com essa opção o Godot produz 360 quadros em `frames/`. O Blender do comando acima ou o FFmpeg podem codificar a sequência a 30 quadros por segundo. Nesta rodada montamos `comparar.html` à parte com o modelo do kit, oito imagens da V06 em `before/`, os arquivos de `after/` e `passeio.mp4`. Preserve as pastas relativas ao HTML.

As vistas de diagnóstico desligam um efeito de cada vez. Em `chase`, variam brilho, oclusão ambiente, sombras dos quatro postes próximos e névoa volumétrica. Em `shop`, variam a sonda da padaria. Em `street`, variam SSR. A revisão inclui ainda cinza e dia seco. A exposição fixa se aplica às vistas noturnas. Capturas e testes sem janela não medem o custo da iluminação indireta (D-041).

## Mobiliário e vegetação V06

Abra `iniciar-v06.cmd` no Windows ou use `python art/lab/run.py --streetscape`. Sem essa opção o programa continua abrindo a V05. As duas cenas compartilham loteamento, comércio, materiais de base e enquadramentos da arquitetura. A [V06](streetscape.gd) substitui o mobiliário, a rede e as seis árvores. A tecla M alterna as vistas abaixo. Combine D e R para inspecionar o dia seco.

| Estudo | Valores de `--view` |
|---|---|
| Praça do Regato, banco e mapa de linhas | `stop`, `route` |
| Fiação, transformador e vão entre apoios | `line`, `transformer`, `span` |
| Copa vista da calçada e poda perto da rede | `understory`, `pruning` |
| Gradil e contexto da avenida | `rail`, `boulevard`, `commute` |

```powershell
python art/lab/run.py --streetscape --smoke
python art/lab/run.py --streetscape --capture --view pruning --day --surface dry
python art/lab/run.py --streetscape --review --frames
blender -b --factory-startup --python-exit-code 1 -P art/lab/encode.py -- --streetscape
```

Em `generated/lab/rounds/V06/` ficam as medidas e as capturas avulsas. A revisão grava em `after/` quatro vistas comuns com a V05 (`chase`, `street`, `avenue`, `return`) e dez pares de noite com chuva e de dia com piso seco. As 24 imagens têm 1920 × 1080. O vento fica fixo nas fotos. Omita `--frames` para dispensar o passeio. Com essa opção o motor produz 360 quadros em `frames/` e avança o vento em tempo de cena. O último comando usa o Blender 5.3 para gerar `passeio.mp4` a 30 quadros por segundo. O comparador local da rodada usa quatro originais em `before/` e os arquivos em `after/`.

O teste sem janela examina as duas pontas dos 108 vãos, as junções, as reservas de calçada, a chuva sob o teto, a fonte de reflexo, as vistas e os comandos herdados. A [poda](canopy.gd) muda um exemplar e preserva as outras cinco árvores. O teste compara os limites da copa e as posições enviadas ao motor. O renderizador sem janela devolve identidade para as transformações de instância, por isso a prova da fiação usa as matrizes enviadas ao MultiMesh. A troca aos 32 m reduz a quantidade de recortes. A área de folhas estima a cobertura geométrica. Para medir sobreposição real de pixels e custo da GPU, siga a D-041.

## Arquitetura V05

A cena padrão [district.tscn](district.tscn) estende a V04 com 32 lotes nos dois lados da avenida. À esquerda há o Bar e Lanches Duas Bicas e um sobrado de esquina com um mural na rua transversal. À direita ficam a padaria e, depois do cruzamento, a Borracharia do Viaduto. As marcas e a rua são fictícias. A distribuição de lojas, torres, sobrados e horários de funcionamento é um estudo visual.

```powershell
python art/lab/run.py --view bar
python art/lab/run.py --view residential --day --surface dry
python art/lab/run.py --capture --view crossing --gray
python art/lab/run.py --smoke
```

| Grupo | Vistas de `--view` |
|---|---|
| Rua e horizonte | `avenue`, `crossing`, `skyline`, `return`, `farther` |
| Comércio | `bar`, `counter`, `workshop`, `tires` |
| Arquitetura | `residential`, `townhouses`, `corner`, `mural` |

As vistas da padaria também continuam disponíveis. As capturas avulsas usam o nome da vista em `generated/lab/` com os sufixos `-day`, `-gray`, expediente, piso e SSR quando aplicáveis. A tecla D ajusta sol, céu, luz ambiente, postes e janelas. O giroflex e o expediente das lojas são independentes dessa tecla. Use R para desligar a chuva. A vista diurna serve para conferir volumes, rejuntes e marcas de água. O sistema de horário ainda é futuro.

### Capturar a V05

Reserve a GPU em [coordenação](../../ag/coordenacao.md). Use `--review` para as imagens. Se também quiser o vídeo, execute apenas a sequência abaixo. No Windows substitua `blender` por `& "$env:ProgramFiles/Blender Foundation/Blender 5.3/blender.exe"` caso esteja instalado na pasta padrão mas fora do PATH.

```powershell
python art/lab/run.py --review --frames
blender -b --factory-startup --python-exit-code 1 -P art/lab/encode.py
```

O Godot usa uma janela de 640 × 360 e gera 30 vistas em 1920 × 1080 numa sessão. São quatro vistas comuns com a V04, 13 novas à noite, duas em cinza e 11 de dia com piso seco. O Blender codifica 360 quadros em 12 s de vídeo H.264 sem som. O tempo de reprodução é fixo. Na pasta local `generated/lab/rounds/V05/` ficam `after/`, `frames/` e `passeio.mp4`. O comparador `comparar.html` foi montado à parte com o script `comparar-3d.mjs` do kit. Para reproduzi-lo, use os pares de `chase`, `street`, `shop` e `garage` com os originais da V04 em `before/`. A câmera e o hatch são iguais. Luz ambiente, reflexos, vegetação e edifícios vizinhos mudaram.

### Geometria e limites

Os lotes cobrem Z +12 a −20 e −40 a −210 em cada margem. O plano frontal local usa +Z para fora do imóvel e X para a direita de quem olha da calçada. Em Y 4 m os sobrados e as torres recebem o primeiro andar acima da loja. O relatório de `--smoke` usa `medidas.json` da V05. A caixa nominal de cada lote exclui sacadas, toldos e volumes cenográficos de fundo. O teste de ocupação examina as caixas transformadas em coordenadas da rua. Há verificações de continuidade, alternância de tipos na mesma quadra, seis variantes residenciais, acessos, controles e percurso. O teste base de piso continua ativo.

O céu, a luz direta e a sonda da padaria compõem os reflexos. A sonda ampla da V02 foi desativada a partir da V05 após aparecerem áreas pretas com halos nas gravações. Um teste amostra pixels extremos em cada imagem antes da gravação. As janelas simulam a profundidade em um plano. Os interiores de bar, oficina e padaria têm geometria. Os demais são de fachada. Os prédios distantes e os dois extremos da avenida só fecham o horizonte. A validação da bancada visual foi feita no Windows. O custo de GPU depende de medição separada.

## Padaria V04

A opção `--bakery` abre a cena [bakery.tscn](bakery.tscn), que mantém o quarteirão e abre dois vãos do térreo à direita de quem chega pela avenida. Para avaliar a escala, comece na câmera 1 e compare com a 3. Use P para chegar até a vitrine. De dentro, a tecla B volta à vista de rua antes de mudar o expediente. Na loja aberta a folha de vidro fica à direita. No encerramento a folha fecha, as mesas saem, a persiana direita baixa e a luz diminui. Fechada, a loja fica com três persianas baixas e iluminação de segurança. As mudanças são instantâneas.

```powershell
python art/lab/run.py --bakery --view shop --shop closing
python art/lab/run.py --bakery --capture --view coffee
python art/lab/run.py --bakery --capture --view front --shop closed
python art/lab/run.py --bakery --smoke
```

Use `--shop open`, `closing` ou `closed` com uma vista numérica pelo nome ou um detalhe (`front`, `window`, `coffee`, `bread`, `awning`). A captura avulsa acrescenta `-closing` ou `-closed` ao nome antes dos sufixos do piso e do SSR. A câmera do café fica fora da porta se a loja estiver fechando ou fechada.

**Revisão.** O comando `python art/lab/run.py --bakery --review` reúne 13 imagens numa única janela pequena. Grava em `generated/lab/rounds/V04/after/` quatro vistas do quarteirão, cinco detalhes e as vistas da rua e da fachada nas duas etapas de fechamento. Reserve a GPU em [coordenação](../../ag/coordenacao.md). Para também gravar o passeio, execute a sequência abaixo uma única vez. O Blender 5.3 codifica os 360 quadros do Godot em `generated/lab/rounds/V04/passeio.mp4`, a 30 frames/s, sem áudio.

```powershell
python art/lab/run.py --bakery --review --frames
blender -b --factory-startup --python-exit-code 1 -P art/lab/encode.py -- --bakery
```

O comparador local `generated/lab/rounds/V04/comparar.html` reúne quatro pares V03/V04. Foi montado à parte com `comparar-3d.mjs` do kit de frontend. O vídeo e as imagens usam chuva, SSR desligado e resolução interna de 1920 × 1080. O vidro combina uma sonda local e uma projeção aproximada da rua oposta. As gotas sob o toldo são ocultadas e o piso recebe menos água. Falta medir o custo desta cena.

**Escala e teste.** A loja ocupa 8 m entre Z −16 e −8, com 4,52 m do vidro em X 9,68 até a parede de fundo. Soleira em Y 0,16 e centro do vão em Z −11,40. O teste sem janela confere o acesso aberto numa faixa de 1,36 m por 2,10 m, a posição dos móveis, a porta e as persianas, as três intensidades dos reflexos da loja, a malha das xícaras, as cinco vistas de detalhe e a interrupção do passeio. As medidas do quarteirão ficam em `generated/lab/rounds/V04/medidas.json`. A planta permanece na V03. A verificação geométrica cobre objetos da loja em repouso. Colisões e circulação de personagens ficam para a integração.

## Quarteirão V03

A opção `--block` abre [block.tscn](block.tscn). Estende a [base V02](lab.tscn) usada pela bancada de desempenho. Os dois testes abaixo rodam sem janela. A opção `--review` usa uma janela de 640 × 360 para a série inteira e renderiza internamente a 1920 × 1080. Confira a [coordenação](../../ag/coordenacao.md) antes de reservar a GPU.

```powershell
python art/lab/run.py --baseline --smoke
python art/lab/run.py --block --smoke
python art/lab/run.py --block --review
```

- O teste da V03 produz `generated/lab/rounds/V03/medidas.json` com caixas de prédios em [X, Z, largura, profundidade, altura] e contatos em [X, Z, Y]. A [planta](plan.py) combina esses dados da cena com as cotas nominais de projeto. O recorte do SVG vai de Z −47,5 a +5,5. Dois veículos distantes ficam fora dele.
- A [verificação](check_block.gd) projeta segmentos verticais sobre as faces da pista e do passeio. Testa as quatro curvas em uma grade de 5 cm, o perfil de cada rampa, as transições da ladeira, a faixa do jogador e a base de quatro pneus de cada instância do GLB. Também confere as caixas estáticas do térreo antes de agrupá-las. É uma amostragem geométrica em repouso. A cena não simula colisão, aderência, esterço nem suspensão.
- A revisão grava nove vistas fixas e quatro pontos do trajeto em `generated/lab/rounds/V03/after/`. A opção `--frames` inclui 360 quadros do mesmo percurso em `frames/`. Execute a variante abaixo **no lugar** da última linha se quiser o vídeo. O Blender 5.3 só codifica as imagens do Godot em MP4. O giroflex fica constante, a chuva continua em movimento e o vídeo não tem áudio. Os 30 quadros por segundo são a taxa de reprodução escolhida.

```powershell
python art/lab/run.py --block --review --frames
blender -b --factory-startup --python-exit-code 1 -P art/lab/encode.py -- --block
```

### Medidas e integração com o Claude

As medidas são escolhas de escala para o cenário fictício. Consulte [sidewalk.gd](sidewalk.gd) para o perfil, [walk.gdshader](walk.gdshader) para o acabamento e [block.gd](block.gd) para os encontros. Valores em metros, X positivo à direita do hatch, Y para cima e avanço em −Z.

| Módulo | Posição e dimensões | Volume sugerido para a física futura |
|---|---|---|
| Avenida | X de −7 a +7, Z de −218 a +18, Y 0 | Piso contínuo |
| Transversal | Z de −36 a −24, até X ±47. Plana até 14 m do eixo, depois desce 1,5% até Y −0,495 | Unir o miolo plano aos dois planos inclinados |
| Passeio e guia | Faixa bruta de 4,65 na avenida até a sobreposição dos lotes e 4 na transversal. Guia de 0,16 × 0,14 com juntas de metro em metro | Seguir altura local e raio 2 nas curvas centradas em X ±9 e Z −22 ou −38 |
| Travessias | Eixos em Z −21 e −39 na avenida, X ±10 na transversal. Pintura com largura de 3,30 | Rebaixos de 1,40 e abas de 0,30. Guia baixa de 0,003, subida de 0,137 em 1,84 até o patamar |
| Entradas | Guia direita em Z −2 e esquerda em Z −14. Largura livre 3,20, abas de 0,60 | Mesma rampa. Preservar o vão do gradil e bloquear a persiana fechada |
| Fachadas e mobiliário fixo | Vitrine em X 9,11, recuo 2,11. Prédios no arquivo de medidas | Caixas simplificadas para paredes e gradil. Cápsulas para postes e troncos |

Juntas, chanfros, 640 relevos táteis, grelhas, tampas, pintura, água, cabos e folhagem são visuais. Mobiliário móvel e veículos ainda aguardam a etapa de física. Os passeios maiores que o enquadramento não definem limites navegáveis do mapa.

O adaptador de C1 pode manter seus quatro arquivos da V02. Para medir a V03 em outra rodada, copie também `block.tscn`, `block.gd`, `sidewalk.gd`, `walk.gdshader` e `check_block.gd`, carregue `res://block.tscn` e registre novamente os hashes. A V02 preserva a interface funcional. Para reproduzir os bytes originais de C1 use os hashes guardados naquela rodada.

### Diagnóstico da bancada

O adaptador pode acrescentar as chaves abaixo depois de `--` e da vista nos argumentos do Godot. Nenhuma vem ligada. No lançador interativo ou no teste use, por exemplo, `python art/lab/run.py --smoke --diagnostic no-drops`. Para isolar custos, varie uma chave por rodada.

| Chave | Efeito |
|---|---|
| `no-drops` | Oculta as gotas sem alterar a umidade do piso |
| `dry-floor` | Zera a umidade na rua e na calçada sem desligar a chuva |
| `no-volfog` | Desliga a névoa volumétrica e mantém a névoa de distância |
| `no-shadows` | Desliga sombras das luzes. Preserva a aproximação de contato no asfalto |
| `no-trees` | Omite troncos e copas. Os canteiros continuam parte da calçada |
| `no-traffic` | Omite as quatro cópias do hatch, giroflex, luzes e reflexos associados |
| `no-ssao`, `no-glow` | Desligam respectivamente oclusão de ambiente em tela e brilho |

## Capturas avulsas

```powershell
python art/lab/run.py --smoke
python art/lab/run.py --capture --view chase
python art/lab/run.py --capture --view street
python art/lab/run.py --capture --view shop
```

A captura grava `chase.png`, `street.png` ou `shop.png` em `generated/lab/`. Cada execução substitui a vista homônima. Guarde as anteriores em uma pasta com o número da rodada antes de comparar. A captura usa uma janela gráfica com viewport de 1920 × 1080 e passo de tempo fixo. A V05 espera 3,5 segundos iniciais e a V04 espera 3,2 segundos iniciais e 42 quadros por vista fixa. A V03 reserva três segundos iniciais para o material da calçada e as versões anteriores esperam 36 quadros por vista. Luzes de emergência e partículas ficam congeladas. O passo fixo não mede FPS. A semente 34 fixa a disposição da geometria. Driver, GPU e efeitos temporais podem alterar pixels.

O teste sem janela usa entradas simuladas no manipulador da cena, verifica trocas de vista, estado da chuva e do material, movimento e retorno. Não valida teclado físico, tela cheia, F12 nem desempenho. Para registrar o custo ver [protocolo do Claude](../../ag/claude-demo.md).

## O que rever

- A V02 mistura três amostras dos mesmos mapas em escala de 3 m. A transversal de mão única segue −X. O shader inclui desgaste, trilhas, cortes, sarjetas e película de água. As tampas e grelhas estão em drainage.gd.
- A sonda, a rugosidade e os reflexos aproximados das 14 fontes sustentam os brilhos. A máscara sob o hatch está fixa nesta bancada. SSR ficou desligado após produzir faixas na vista da padaria. Comparar de novo em movimento.
- Há cópias do carro de estúdio no trânsito, inclusive na viatura. Não há rodas independentes, física, colisões nem navegação.
- A rua é um cenário de estudo. A copa das árvores e os prédios distantes ainda têm geometria simplificada. As luzes distantes têm sombras simplificadas.
- A interface, as colisões e os controles de condução pertencem ao projeto principal. Evitar copiar este montador inteiro para o jogo.

## Provas de piso V02

```powershell
python art/lab/run.py --baseline --capture --view near
python art/lab/run.py --baseline --capture --view far
python art/lab/run.py --baseline --capture --view junction
python art/lab/run.py --baseline --capture --surface dry
python art/lab/run.py --baseline --capture --surface damp
python art/lab/run.py --baseline --capture --view shop --ssr
```

O padrão é `wet` com SSR desligado. Outros estados acrescentam `-dry`, `-damp` e/ou `-ssr` antes de `.png` ou `-manual.png`. A bancada escolhe um estado instantâneo. Os pares da primeira revisão ficam em `generated/lab/rounds/V02/comparar.html`. As capturas são locais e não entram no Git.
