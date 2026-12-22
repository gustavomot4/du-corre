# Catálogo de componentes

> O que já existe para reaproveitar, como um Storybook. **Antes de criar, procure aqui.** Ao criar algo que outra parte pode usar, acrescente uma linha no mesmo commit. Regras em [arquitetura.md](arquitetura.md#reaproveitamento-e-composição) (D-030).

Formato de cada linha: nome, onde está, o que faz, como usar, estado (`pronto`, `protótipo`, `planejado`).

## Jogo

Fase 0 em código. O que já existe:

| Componente | Onde | O que faz | Estado |
|---|---|---|---|
| `frame` | `game/crates/dc-core/src/frame.rs` | Contrato de eixos e unidades: `Vec3`, `UP` (+Y), `FORWARD` (−Z), `RIGHT` (+X), metros. Todo transform do jogo segue isto | pronto |
| `TestDrive` | `game/crates/dc-core/src/test_drive.rs` | Movimento cinemático de teste: acelerador e direção limitados a ±1, direção positiva vira à esquerda, erro tipado para passo de tempo inválido. Substituído pelo `Vehicle` na fase 1 | protótipo |
| `DcTestCube` | `game/crates/dc-bridge/src/lib.rs` | Nó `Node3D` em Rust que dirige com as setas; `drive(dt, acelerador, direção)` para testes | protótipo |
| `Vehicle` | `game/crates/dc-vehicle/src/vehicle.rs` | Um modelo de carro para todos: comandos e contatos das rodas entram, forças no referencial do carro saem. Suspensão com barra estabilizadora, pneus, transmissão em 4 subpassos (480 Hz) e camada simcade opcional (`AssistsSpec`: janela de esterço, contra-esterço, ABS, tração, estabilidade, downforce e derrapagem no freio de mão) | existe (fase 1) |
| `VehicleSpec` | `game/crates/dc-vehicle/src/spec.rs` e `game/data/cars/*.toml` | Ficha do carro em TOML (incluindo `[assists]` e `grip_scale` por eixo), validada ao carregar; deriva molas, amortecedores e cargas por roda da frequência e do centro de massa | existe (fase 1) |
| Pneu | `game/crates/dc-vehicle/src/tire.rs` | Fórmula mágica simplificada com escorregamento combinado e comprimento de relaxação (o carro parado fica parado sem caso especial) | existe (fase 1) |
| Motor e câmbio | `game/crates/dc-vehicle/src/powertrain.rs` | Curva de torque, freio-motor, embreagem automática na saída, câmbio automático pela velocidade da rua ou manual, ré pelo freio com o carro parado | existe (fase 1) |
| `DcCar` | `game/crates/dc-bridge/src/car.rs` | `RigidBody3D` em Rust: raio por roda, aplica as forças no Jolt, posiciona `WheelFL`…`WheelRR` e, se existirem, as pinças `Body/CaliperXX` e a `Body/ContactShadow`; `set_controls`, `speed_kmh`, `rpm`, `gear_label`, `throttle_pedal`, `brake_pedal`, `brake_light`, `reverse_light`, `reset_car` | existe (fase 1) |
| Carroceria do carro | `game/godot/cars/car_model.gd` | Fica no nó `Body`. Carrega a malha gerada (`model_paths`), põe corpo e rodas nos pivôs do `DcCar`, placas e sombra de contato, e liga freio, ré e faróis (`running_lights`). `set_weather(água, sujeira)` muda a pintura. Sem a malha, deixa o carro de caixas (D-044) | existe (fase 1) |
| Acabamento do carro | `game/godot/cars/finish/` | `car_finish.gd` dá a cada carro a própria paleta de pintura, vidro, borracha e luzes. Os três shaders são cópias exatas dos de `art/lab/`: mude lá e copie | existe (fase 1) |
| Luzes do carro provisório | `game/godot/cars/car_lights.gd` | Acende `TaillightL`/`R` e `ReverseLightL`/`R` do carro de caixas a partir dos sinais por passo do `DcCar` | existe (fase 1) |
| Teste da carroceria | `game/godot/tests/car_model.gd` | Confere sem janela a malha e a reserva sem ela, os pivôs, as pinças, a luz de freio, a sombra de contato e a roda fora da caixa na lombada | existe (fase 1) |
| Comandos de direção | `game/crates/dc-bridge/src/input.rs` | Ações `dc_*` de teclado e controle (zona morta curta de 5 % nos gatilhos `LT`/`RT` e 15 % nos analógicos), criadas só se o projeto não as tiver | existe (fase 1) |
| Pista de teste | `game/godot/tracks/test_track.tscn` | Piso plano de 3 km com grade de 1 e 10 m, reta e círculo de 60 m em shader, usado nas provas de calibração | existe (fase 1) |
| Circuito de teste | `game/godot/tracks/circuit.tscn` e `circuit_builder.gd` | Circuito fechado de 1,6 km gerado na carga (asfalto, zebras, taludes e colisão única), com subida a 15 m, descida, curva inclinada a 8°, grampo, "S", grama (`0.55`), paralelepípedo (`0.85`), trecho molhado (`0.60`), lombadas e pátio com slalom de cones e rampa | existe (fase 1) |
| Avenida dirigível | `tools/avenue-drive/` | Monta um projeto temporário que põe o `DcCar` nas cenas V02 a V07 de `art/lab/`, com colisores e aderência conforme a chuva; `--smoke` prova sem janela | existe (fase 1) |
| Estudo de HUD | `art/hud/` | Página com três propostas de painel sobre vídeo da avenida e telemetria real; `capture.py` grava, `build.py` monta | concluído (D-043) |
| HUD de direção | `game/godot/hud/driving_hud.tscn` | Junta velocímetro, mapa, aviso curto (`notify`) e menu de pausa em qualquer pista. Recebe `car_path` e, se houver ruas, `streets_path` (nó com `map_streets()` e `map_blocks()`) ou `set_streets()`. Encaixa nos cantos em qualquer formato de janela (D-043) | existe (fase 1) |
| Velocímetros | `game/godot/hud/gauges/` | `cup_gauge` (Copo, padrão), `blade_gauge` (Lâmina) e `closing_gauge` (Cerco), todos sobre `gauge.gd`. Leem só o `DriveState` e redesenham só o que mudou. Um novo entra em `GAUGES` e em `GameSettings.OPTIONS` | existe (fase 1) |
| Mapa do HUD | `game/godot/hud/map/` | `street_map.gd` nos três visuais. `street_mesh.gd` transforma ruas e prédios reais em uma malha montada uma vez; o shader `streets.gdshader` a posiciona pelo carro. Serve para as ruas do OpenStreetMap | existe (fase 1) |
| `GameSettings` | `game/godot/shared/settings/game_settings.gd` | Ajustes do jogador em `user://settings.cfg`, com opções válidas, padrão e sinal `changed`. `use()` troca o arquivo nos testes | existe (fase 1) |
| Menu de pausa | `game/godot/menu/pause_menu.tscn` | Esc ou Start. Pausa, com as páginas de ajustes e de comandos (`extra_commands` por pista), a garagem e a volta à tela inicial. Os dois últimos somem na avenida do laboratório, que não leva essas cenas | existe (fase 1) |
| `MenuList` | `game/godot/shared/ui/menu_list.gd` | Lista de menu por teclado, controle e mouse, com a faixa de seleção da marca: `add_action`, `add_choice` e `add_entry`, que aceita um texto ou uma cor à direita | existe (fase 1) |
| Desenho Vão | `game/godot/shared/ui/vao.gd` | Cores da noite, fonte `dc-vao` com reserva para o CI, texto com contorno escuro, brilho e camadas para telas desenhadas por código | existe (fase 1) |
| Teste do HUD | `game/godot/tests/hud.gd` | Confere sem janela o padrão Copo, os nove pares, o tamanho e a margem das peças, o menu por teclado e controle, o arquivo de ajustes e as peças dentro da tela | existe (fase 1) |
| Tema do Godot | `game/godot/shared/theme/vao_theme.tres` | Superfícies, bordas, barra primária e cantos da direção Vão gerados a partir de `art/brand/DESIGN.md` (D-039) | existe (fase 1) |
| Câmera de perseguição | `game/godot/camera/chase_camera.gd` | Segue a trajetória (vetor velocidade) nas derrapagens e acompanha rampas. Três distâncias, o capô e o banco do motorista (`dc_camera`), olhar em volta com o analógico direito ou o mouse e volta sozinha, olhar para trás (`dc_look_back`). Dinâmica: aproxima na frenagem forte, recua na aceleração, abre o campo de visão com a velocidade, inclina nas curvas e treme em alta, no piso áspero e nos trancos (`shake_scale = 0` desliga) | existe (fase 1) |
| Interior do carro | `game/godot/cars/cabin/cabin.gd` | Nó `Cabin` no carro. Carrega `hatch-cabin.glb` só quando a câmera chama `prepare()`, e sem o arquivo a vista de dentro não é oferecida. Move volante, câmbio, freio de mão, ponteiros, limpadores e a fitinha do espelho com o que o `DcCar` informa. Avisa com `occupied` e `wiped` | existe (fase 4) |
| Luz pelas janelas | `game/godot/cars/cabin/window_light.gdshaderinc` | `through_windows(ponto, direção)`: quanta luz de fora chega a um ponto da cabine. Segue as janelas do Hatch 03, então outro carro precisa das suas medidas | existe (fase 4) |
| Chuva no vidro | `game/godot/cars/cabin/windshield.gdshader` | Gotas que entortam a imagem, escorrem conforme a velocidade e somem no arco dos limpadores | existe (fase 4) |
| Retrovisores | `game/godot/cars/cabin/rear_view.gd` e `mirror.gdshader` | Uma câmera barata na traseira. Cada espelho procura nela a direção que reflete, então mexer a cabeça mexe a imagem | existe (fase 4) |
| Teste do interior | `game/godot/tests/cabin.gd` | Confere sem janela a troca entre dentro e fora, volante, ponteiros, freio de mão, limpadores e o jogo sem a malha | existe (fase 4) |
| Efeitos do carro | `game/godot/feedback/car_feedback.tscn` | Junta vibração, marcas, fumaça e som em uma cena só, aplica o volume dos ajustes e abafa tudo quando o jogador está dentro do carro. Ponha na pista com o nome `Feedback` e aponte `car_path` para o `DcCar` | existe (fase 1) |
| Dano do carro | `game/crates/dc-vehicle/src/damage.rs` e `bodywork.rs` | `Damage::take(Hit)` guarda a pancada e diz o que amassou, quebrou ou caiu. `Panel` aplica os amassados aos vértices de uma malha. Serve a qualquer carro com frente em −Z | existe (fase 6) |
| `DcBodywork` | `game/crates/dc-bridge/src/bodywork.rs` | Amassa as malhas do carro sem travar: `adopt(malha)`, `show(carro)` e `draw()` a cada quadro, até devolver falso | existe (fase 6) |
| Batida no `DcCar` | `game/crates/dc-bridge/src/car.rs` | Sinal `damaged(crash)`, `damage_report()`, `take_hit()`, `repair()` e `set_damage_mode(amassa, estraga)` | existe (fase 6) |
| Vapor e fumaça do motor | `game/godot/feedback/engine_smoke.gd` | Radiador furado solta vapor, motor ruim solta fumaça escura. Vem na cena `Feedback` | existe (fase 6) |
| Fumaça em flocos | `game/godot/feedback/puffs.gd` | Emissor pronto com o `puff.gdshader`, usado pelos pneus e pelo motor | existe (fase 6) |
| Teste do dano | `game/godot/tests/damage.gd` | Bate de frente e de lado sem janela, salva, recarrega e conserta | existe (fase 6) |
| Marcas de pneu | `game/crates/dc-bridge/src/tyre_marks.rs` (`DcTyreMarks`) e `feedback/tyre_marks.gdshader` | Rastro escuro onde o pneu raspa, numa malha única de tamanho fixo que recicla os trechos mais velhos e envia à placa só o que mudou. Multiplica a cor do piso, sem luz própria. `clear()` apaga tudo | existe (fase 1) |
| Fumaça dos pneus | `game/godot/feedback/tyre_smoke.gd` e `puff.gdshader` | Fumaça no seco, borrifo no molhado e poeira na grama, por roda. Lê `tyre_slide`, `tyre_load`, `tyre_wet`, `tyre_loose` e `tyre_point` do `DcCar`; água e terra saem da aderência e da aspereza do piso (`dc_grip` e `dc_roughness`) | existe (fase 1) |
| Síntese de som | `game/crates/dc-audio/` | Calcula os sons do carro por código, sem gravação: motor em 13 rotações com e sem carga, canto e raspagem de pneu, rolagem, paralelepípedo, vento, engate e batida, além da chuva na rua e no teto e do limpador. Só `std`, mesma semente, mesmo som. `cargo run --release -p dc-audio --example render` grava tudo em `generated/audio/` | existe (fase 1) |
| `DcCarSound` | `game/crates/dc-bridge/src/car_sound.rs` | Toca os sons do carro do jogador. Sintetiza fora da thread principal e, a cada quadro, muda só volume e tom. As 26 faixas do motor giram juntas, travadas em fase. `exhaust` vai do escape original ao aberto. `level("engine")` e os outros nomes servem aos testes | existe (fase 1) |
| `DcRainSound` | `game/crates/dc-bridge/src/rain_sound.rs` | Chuva em volta de quem ouve. `rain` diz quanto chove e `inside` troca a rua pelo teto do carro. `wipe()` toca uma passada do limpador | existe (fase 4) |
| Mapa em blocos | `game/crates/dc-world/` | Formato dos blocos de 256 m, grafo de ruas, regra de quais blocos ter em volta do carro (`Ring`), leitura em threads (`Loader`), rota por nome de rua (`StreetGraph::along`) e o mapa de luz dos postes (`LampMap`). Sem Godot. `cargo run -p dc-world --example toy_map -- <pasta>` escreve um mapa inventado para testes | existe (fase 2) |
| Gerador do mapa | `tools/osm-import/` | Transforma o OpenStreetMap e o relevo do Copernicus nos blocos de `dc-world`: ruas, calçadas, prédios, lojas, faixas, árvores, postes, semáforos e viadutos. Saída idêntica para a mesma entrada. `build`, `verify` (procura buracos e objetos fora do lugar) e `preview` (imagem sem GPU). [Comandos e limites](../tools/osm-import/README.md) | existe (fase 2) |
| Trânsito | `game/crates/dc-traffic/`, `DcTraffic` em `game/crates/dc-bridge/src/traffic.rs` | Faixas e conversões tiradas do grafo de ruas, motoristas que seguem o da frente, param no semáforo, dão a vez e desviam do jogador, e vagas ocupadas. A ponte desenha tudo por instâncias e dá corpo físico só a quem está perto. `cargo run --release -p dc-traffic --example rush -- <mapa>` mede o fluxo sem o Godot | existe (fase 2) |
| Pedestres | `game/crates/dc-traffic/src/people.rs`, `game/crates/dc-world/src/walks.rs`, `game/crates/dc-bridge/src/crowd.rs`, `game/godot/world/people_mesh.gd` e `people.gdshader` | Gente que anda pela calçada, espera o semáforo, atravessa na faixa e foge do jogador. Os caminhos saem de `walks.bin`, escrito pelo gerador do mapa. Um corpo só, com cerca de 2.800 triângulos: o shader escolhe roupa, cabelo, bolsa e guarda-chuva e move pernas e braços | existe (fase 2) |
| Carros do trânsito | `game/godot/world/traffic_cars.gd`, `traffic_car.gdshader`, `traffic_ground.gdshader` e `traffic_sound.gd` | Hatch, sedã, van, picape, táxi e ônibus com cerca de mil triângulos cada. Vidros, lanternas, placas e portas são desenhados no shader. Facho, reflexo no molhado e brilho dos faróis sem luz real | existe (fase 2) |
| `DcWorld` | `game/crates/dc-bridge/src/world.rs` | Nó que carrega o mapa em volta do carro, com orçamento de tempo por quadro (`budget_ms`). `follow(carro)`, `load_around(ponto)`, `route_along(rua, de, sentido)`, `street_at`, `nearest_road`, `lamps_near`, `take_stats`. Serve de fonte de ruas para o HUD | existe (fase 2) |
| Cena da cidade | `game/godot/world/paulista.tscn` | A Paulista gerada, com noite, chuva, postes, faróis e HUD. Sem o mapa em `generated/world/paulista/`, volta para o circuito. `F1` clima, `F2` dia e noite, `Home` início | existe (fase 2) |
| Materiais da cidade | `game/godot/world/city_materials.gd` | Um material por `Surface`, desenhado a partir da posição no mundo, com chuva, luz dos postes e reflexo no molhado. As fachadas leem os dados do prédio na cor do vértice (`facade.gdshader`) e mostram cômodos atrás das janelas acesas. Pilares e vigas usam a cor do mapa (`paint.gdshaderinc`), e o museu suspenso tem o próprio vidro | existe (fase 2) |
| Objetos de rua | `game/godot/world/prop_meshes.gd` | Árvores, postes, semáforos com ciclo, postes de fiação e pontos de ônibus, feitos no carregamento e desenhados em lote por bloco | existe (fase 2) |
| Objetos leves da calçada | `game/godot/world/thing_meshes.gd` | Lixeira, sacos de lixo, placas, orelhão e cone, na ordem de `PropKind`. Um tipo novo entra aqui e em `dc-world` (`PropKind::loose`, com peso e tamanho), além do hábito no `osm-import` | existe (fase 6) |
| Malhas por código | `game/godot/world/mesh_tools.gd` | Tubo, caixa, ovo e placa sobre um `SurfaceTool`, com cor por vértice. Use ao desenhar qualquer objeto de rua | existe (fase 6) |
| Destroços | `game/godot/world/debris.gd` | Nó `Debris` da cidade. Ouve o sinal `knocked` do `DcWorld`, faz o objeto voar, toca o som e risca o carro. Recicla 18 corpos | existe (fase 6) |
| Postes e pancadas na rua | `game/crates/dc-bridge/src/street_things.rs` | `posts` junta postes e troncos de um bloco em um corpo só. `Striker` diz se um carro encosta em um objeto. No `DcWorld`: `strikes(carro)` inscreve um carro, `things()` lista o que está de pé | existe (fase 6) |
| `DcKnockSound` | `game/crates/dc-bridge/src/knock_sound.rs` e `Knock` em `dc-audio` | `stream(tipo)` devolve o barulho de cada objeto leve, calculado uma vez | existe (fase 6) |
| Teste da calçada | `game/godot/tests/sidewalk.gd` | Bate em um objeto de cada tipo e em um poste, sem janela | existe (fase 6) |
| Letreiros | `game/godot/world/shop_signs.gd` | Nomes das lojas em um atlas só, desenhado na carga com a fonte da marca. Cada fachada pega o seu recorte | existe (fase 2) |
| Abertura | `game/godot/world/opening_curtain.gd` | Cobre a tela enquanto a cidade carrega, com o nome da rua e os créditos do OpenStreetMap e do Copernicus | existe (fase 2) |
| Peças do carro | `game/crates/dc-tuning/` e `game/data/parts/` | Lê as peças (`Catalog`), monta o carro (`install`), calcula os números da tela (`Figures`) e guarda a montagem (`Setup`, com versão). Peça nova é um TOML novo na pasta do encaixe. `cargo run -p dc-tuning --example figures` imprime a tabela de equilíbrio | existe (fase 3) |
| `DcGarage` | `game/crates/dc-bridge/src/garage.rs` | O ViewModel da garagem: encaixes, prateleira, números com e sem a peça, pintura e o sinal `changed`. `DcCar.wear(garagem)` veste o carro e `try_on` prova uma peça sem instalar | existe (fase 3) |
| Garagem do jogador | `game/godot/shared/garage/player_garage.gd` | A única garagem da partida, salva em `user://garage.toml`. `dress(carro)` aplica física, som e visual. Testes usam `PlayerGarage.use(PlayerGarage.new(""))` para não tocar no arquivo do jogador | existe (fase 3) |
| Carro do jogador | `game/godot/cars/player_car.gd` | Nó que veste o carro da cena com a garagem do jogador e acompanha as trocas | existe (fase 3) |
| Visual das peças | `game/godot/cars/part_meshes.gd` | Rodas (ferro, estrela, colmeia, turbina) e ponteiras (larga, dupla, reta) feitas na carga, no tamanho da roda do carro | existe (fase 3) |
| Tela da garagem | `game/godot/garage/garage.tscn` | Encaixes, prateleira, pintura e números com a diferença ao lado. A câmera (`orbit_camera.gd`) vai até a peça e desconta os painéis do enquadramento. O cenário sai de `workshop.gd`. `W` ou `RT` acelera o motor parado | existe (fase 3) |
| `Trip` | `game/godot/shared/trip.gd` | Troca de cena: cidade, circuito, tela inicial e garagem. Lembra a cena e o ponto do carro para voltar | existe (fase 3) |
| Regras da carreira | `game/crates/dc-career/` e `game/data/career/` | Dinheiro em centavos, respeito, entregas (`DeliveryRun`), rachas (`RaceRun`), dia de pista (`TrackDay`), relógio, compras e salvamento com versão (`Career`). `Dispatch` monta as ofertas sobre o mapa. Carga e rival novos são entradas nos TOML. `cargo run -p dc-career --example week -- <mapa>` simula uma semana e imprime ganhos e tempos | existe (fase 5) |
| Caminhos na cidade | `game/crates/dc-world/src/reach.rs` | `StreetGraph::reach(de, sentido)` calcula de uma vez os caminhos a partir de um ponto. `drive_to` devolve a linha da faixa com as esquinas arredondadas, ao lado dos carros estacionados. `stops` lista onde dá para encostar | existe (fase 5) |
| `DcCareer` | `game/crates/dc-bridge/src/career.rs` | O ViewModel da carreira: `status`, `deliveries`, `races`, `way`, `step_delivery`, `step_race`, `step_track`, `buy_part`, `saved` e o sinal `changed` | existe (fase 5) |
| Carreira do jogador | `game/godot/shared/career/player_career.gd` | A carreira aberta e o carro dela, salvos em `user://career.toml`. `active()` é nulo no modo livre. Testes trocam `PlayerCareer.file` | existe (fase 5) |
| Carreira na cidade | `game/godot/career/city_career.gd` | Nó da cena da cidade que conduz entrega e racha. Usa o bipe (`pager.gd`, com o mapa em `way_sheet.gd`), a faixa do topo (`job_band.gd`), a marca na rua (`job_marker.gd`), o cartão de resultado (`result_card.gd`) e o rival (`rival.gd`). Os textos ficam juntos em `career_texts.gd` | existe (fase 5) |
| Dia de pista | `game/godot/career/track_day.gd` | Nó do circuito que cronometra as três voltas quando o jogador vem do bipe | existe (fase 5) |
| `SaveFile` | `game/godot/shared/save_file.gd` | Lê e grava texto do jogador sem risco de arquivo pela metade, e põe de lado o que não consegue ler | existe (fase 5) |
| Teste da carreira | `game/godot/tests/career.gd` | Um dia inteiro sem janela: pega um corre, o piloto automático busca e entrega, a loja cobra, o racha acontece e o arquivo traz tudo de volta | existe (fase 5) |
| Tela inicial | `game/godot/menu/title.tscn` | Cena principal do jogo. Usa a cidade ou o circuito como palco, com a câmera em volta do carro, e desliza para a câmera de direção no BORA | existe (fase 3) |
| Páginas de menu | `game/godot/menu/settings_rows.gd` e `commands_page.gd` | Ajustes e lista de comandos, iguais na tela inicial e na pausa | existe (fase 3) |
| Testes da garagem e da tela inicial | `game/godot/tests/garage.gd` e `title.gd` | O primeiro instala e prova peças, mede a arrancada e confere altura, rodas e arquivo salvo. O segundo abre a tela, começa a dirigir, vai à garagem e volta | existe |
| Teste dos efeitos | `game/godot/tests/feedback.gd` | Confere sem janela que rodar não deixa rastro, que a derrapagem solta fumaça, borrifo ou poeira conforme o piso e que o som acompanha | existe (fase 1) |
| Vibração do controle | `game/godot/feedback/rumble.gd` | Motor leve com o pneu escorregando e o piso áspero, motor forte nos trancos (lombada, zebra, pouso, batida). `enabled` e `strength` para o futuro menu | existe (fase 1) |
| Sensações do carro | `game/crates/dc-bridge/src/car.rs` (`Feel`) | Aceleração do corpo suavizada, tranco e aspereza média do piso sob as rodas, calculados a cada passo em Rust para a câmera e a vibração. A aspereza vem do metadado `dc_roughness` (0 a 1) do colisor | existe (fase 1) |
| Teste de câmera | `game/godot/tests/camera.gd` | Confere sem janela que a câmera aproxima na frenagem, olha para trás, gira com o analógico e volta, e percorre as quatro vistas | existe (fase 1) |
| Teste de direção | `game/godot/tests/drive.gd` | Dirige o hatch sem janela na pista plana e confere repouso, 0 a 100, frenagem reta, curva e derrapagem no freio de mão | existe (fase 1) |
| `Driver` | `game/crates/dc-vehicle/src/driver.rs` | Quem dirige o carro: o jogador, o piloto automático e, depois, o trânsito e a polícia entregam os mesmos `Controls` ao mesmo `Vehicle`. `DriverView` é o que o piloto vê (posição, frente, direita e velocidade no mundo) | existe (fase 1) |
| `Autopilot` | `game/crates/dc-vehicle/src/driver.rs` | Segue uma `Route` por perseguição pura (mira um ponto à frente, que se afasta com a velocidade) e controla acelerador e freio pelo perfil da rota; no fim de rota aberta segura no freio de mão, porque o pé no freio parado engata a ré. No Godot: `DcCar.follow_route`, `limit_route_speed`, `route_progress`, `route_offset` | existe (fase 1) |
| `Route` | `game/crates/dc-vehicle/src/route.rs` | Trajeto reamostrado a cada metro, aberto ou fechado: ponto mais próximo com janela em torno da última posição, raio das curvas e perfil de velocidade com a frenagem para cada curva e limite à frente (`SpeedPlan`) | existe (fase 1) |
| Teste de volta | `game/godot/tests/lap.gd` | Entrega o circuito ao `Autopilot` do carro, limita a velocidade nas lombadas e confere a volta inteira pelo CI sem sair da pista nem capotar | existe (fase 1) |
| Teste da ponte | `game/godot/tests/smoke.gd` | Carrega a extensão sem janela e confere frente, curva e recusa de passo inválido; usado pelo CI | pronto |

Os componentes previstos, para que ninguém crie um segundo com outro nome:

| Componente | Onde vai ficar | O que faz | Estado |
|---|---|---|---|
| `car.tscn` | `game/godot/cars/` | Cena base de qualquer carro: corpo, quatro rodas, luzes, som. Hoje há só o [hatch de teste](../game/godot/cars/test_hatch.tscn) | planejado (fase 1) |

## Ferramentas e pipeline

| Componente | Onde | O que faz | Como usar | Estado |
|---|---|---|---|---|
| Biblioteca de referências | [sync.py](../tools/references/README.md) | Localiza, baixa e valida revisões para estudo em `generated/references/` | `python tools/references/sync.py --list` e [guia por tarefa](../ag/references/README.md) | pronto |
| Gerador da marca | [gerar.py](../art/brand/gerar.py) | Fonte Du Corre Vão (TTF e WOFF2), logos, símbolo e ícone (PNG e ICO) | `python art/brand/gerar.py` | pronto |
| Tokens da marca | [DESIGN.md](../art/brand/DESIGN.md) | Cores de noite e dia, letras, cantos e espaçamento, com contraste calculado | Fonte única para o tema do Godot e qualquer página | pronto |
| Hatch 03 | [hatch-v3/hatch.js](../art/cars/hatch-v3/hatch.js) | Hatch de cinco portas por código, exporta GLB. Referência visual aceita (D-028) | Ver o [README do Hatch 03](../art/cars/hatch-v3/README.md) | protótipo |
| Menu Vão dos hatches | [vao.py](../art/cars/vao.py) | Composição em 1440 × 900 e captura com prova de foco. Cada hatch informa as posições de rodas e lanternas | Na pasta do estudo, `python compose.py` e `python show.py` após o render | protótipo |
| Hatch web | [car.js](../art/cars/hatch-web/car.js) | Primeiro hatch procedural, em Three.js, com versões básico, completo e esportivo | Abrir `art/cars/hatch-web/index.html` | protótipo |
| Render de carro | [render.html](../art/cars/render.html) | Um quadro do hatch com cor, versão, luz e câmera por parâmetro na URL | `render.html?cor=%23hex&v=esportivo&luz=giroflex&cam=x,y,z` no Chrome sem janela | protótipo |
| Bancada de medição | [tools/visual-bench/](../tools/visual-bench/README.md) | Tempo de cada quadro, GPU e chamadas de desenho da bancada visual numa janela real; relatório com mediana, p95, p99, 1% low, comparação com a base e recusas | `python tools/visual-bench/bench.py --rodada NOME --scenarios chase-rain,tour-dry` | pronto (C1) |
| Relatório de quadros | [tools/visual-bench/report.py](../tools/visual-bench/report.py) | Estatísticas e validação de qualquer CSV `index,time_ms,frame_ms,gpu_ms,render_cpu_ms,draw_calls`; reaproveitar no benchmark da fase 1 | `python tools/visual-bench/report.py generated/visual-bench/NOME` | pronto |

## De fora do projeto

| Ferramenta | Onde | Para quê |
|---|---|---|
| kit-frontend | `C:\Users\gusta\Desktop\kit-frontend\skill\kit-frontend` (local, não versionado aqui) | Paletas (`paleta.mjs`), contraste (`contraste.mjs`), prova de logo (`prancha-marca.mjs`), conferência de marca (`conferir-marca.mjs`) e verificação de página (`verificar.mjs`) |

## Coordenação de agentes

[Swarm](../.agents/skills/swarm/SKILL.md) é a skill local de orquestração. Use `$swarm` ou consulte o arquivo diretamente para distribuir especialidades, modelos, esforço, propriedade de arquivos e validação. O catálogo vem da sessão.

## Bibliotecas de fora

Antes de escrever algo, veja se uma biblioteca já adotada resolve: a tabela com crate e fase está em [arquitetura.md](arquitetura.md#bibliotecas-de-fora-d-033), e a avaliação de cada uma em [repositorios.md](repositorios.md) (D-033).

## Laboratório de arte (D-035)

- [Cena e controles](../art/lab/lab.gd) montam a rua com MultiMesh e instanciam o GLB original. Uso experimental separado da ponte.
- [Piso molhado](../art/lab/wet.gdshader) recebe os três mapas do asfalto e umidade. Candidato a recurso compartilhado após V02.
- [Lançador](../art/lab/run.py) verifica ferramentas e mapas e executa a cena. O medidor do Claude pode chamar `--prepare` para reutilizar o cache.

- [Drenagem da bancada](../art/lab/drainage.gd) instancia tampas, aberturas e grelhas com as mesmas unidades da pista. A sarjeta é um material de superfície do shader.
- [Quarteirão V03](../art/lab/block.gd) estende a cena V02. A [calçada](../art/lab/sidewalk.gd) gera guia, curva, passeio, piso tátil e rebaixos. O [material](../art/lab/walk.gdshader) reaproveita os mapas do concreto.
- [Inspeção da malha](../art/lab/check_block.gd) e [planta](../art/lab/plan.py) conferem cotas e contatos. [Instruções e volumes](../art/lab/README.md#medidas-e-integração-com-o-claude).
- [Padaria V04](../art/lab/bakery.gd) coordena expediente, passeio, luz na pista e chuva. O [montador](../art/lab/bakehouse.gd) agrupa caixas por material e separa porta, persianas e mesas. Os [acabamentos](../art/lab/bakery_surface.gdshader), o [vidro](../art/lab/bakery_glass.gdshader) e a [máscara de chuva](../art/lab/sheltered_rain.gdshader) usam a escala da loja em metros.
- [Vitrine](../art/lab/pastries.gd) com [casca dos pães](../art/lab/crust.gdshader), [balcão e louça](../art/lab/backbar.gd) e [móveis da calçada](../art/lab/terrace.gd) geram as malhas de detalhe na montagem da cena.
- [Avenida V05](../art/lab/district.gd) distribui lotes em metros. O [montador de fachadas](../art/lab/frontage.gd) transforma e agrupa as peças. [Térreo](../art/lab/street_level.gd), [vitrines](../art/lab/storefronts.gd) e [moradias](../art/lab/housing.gd) compartilham [revestimentos](../art/lab/rendered_wall.gdshader) e [janelas com profundidade aparente](../art/lab/rooms.gdshader).
- [Hatch 03 na avenida V08](../art/lab/README.md#hatch-03-na-avenida-v08) combina o [gerador de pista](../art/cars/hatch-v3/road.cjs), a [prova de folga](../art/cars/hatch-v3/fit.py) e o [acabamento por carro](../art/lab/auto_finish.gd). A [montagem](../art/lab/motor/run.py) usa o adaptador de direção com ficha local. [Nós, materiais e limites](../ag/references/carro.md#montagem-v08).
- [Noite Paulista V07](../art/lab/night.gd) usa a rede e os acessos da V06. [Postes](../art/lab/night_lamps.gd) sincronizam a lente, a cor das gotas e o reflexo nos três esquemas. [Trânsito de teste](../art/lab/night_traffic.gd) isola os materiais de dois carros do GLB original. [Pedestre](../art/lab/walker.gd) monta o corpo e o guarda-chuva e controla os apoios na faixa. [Controles e provas](../art/lab/README.md#noite-paulista-v07).
- [Avenida V06](../art/lab/streetscape.gd) herda a V05. O [mobiliário](../art/lab/furniture.gd) reaproveita o montador de fachadas para medir os volumes antes de agrupar as peças. A [rede](../art/lab/power_grid.gd) liga apoios reais e mantém a ordem das luzes. As [árvores](../art/lab/canopy.gd) compartilham tronco, [casca](../art/lab/canopy_bark.gdshader) e [vento](../art/lab/canopy.gdshader) nas duas distâncias. [Comandos e provas](../art/lab/README.md#mobiliário-e-vegetação-v06).
- [Bar](../art/lab/snack_bar.gd), [borracharia](../art/lab/workshop.gd) e [mural de esquina](../art/lab/viaduct.gdshader) são os módulos especiais da V05. O bar reaproveita os perfis de revolução da louça da padaria. [Teclas e capturas](../art/lab/README.md#arquitetura-v05).
