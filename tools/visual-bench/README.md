# Bancada de medição | Noite Paulista

Mede o tempo de cada quadro da [bancada visual](../../art/lab/README.md) numa janela real e gera um relatório com recusas explícitas. Faz parte da frente técnica do Claude ([C1 e C2](../../ag/claude-demo.md)). A arte fica com o Codex (D-035): esta pasta não altera `art/lab/`.

## Como funciona

1. `bench.py` chama `python art/lab/run.py --prepare` para conferir o Godot 4.8 e os mapas em `generated/lab/`.
2. Monta um projeto temporário em `generated/visual-bench/project/`. Ele fica um nível abaixo do laboratório, então o cache vai sempre por caminho absoluto (`cache=`). Copia `lab.gd`, `lab.tscn`, `wet.gdshader` e `drainage.gd` sem alterar nada e grava o SHA-256 de cada um. O `project.godot` gerado repete as opções `[rendering]` e `[display]` da bancada, com quatro exceções: nome próprio, cena principal `bench.tscn`, VSync desligado e janela sem borda. As configurações normais do Godot não mudam.
3. O [adaptador](adapter/bench.gd) instancia a cena da bancada, passa o cache por caminho explícito e aciona chuva e passeio pelas mesmas teclas simuladas do teste da bancada. A câmera não é alterada.
4. Cada rodada é um processo do Godot com janela 1920 × 1080 sem borda, `--disable-vsync --max-fps 0 --delta-smoothing disable` e sem passo fixo. Primeiro vem o aquecimento, depois a janela de medição. Os quadros ficam na memória e só vão para o disco no fim.
5. `report.py` valida tudo, calcula as estatísticas e grava `report.md` e `summary.json` na pasta da rodada.

## Comandos

Na raiz do repositório, um por vez:

```powershell
python -m unittest tools/visual-bench/test_report.py
```

```powershell
python tools/visual-bench/bench.py --rodada teste --quick
```

```powershell
python tools/visual-bench/bench.py --rodada c1-AAAAMMDD --scenarios chase-rain,tour-rain,tour-dry
```

```powershell
python tools/visual-bench/report.py generated/visual-bench/c1-AAAAMMDD
```

| Opção | Efeito |
|---|---|
| `--quick` | Validação: 2 s de aquecimento, 1 rodada de 8 s. O relatório avisa que não é medição |
| padrão (real) | 10 s de aquecimento, 3 rodadas de 60 s, cada uma num processo |
| `--scenarios a,b` | Lista de cenários. O primeiro é a base das comparações |
| `--rounds`, `--warmup`, `--duration` | Trocam os padrões do modo |
| `--shader-cache cold` | Apaga só o cache de shaders e de pipelines do projeto temporário antes de cada rodada |
| `--force` | Sobrescreve uma rodada existente. `project`, `drive` e `city` são nomes reservados |

Cenário = `<câmera>-<clima>[-s<pct>]`. Câmera: `chase`, `street`, `shop`, `tour` (vista traseira com o passeio de 5 s repetido), `drive`, `paulista` ou `augusta`. Clima: `rain` ou `dry`. `-s75` desenha o 3D a 75 % e entrega em 1920 × 1080.

**`drive` mede o jogo, não a cena parada.** Monta em `generated/visual-bench/drive/` a avenida V07 com o Hatch 03, como em [tools/avenue-drive](../avenue-drive/README.md), e compila a ponte otimizada. O piloto automático faz o desvio dos carros parados, puxa o freio de mão e recomeça, sempre com HUD, física a 120 Hz, fumaça, marcas e som. O campo `tour_starts` conta as voltas. Não compare com `chase`: são cenas diferentes.

```powershell
python tools/visual-bench/bench.py --rodada fase1-AAAAMMDD --scenarios drive-rain,drive-dry
```

**`paulista` e `augusta` medem a cidade gerada.** Montam em `generated/visual-bench/city/` uma cópia do jogo com a ponte otimizada e percorrem a rua do mapa em `generated/world/paulista/` a 100 km/h, então carregar blocos entra na conta. Cada rodada anda os mesmos metros. Para cobrir a rua inteira, meça por 110 s:

```powershell
python tools/visual-bench/bench.py --rodada fase2-AAAAMMDD --scenarios paulista-rain,augusta-rain --duration 110
```

