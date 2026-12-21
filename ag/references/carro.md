# Carro e pista · consulta para C3

Leitura de 21/12/2026 para o Claude. [Contrato de veículo](../../docs/carros.md) e [revisões](../../tools/references/sources.toml). Conferir com `python tools/references/sync.py --check vehicles godot-road-generator`. As hipóteses abaixo ainda precisam de testes no núcleo.

| Questão | Referência lida | Decisão para a prova |
|---|---|---|
| Contato e giro da roda | [Godot Advanced Vehicle](https://github.com/Dechode/Godot-Advanced-Vehicle/blob/84eaaec204a4f40b70d024752edacad055b869f4/scenes/vehicle/wheel_suspension.gd) · MIT · `apply_forces`, `calculate_slip_ratio` e `apply_torque` | Comparar os sinais de velocidade e giro perto de zero, em ré e na frenagem. Manter o passo físico em Rust e o contrato de eixos de `dc-core` |
| Curso da suspensão | [VDrift](https://github.com/VDrift/vdrift/blob/b4338c00ae8449385709e928deb873384cfef75f/src/physics/carsuspension.cpp) · GPL-3.0-or-later · `SetDisplacement` e `UpdateDisplacement` | Estudar limite de curso e variação por passo. Propor testes de compressão, extensão e perda de contato. Não carregar carros nem dados do simulador |
| Malha da pista | [Godot Road Generator](https://github.com/TheDuckCow/godot-road-generator/blob/7cbefde04e57a84499c5d8ba636c9cb4fd7d22c0/addons/road-generator/procgen/segment_geo.gd) · MIT · `pts_square` e `quad` | Avaliar continuidade entre seções de pista e normais na curva antes de adotar o plugin. Garantir que a roda visual e a colisão usem o mesmo apoio |

Reaproveitar o [Hatch 03](../../art/cars/hatch-v3/README.md) como referência exterior. Verificar cada roda separável e seu pivô antes de agrupar malhas. A V05.1 não mudou a física nem as dependências do jogo.
