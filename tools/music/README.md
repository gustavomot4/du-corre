# Estúdio da trilha

Faz as músicas do **Du Corre**: toca os instrumentos, põe as vozes para cantar e mixa. Nada é gravado nem baixado pronto. Cada música é um arquivo de texto em [game/data/music](../../game/data/music/), e o resultado vai para `generated/music/<id>.ogg`, fora do Git.

Sem esses arquivos, o jogo toca as mesmas músicas só com os instrumentos, calculados na hora pela crate [dc-music](../../game/crates/dc-music/).

## Usar

Na raiz, com Python 3.11+ e Cargo:

```sh
python tools/music/studio.py                 # todas as músicas
python tools/music/studio.py racha neon      # só estas
python tools/music/studio.py --check         # lê tudo e confere as sílabas, sem cantar
python tools/music/studio.py --list          # o que existe
python tools/music/studio.py --stems racha   # grava também só as vozes
```

Na primeira vez, o programa cria um ambiente próprio em `generated/music/.venv` e baixa o modelo de voz descrito em [models.toml](models.toml) (cerca de 200 MB, com sha256 conferido). As doze músicas levam uns minutos na primeira vez. Depois, só o verso que mudou é cantado de novo.

## A lista

| Música | Quem | Vozes | Quando toca |
|---|---|---|---|
| Du Corre | Bonde do Retorno | brasileiras | tela inicial (é o tema) |
| Rebaixado | Bonde do Retorno | brasileiras | tela inicial, garagem e rua |
| Embaixo do Vão | Seu Graveto | brasileira | rua |
| Marginal Vazia | Dona Marcha e MC Rebite | brasileiras | rua |
| Montagem Acende o Farol | DJ Faixa Dupla | brasileira | rua |
| Dona da Pista | Dona Marcha | brasileiras | racha e rua |
| Giroflex no Retrovisor | MC Rebite | brasileiras | fuga |
| Racha na Paulista | DJ Faixa Dupla | misturadas | racha |
| Cadê? Sumiu | Os Cria do Vão | misturadas | fuga |
| Liberdade, 2 da Manhã | Yoru 84 | japonesas | tela inicial e racha |
| Serra Velha | Yoru 84 | japonesas | racha e fuga |
| Neon Augusta | Neko Garoa | japonesas | rua e tela inicial |

Artistas, letras e melodias são inventados. Nenhum MC real é imitado: usar a voz ou a música de alguém pede autorização por escrito, mesmo quando a pessoa é conhecida por liberar.

## Escrever uma música

Tudo em semicolcheias, 16 por compasso.

- **`[track.<nome>]`** é um instrumento, com `voice` (kick, bass, brass, cowbell, bell, pad...), volume, eco e sala. `duck` faz o som ceder ao bumbo.
- **`riff.<nome>`** é o que ele toca. Bateria usa um sinal por semicolcheia (`X` forte, `x` médio, `o` fraco, `,` quase nada, `r` e `t` rufam, `.` silêncio). Melodia usa nota, oitava e duração: `D3!:2` é um ré acentuado de duas semicolcheias, e `~` escorrega da nota anterior.
- **`[part.<nome>]`** diz quantos compassos dura e que riff cada instrumento toca. `end` troca o último compasso. `form` põe as partes em ordem, e `drop_bar` marca o ponto forte, por onde a fuga e o racha começam.
- **`[[sing]]`** é um verso: parte, compasso, quem canta (`who`, de [cast.toml](cast.toml)) e o texto. Com `notes` a voz canta. Com `flow` ela faz rap, um sinal por sílaba. O número de sílabas tem que bater, e o `--check` diz onde não bate. Verso em japonês leva `lang = "ja"`.

`cargo test -p dc-music`, dentro de `game/`, confere se toda música pode ser lida e se todo momento do jogo tem opção.

## Como a voz canta

O [Kokoro](https://github.com/thewh1teagle/kokoro-onnx) é um modelo de fala. [singer.py](singer.py) troca a altura e a duração que ele escolheu para cada fonema pelas da partitura, antes de o som existir. Assim a voz sai cantada na nota, e não esticada depois. Cada artista mistura vozes do modelo, e daí sai um timbre que não é o de ninguém. [effects.py](effects.py) distorce, dobra, passa no vocoder ou faz a galera gritar junto.

## Referências consultadas em 22/12/2026

| Fonte | Licença | O que foi aproveitado |
|---|---|---|
| [thewh1teagle/kokoro-onnx](https://github.com/thewh1teagle/kokoro-onnx) 0.6.1 e o modelo Kokoro v1.0 | MIT e Apache-2.0 | O modelo de voz e o leitor em português |
| [hexgrad/misaki](https://github.com/hexgrad/misaki) 0.9.4 | Apache-2.0 | Leitura do japonês |
| [spotify/pedalboard](https://github.com/spotify/pedalboard) 0.9.26 | GPL-3.0 | Filtros, sala, distorção e gravação em ogg |
| [Speechrezz/Le-Phonk](https://github.com/Speechrezz/Le-Phonk) | MIT | Só lido: ordem dos estágios de distorção |
| [hablamusic/suno-latin-producer](https://github.com/hablamusic/suno-latin-producer) | MIT | Só lido: estrutura de letra por estilo |
| Pacotes de vozes de funk no GitHub e no SampleFocus | sem licença ou sem CC0 | Nada. Não dá para usar |
