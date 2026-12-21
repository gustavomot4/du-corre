# Propostas de HUD

Três direções para o painel de direção, desenhadas sobre a [avenida dirigível](../../tools/avenue-drive/README.md) com a telemetria real do hatch. **O dono escolheu o Copo como padrão** (D-043). Lâmina e Cerco ficam nos ajustes do jogador. O HUD do jogo está em [game/godot/hud/](../../game/godot/hud/) e esta pasta guarda o estudo.

| Proposta | Ideia | Risco |
|---|---|---|
| **A · Lâmina** | A faixa inclinada do menu Vão vira o conta-giros e engrossa até o corte. A marcha vai na faixa | É a mais próxima do que outros jogos de corrida fazem |
| **B · Copo** | Conta-giros de copo com shift light, o acessório de carro preparado | Ocupa mais área, e a velocidade é a menor das três |
| **C · Cerco** | Sem painel. A luz entra pelos cantos e fecha na velocidade quando chega o corte | Usa brilho, que o [DESIGN.md](../brand/DESIGN.md) reservava para fora do HUD até a D-043 |

Os dados são os mesmos nas três: velocidade, marcha, giro, mapa, rua e saldo. "MANUAL" só aparece no câmbio manual. As barras dos pedais saíram, porque eram diagnóstico. Velocidade, marcha e giro vêm do carro. **O mapa, o nome da rua e o saldo são ilustrativos.** No jogo, o mapa usa as ruas reais de cada pista e o saldo não aparece, porque ainda não há economia.

## Reproduzir

```sh
python art/hud/capture.py          # uma janela do Godot por cerca de um minuto, depois o Blender
python art/hud/build.py --stills   # página e imagens, com o Chrome sem janela
```

A saída fica em `generated/hud-study/`. Abra `propostas-hud.html` no navegador. Teclas 1, 2 e 3 trocam a proposta. Exige a fonte de `python art/brand/gerar.py`.

O desenho usa coordenadas de 1920 × 1080 e só formas, texto e gradiente, e foi assim que passou ao Godot.
