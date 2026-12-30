# Filme da tela de carregamento

Carros tunados do jogo com o motor no máximo, cortados na batida de uma música feita para eles (D-139). Este programa grava tudo: cenas, motores e música.

## Usar

Na raiz, com Python 3.11+ e NumPy (que já vem com a biblioteca `shapely` do gerador da marca):

```sh
python tools/loading/make.py
python tools/loading/make.py --godot "C:/caminho/Godot.exe"
```

Antes, o jogo precisa estar pronto para abrir: ponte compilada, malhas dos carros e fonte da marca. O programa usa o Godot da variável `GODOT`, do `PATH` ou de `generated/lab/tools`. **Precisa de placa de vídeo:** uma janela mostra o filme enquanto ele é desenhado. Não minimize essa janela, porque o Godot para de desenhar.

Saem `film.jpgs` (imagem, 1280 × 720, cerca de 45 MB) e `film.wav` (som) em `generated/loading/`, fora do Git. Sem os dois, o jogo usa a cortina simples. O [iniciador do Windows](../launcher/README.md) grava sozinho na primeira atualização e só repete quando algo aqui, em `game/godot/loading/` ou em `dc-audio` muda.

## Como sai

1. [reel_cues.gd](../../game/godot/loading/reel_cues.gd) escreve o que cada motor faz em cada cena.
2. O exemplo `reel` da `dc-audio` toca esses motores com as vozes do jogo.
3. [song.py](song.py) toca a música, e [mix.py](mix.py) põe os motores embaixo dela.
4. [reel_film.gd](../../game/godot/loading/reel_film.gd) desenha os 576 quadros. Cada um soma quatro instantes, o que dá o rastro do movimento.
5. `pack`, em [make.py](make.py), põe os quadros um atrás do outro em `film.jpgs`, com o fim de cada um no começo do arquivo. O jogo abre cada foto fora do quadro ([film_frames.gd](../../game/godot/loading/film_frames.gd)). Era um vídeo `.ogv`, que parava o jogo por 0,25 s a cada pulo.

## Mudar

- **Carros, peças, cores e câmeras:** `LOOKS` e `SHOTS`, em [reel.gd](../../game/godot/loading/reel.gd). O teste `res://tests/loading.gd` reprova buraco entre cenas e peça que não cabe no carro.
- **Cenas com outra duração:** mude também `SHOTS` em `mix.py`. `python tools/loading/test_loading.py` confere se os dois batem.
- **Outra música:** o filme é cortado a 100 batidas por minuto, em quatro tomadas de oito batidas. Cada tomada precisa abrir no primeiro tempo de um compasso.

## Direitos

A música é original e calculada por código, sem gravação, letra nem voz de ninguém. O pedido citou *Need for Speed Underground 2* e "Get Low" só como clima: nada dos dois foi usado nem imitado.
