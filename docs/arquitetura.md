# Arquitetura

> Em código: `dc-core`, `dc-vehicle`, `dc-audio`, `dc-music`, `dc-world`, `dc-surfaces`, `dc-traffic`, `dc-police`, `dc-tuning`, `dc-career`, `dc-bridge` e a ferramenta `osm-import`.

## Visão geral em camadas

A ideia central é a mesma do MVVM: a lógica não sabe nada da tela.

```
┌──────────────────────────────────────────────────────────────┐
│ Apresentação (Godot)                                          │  ≈ View
│ cenas, malhas, shaders, câmera, áudio, entrada, interface     │
├──────────────────────────────────────────────────────────────┤
│ Ponte (crate dc-bridge, Rust + gdext)                      │  ≈ ViewModel
│ nós Godot escritos em Rust; traduz estado ↔ objetos da cena   │
├──────────────────────────────────────────────────────────────┤
│ Núcleo de simulação (crates Rust puras, sem Godot)            │  ≈ Model
│ veículo, peças, dano, economia, carreira, trânsito, salvamento│
└──────────────────────────────────────────────────────────────┘
        ▲ dados (TOML)                     ▲ conteúdo gerado (glTF, blocos)
        │                                  │
   game/data/                        tools/ (pipeline em Rust)
```

**Regra de ouro:** dependências só descem. O núcleo não importa `godot`. Assim ele é testável com `cargo test`, roda sem abrir o jogo e pode, no futuro, rodar num servidor de multiplayer.

O BFF não se aplica: não há servidor. Se o multiplayer chegar um dia, o núcleo vira a base do servidor.

## Monólito modular, não microsserviços

Um site roda em vários servidores que conversam pela rede. O jogo é um programa só, na máquina do jogador, que precisa desenhar uma imagem a cada 16,6 ms: uma chamada de rede entre "serviços" gastaria esse tempo inteiro. Por isso o jogo é um **monólito modular** (D-030), como um monorepo de frontend com pacotes:

- Cada crate é um pacote com fronteira clara. O carro não conhece a carreira; nada no núcleo conhece o Godot.
- Os módulos conversam por **contratos** (traits, as interfaces do Rust) e por **eventos** (pub/sub dentro do programa).
- Dá para trocar um módulo sem mexer nos outros, que é o ganho dos microsserviços, sem pagar rede.

## Reaproveitamento e composição

A meta é escrever pouco código e mudar as coisas num lugar só (D-030). Três regras:

1. **Composição em vez de herança.** Há um `Vehicle` só. O carro do jogador, o do trânsito e a viatura são o mesmo carro com outro `Driver` (entrada do jogador, IA de trânsito, IA de perseguição) e outros acessórios (giroflex e sirene). Uma correção na física vale para todos.
2. **Dados em vez de código.** Carro, peça, marca, missão e corrida são TOML em `game/data/`. Peça nova não exige programar. O carro final é sempre o chassi mais as peças, pela mesma fórmula.
3. **Catálogo.** O que pode ser reusado entra em [componentes.md](componentes.md). Antes de criar, procure lá; na terceira repetição, vira componente.

No Godot, a cena (`.tscn`) é o componente, com o mesmo papel de um componente de frontend:

| Frontend | Godot |
|---|---|
| Componente | Cena: `wheel.tscn`, `menu_list.tscn` |
| Props | Propriedades exportadas |
| Eventos (`emit`) | Sinais |
| Design tokens | Tema gerado do `art/brand/DESIGN.md` |
| Página montada pelo CMS | Conteúdo montado a partir de `game/data/` |

Nomes, commits e siglas seguem [padroes.md](padroes.md).

## Workspace Rust

Versões fixadas (D-039): Rust 1.100.1 em `game/rust-toolchain.toml`, edição 2024, Godot 4.8-stable e gdext 0.5.6. O gdext 0.5.6 não tem a opção `api-4-8`; sem opção, ele compila contra a API 4.6 e o Godot 4.8 carrega a biblioteca pela compatibilidade para a frente do GDExtension (`compatibility_minimum = "4.7"` em `game/godot/dc.gdextension`). Funções novas do 4.7 e do 4.8 só ficam disponíveis quando o gdext publicar a opção correspondente. As regras `unwrap_used` e `expect_used` do clippy estão como erro no workspace.

