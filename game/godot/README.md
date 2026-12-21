# Projeto Godot do Du Corre

Projeto principal do jogo em Godot 4.8 (Forward+). A lógica fica em Rust, em `game/crates/`. Esta pasta guarda cenas, shaders e interface. A biblioteca Rust entra pelo [dc.gdextension](dc.gdextension), que aponta para `../target/debug` ou `../target/release` (D-039).

## Estado: fase 0

A [cena principal](main.tscn) mostra um chão, um sol e o `DcTestCube`, um cubo laranja com um marcador branco apontando para a frente (−Z). O nó é escrito em Rust e anda pelo `TestDrive` da `dc-core`. As setas aceleram e viram.

## Rodar

Na raiz do repositório, no PowerShell, compile a ponte antes de abrir o Godot. No Windows é preciso a carga "Desenvolvimento para desktop com C++" do Visual Studio.

```powershell
cargo build -p dc-bridge
```

```powershell
godot --headless --path godot --import
```

```powershell
godot --headless --path godot --script res://tests/smoke.gd
```

O teste imprime uma linha `OK: ...` e sai com código 0. Antes dela aparece de propósito a linha `ERROR: DcTestCube: step rejected: time step is negative`, porque o teste confere que um passo de tempo negativo é recusado.

O `--import` só é necessário no primeiro uso de cada cópia do repositório: ele cria `.godot/extension_list.cfg`, sem o qual o Godot não carrega a extensão. Para ver o cubo, abra esta pasta no editor do Godot 4.8 e rode a cena principal (F5).

## Limites conhecidos

- O gdext 0.5.6 compila contra a API do Godot 4.6. O 4.8 carrega a biblioteca pela compatibilidade para a frente, então funções novas do 4.7 e do 4.8 ainda não estão disponíveis em Rust.
- Só o Windows foi testado localmente. Linux e macOS são conferidos pelo [CI](../../.github/workflows/ci.yml). No macOS, o CI compila só para arm64. O binário universal fica para quando houver distribuição.
- O áudio pode falhar ao iniciar numa máquina sem saída de som (`WASAPI: init_output_device error`). O Godot cai para o driver mudo, e o teste continua valendo.
