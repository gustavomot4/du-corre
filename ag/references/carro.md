# Carro e pista · consulta para C3

Leitura de 21/12/2026 para o Claude. [Contrato de veículo](../../docs/carros.md) e [revisões](../../tools/references/sources.toml). Conferir com `python tools/references/sync.py --check vehicles godot-road-generator`. As hipóteses abaixo orientaram a prova inicial. O [quadro de coordenação](../coordenacao.md) registra os testes do Claude e o pedido da malha leve.

| Questão | Referência lida | Decisão para a prova |
|---|---|---|
| Contato e giro da roda | [Godot Advanced Vehicle](https://github.com/Dechode/Godot-Advanced-Vehicle/blob/84eaaec204a4f40b70d024752edacad055b869f4/scenes/vehicle/wheel_suspension.gd) · MIT · `apply_forces`, `calculate_slip_ratio` e `apply_torque` | Comparar os sinais de velocidade e giro perto de zero, em ré e na frenagem. Manter o passo físico em Rust e o contrato de eixos de `dc-core` |
| Curso da suspensão | [VDrift](https://github.com/VDrift/vdrift/blob/b4338c00ae8449385709e928deb873384cfef75f/src/physics/carsuspension.cpp) · GPL-3.0-or-later · `SetDisplacement` e `UpdateDisplacement` | Estudar limite de curso e variação por passo. Propor testes de compressão, extensão e perda de contato. Não carregar carros nem dados do simulador |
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