| Crate | Papel | Depende de |
|---|---|---|
| `dc-core` | Tipos comuns, relógio, barramento de eventos, salvamento, matemática | — |
| `dc-vehicle` | Modelo do carro: motor, câmbio, diferencial, suspensão, pneu, ajudas, dano mecânico | `dc-core` |
| `dc-tuning` | Peças, encaixes, como cada peça altera os parâmetros do `dc-vehicle` | `dc-core`, `dc-vehicle` |
| `dc-career` | Dinheiro, respeito, entregas, rachas, dia de pista, relógio e salvamento | `dc-tuning`, `dc-world` |
| `dc-audio` | Som do carro calculado por código | — |
| `dc-music` | Violão dos músicos de rua, tocado a partir de texto | `dc-audio` |
| `dc-traffic` | Faixas, motoristas, rachadores, vagas e pedestres | `dc-core`, `dc-world` |
| `dc-police` | Desconfiança, perseguição, multa, de onde vem a viatura e quem a dirige | `dc-vehicle`, `dc-world` |
| `dc-world` | Formato dos blocos do mapa, grafo de ruas, regras de carregamento, luz dos postes | — |
| `dc-surfaces` | Texturas de parede, rua e calçada desenhadas por regra (D-100) | — |
| `dc-bridge` | Única crate que usa `godot` (gdext). Expõe nós como `DcCar`, `DcWorld`, `DcTraffic` e o `DcGarage` | todas |
| `tools/osm-import` | OpenStreetMap + relevo → blocos do mapa | `dc-world` |
| `tools/car-gen` | Gera carros por código (herdeiro do protótipo `car.js`, com o [Hatch 03 como referência externa](carros.md)) | — |

## Bibliotecas de fora (D-033)

Escrever menos código é usar o que já existe e é bom. Cada biblioteca entra na crate ou ferramenta abaixo, na fase indicada. Avaliação e licenças em [repositorios.md](repositorios.md).

| Onde | Biblioteca | Para quê | Fase |
|---|---|---|---|
| `dc-bridge` | gdext | Ponte com o Godot 4 | 0 |
| Godot | Jolt (embutido) | Colisão e corpos rígidos | 1 |
| Godot | G.U.I.D.E | Troca de teclas no menu | quando houver menu de controles; a fase 1 usa o `InputMap` do Godot |
| Godot | gdUnit4 | Testes de cena | adiado; a fase 1 testa por scripts sem janela (`tests/*.gd`) |
| Godot | godot-road-generator | Pistas com curvas | adiado; o circuito da fase 1 usa um gerador próprio enxuto. O trânsito do plugin anda pela faixa sem física, então o `Autopilot` não o reaproveita; o grafo de faixas fica para estudo na fase 6 |
| Godot | Sky3D | Dia, noite e atmosfera | dispensado; a cidade usa um céu próprio em shader, com a luz calculada pela hora (D-062) |
| `dc-vehicle` (depois `dc-core`) | serde, toml | Ler `game/data/` e, depois, salvar o jogo | 1 |
| `dc-core` | tracy (rust_tracy_client) | Medir cada passo no benchmark | 1 |
| `tools/osm-import` | ver o [README](../tools/osm-import/README.md) | Ler o OpenStreetMap e o relevo e montar os blocos. O previsto `osmpbf`, `osm2streets`, `geo`, `meshopt-rs` e `gltf` não foi preciso: o recorte vem em XML e os blocos têm formato próprio | 2 |
| Gerador de carros (JS) | glTF-Transform | Otimizar e comprimir o carro exportado | 1 |
| CI | setup-godot, gdtoolkit | Godot sem janela nos três sistemas; formatar e checar GDScript | 0 |

## O laço do jogo

- **Física em passo fixo:** 120 Hz para o mundo, com subpassos de pneu (4× → 480 Hz). Passo fixo deixa a física estável e reproduzível: mesma entrada, mesmo resultado. Isso ajuda em replays, testes e, um dia, multiplayer.
- **Desenho em taxa livre** (60 fps ou mais), interpolando entre dois passos de física para não tremer.
- **Lógica de jogo** (missões, economia) roda devagar, em eventos ou poucas vezes por segundo.

## Física do carro

