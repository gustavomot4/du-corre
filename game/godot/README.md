# Projeto Godot do Du Corre

Projeto principal do jogo em Godot 4.8 (Forward+). A lógica fica em Rust, em `game/crates/`. Esta pasta guarda cenas, shaders e interface. A biblioteca Rust entra pelo [dc.gdextension](dc.gdextension), que aponta para `../target/debug` ou `../target/release` (D-039).

## Estado: fases 1 e 2 prontas, garagem, interior, carreira, dano e polícia em teste

A [cena principal](menu/title.tscn) é a tela inicial. Atrás do menu está a [cidade](world/paulista.tscn), já carregada, com o carro do jogador parado na rua. BORA começa a dirigir ali mesmo. Sem o mapa gerado, o fundo é o circuito. O mapa sai do [osm-import](../../tools/osm-import/README.md).

## Corrida rápida e Tela dividida

Na tela inicial, escolha uma das duas opções. Troque de aba com Q e E ou LB e RB sem perder a pista selecionada. As duas usam a [mesma sala](party/circuit_party.gd). O teclado vale por uma pessoa. Cada controle adicional vale por outra, até quatro no total.

1. Escolha a pista e confirme com Enter ou A. Na Corrida rápida você já entra. Na Tela dividida cada pessoa entra com Enter ou A.
2. Antes de largar, outra pessoa pode entrar com seu próprio dispositivo. Use esquerda e direita para escolher carro, cima e baixo para a cor. Confirme de novo.
3. Depois de confirmar, J1 muda as voltas com esquerda e direita (1 a 10 nas urbanas) e os rivais com cima e baixo (0, 3 ou 6, até oito carros no total). Com todos prontos, J1 aperta Enter ou A para largar.
4. Siga as setas verdes. R ou Back retorna ao último ponto de controle. Esc ou Start pausa. A revanche mantém a pista e os carros. A prova não altera a garagem nem a carreira.

As seis [voltas](party/courses.gd) usam a malha de ruas da Paulista, Brasilândia e Itaquera. A lista mostra apenas percursos que fecham no mapa disponível e a pista de teste. A pista urbana usa os mesmos blocos da cidade, sem trânsito, carros estacionados ou polícia. A linha de corrida vem dos cruzamentos e da altura do asfalto. Em viadutos, só saídas conectadas no mesmo cruzamento recebem bloqueios.

## Garagem

A [garagem](garage/garage.tscn) abre pela tela inicial ou pela pausa. A primeira página é uma fita de fotos com sete grupos: carros, motor, rodas, lataria, pintura, luzes e interior. O conserto só aparece com o carro batido. Dentro de cada grupo, Q e E (ou LB e RB) trocam de aba, e o acerto aparece quando há o que regular. Cada uma das 31 trocas aparece no carro, nos números, na curva do motor e no som. As cores do corpo, da segunda cor, das rodas, das pinças, do neon e do painel são escolhidas à parte. O acerto regula altura, molas, cambagem, freio, câmbio, turbina e asa, se a peça permitir. O nitro sai no F ou no B do controle. As peças são arquivos TOML em [data/parts](../data/parts/), uma pasta por encaixe. A montagem do jogador fica em `user://garage.toml`.

A [carreira](career/city_career.gd) é o modo padrão, e a linha MODO da tela inicial troca para o livre. O jogador começa com R$ 120 e o carro original. O bipe (Tab ou direcional para baixo) é uma fita de fotos com três entregas de cada vez: o cartão traz o caminho no mapa e o pagamento, e ao lado ficam a distância e o prazo. De dia há também o dia de pista, no circuito. De noite, os rachas, apostando dinheiro e respeito. O que se ganha compra peça na garagem. O relógio anda a cada trabalho, e o bipe também deixa esperar anoitecer ou amanhecer. Regras e valores ficam em `dc-career` e em [data/career](../data/career/). O progresso vai para `user://career.toml`, separado da garagem do modo livre.

