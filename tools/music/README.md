# Preparo da trilha

As músicas do **Du Corre** são gravações escolhidas pelo dono (D-094). Este programa pega os arquivos originais, corta o silêncio das pontas, fecha o loop, iguala o volume e grava `.ogg` em `generated/music/`, com a lista `songs.json` que o jogo lê.

## Usar

Na raiz, com Python 3.11+:

```sh
python tools/music/prepare.py "C:/pasta/com/as/musicas"
python tools/music/prepare.py "C:/pasta/com/as/musicas" race chase   # só estas
```

Na primeira vez, o programa cria um ambiente próprio em `generated/music/.venv` e instala NumPy e pedalboard. Para ler os originais, usa o `ffmpeg` se houver. Sem ele, usa o decodificador do Windows ([decode.ps1](decode.ps1)) ou o `afconvert` do macOS. As 21 músicas levam cerca de dois minutos.

**Os originais e os `.ogg` ficam fora do Git.** Uma cópia nova do repositório roda sem música até alguém rodar o comando com a pasta dos originais. Guarde uma cópia dessa pasta.

## Qual toca quando

O momento de cada uma está em [songs.toml](../../game/data/music/songs.toml).

| Momento | Música | Andamento | Comportamento |
|---|---|---|---|
| Abertura do jogo | Bloodline Anthem | 88 | uma vez. Sai quando o jogador mexe no menu |
| Menu | Car Audio | 94 | loop, e depois as de rádio com a tecla N |
| Garagem | Garagem e as nove novas | — | uma depois da outra, em ordem sorteada |
| Rua de dia | as treze de rádio | — | uma depois da outra, em ordem sorteada |
| Rua à noite | Night Street | 90 | loop, e as de rádio com a tecla N |
| Racha | Racha | 150 | loop. O ponto forte cai na largada |
| Racha contra o chefe | Vendetta | 80 | loop. Chefe é quem tem `boss = true` em [rivals.toml](../../game/data/career/rivals.toml) |
| Fuga | Fuga | 143 | loop, já no ponto forte |
| Racha perdido ou preso | Defeat | 74 | uma vez, 22 segundos, e a rua volta |

De rádio na rua: Baile Melódico, Ignition Chase, Lluvia En Cristal, Turbo Rush e, também na garagem, After Hours, Asfalto, Bad Habits, Broken Vows, Concreto, Lowrider, No Snitches, Sin Perdón e Veneno (D-112). As quatro primeiras são também as que saem dos bares e do porta-malas do ponto de encontro, menos a Lluvia. Os músicos de calçada tocam violão por código, com as músicas escritas em `game/data/music/violao-*.toml` (D-096). Este preparo não mexe nelas.

## Como o loop é escolhido

O programa acha a batida, testa todo par de compassos em que cabe pelo menos metade da música e fica com o par em que os oito tempos em volta mais se parecem. Depois alinha as duas ondas e mistura um tempo de uma com a outra. A coluna `alike` da saída diz o quanto se parecem, de 0 a 1. `drop`, o segundo em que a música explode, também sai da medição, e dá para escrever à mão em `songs.toml`.

## Direitos

A etiqueta interna dos arquivos diz que vieram do Producer.ai, hoje do Google. Em 23/12/2026, os [termos gerais](https://policies.google.com/terms) diziam que o Google não reivindica o conteúdo gerado. Não encontramos regra sobre distribuir essas músicas dentro de um jogo. **Antes de publicar uma versão do jogo com elas, confira os termos do serviço e do plano usado.** Elas não estão sob a GPL.