- Colisões e corpos rígidos: **Jolt**, o motor de física que já vem integrado ao Godot 4.
- O comportamento do carro é **modelo próprio em Rust** (crate `dc-vehicle`). A cada passo:
  1. A ponte faz os raycasts das rodas no Godot (onde está o chão, qual o material do piso).
  2. O `dc-vehicle` recebe contato, velocidade e comandos e devolve forças: suspensão, pneu, arrasto, freio.
  3. A ponte aplica essas forças no corpo rígido do Jolt.
- O pneu usa um modelo tipo Pacejka simplificado, com aderência por material do piso (asfalto, paralelepípedo, terra, molhado).
- Ajudas (ABS, controle de tração, estabilidade) são camadas opcionais sobre os comandos.

O núcleo fica como função pura (entrada → forças), testável sem o Godot, enquanto colisão com o mundo fica com o Jolt, que já é bom nisso.

Como está na fase 1: o raio de cada roda sai do topo do curso da suspensão; a mola fica solta no fim do curso e tem a carga estática no meio dele; a força vertical age ao longo do eixo +Y do carro e as horizontais do pneu entram numa altura intermediária configurável (`roll_center_ratio`), reduzindo inclinação excessiva sem tirar transferência de peso. O pneu guarda a deformação da carcaça (comprimento de relaxação), o que mantém o carro parado sem atrito artificial. A camada simcade (`[assists]` no TOML, desligável em `assists_enabled`) traz janela de aderência na direção com contra-esterço pela trajetória, ABS no pedal (preservando o travamento traseiro do freio de mão), controle de tração na saída, empuxo aerodinâmico (`downforce`) e amortecimento de sobre-esterço em alta velocidade. O freio de mão acima de uns 20 km/h abre uma derrapagem assistida (D-045): um estado de 0 a 1 que sobrevive à alavanca, reduz a aderência traseira e aplica um par de guinada limitado pela aderência, mirando a rotação da trajetória mais a correção até o ângulo pedido no volante. Com `slide_control = 0`, volta a ser só a trava das rodas traseiras. O motor não tem inércia própria: com a embreagem fechada, o giro sai das rodas motrizes. O câmbio automático decide pela velocidade do carro, não pelo giro das rodas, para não trocar de marcha quando a roda patina. O amortecimento padrão do Godot fica zerado no `DcCar`, porque o modelo já tem arrasto e resistência ao rolamento. Quem dirige é um `Driver`: o teclado e o controle, `set_controls` para scripts ou o `Autopilot` em Rust, que segue uma `Route` com o perfil de velocidade já planejado. O mesmo piloto vai servir ao trânsito e à polícia, mudando só a rota e o ajuste.

## Som

- Todo efeito sonoro é **calculado por código** na crate `dc-audio`, sem gravações (D-046). Ela não conhece o Godot: devolve laços prontos, sempre iguais para a mesma semente.
- O motor é um conjunto de laços em rotações fixas, cada um com e sem carga. O `DcCarSound`, na ponte, mistura os dois mais próximos e ajusta o tom pela rotação. Os laços começam e mudam de velocidade entre os mesmos dois passos do misturador (`AudioServer.lock`), porque fora de fase um cancela o outro e a nota perde até 10 dB.
- A trilha são gravações do dono, fora do Git (D-094). [songs.toml](../game/data/music/songs.toml) diz o momento de cada uma, e o [preparo](../tools/music/README.md) corta, fecha o loop, iguala o volume e grava os `.ogg` e a lista que o jogo lê. Sem eles, o jogo roda sem música. A exceção é o violão dos músicos de rua, que a crate `dc-music` toca a partir de texto (D-096).
- O nó `Soundtrack` mora acima das cenas, por isso a música atravessa a troca delas. Cada cena só diz qual é o momento (abertura, menu, garagem, rua, racha, chefe, fuga, derrota), e o mais forte escolhe a música. A rua vira dia ou noite conforme a hora da cidade.
- O filme do carregamento (D-139) tem música própria, no canal `Music`. Enquanto ele passa, a trilha fica parada (`hush`). A música conduz e a imagem a segue: se uma cena trava o quadro, o som não para.
- Dois canais de som, `World` e `Music`, têm volumes separados nos ajustes. Tudo o que é da rua e do carro toca no `World`.
- As regras de volume e tom são uma conta pura na `dc-audio` (`performance.rs`). O jogo e as [cenas de prova](../game/crates/dc-audio/examples/scenes/main.rs), que gravam WAV com a física de verdade, usam a mesma (D-116).
- Pneu, piso e vento vêm do que cada roda informa (`TyreTrace`, e `Tread` para o ouvido): quanto a borracha raspa, a carga, a água, a terra e a aspereza. A fumaça e as marcas leem os mesmos números, então imagem e som nunca discordam.

