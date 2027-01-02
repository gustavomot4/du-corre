# Glossário

Termos de desenvolvimento de jogos usados neste projeto, com a comparação mais próxima de sistemas comuns quando existe.

| Termo | O que é | Paralelo em sistemas |
|---|---|---|
| **Laço do jogo** (game loop) | Ciclo que se repete a cada quadro: ler entrada, atualizar a simulação, desenhar | O loop de eventos de uma aplicação |
| **Quadro** (frame) | Uma imagem desenhada. 60 fps = um quadro a cada 16,6 ms | — |
| **Passo fixo** (fixed timestep) | A física avança sempre o mesmo intervalo (ex.: 1/120 s), independente dos fps | Um job agendado em intervalo fixo |
| **Interpolação** | Desenhar entre dois passos de física para o movimento ficar suave | — |
| **Núcleo de simulação** | A lógica do jogo sem nada de gráfico | O Model do MVVM / a camada de domínio |
| **Ponte** | Código que liga o núcleo ao motor | O ViewModel |
| **Nó** (node) | Unidade básica do Godot: tudo na cena é um nó numa árvore | Um componente de interface |
| **Cena** (`.tscn`) | Um conjunto de nós salvo em texto, reutilizável | Um componente composto |
| **gdext** | Biblioteca que permite escrever nós do Godot em Rust | Um binding/SDK |
| **Jolt** | Motor de física integrado ao Godot (colisões, corpos rígidos) | Uma biblioteca de infraestrutura |
| **Corpo rígido** | Objeto que a física move por forças, sem se deformar | — |
| **Raycast** | "Raio" lançado para saber onde ele bate (usado para achar o chão sob cada roda) | Uma consulta espacial |
| **Pacejka** | Família de fórmulas que descrevem quanto um pneu agarra conforme escorrega | Um modelo de cálculo |
| **Simcade** | Meio-termo entre simulador e arcade | — |
| **Bloco** (chunk) | Pedaço do mapa (aqui 256 × 256 m) carregado e descarregado conforme o jogador anda | Paginação / lazy loading |
| **LOD** | Versões mais simples de um objeto para quando está longe | Thumbnails em vez da imagem cheia |
| **HLOD** | LOD de um grupo inteiro (um quarteirão vira uma malha só lá longe) | Agregação |
| **Culling** | Não desenhar o que está fora da tela ou escondido | Filtrar antes de buscar |
| **Draw call** | Cada pedido de desenho à placa de vídeo; muitos deixam o jogo lento | Uma requisição de rede: melhor agrupar |
| **Origem flutuante** | Deslocar o mundo de volta para perto do zero quando o jogador vai longe, para não perder precisão numérica | — |
| **Barramento de eventos** | Sistemas publicam eventos e outros escutam, sem se conhecerem | Pub/sub, filas de mensagens |
| **Pipeline de conteúdo** | Ferramentas que transformam dados brutos (mapa, definições) em arquivos prontos para o jogo | ETL |
| **Gerador determinístico** | Mesma entrada e semente produzem sempre o mesmo resultado | Função pura / build reproduzível |
| **glTF / GLB** | Formato aberto de modelos 3D, lido pelo Godot | O "JSON" dos modelos 3D |
| **Profiler** | Ferramenta que mede onde o tempo e a memória são gastos | APM / tracing |
| **Integração contínua** (CI) | Compilar e testar automaticamente a cada envio ao GitHub | O mesmo de sistemas |

## Domínio do jogo: português → código

Um nome por conceito, em todo o código (D-031). Termo novo entra aqui antes de entrar no código.

