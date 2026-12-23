# Estúdio da trilha

Faz as músicas do **Du Corre**: toca os instrumentos, põe os recortes de voz na batida e mixa. Cada música é um arquivo de texto em [game/data/music](../../game/data/music/), e o resultado vai para `generated/music/<id>.ogg`, fora do Git.

Sem esses arquivos, o jogo toca as mesmas músicas só com os instrumentos, calculados na hora pela crate [dc-music](../../game/crates/dc-music/).

## Usar

Na raiz, com Python 3.11+ e Cargo:

```sh
python tools/music/studio.py                 # todas as músicas
python tools/music/studio.py racha neon      # só estas
python tools/music/studio.py --check         # lê tudo e confere vozes e recortes, sem gravar
python tools/music/studio.py --list          # o que existe
python tools/music/studio.py --stems racha   # grava também só as vozes
```

Na primeira vez, o programa cria um ambiente próprio em `generated/music/.venv` e baixa o que está em [models.toml](models.toml) (cerca de 330 MB, com sha256 conferido). As 28 músicas levam de um a três minutos.

## A lista

Ninguém canta verso. A voz entra como nas montagens de baile: palavras curtas, gritos e vogais que repetem e viram melodia (D-080).

| Música | Quem | Vozes | Quando toca |
|---|---|---|---|
| Du Corre | Bonde do Retorno | "Du corre", palavras de quebrada e vozes de gente | tela inicial (é o tema) |
| Rebaixado | Bonde do Retorno | gritos, rima picada e "baixou" | tela inicial e rua |
| Embaixo do Vão | Dona Marcha | canto picado e vogais | rua |
| Marginal Vazia | Dona Marcha | melodia de vogal | rua |
| Montagem Acende o Farol | DJ Faixa Dupla | vogais e "acende" | rua |
| Dona da Pista | Dona Marcha | "dela", "chora", "vem" | racha e rua |
| Giroflex no Retrovisor | MC Rebite | rádio da polícia, rima picada e vogais | fuga |
| Racha na Paulista | DJ Faixa Dupla | "pisa", "mete marcha", "sexta-feira" | racha |
| Cadê? Sumiu | Os Cria do Vão | "cadê", "sumiu" e japonesa | fuga |
| Liberdade, 2 da Manhã | Yoru 84 | japonesa | tela inicial e racha |
| Serra Velha | Yoru 84 | japonesa | racha e fuga |
| Neon Augusta | Neko Garoa | japonesa, com um refrão curto | rua e tela inicial |

"Troco no Chapéu" e "Ladeira de Bossa" são de violão sozinho, para os músicos de calçada.

As batidas de baile não têm voz nenhuma. São para os bares e para as corridas no meio do baile. Três já tocam também no racha e na fuga.

| Batida | Estilo | BPM | O que a reconhece |
|---|---|---|---|
| Mandelão do Escadão | mandelão (São Paulo) | 132 | bumbo estourado, tom de lata e uma nota só |
| Berimbau Elétrico | beat berimbau | 130 | toque de capoeira com caxixi no lugar do sintetizador |
| Bolha d'Água | beat bolha (Baixada Fluminense) | 138 | melodia de bolhas |
| Agudo de Trincar Vidro | beat agudo, o "tuim" | 136 | apito que atravessa a parede |
| Bruxaria da Meia-Noite | bruxaria (São Paulo) | 142 | coro, caixinha de música e trítono |
| Fininho de Vitória | beat fino (Espírito Santo) | 145 | boca, lata e metal, quase sem grave |
| Paredão Automotivo | automotivo | 136 | grave serrado e buzina |
| Cento e Cinquenta | 150 BPM (Rio) | 150 | tamborzão acelerado |
| Tamborzão da Laje | tamborzão dos anos 2000 | 130 | bateria eletrônica, atabaque e agogô |
| Praça às Três | funk de BH | 128 | vazio, grave e sino no eco |
| Rasteirinha no Quintal | rasteirinha | 96 | pandeiro, atabaque e cavaquinho |
| Brega da Lata | brega funk (Recife) | 164 | lata no contratempo e teclado |
| Eletrofunk na BR | eletrofunk (Paraná) | 130 | bumbo reto e serra larga |
| Flauta do Beco | beat de flauta | 131 | flauta doce no comando |

Artistas, palavras e melodias são inventados. Nenhum MC real é imitado, e nenhuma gravação de meme entra. Usar a voz ou a música de alguém pede autorização por escrito, mesmo em trecho curto e mesmo quando a pessoa é conhecida por liberar. As palavras são livres: "sexta-feira" está aqui na voz de um MC que não existe.