## Interior do carro

- O mesmo gerador escreve a carroceria e o interior. O interior parte dos pontos finais dos vidros, por isso acompanha qualquer mudança na lataria. Só existe na memória depois que uma câmera pede (D-054).
- Quem decide se o jogador está dentro é a câmera atual. O nó `Cabin` percebe a troca, esconde a carroceria e avisa o resto: som abafado, chuva no teto, velocímetro da tela apagado. O núcleo não sabe de nada disso.
- As peças móveis giram no nó e informam o giro ao material, porque a luz é calculada no espaço do carro. Cada luz da rua segue um raio até a janela por onde entra (D-055).

## Peças e modificação

- Cada carro é um **chassi com encaixes**, em quatro grupos: mecânica, visual, pintura e interior (`Slot` e `Group`, em [part.rs](../game/crates/dc-tuning/src/part.rs)).
- Cada peça é um arquivo TOML em `game/data/parts/<encaixe>/` que **modifica parâmetros** do `dc-vehicle` (curva de torque, relações, rigidez, massa, aderência) e aponta para o visual. Os arquivos entram no executável na compilação, e um erro de escrita quebra o teste, não o jogo.
- `dc-tuning` calcula o carro final = ficha do carro + peças, sempre na ordem dos encaixes. A ordem em que o jogador monta não muda o resultado. O carro montado passa pela mesma validação da ficha.
- São 34 encaixes (D-101, D-124 e D-126). O TOML da peça traz os números e o nome do **estilo**. Quem desenha recebe só o estilo de cada encaixe (`DcGarage.look()`), e nunca o id da peça.
- As **cores** (`Tint`) e as **regulagens** (`Knob`) não são peças. Ficam na montagem (`Setup`) e se aplicam depois delas. Uma regulagem só gira se a peça do encaixe for ajustável, e volta ao meio quando a peça sai.
- O carro da rua, o rival, o encontro e a garagem se vestem pelo mesmo caminho: `Body.dress(look)`. O sinal `dressed` avisa quem depende disso, como o interior e o facho do farol.
- Os números da tela (0 a 100, freada, curva) saem de uma conta sobre a mesma ficha que o carro usa na rua, não de texto escrito à mão.
- O som acompanha: motor ou escape novo refaz a síntese do ronco fora da thread principal.
- O desgaste por peça ainda não existe. O dano de batida é do carro inteiro, descrito a seguir.

## Batidas e dano

- **O núcleo recebe pancadas** (`Hit`: ponto, tamanho, direção e velocidade perdida) e guarda o estado em `Damage`, na `dc-vehicle`. Dali saem a lataria amassada, os faróis apagados, os vidros trincados, as peças que caem e a perda de motor, aderência e alinhamento (D-059, D-060 e D-098).
- **A ponte lê as pancadas dos contatos do Jolt**, uma por objeto tocado, dentro do passo de física. Um passo depois a velocidade já mudou, e o sinal `damaged` avisa a cena.
- **A malha acompanha em outra thread.** O `DcBodywork` recalcula vértices e normais a partir da malha original e entrega até 9.000 por quadro. No pior quadro isso custa 1,5 ms.
- **O dano pertence ao carro.** Fica no arquivo da garagem ou da carreira, com o resto da montagem.
- **Objetos de rua** (D-061). Cada bloco tem um único corpo parado com todos os postes, troncos e colunas, numa camada que as rodas não enxergam. Os leves não têm corpo: o `DcWorld` compara a posição deles com as caixas do carro a cada passo, tira da calçada o que foi atingido e emite `knocked`. O [debris.gd](../game/godot/world/debris.gd) põe no lugar um corpo rígido e devolve ao carro o empurrão.
- **O trânsito tem um dano próprio, mais simples** (D-064). `Wreck`, na `dc-traffic`, guarda a profundidade de oito pontos em volta do carro. A ponte lê as pancadas com o mesmo código do jogador (`blow.rs`) e manda o estado ao shader dentro dos dados da instância. O `traffic_car.gdshader` dobra a malha, raspa a tinta, trinca o vidro e apaga a lanterna do canto atingido.
- **Quem apanha reage.** O motorista buzina e, parado há uns segundos, volta para a faixa se o carro anda e há uma faixa no sentido dele ali perto (`Traffic::rejoin`). Quase metade dos carros estacionados tem alarme. Quem está a pé corre de carro desgovernado, para e olha, e alguns ficam filmando (`People::startle`).
- **Um carro parado pela simulação só vira corpo solto no passo exato do choque.** A ponte compara os dois carros onde eles estarão no fim do passo. Um passo de atraso transforma o carro numa parede.