| No jogo e na documentação | No código | Observação |
|---|---|---|
| corre, trampo (o trabalho do dia) | `job` | Entrega é um tipo de `job` |
| entrega | `delivery` | |
| cliente | `client` | |
| racha | `race` | Corrida ilegal na rua, à noite, contra um rival |
| rival | `rival` | Quem o jogador desafia. A lista fica em `game/data/career/rivals.toml` |
| rachador | `racer` | Quem roda pela cidade no meio do trânsito e aceita racha na hora. A lista fica em `game/data/career/racers.toml` |
| bipe | `pager` | O aparelho onde chegam corres e rachas |
| mapa da cidade | `city_map` | O mapa de tela cheia (D-097). O pequeno, no painel, é `street_map` |
| ponto do jogador | `player_points` | O que o jogador guardou no mapa. O destino do momento é `target` |
| dia de pista | `track_day` | A corrida legal: três voltas no circuito, pagas por medalha (`medal`) |
| fuga, perseguição | `pursuit` | Do lado da polícia; o sistema todo se chama assim |
| polícia, os home | `police` | |
| viatura em perseguição | `unit` | É um `DcCar` com giroflex e um `Chaser` ao volante |
| viatura de ronda | `patrol` | Carro do trânsito que observa o jogador |
| desconfiança | `suspicion` | De 0 a 1, o quanto a ronda já viu |
| infração | `offence` | Uma linha da multa (`ticket`) |
| giroflex | `lightbar` | |
| nível de procura | `level` | De 1 a 3, quantas viaturas vêm |
| multa | `fine` | |
| pontos na carteira | `licence` | Zeram aos 40, com a reciclagem (`course`) |
| fiança, pátio | `bail`, `yard` | Só nos níveis que dão cadeia |
| carreira | `career` | |
| missão | `mission` | Qualquer atividade com início e fim: `job`, `race`, `track_day` |
| respeito (a reputação) | `respect` | Sobe com racha vencido e medalha, desce com derrota |
| dinheiro, saldo | `money`, `balance_cents` | Sempre em centavos inteiros |
| garagem | `garage` | Onde o jogador guarda e mexe nos carros |
| oficina, loja de peças | `shop` | |
| encaixe, peça, estilo | `slot`, `part`, `style` | O estilo é o nome do desenho da peça, sem os números |
| regulagem, acerto | `knob`, `tune` | Altura, cambagem, pressão. Gira em passos |
| cor de alguma coisa do carro | `tint` | A lata de tinta é `paint` |
| envelopamento, adesivo | `wrap` | |
| nota e classe do carro | `rating`, `class` | Até 999, de D a S. Abaixo de 100, só quem demora para embalar, como a Kombi |
| piloto (quem dirige) | `driver` | Jogador ou IA; compõe com o carro |
| jogador | `player` | |
| carro, veículo | `vehicle` | `car` só em nome de cena e de nó (`car.tscn`, `DcCar`) |
| marca (fictícia) | `brand` | |
| modelo | `model` | |
| versão (básico, completo, esportivo) | `trim` | |
| chassi | `chassis` | A base onde as peças encaixam |
| peça | `part` | Nunca `piece`, `component` nem `item` |
| encaixe | `slot` | |
| carroceria | `body` | |
| pintura | `paint` | |
| motor | `engine` | |
| câmbio | `gearbox` | |
| marcha | `gear` | |
| embreagem | `clutch` | |
| diferencial | `differential` | |
| suspensão | `suspension` | |
| mola | `spring` | |
| amortecedor | `damper` | |
| freio | `brake` | |
| roda | `wheel` | |
| pneu | `tire` | Grafia americana |
| escape | `exhaust` | |
| admissão | `intake` | |
| aderência | `grip` | |
| desgaste | `wear` | |
| dano | `damage` | Do carro inteiro. Uma batida é `crash` |
| pancada | `hit` | O que o núcleo recebe de um contato |
| amassado | `dent` | |
| lataria | `bodywork` | |
| conserto | `repair` | `Mechanical` ou `Bodywork` |
| objeto leve da calçada | `loose thing` | Lixeira, saco de lixo, placa, orelhão e cone |
| destroço | `debris` | O objeto leve depois de atingido |
| piso (asfalto, paralelepípedo...) | `surface` | |
| trânsito | `traffic` | |
| rua | `street` | |
| bairro | `district` | |
| bloco do mapa | `chunk` | |
| tela inicial | `title_screen` | |
| câmera de perseguição (3ª pessoa) | `chase_camera` | |
| câmera de capô | `hood_camera` | |
| câmera de dentro | `cockpit_camera` | |
| interior do carro, cabine | `cabin` | |
| painel do carro | `dash` | |
| volante | `steering_wheel` | |
| retrovisor | `mirror` | |
| limpador de para-brisa | `wiper` | |
| salvamento | `save` | |

## Siglas permitidas

Só estas aparecem sem estar por extenso. No código, escritas como palavra (`Hud`, `Lod`). Sigla nova entra aqui antes de ser usada.

| Sigla | Significa |
|---|---|
| ABS | freio antitravamento |
| AI | inteligência artificial (no código; na documentação, IA) |
| CI | integração contínua |
| ESC | controle de estabilidade |
| FOV | campo de visão da câmera |
| glTF, GLB | formato de modelo 3D |
| HLOD | nível de detalhe de um grupo de objetos |
| HUD | informações sobre a imagem do jogo (velocímetro, mapa, saldo) |
| LOD | nível de detalhe |
| OSM | OpenStreetMap |
| RPM | rotações por minuto |
| SI | Sistema Internacional de unidades |
| TCS | controle de tração |
| UI | interface |