As rodadas são intercaladas: primeiro a rodada 1 de cada cenário, depois a 2. Assim, o aquecimento da placa e as variações de relógio se espalham entre os cenários.

**Durante a medição não use o computador.** A janela cobre a tela e o som não sai: ele é calculado e misturado, mas vai para o driver mudo do Godot. Qualquer perda de foco recusa a rodada.

## Saída

Em `generated/visual-bench/<rodada>/`, fora do git:

| Arquivo | Conteúdo |
|---|---|
| `manifest.json` | Modo, cenários em ordem, rodadas, tempos, comando |
| `<cenário>-r<n>-frames.csv` | `index,time_ms,frame_ms,gpu_ms,render_cpu_ms,draw_calls` do trecho estável |
| `<cenário>-r<n>-warmup.csv` | As mesmas colunas no aquecimento, para ver travadas de compilação |
| `<cenário>-r<n>-meta.json` | Hardware, driver, versões, janela, resolução, VSync, fases, memória, revisão e hashes |
| `<cenário>-r<n>-godot.log` | Log do motor |
| `report.md`, `summary.json` | Relatório e números |

## Fórmulas

Sobre `frame_ms` de cada rodada:

- n = quadros; duração = soma de `frame_ms`; **FPS efetivo = n / duração**.
- Mediana clássica. **p95 e p99 por posição**: lista em ordem crescente, elemento na posição ⌈p/100 · n⌉ − 1.
- **1% low = 1000 / média dos k quadros mais lentos**, com k = max(1, ⌈0,01 · n⌉).
- Proporção de quadros acima de 16,67 ms e de 33,33 ms.
- Entre rodadas: mediana dos valores das rodadas, mínimo, máximo e variação = (máx − mín) / mediana.
- Comparação com a base: diferença das medianas. Ela só conta como **acima do ruído** se for maior que a maior amplitude entre rodadas dos dois cenários. Com uma rodada a amplitude é zero e a comparação não vale.
- `gpu_ms` e `render_cpu_ms` aparecem em colunas próprias e **nunca são somados** a `frame_ms` nem entre si: CPU e GPU trabalham ao mesmo tempo.

## Recusas

Uma rodada é recusada, com o motivo no relatório, se faltar arquivo, o CSV estiver vazio ou só com cabeçalho, houver valor ausente ou não numérico, algum quadro tiver tempo zero ou negativo, faltarem amostras (real: 50 s e 600 quadros; rápido: 2 s e 60 quadros), não houver janela gráfica, a resolução de saída for outra, o VSync for diferente do pedido, a janela perder o foco, o Godot sair com erro ou registrar erro, ou a execução for interrompida.

## Limites do método

- **O que é medido:** o intervalo entre quadros no laço principal do Godot (`Time.get_ticks_usec`). Com VSync desligado, ele acompanha o ritmo de apresentação, mas não é a latência até a tela.
- **GPU:** `viewport_get_measured_render_time_gpu` mede o desenho da viewport principal. O valor chega alguns quadros atrasado e não inclui a composição do Windows. A bancada não grava o tempo por passe (sombras, névoa, partículas). O Godot mostra esse tempo no profiler do editor ou no console com `--gpu-profile`, que ainda não foi integrado ao relatório.
- **Memória:** os monitores do Godot cobrem só o que o motor rastreia. A VRAM total do processo não está disponível.
- **Cache de shaders:** o modo frio apaga só o cache do projeto temporário. O cache do driver AMD continua ativo, então "frio" ainda é parcial. A compilação aparece em `first_frame` e no começo do aquecimento.
- **Janela:** sem borda e cobrindo o monitor de 1920 × 1080. O Godot a informa como `exclusive_fullscreen`. Com a opção `--borderless`, que o Godot 4.8 ignora, a área útil cai para 1920 × 1061. Por isso a opção vai no `project.godot` temporário.
- **Custo do medidor:** uma gravação em vetor pré-alocado por quadro, em GDScript. É desprezível diante de quadros de milissegundos, mas não é zero.
- **Tracy (D-033):** ainda não integrado. O Godot oficial não vem compilado com Tracy. Por isso esta medição é externa ao núcleo e não divide o quadro por sistema.
- Só testado no Windows 11 com RX 6600. Em Linux e macOS, o hardware fica como `indisponível` além do que o módulo `platform` informa.