## Carreira

- **Todas as regras ficam em `dc-career`**, sem Godot: quanto paga, quanto tempo há, quem aceita racha, que horas são. O `DcCareer` da ponte é o ViewModel. As cenas em `game/godot/career/` só mostram e avisam o que o jogador escolheu (D-056).
- **Os lugares saem do mapa.** `StreetGraph::stops` lista onde dá para encostar e `StreetGraph::reach` calcula o caminho respeitando a mão das ruas. `Dispatch` combina os dois e propõe corres e rachas a partir de onde o carro está. Nenhum trajeto é escrito à mão.
- **O sorteio é repetível.** As ofertas dependem do dia e do lugar, então abrir o bipe duas vezes mostra a mesma lista.
- **O relógio só anda com trabalho feito** (D-057). A luz acompanha: o [daylight.gd](../game/godot/world/daylight.gd) calcula sol, céu e sombra pela hora, e o céu desliza por 26 s depois de cada trabalho (D-062). Só dormir e a largada de um racha usam a cortina, e a largada passa o filme do carregamento por cima (D-139).
- **O rival é outro `DcCar`**, com as peças da ficha dele e o piloto automático com pressa. O chão só é sólido perto do jogador. Longe dali o rival desliza pela rota na velocidade planejada (`glide`) e volta à física quando há chão.
- **Salvamento:** `user://career.toml` guarda dinheiro, respeito, relógio, peças compradas e a montagem do carro, com número de versão e uma lista de migrações. A gravação passa por um arquivo temporário, e um arquivo ilegível é posto de lado, nunca apagado.

## Polícia

- **As regras ficam em `dc-police`**, sem Godot. `Watch` soma o que a viatura viu, `Pursuit` passa por calma, perseguição e busca, e `Tally` vira a multa. Quem cobra e quem dá respeito é a `dc-career` (D-066, D-067).
- **O trânsito diz se houve infração.** `Traffic::judge` compara o carro com a faixa, o limite da rua e o semáforo. A polícia não relê o mapa.
- **O `DcPolice` da ponte é olho e perna.** Lança os raios que dizem quem vê quem, escolhe de onde a próxima viatura sai (`Posts`), calcula os caminhos e avisa a cena pelo sinal `news`.
- **Quem dirige é o `Chaser`**, outro `Driver`. Longe, segue as ruas ou o rastro deixado pelo jogador. Perto, mira o lugar do seu papel: atrás, ao lado ou à frente. Nove sensores de distância mostram para onde há espaço, e a meia-volta com velocidade sai no freio de mão.
- **A cena cuida do resto** em `game/godot/police/`: pintura, giroflex, sirene, aviso, faixa do topo e multa.
- **As viaturas ficam prontas e guardadas** debaixo do mapa. Montar as três leva uns 0,2 s, atrás da cortina, onde também são desenhadas pela primeira vez (D-069).

## Mundo e carregamento em blocos