**Bater amassa o carro.** A lataria dobra onde levou a pancada, faróis e vidros quebram, para-choque e retrovisor caem, e o carro perde motor, aderência e alinhamento, sem nunca parar de vez. O conserto fica na garagem, em CONSERTO, dividido em mecânica e lataria. Na carreira ele é pago. Em AJUSTES, DANO aceita completo, só na lata ou desligado. Postes e árvores seguram o carro. Lixeiras, sacos de lixo, placas, orelhões e cones voam.

**O trânsito também apanha.** O carro atingido amassa, perde lanterna e buzina. Se ainda anda, o motorista volta para a faixa. Se não anda, fica no lugar com o alerta ligado e soltando vapor. Alguns carros estacionados disparam o alarme, e quem está na calçada para para olhar. Bater durante uma entrega estraga a carga, e a barra no topo mostra quanto se perdeu.

**A polícia roda no trânsito.** Correr, derrapar ou furar farol deixa a viatura de olho, e o aviso aparece no canto da tela. Batida, contramão demorada ou pancada nela viram perseguição, em cinco níveis e com até dez viaturas. Parar com uma ao lado termina em multa, de no máximo metade do dinheiro. Sumir da vista por uns segundos termina em respeito. No modo livre a multa não cobra. Em AJUSTES, POLÍCIA tira todas de serviço. As cenas estão em [police](police/city_police.gd) e as regras em `dc-police`.

**M abre o mapa da cidade.** Clique ou Enter traça o caminho até uma rua ou um lugar, em âmbar. O botão direito, P ou X guarda um ponto seu, de seis tipos. Q e E pulam entre os lugares, a roda aproxima e Espaço volta ao carro. Os pontos ficam em `user://points.json`. Um tipo novo é uma linha em [map_kinds.gd](hud/map/map_kinds.gd) e uma fonte em [city_map.gd](city_map/city_map.gd).

**As texturas de parede, rua e calçada são desenhadas pelo próprio jogo ao abrir a cidade (D-100).** Elas saem da crate `dc-surfaces`, sem nenhum arquivo para baixar. Na primeira abertura depois de uma atualização, a placa de vídeo leva cerca de 30 s para preparar tudo. Depois são uns 5 s.

