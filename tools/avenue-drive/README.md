# Avenida Paulista dirigível (`avenue-drive`)

Monta um projeto Godot 4.8 temporário em `generated/avenue-drive/project/` (fora do Git) combinando a frente visual de `art/lab/` (V02 a V07) com o carro dirigível `DcCar` em Rust/Jolt, câmera dinâmica, vibração do controle, luzes de freio/ré, HUD e menu de ajustes de `game/godot/`, **sem alterar nenhum arquivo de `art/`** (D-035).

## Como abrir e dirigir

Na raiz do repositório:

```sh
python tools/avenue-drive/run.py
```

Por padrão, abre a **Noite Paulista V07** (`night.tscn`) sob chuva (`dc_grip = 0,68`), postes mistos (LED + sódio) e viatura com giroflex na transversal. O carro estático de inspeção da bancada é ocultado e substituído pelo Hatch 03 dirigível (`DcCar`), mantendo os faróis, as lanternas e os reflexos vermelhos no asfalto molhado presos ao carro em movimento. O emissor de chuva acompanha a câmera ativa por toda a avenida e pela rua transversal em declive.

### Opções de linha de comando

- `--night` (padrão, V07), `--streetscape` (V06), `--district` (V05), `--bakery` (V04), `--block` (V03) ou `--baseline` (V02)
- `--surface {wet,damp,dry}`: começa com pista molhada (`0,68`), úmida (`0,82`) ou seca (`1,00`)
- `--day`: começa de dia (V05+)
- `--lamps {mixed,led,sodium}`: esquema inicial dos postes na V07
- `--no-patrol`, `--unlit`, `--steady`: oculta a viatura, apaga a padaria ou fixa o giroflex na V07
- `--resolution LxA` (padrão `1280x720`) ou `--fullscreen`
- `--build`: recompila `dc-bridge` antes de abrir
- `--prepare`: só monta `generated/avenue-drive/project/` e encerra
- `--smoke`: roda a prova automatizada sem janela a 120 Hz

A malha do carro é gerada com Node quando falta ou quando o gerador muda. Sem Node, o carro abre com a carroceria provisória. A pintura molha com a chuva e as luzes acendem à noite.

## Controles na avenida

Os atalhos de inspeção do laboratório (`A`, `S`, `D`, `Espaço`, `B`, `M`, `R`) ficam silenciados no modo dirigível para não conflitar com a condução; o clima e a iluminação da avenida passam para `F1`–`F5`, com um aviso curto na tela. O mapa do HUD mostra a avenida, a transversal e os prédios que a cena tem:

| Comando | Teclado | Controle |
|---|---|---|
| Acelerar e frear / ré | `W` / `S` ou `↑` / `↓` | Gatilhos `RT` / `LT` |
| Esterçar | `A` / `D` ou `←` / `→` | Analógico esquerdo |
| Freio de mão | `Espaço` | `A` (sul) |
| Subir / reduzir marcha | `E` / `Q` | `RB` / `LB` |
| Câmbio automático / manual | `T` | `X` (oeste) |
| Distância da câmera / capô | `C` | `Y` (norte) |
| Olhar em volta / para trás | Botão direito do mouse / `B` | Analógico direito / clique `RS` |
| Desvirar no lugar / voltar ao início | `R` / `Home` | `Back` / `Select` |
| Alternar chuva / úmido / seco (muda `dc_grip` ao vivo) | `F1` | — |
| Alternar noite / dia | `F2` | — |
| Alternar postes mistos / LED / sódio (V07) | `F3` | — |
| Mostrar / ocultar viatura e colisor (V07) | `F4` | — |
| Alternar expediente e luz da padaria | `F5` | — |
| Pausa, ajustes do HUD, comandos e sair | `Esc` | `Start` |
| Tela cheia | `F11` | — |

## Testes sem janela

```sh
python tools/avenue-drive/test_run.py
python tools/avenue-drive/run.py --smoke
```

O modo `--smoke` confere sem janela, a 120 Hz: mapa do HUD com o nome da avenida e os prédios, apoio das quatro rodas, atualização de `dc_grip` entre chuva, pista úmida e pista seca (D-016), troca dos três esquemas de postes e do colisor da viatura na V07, slalom do `Autopilot` desviando dos carros estacionados na avenida e conversão de 90° à esquerda descendo a transversal com inclinação de 1,5 %.
