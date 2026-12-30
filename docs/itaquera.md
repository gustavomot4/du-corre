# Radial Leste, do Tatuapé a Itaquera

Notas da área que continua a [Radial Leste](radial-leste.md) do Tatuapé ao estádio, feita em 30/12/2026. Tudo na escala e no lugar reais. Coordenadas do mundo, em metros (x para leste, z para o sul, a partir do MASP).

## O que tem

224 blocos, 14,7 km², 171 MB, 308 km de ruas. O bloco mais pesado tem 86 mil triângulos (o limite é 150 mil), e o típico, 56 mil, como na Radial. A avenida muda de nome no caminho: Rua Melo Freire, Avenida Conde de Frontin, Avenida Antônio Estêvão de Carvalho, Avenida Doutor Luíz Ayres e Avenida José Pinheiro Borges. Passa por Vila Carrão, Penha, Vila Matilde, Guilhermina, Patriarca e Artur Alvim, com o metrô e o trem do lado.

Do Tatuapé a Artur Alvim o recorte é uma faixa que segue a avenida. Em Itaquera ele abre: estádio, estação, shopping, os conjuntos da Cohab I e o bairro em volta, com casa de laje, bloco aparente e caixa d'água (mistura `quebrada`). No Aricanduva, ao norte, ficam as oficinas (mistura `oficinas`).

## Divisa com a Radial

Em x = 8960, com 579 alturas em `seams/itaquera-radial.txt`. A Radial ganhou os blocos (33, −11) e (34, −11), para a divisa não cortar um viaduto. Não há degrau: o maior erro medido é de 5,8 mm.

Livres para quem vier depois: ao norte de z = −16 (blocos) e a oeste de x = 39. A Marginal Tietê pode chegar pela Avenida Aricanduva.

## Túneis da avenida

O mapa tem três passagens por baixo, e as três se dirigem: na frente da estação, por baixo dos trilhos (Túnel Jornalista Odon Pereira) e a da Águia de Haia por baixo da avenida. O lado oeste do Odon Pereira tem 60 m a mais de rampa aberta que na vida real, porque o relevo de satélite não mostra o corte e a descida ficaria com 30 %.

## Estádio

Planta em [arena.rs](../tools/osm-import/src/arena.rs), prédio em [landmarks/arena.rs](../tools/osm-import/src/landmarks/arena.rs), materiais em [arena_looks.gdshaderinc](../game/godot/world/arena_looks.gdshaderinc) e piso em [arena_floor.gdshaderinc](../game/godot/world/arena_floor.gdshaderinc).

| Parte | No jogo | De onde vem |
|---|---|---|
| Lugar e contorno | Os do mapa, com a esplanada em nível e o campo 10 m abaixo dela | OpenStreetMap; o rebaixo, de fotos |
| Cobertura | 246 m de leste a oeste, branca, com abertura de 90 por 149 m sobre o campo, faixa de vidro em volta e treliças | Contorno do OpenStreetMap, espessura e curva das fotos |
| Prédio oeste | Caixa de vidro leitoso de 221 m, com a ondulação no meio, sobre o térreo recuado | Contorno do OpenStreetMap, desenho das fotos |
| Prédio leste | Tela de lâminas de vidro que acende à noite, sobre pernas inclinadas | Contorno do OpenStreetMap, desenho das fotos |
| Arquibancadas | Anel de baixo em toda a volta, dois níveis nos lados, pontas norte e sul abertas para a rua | Fotos |
| Esplanada | Lajes claras, catracas, grades, postes, bares, quadra de basquete e de futsal | OpenStreetMap e fotos |
| Estacionamentos | Leste e oeste, com as vagas | OpenStreetMap |

**Fora de propósito:** o escudo do clube, o nome do patrocinador e as imagens da tela. No lugar delas há um desenho de luz nosso. É a mesma regra das lojas e dos murais.

**Simplificado ou estimado:** alturas e proporções saíram de fotos, com erro de até um metro. O relevo de satélite é da época da obra, então a esplanada e os taludes foram refeitos à mão. Não há interior nos prédios nem torcida nas cadeiras. Ninguém entra de carro no gramado.

## Estação, passarela e shopping

- **Estação Corinthians-Itaquera:** cobertura sobre pilares, com a faixa de telha vermelha (`red`, em `[rails]`). Por dentro só há plataforma e trilho.
- **Passarela do estádio:** 141 m, viga de concreto, fita de janelas, telhado vermelho, escoras amarelas e duas torres. A escada não se sobe.
- **Shopping ao lado da estação:** o mesmo desenho de listras do shopping do Tatuapé, sem nome.
- **Outras estações da linha** (Carrão, Penha, Vila Matilde, Guilhermina-Esperança, Patriarca e Artur Alvim): cobertura e plataformas, como na Radial.

## Campinhos e escadões

São 236 campos e quadras e 8 escadões. [pitches.rs](../tools/osm-import/src/pitches.rs), ligado por `pitches = true` no `area.toml`. Todo campo que o mapa marca vira campo de verdade: terra batida, grama gasta ou quadra pintada, com linhas, traves e alambrado. Escada entre duas ruas vira escadão, e parte deles é pintada. O lugar e o tamanho são do mapa. Quando o mapa não diz o piso, ele é sorteado. Outras áreas podem usar.

## Trens

Dois consertos que valem para as duas áreas:

- **Os trens não apareciam no jogo aberto pela Paulista:** só a área de partida era lida. Agora [trains.gd](../game/godot/world/trains.gd) lê todas as que estão em `city.toml` e emenda a linha na divisa.
- **O sentido vem do mapa:** o metrô corre pela direita e o trem pela esquerda, como na vida real.

## Números em uso

`Landmark` 200 (estádio) e 201 (passarela), com 202 a 209 guardados. `detail` de `Trim::Ashlar` de 120 a 138. Piso 22 em `old_town::pavement`.

## Onde o jogo se afasta da realidade

- As obras e a data são as do mapa de 21/12/2026. Obra em andamento não aparece.
- Uma rua de serviço passa a 0,4 m de um trilho, em (18658, −2122), e há uma saída de 48 % com poucos metros, em (18791, −1717). Nenhuma das duas fica no caminho da avenida.
- Uma rua sem saída da borda fecha com tapume, como nas outras áreas.

## Teste

`tests/avenue.gd` dirige sozinho do Centro ao estádio e volta. Em 30/12/2026 fez 18,4 km em cada sentido, a até 90 km/h, sem parar e sem sair da faixa mais que 1,1 m.

## De onde vem o mapa

OpenStreetMap de 21/12/2026 (ODbL) e o relevo do Copernicus. Fotos foram vistas só para conferir forma e proporção. Nenhuma entra no jogo nem no repositório.
