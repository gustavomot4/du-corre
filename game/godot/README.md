# Projeto Godot do Du Corre

Projeto principal do jogo em Godot 4.8 (Forward+). A lógica fica em Rust, em `game/crates/`. Esta pasta guarda cenas, shaders e interface. A biblioteca Rust entra pelo [dc.gdextension](dc.gdextension), que aponta para `../target/debug` ou `../target/release` (D-039).

## Estado: fase 1 em andamento

A [cena principal](tracks/test_track.tscn) é a pista de teste: um piso plano de 3 km com grade de 1 e 10 m, uma reta de 1,2 km e um círculo de 60 m para curva contínua. O [hatch de teste](cars/test_hatch.tscn) é um `DcCar`, nó em Rust que lança um raio por roda, entrega o contato ao modelo da `dc-vehicle` e aplica as forças no corpo rígido do Jolt a 120 Hz. Pneus, rodas e transmissão rodam em 4 subpassos (480 Hz). A ficha do carro está em [hatch.toml](../data/cars/hatch.toml).

A carroceria é provisória (caixas e cilindros), só para conferir frente, rodas e câmeras. A malha leve do Hatch 03 vem do Codex e entra no lugar mantendo os nomes `WheelFL`, `WheelFR`, `WheelRL`, `WheelRR` e `HoodCamera`.

| Comando | Teclado | Controle |
|---|---|---|
| Acelerar e frear | W e S (ou setas) | gatilhos direito e esquerdo |
| Ré | segurar S com o carro parado | gatilho esquerdo parado |
| Esterçar | A e D (ou setas) | analógico esquerdo |
| Freio de mão | Espaço | A |
| Marcha acima e abaixo | E e Q | RB e LB |
| Câmbio manual ou automático | M | X |
| Câmera de perseguição ou de capô | C | Y |
| Endireitar o carro | R | Back |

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

O primeiro teste carrega a extensão e o cubo. O segundo dirige o hatch na pista pela física real: confere que ele fica parado, faz 0 a 100 km/h, freia em linha reta e vira à esquerda sem capotar, e imprime as medidas. Com `$env:DC_TRACE='1'` ele mostra a telemetria a cada meio segundo. Cada teste imprime uma linha `OK: ...` e sai com código 0. Antes dela aparece de propósito a linha `ERROR: DcTestCube: step rejected: time step is negative`, porque o teste confere que um passo de tempo negativo é recusado.

O `--import` só é necessário no primeiro uso de cada cópia do repositório: ele cria `.godot/extension_list.cfg`, sem o qual o Godot não carrega a extensão. Para dirigir, abra esta pasta no editor do Godot 4.8 e rode a cena principal (F5).

## Limites conhecidos

- O gdext 0.5.6 compila contra a API do Godot 4.6. O 4.8 carrega a biblioteca pela compatibilidade para a frente, então funções novas do 4.7 e do 4.8 ainda não estão disponíveis em Rust.
- Só o Windows foi testado localmente. Linux e macOS são conferidos pelo [CI](../../.github/workflows/ci.yml). No macOS, o CI compila só para arm64. O binário universal fica para quando houver distribuição.
- Rodando sem janela com `--fixed-fps`, o Jolt às vezes avisa `Jolt Physics job system exceeded the maximum number of jobs` uma vez. O teste continua válido; o aviso não apareceu fora desse modo acelerado.
- O teste de direção usa limites largos (0 a 100 entre 8 e 15 s, frenagem entre 30 e 55 m). Ele pega regressões grosseiras, não substitui o dono dirigindo.
- O áudio pode falhar ao iniciar numa máquina sem saída de som (`WASAPI: init_output_device error`). O Godot cai para o driver mudo, e o teste continua valendo.
