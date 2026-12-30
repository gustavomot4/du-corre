# Vila Madalena, Pinheiros e Rebouças

Notas da área `madalena`, feita em 30/12/2026. Ela liga a Paulista à Marginal Pinheiros pela Avenida Rebouças e leva à Vila Madalena por ruas de verdade. Tudo fica na escala e no lugar reais: nada foi encolhido nem deslocado. Coordenadas do mundo, em metros (x para leste, z para o sul, a partir do MASP).

## Divisas

| Com | Onde |
|---|---|
| Paulista | x = −1536, na Rebouças, na Doutor Arnaldo, na Oscar Freire e nas ruas dos Jardins |
| Marginal Pinheiros | a sul e a oeste, com as linhas em `area.toml`: Rebouças, Faria Lima, Teodoro Sampaio, Cardeal Arcoverde e as vizinhas |

Ao norte e a leste das linhas a área é fechada: Perdizes e Alto de Pinheiros são só vista. As alturas das divisas estão em `areas/seams/madalena-*.txt`, e os dois lados as seguem.

O recorte da Marginal traz as mesmas ruas que este em volta da divisa. Um retoque num dos `map.osm.gz` tem de ser repetido no outro.

## Beco dos grafites

É o Beco do Batman, com outro nome no jogo, porque marca e personagem de verdade ficam de fora. São a travessa e a Rua Gonçalo Afonso, com paralelepípedo, calçada estreita e os muros pintados do chão ao topo.

- **Os desenhos são do jogo.** Os murais de lá são obra de artistas e não entram, nem parecidos. São dez desenhos originais, calculados no shader ([street_art.gdshaderinc](../game/godot/world/street_art.gdshaderinc)): letras gordas, rosto com a cidade no cabelo, polvo com latas, fusquinha com fumaça colorida, onça, baleia, azulejos, rádio, beija-flor e pichação. Cada muro muda as cores, e o mesmo desenho não aparece duas vezes seguidas.
- **Onde:** no beco inteiro e, com menos muros, em volta (Medeiros de Albuquerque, Aspicuelta, Harmonia, Girassol, Fidalga, Luís Murat, Belmiro Braga e um trecho da Cardeal Arcoverde). A lista e a proporção de cada rua estão em [madalena.rs](../tools/osm-import/src/madalena.rs).
- **Outro lugar com grafite:** some a rua em `PAINTED` e aumente `AROUND`.

## Lojas e noite

As ruas da Vila têm um mercado próprio, `vila`, em [shops.toml](../game/data/shops.toml): bar, ateliê, galeria e restaurante. Aspicuelta, Mourato Coelho, Fidalga e vizinhas ficam abertas à noite. Do outro lado da Rebouças, Pinheiros vende o que a rua costuma vender. Antes o gerador dava a tudo depois da Paulista as lojas dos Jardins.

## Lugares

| Lugar | O que tem | Medida |
|---|---|---|
| Igreja do Calvário | A frente branca com capitéis marrons, o frontão com volutas, os quatro santos, a torre com pilares vermelhos, a casa ao lado, o terraço com as escadas e as três cruzes. Os painéis em cima das portas são obra de artista: aqui são placas lisas com uma cruz | Contorno do OpenStreetMap. Alturas por proporção em [fotos](https://commons.wikimedia.org/wiki/Category:Igreja_do_Calv%C3%A1rio_(S%C3%A3o_Paulo)) |
| Faculdade de Medicina | Os dois prédios gêmeos, com pórtico, arcos, torre, relógio e alas, o pátio de pedra portuguesa, o busto e os gramados com árvores. Fica na área `paulista` | Contorno do OpenStreetMap. Alturas por proporção em [foto](https://commons.wikimedia.org/wiki/Category:Faculdade_de_Medicina_da_Universidade_de_S%C3%A3o_Paulo). O jardim é estimado |
| Antenas do Sumaré | As quatro torres de televisão, vermelhas e brancas, com as luzes de aviso | Lugar do OpenStreetMap. Duas têm altura no mapa (155 e 160 m). As outras duas, de 105 e 46 m, são estimadas |

## O que é estimado

- Largura do beco (4,5 m), da Gonçalo Afonso (5 m) e das calçadas de lá (0,9 e 1,2 m), por foto.
- Quais muros são pintados fora do beco.
- Prédio que falta no OpenStreetMap vem do Google e da Microsoft, pela Overture, e altura que falta vem do Google Open Buildings 2.5D, como na Marginal (D-150).

## O que ficou simplificado

- **Estação Sumaré:** o viaduto existe, mas a estação de vidro pendurada nele, não. O relevo público deixa uns 6 m entre a avenida e o viaduto, e lá são uns 12.
- **Rua Artur de Azevedo:** saíram as duas alças de uma faixa ao lado da ponte sobre a Paulo Gontijo de Carvalho. No mapa elas desciam a 26 % e passavam a 0,6 m da laje.
- **Teodoro Sampaio:** as lojas de instrumento não têm ramo próprio, porque a lista de nomes está cheia (254 de 256).
- Santuário de Fátima, MuBE, Praça do Pôr do Sol e estação Vila Madalena estão no lugar, com o desenho comum.
- **Feira da Benedito Calixto:** a praça está vazia, sem as barracas de sábado.

## Refazer o recorte

Os programas e a ordem em que rodam ficam fora do Git, com o dono, porque dependem de arquivos de vários gigas. O recorte pronto é `areas/madalena/map.osm.gz`.

## Teste

[reboucas.gd](../game/godot/tests/reboucas.gd) leva o carro do piloto automático da Paulista à Marginal pela Rebouças, volta, entra na Vila e passa pelo beco. Ele precisa das três áreas geradas: `godot --headless --path godot --fixed-fps 120 --script res://tests/reboucas.gd -- kmh=60`. Roda com a rua vazia, sem carros estacionados: o piloto sai das curvas até 1,5 m fora da linha, e as vagas ocupadas mudam a cada mapa gerado. As três curvas em grampo da Vila são feitas a 26 km/h.