**GRÁFICOS tem quatro níveis em AJUSTES (D-099).** O alto liga reflexo no asfalto, luz rebatida, sombra dos postes e fumaça com volume. O máximo é para placa de vídeo mais forte. O que cada um liga está em [graphics.gd](shared/graphics/graphics.gd), e o custo em [graficos.md](../../docs/graficos.md#níveis-do-jogo-d-099).

**A luz segue a hora.** Na carreira, o céu anda depois de cada trabalho, da manhã até a noite. No modo livre, F1 troca o clima e F2 passa por cinco horários. Para abrir direto numa hora, acrescente `-- hour=17.5` ao comando da cidade.

O [circuito de teste](tracks/circuit.tscn) tem 1,6 km e é montado em tempo de carga por [circuit_builder.gd](tracks/circuit_builder.gd) com a mesma geometria na malha visual e na colisão: reta principal com trechos de paralelepípedo (`dc_grip = 0.85`) e piso molhado (`0.60`), grampo de 15 m de raio, "S" em subida, crista a 15 m de altura e descida para uma curva inclinada a 8°, zebras elevadas, taludes e gramado com menos aderência (`0.55`), duas lombadas antes da chegada e um pátio asfaltado à esquerda da largada com slalom de oito cones ([cone.tscn](tracks/cone.tscn)) e rampa de salto. A [pista plana](tracks/test_track.tscn) de 3 km continua no projeto para as medições de aceleração, frenagem e curva contínua.

O [hatch de teste](cars/test_hatch.tscn) é um `DcCar`, nó em Rust que lança um raio por roda, lê o `dc_grip` e o `dc_roughness` do piso atingido, entrega o contato ao modelo da `dc-vehicle` e aplica as forças no corpo rígido do Jolt a 120 Hz. Pneus, rodas e transmissão rodam em 4 subpassos (480 Hz). Os gatilhos analógicos têm zona morta curta (5 %) e curva progressiva (suave no início, forte ao fim), com corte suave de motor ao sobrepor freio e acelerador em velocidade. A ficha do carro está em [hatch.toml](../data/cars/hatch.toml), o tema visual Vão em [vao_theme.tres](shared/theme/vao_theme.tres) e o painel em [driving_hud.tscn](hud/driving_hud.tscn), com três visuais de velocímetro e de mapa (D-043). O Copo é o padrão.

A carroceria é a do Rolê Corça (D-110), montada na carga por [car_model.gd](cars/car_model.gd), que também cuida da pintura e das luzes. A malha é saída de gerador e fica fora do git. O mesmo comando gera o interior, usado por [cabin.gd](cars/cabin/cabin.gd) na câmera de dentro. Gere uma vez, na raiz do repositório, com Node:

```powershell
node art/cars/coachwork/build.cjs
```

Sem ela, o carro abre com uma carroceria provisória de caixas e dirige igual, sem a vista de dentro. Os nós `Body`, `WheelFL`, `WheelFR`, `WheelRL`, `WheelRR` e `HoodCamera` são o contrato com a ponte e com a bancada V08.

| Comando | Teclado | Controle |
|---|---|---|
| Acelerar e frear | W e S (ou setas) | gatilhos direito e esquerdo |
| Ré | segurar S com o carro parado | gatilho esquerdo parado |
| Esterçar | A e D (ou setas) | analógico esquerdo |
| Freio de mão | Espaço | A |
| Marcha acima e abaixo | E e Q | RB e LB |
| Nitro, se o carro tiver | F | B |
| Câmbio manual ou automático | T | X |
| Trocar a câmera: perto, média, longe, capô e dentro | C | Y |
| Olhar em volta (volta sozinha ao soltar) | botão direito do mouse segurado | analógico direito |
| Olhar para trás | B | clicar o analógico direito |
| Endireitar o carro | R | Back |
| Bipe, na carreira | Tab | direcional para baixo |
| Mapa da cidade | M | direcional para cima |
| Buzina | H | clicar o analógico esquerdo |
| Farol alto e baixo | L | direcional para a esquerda |
| Próxima música | N | direcional para a direita |
| Pausa e ajustes | Esc | Start |
| Tela cheia ou janela | F11 ou Alt+Enter | no ajuste TELA |
| Gravar a medição de desempenho na Área de Trabalho | F9 | |

**Drift:** acima de uns 40 km/h, vire e dê um toque curto no freio de mão. Solte e segure o acelerador. Volante para dentro mantém o ângulo, solto endireita, para o lado contrário fecha rápido. Alavanca segurada por cerca de 1 s com o volante virado dá um cavalo de pau.

As ações se chamam `dc_*` e são criadas pela ponte só se o projeto ainda não as definir, então uma troca de teclas no `project.godot` prevalece.

A cena da fase 0 continua em [main.tscn](main.tscn), com o `DcTestCube`.

## Rodar

Na pasta `game/`, no PowerShell, compile a ponte antes de abrir o Godot. No Windows é preciso a carga "Desenvolvimento para desktop com C++" do Visual Studio.

```powershell
cargo build -p dc-bridge
```

```powershell
godot --headless --path godot --import
```

```powershell
godot --headless --path godot --script res://tests/smoke.gd
```

```powershell
godot --headless --path godot --fixed-fps 120 --script res://tests/drive.gd
```

```powershell
godot --headless --path godot --fixed-fps 120 --script res://tests/lap.gd
```

```powershell
godot --headless --path godot --fixed-fps 120 --script res://tests/hud.gd
```

```powershell
godot --headless --path godot --fixed-fps 120 --script res://tests/car_model.gd
```

```powershell
godot --headless --path godot --fixed-fps 120 --script res://tests/cabin.gd
```

```powershell
godot --headless --path godot --fixed-fps 120 --script res://tests/feedback.gd
```

```powershell
godot --headless --path godot --fixed-fps 120 --script res://tests/garage.gd
```

```powershell
godot --headless --path godot --fixed-fps 120 --script res://tests/title.gd
```

```powershell
godot --headless --path godot --fixed-fps 120 --script res://tests/damage.gd
```

```powershell
godot --headless --path godot --fixed-fps 120 --script res://tests/music.gd
```

```powershell
godot --headless --path godot --fixed-fps 120 --script res://tests/loading.gd
```

O da carreira e o da calçada precisam de um mapa. O inventado serve:

```powershell
cargo run -p dc-world --example toy_map -- ../generated/world/toy
```

```powershell
godot --headless --path godot --fixed-fps 120 --script res://tests/career.gd -- map=res://../../generated/world/toy
```

```powershell
godot --headless --path godot --fixed-fps 120 --script res://tests/sidewalk.gd -- map=res://../../generated/world/toy
```

```powershell
godot --headless --path godot --fixed-fps 120 --script res://tests/police.gd -- map=res://../../generated/world/toy
godot --headless --path godot --fixed-fps 120 --script res://tests/meet.gd -- map=res://../../generated/world/toy
godot --headless --path godot --fixed-fps 120 --script res://tests/map.gd -- map=res://../../generated/world/toy
```

O primeiro teste carrega a extensão e o cubo. O segundo dirige o hatch na pista plana pela física real: confere que ele fica parado, faz 0 a 100 km/h, freia em linha reta e vira à esquerda sem capotar, e imprime as medidas. O terceiro entrega o circuito ao piloto automático do carro (`DcCar.follow_route`, em Rust) para completar uma volta inteira com relevo, curvas, pisos de aderência diferente e lombadas. O de HUD confere os visuais, o menu e o arquivo de ajustes. O da carroceria monta cada carro, passa na lombada e confere que a roda não entra na lataria. O de efeitos derrapa no seco, no molhado e na grama e confere fumaça, marca, borrifo e poeira. O da garagem troca peças e mede a arrancada antes e depois. O da tela inicial começa a dirigir, vai à garagem e volta. O de dano bate, salva, recarrega e conserta. O da calçada derruba um objeto de cada tipo e para em um poste. O da polícia é multado, foge e encara uma viatura na contramão. Com `$env:DC_TRACE='1'` o `drive.gd` mostra a telemetria a cada meio segundo. Cada teste imprime uma linha `OK: ...` e sai com código 0. Antes dela, no `smoke.gd`, aparece de propósito a linha `ERROR: DcTestCube: step rejected: time step is negative`, porque o teste confere que um passo de tempo negativo é recusado.

O `--import` só é necessário no primeiro uso de cada cópia do repositório: ele cria `.godot/extension_list.cfg`, sem o qual o Godot não carrega a extensão. Para dirigir, abra esta pasta no editor do Godot 4.8 e rode a cena principal (F5).

## Limites conhecidos

- O gdext 0.5.6 compila contra a API do Godot 4.6. O 4.8 carrega a biblioteca pela compatibilidade para a frente, então funções novas do 4.7 e do 4.8 ainda não estão disponíveis em Rust.
- Só o Windows foi testado localmente. Linux e macOS são conferidos pelo [CI](../../.github/workflows/ci.yml). No macOS, o CI compila só para arm64. O binário universal fica para quando houver distribuição.
- Rodando sem janela com `--fixed-fps`, o Jolt às vezes avisa `Jolt Physics job system exceeded the maximum number of jobs` uma vez. O teste continua válido; o aviso não apareceu fora desse modo acelerado.
- O teste de direção usa limites largos (0 a 100 entre 8 e 15 s, frenagem entre 30 e 55 m). Ele pega regressões grosseiras, não substitui o dono dirigindo.
- O áudio pode falhar ao iniciar numa máquina sem saída de som (`WASAPI: init_output_device error`). O Godot cai para o driver mudo, e o teste continua valendo.
