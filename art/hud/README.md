# Propostas de HUD

Três direções para o painel de direção, desenhadas sobre a [avenida dirigível](../../tools/avenue-drive/README.md) com a telemetria real do hatch. **Aguardam a escolha do dono.** Nada aqui entra no Godot antes disso.

| Proposta | Ideia | Risco |
|---|---|---|
| **A · Lâmina** | A faixa inclinada do menu Vão vira o conta-giros e engrossa até o corte. A marcha vai na faixa | É a mais próxima do que outros jogos de corrida fazem |
| **B · Copo** | Conta-giros de copo com shift light, o acessório de carro preparado | Ocupa mais área, e a velocidade é a menor das três |
| **C · Cerco** | Sem painel. A luz entra pelos cantos e fecha na velocidade quando chega o corte | Usa brilho, que o [DESIGN.md](../brand/DESIGN.md) hoje reserva para fora do HUD |

Os dados são os mesmos nas três: velocidade, marcha, giro, mapa, rua e saldo. "MANUAL" só aparece no câmbio manual. As barras dos pedais saíram, porque eram diagnóstico. Velocidade, marcha e giro vêm do carro. **O mapa, o nome da rua e o saldo são ilustrativos:** o jogo ainda não tem esses sistemas.

## Reproduzir

```sh
python art/hud/capture.py          # uma janela do Godot por cerca de um minuto, depois o Blender
python art/hud/build.py --stills   # página e imagens, com o Chrome sem janela
```

A saída fica em `generated/hud-study/`. Abra `propostas-hud.html` no navegador. Teclas 1, 2 e 3 trocam a proposta. Exige a fonte de `python art/brand/gerar.py`.

O desenho usa coordenadas de 1920 × 1080 e só formas, texto e gradiente, para passar ao `_draw()` do Godot depois da escolha.
