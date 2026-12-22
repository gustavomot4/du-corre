# Carro e pista · consulta para C3

Leitura de 21/12/2026 para o Claude. [Contrato de veículo](../../docs/carros.md) e [revisões](../../tools/references/sources.toml). Conferir com `python tools/references/sync.py --check vehicles godot-road-generator`. As hipóteses abaixo orientaram a prova inicial. O [quadro de coordenação](../coordenacao.md) registra os testes do Claude e o pedido da malha leve.

| Questão | Referência lida | Decisão para a prova |
|---|---|---|
| Contato e giro da roda | [Godot Advanced Vehicle](https://github.com/Dechode/Godot-Advanced-Vehicle/blob/84eaaec204a4f40b70d024752edacad055b869f4/scenes/vehicle/wheel_suspension.gd) · MIT · `apply_forces`, `calculate_slip_ratio` e `apply_torque` | Comparar os sinais de velocidade e giro perto de zero, em ré e na frenagem. Manter o passo físico em Rust e o contrato de eixos de `dc-core` |
| Curso da suspensão | [VDrift](https://github.com/VDrift/vdrift/blob/b4338c00ae8449385709e928deb873384cfef75f/src/physics/carsuspension.cpp) · GPL-3.0-or-later · `SetDisplacement` e `UpdateDisplacement` | Estudar limite de curso e variação por passo. Propor testes de compressão, extensão e perda de contato. Não carregar carros nem dados do simulador |
| Marcas e fumaça | [VDrift](https://github.com/VDrift/vdrift/blob/b4338c00ae8449385709e928deb873384cfef75f/src/skidmarks.cpp) · GPL-3.0-or-later · `UpdateEmitter`; `game.cpp`, `AddTireSmokeParticles`; `cardynamics.cpp`, `GetTireSqueal` | Aproveitada a ideia do trecho que estica até o pneu e congela ao atingir o tamanho, num anel que recicla os mais velhos. O código é próprio: aqui só os trechos novos vão à placa, a cor multiplica o piso e o sinal é a velocidade com que a borracha raspa |
| Som do motor | [VDrift](https://github.com/VDrift/vdrift/blob/b4338c00ae8449385709e928deb873384cfef75f/src/carsound.cpp) · GPL-3.0-or-later · `carsound.cpp` e `enginesoundinfo.h` | Aproveitada a ideia de laços em rotações fixas, com e sem carga, misturados e afinados pela rotação. A síntese é própria: o VDrift toca gravações |
| Freio de mão | [VDrift](https://github.com/VDrift/vdrift/blob/b4338c00ae8449385709e928deb873384cfef75f/src/physics/carbrake.h) · GPL-3.0-or-later · `handbrake_factor` e `GetTorque`; Godot Advanced Vehicle, `base_car.gd` | Os dois só somam torque no eixo traseiro, fora do ABS. Já era assim aqui. Nenhum tem derrapagem assistida, então o estado e o controle de ângulo (D-045) são próprios, em `vehicle.rs`. Nada copiado |
| Malha da pista | [Godot Road Generator](https://github.com/TheDuckCow/godot-road-generator/blob/7cbefde04e57a84499c5d8ba636c9cb4fd7d22c0/addons/road-generator/procgen/segment_geo.gd) · MIT · `pts_square` e `quad` | Avaliar continuidade entre seções de pista e normais na curva antes de adotar o plugin. Garantir que a roda visual e a colisão usem o mesmo apoio |

Reaproveitar o [Hatch 03](../../art/cars/hatch-v3/README.md) como referência exterior. Verificar cada roda separável e seu pivô antes de agrupar malhas. A V05.1 não mudou a física nem as dependências do jogo.

## Encaixe do Hatch 03 no carro dirigível

O [gerador do estudo](../../art/cars/hatch-v3/hatch.js) usa `WHEELS` e `WR` para posicionar as rodas. A [ficha de teste](../../game/data/cars/hatch.toml) usa a meia bitola, a posição longitudinal e o raio de cada eixo. Medidas nominais em milímetros, conferidas em 21/12/2026.

| Medida | Hatch 03 | Ficha de teste | Estudo menos ficha |
|---|---:|---:|---:|
| Bitola dianteira | 1464 | 1400 | +64 |
| Bitola traseira | 1464 | 1380 | +84 |
| Entre-eixos | 2490 | 2470 | +20 |
| Raio da roda | 290 | 288 | +2 |

O estudo olha para +X. O ponto médio dos eixos está em x = −0,095 m. Para centrar a origem no chão entre os eixos e olhar para −Z, use `(X, Y, Z) = (z, y, −(x + 0,095))`, em metros. Os centros do estudo ficam em X = ±0,732, Y = 0,290 e Z = −1,245 na dianteira ou +1,245 na traseira. A esquerda fica em X negativo.

A diferença nominal entre o arco e o raio do pneu é de 52 mm (`ARCH − WR`). A variante esportiva ainda baixa a carroceria em 12 mm. A ficha permite 80 mm de compressão. Há risco de contato. A prova deve percorrer todo o curso e os dois limites de esterço na malha leve antes de decidir sobre o encaixe. Não alterar a física com base apenas nessas cotas.

Na [cena de teste](../../game/godot/cars/test_hatch.tscn), mantenha `WheelFL`, `WheelFR`, `WheelRL`, `WheelRR` e `HoodCamera` como filhos diretos do carro. A [ponte](../../game/crates/dc-bridge/src/car.rs) reposiciona cada pivô em `pose_wheels`, com giro em X e esterço em Y. A carroceria fica fora das rodas. Verifique a visão do capô no modelo montado.

O [agrupamento de instâncias do glTF-Transform](https://github.com/donmccurdy/glTF-Transform/blob/c5cfdeb0d57162b4d920104d2e8c203331f2810b/packages/functions/src/instance.ts) (MIT) cria um novo nó, desvincula as malhas originais e pode remover nós vazios. Reserve os pivôs móveis fora do agrupamento. Compare nomes, hierarquia e centros antes e depois de otimizar. A consulta foi de código, sem aplicar a transformação.

## Montagem V08

A [versão de pista](../../art/cars/hatch-v3/road.cjs) já vem centrada e orientada. Não aplique a conversão do estudo outra vez. A origem é o ponto no chão entre os eixos em repouso. Unidades em metros, frente em −Z, direita em +X, altura em +Y. O GLB tem 51 malhas, 24 materiais em uso e 89.758 triângulos. Dimensões externas de 1,948 × 1,631 × 3,948 m em X, Y, Z com retrovisores e antena. Use volumes próprios para colisão.

| Filho direto do carro | Centro local (X, Y, Z) | Movimento ou função |
|---|---|---|
| `Body` | (0, 0, 0) | Segue o chassi. Contém as quatro pinças |
| `WheelFL` | (−0,732, 0,290, −1,245) | Dianteira esquerda |
| `WheelFR` | (+0,732, 0,290, −1,245) | Dianteira direita |
| `WheelRL` | (−0,732, 0,290, +1,245) | Traseira esquerda |
| `WheelRR` | (+0,732, 0,290, +1,245) | Traseira direita |
| `HoodCamera` | (−0,290, 1,260, −0,780) | Da cena de teste, fora do GLB. Inclinação −6°, abertura vertical 68° |

O [montador](../../art/lab/motor/road_model.gd) preserva a colisão provisória e a câmera, troca os cinco nós visuais antes de `DcCar.ready` e deixa a ponte aplicar `pose_wheels`. O disco `freio`, o aro `aroLiga` e o `pneu` giram em X antes do esterço em Y. Cada `Body/CaliperXX` acompanha o centro e a direção do eixo X da roda correspondente. A pinça não acompanha a rotação do disco.

| Chave de superfície ou nó de Body | Ligação da bancada |
|---|---|
| `pintura`, `pinturaDet` | Tinta metálica, verniz, gotas e sujeira baixa. A coluna B usa máscara local |
| `vidroEscuro`, `trim`, `pneu` | Vidro fumê opaco sobre chapa, filamentos de desembaçador e borracha |
| `lens`, `farol`, `lampada`, `cromado` | Cobertura, refletor, lâmpada e aros |
| `TaillightL/R`, `BrakeL/R`, `BrakeCenter` | Presença e freio independentes, comandados por noite e `brake_light()` |
| `ReverseLightL/R`, `IndicatorL/R` | Ré branca por `reverse_light()`, seta traseira âmbar na parte externa da mesma lente e seta dianteira separada |

Na notação L/R há um nó por lado. Os materiais da [paleta](../../art/lab/auto_finish.gd) são locais à instância. Os ópticos usam `ShaderMaterial`. Use `lights(head, tail, brake, turn, reverse)` como na [bancada](../../art/lab/motor/drive08.gd). A rotina de produção que altera a emissão de `StandardMaterial3D` exige adaptação. A seta aceita −1, 0, +1 e 2 para esquerda, apagada, direita e alerta.

### Folga medida em 21/12

1. Gere o GLB com `node art/cars/hatch-v3/road.cjs` e execute `python art/cars/hatch-v3/fit.py` com NumPy. O relatório em `generated/lab/rounds/V08/encaixe.json` identifica a ficha e a malha por SHA-256. O arco desta malha sobe até 32 mm localmente e o fundo da caixa está a 460 mm do centro.
2. A prova varre o giro com vinte cilindros por roda, da extensão de 62,123 mm na frente e 53,757 mm atrás até a compressão. À frente usa 141 ângulos de −35° a +35°, dilatando a envoltória para cobrir os intervalos de meio grau. O limite conservador de compressão em mm é 54,407 (FL), 51,334 (FR), 54,034 (RL) e 53,997 (RR). A trajetória de um vértice real confirma interferência aos 80 mm nas oito poses avaliadas.
3. A cópia de ensaio usa **48 mm** nos dois eixos, com reserva mínima de 3 mm. Para C3, avaliar o curso com a dinâmica do carro ou redesenhar as caixas se for necessário manter 80 mm. Trocar só o GLB deixa a bitola e o raio incompatíveis. **Resolvido na D-044:** a ficha do jogo adotou as cotas da malha, a física ficou com 80 mm e a roda desenhada para em 48 mm (`arch_clearance_m`).
4. Em repouso, a distância nominal entre pneu e pista é zero. O limite de variação por facetamento durante o giro é 0,895 mm. A prova considera peças rígidas e não mede deformação do pneu, folga interna do aro ou colisões com obstáculos.

### Integração no jogo em 21/12 (Claude)

[car_model.gd](../../game/godot/cars/car_model.gd) monta a mesma malha na [cena do hatch](../../game/godot/cars/test_hatch.tscn). A ponte em Rust move as pinças e a sombra de contato junto com as rodas. Medido no circuito, com a sonda lendo o chão sob cada roda:

| Ensaio | Compressão na frente, 80 mm | Tranco, 80 mm | Tranco com a física em 48 mm |
|---|---|---|---|
| Lombada a 20 km/h | 59 mm | 0,3 g | 0,9 g |
| Lombada a 35 km/h | 71 mm | 0,5 g | 1,7 g |
| Lombada a 70 km/h | 77 mm | 0,6 g | 2,5 g |
| Frenagem de 100 km/h | 30 mm | 0,1 g | 0,1 g |
| Volta completa | 74 mm, 73,8 s | 0,5 g | 1,9 g, 73,8 s |

Mais amortecimento ou mola mais firme não tiraram o tranco. Por isso a roda desenhada para em 48 mm e entra até uns 30 mm no piso por um instante, como um pneu que amassa. Na rampa de salto a compressão passa de 100 mm com qualquer ficha. A colisão agora tem a forma do carro, com teto: dois volumes convexos medidos na malha. **Fontes (D-042):** a montagem V08 em `bdec506` (`road_model.gd`, `auto_finish.gd` e três shaders, GPL-3.0-or-later), reaproveitada com os shaders copiados sem mudança. Nenhum código externo.

### Interior em 22/12 (Claude)

[cabin.cjs](../../art/cars/hatch-v3/cabin.cjs) constrói o interior e grava `generated/lab/hatch-cabin.glb` junto com a malha de pista, que continua idêntica byte a byte. O gancho em `hatch.js` entrega a função que leva um ponto da carroceria ao espaço da pista e os contornos finais dos seis vidros. São 36 malhas e 103.148 triângulos. Nós lidos pelo jogo: `SteeringWheel`, `GearLever`, `Handbrake`, `Ribbon`, `WiperL/R`, `MirrorInner/Left/Right`, `Cluster`, `Radio` e `DriverEye`. **Fontes (D-042):** VDrift `b4338c00ae84`, GPL-3.0-or-later, `src/camera_mount.cpp` e `src/cargraphics.cpp`, lidos para o balanço da cabeça e o giro do volante. Nenhum código copiado. O catálogo não tem gerador de interior.

**Fontes consultadas (D-042).** Du Corre `8e813ec`, GPL-3.0-or-later, `hatch.js`, `lab.gd`, `night_traffic.gd`, `car_lights.gd`, `VehicleSpec::wheels`, `DcCar::pose_wheels` e o adaptador de `tools/avenue-drive/` forneceram a malha, a convenção e o teste real. Os arquivos de suspensão do VDrift e Godot Advanced Vehicle da tabela acima orientaram a ordem dos movimentos. No glTF-Transform da revisão citada, `packages/functions/src/instance.ts` e `simplify.ts` motivaram conservar os pivôs e reduzir a tesselação já no gerador. A prova das caixas é local. Nenhum código ou ativo de terceiros foi importado.