- O mapa é dividido em **blocos de 256 × 256 m**, gerados pelo `tools/osm-import` e guardados em `generated/`.
- **A cidade é feita de áreas** (D-142), uma pasta para cada, e o `city.toml` diz quais. O `City` junta ruas, caminhos, placas, luz e pontos de partida na abertura e sabe em que pasta está cada bloco. O gerador segue o [guia](mapa.md#para-quem-abre-uma-área-nova).
- **Dois níveis em volta de cada jogador** (`Ring`): completo, com física, a menos de 260 m; simplificado, só para ver, até 2,6 km. Árvores e postes somem depois de 420 m. Uma folga evita carregar e soltar o mesmo bloco na divisa.
- **Nada trava o quadro.** Ler e montar a malha acontece em threads. A thread principal só entrega o que ficou pronto, dentro de um orçamento por quadro (`budget_ms`, 1,5 ms). O bloco à frente do carro vem primeiro.
- **Luz dos postes sem luz real:** o gerador do mapa grava onde cada poste clareia (`LampMap`), e os materiais leem isso. Só os poucos postes perto do carro são luzes de verdade.
- **Semáforos** têm uma fase por cruzamento, gravada pelo gerador. A lente, os motoristas e os pedestres leem a mesma conta.
- **Trânsito e gente** (`dc-traffic`) andam sobre o grafo de faixas e de calçadas do mapa, sem física, e são desenhados por instâncias (D-047, D-048).
- **O trânsito deixa passar** (D-131). Cada faixa diz para que lado os carros dela abrem. Em movimento abrem um terço, e na fila ou com o jogador chegando a mais de 45 km/h, tudo. Quem o vê no retrovisor não troca de faixa, e quem ia cruzar espera. Os números ficam no começo de `sim.rs`: `OPEN_M` (quanto abrem), `QUICK_MPS` (a partir de que velocidade notam) e `CUT_OFF_S` (quanto antes quem cruza espera).
- **Origem flutuante:** ainda não existe. O mapa atual cabe em cerca de 2 km a partir da origem. Entra quando ele crescer (fase 7): longe do zero, a precisão simples do Godot começa a tremer.

## Eventos

O núcleo publica eventos tipados (`Collision`, `PartInstalled`, `RaceFinished`, `MoneyChanged`...) num barramento. A ponte converte em sinais do Godot para a interface e o áudio. Nenhum sistema chama outro diretamente só para avisar algo.

## Interface

- Menus e telas são nós `Control` do Godot.
- A garagem usa MVVM de verdade: o [DcGarage](../game/crates/dc-bridge/src/garage.rs) em Rust expõe propriedades e o sinal `changed` (peças disponíveis, números antes e depois), e a [tela](../game/godot/garage/garage.gd) só exibe e envia comandos.
- As telas se trocam pelo [Trip](../game/godot/shared/trip.gd), que lembra de onde o jogador veio. Sair da garagem devolve o carro ao mesmo ponto da rua.

## Salvamento

- O estado do núcleo é serializável com `serde`, num formato de texto versionado.
- Cada versão do formato tem migração da anterior, então o save nunca quebra entre atualizações.

## Threads (máquina de referência: 6 núcleos / 12 threads)

| Thread | Faz |
|---|---|
| Principal (Godot) | Entrada, cena, interface |
| Física | Jolt + modelo do carro, 120 Hz |
| Trabalho (2 a 4) | Carregar e montar blocos do mapa, trânsito distante |
| Áudio | Mixagem (Godot) |

## Desempenho: orçamentos iniciais

Metas para a máquina de referência, a revisar quando houver medições:
- **Quadro:** 16,6 ms (60 fps) em 1080p.
- **Física:** até 4 ms por quadro.
- **RAM do jogo:** até 6 GB. **VRAM:** até 6 GB, dos 8 GB da placa.
- Sem travadas ao carregar blocos: todo carregamento é assíncrono.

## Multiplataforma

- Windows e Linux renderizam com Vulkan (Forward+); o macOS com Metal.
- A crate `dc-bridge` é compilada para cada alvo (Windows x64, Linux x64, macOS universal x64 + ARM).
- Integração contínua no GitHub Actions com as três plataformas. Para repositório público, os minutos são gratuitos. Para privado, há uma cota mensal, e minutos de macOS gastam mais da cota.
- **Ressalva do macOS:** distribuir sem a conta paga de desenvolvedor da Apple faz o sistema avisar que o app não é verificado, e o jogador precisa liberar nas configurações. Funciona de graça, com esse passo a mais.

## Pipeline de conteúdo

| Entrada | Ferramenta | Saída (em `generated/`) |
|---|---|---|
| OpenStreetMap (recorte da área) | `osm-import` | Ruas como malhas e curvas, calçadas, prédios por contorno e altura, grafo de trânsito |
| Modelo de elevação (SRTM/Copernicus) | `osm-import` | Relevo por bloco |
| Definições em TOML + código | `car-gen` | Carros em glTF, com rodas e portas separadas |
| Texturas CC0 (Poly Haven, ambientCG) | script de importação | Materiais do Godot |

Os geradores são determinísticos: a mesma versão com a mesma semente gera o mesmo arquivo. Por isso a saída não precisa ir para o git.