## Escrever uma música

Tudo em semicolcheias, 16 por compasso.

- **`[track.<nome>]`** é um instrumento, com `voice` (kick, bass, brass, cowbell, bell, pad...), volume, eco e sala. `duck` faz o som ceder ao bumbo.
- **`riff.<nome>`** é o que ele toca. Bateria usa um sinal por semicolcheia (`X` forte, `x` médio, `o` fraco, `,` quase nada, `r` e `t` rufam, `.` silêncio). Melodia usa nota, oitava e duração: `D3!:2` é um ré acentuado de duas semicolcheias, e `~` escorrega da nota anterior.
- **`[part.<nome>]`** diz quantos compassos dura e que riff cada instrumento toca. `end` troca o último compasso. `form` põe as partes em ordem, e `drop_bar` marca o ponto forte, por onde a fuga e o racha começam.
- **`[[adlib]]`** põe recortes de voz na batida, como os botões de um DJ. `pads` dá uma letra a cada recorte de [chops.toml](chops.toml), e `play` diz em que semicolcheia cada um entra (maiúscula é mais forte). Um recorte corta o anterior. Com `pad` e `notes`, um recorte só vira instrumento e toca a melodia. `fx` troca o tratamento e `tape` sobe ou desce em semitons.
- **`[[sing]]`** é um verso cantado, para os refrões curtos em japonês: `who` ([cast.toml](cast.toml)), texto, `lang` e `notes`. O número de sílabas tem que bater, e o `--check` diz onde não bate.

Um recorte novo em `chops.toml` pode ser gravação em CC0 (`file`), uma palavra falada por um MC do Piper (`mc`) ou por alguém do elenco (`who`).

`cargo test -p dc-music`, dentro de `game/`, confere se toda música pode ser lida e se todo momento do jogo tem opção.

## Como a voz canta

O [Kokoro](https://github.com/thewh1teagle/kokoro-onnx) é um modelo de fala. [singer.py](singer.py) troca a altura e a duração que ele escolheu para cada fonema pelas da partitura, antes de o som existir. Assim a voz sai cantada na nota, e não esticada depois. Cada artista mistura vozes do modelo, e daí sai um timbre que não é o de ninguém. [pads.py](pads.py) corta, afina e repete os recortes, e [effects.py](effects.py) estreita, satura, dobra e põe o eco que pula de um ouvido para o outro.

## Referências consultadas em 22 e 23/12/2026

| Fonte | Licença | O que foi aproveitado |
|---|---|---|
| [thewh1teagle/kokoro-onnx](https://github.com/thewh1teagle/kokoro-onnx) 0.6.1 e o modelo Kokoro v1.0 | MIT e Apache-2.0 | O modelo de voz e o leitor em português |
| [hexgrad/misaki](https://github.com/hexgrad/misaki) 0.9.4 | Apache-2.0 | Leitura do japonês |
| [rhasspy/piper-voices](https://huggingface.co/rhasspy/piper-voices), vozes cadu e faber, com [piper-tts](https://github.com/OHF-Voice/piper1-gpl) 1.9.2 | CC0 e GPL-3.0 | Os dois MCs das palavras curtas, os mesmos da primeira música do menu |
| [CAT-FOX_ALEX no Freesound](https://freesound.org/people/CAT-FOX_ALEX/) (868430, 833678, 881811 e 868417) e [blainksaint 738227](https://freesound.org/people/blainksaint/sounds/738227/) | CC0 | Vozes de gente: roda de funk, gritos, canto e cacos de rima |
| [spotify/pedalboard](https://github.com/spotify/pedalboard) 0.9.26 | GPL-3.0 | Filtros, sala, distorção e gravação em ogg |
| [Speechrezz/Le-Phonk](https://github.com/Speechrezz/Le-Phonk) | MIT | Só lido: ordem dos estágios de distorção |
| [hablamusic/suno-latin-producer](https://github.com/hablamusic/suno-latin-producer) | MIT | Só lido: estrutura de letra por estilo |
| Estilos de funk em [Rate Your Music](https://rateyourmusic.com/genre/funk-brasileiro/), [Melodigging](https://www.melodigging.com/genre/funk-mandelao) e [Mixmag](https://mixmag.net/feature/the-mix-073-dj-k-brazil-bruxaria-funk-mandelao-interview) | texto | Só lido: andamento e marca de cada batida. Berimbau e agudo não têm fonte escrita e saíram de conhecimento próprio |
| Pacotes de vozes de funk no GitHub e no SampleFocus | sem licença ou sem CC0 | Nada. Não dá para usar |
