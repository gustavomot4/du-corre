# Mapa do protótipo: Avenida Paulista e arredores

## Área

A Avenida Paulista inteira, da Consolação ao Paraíso, mais algumas quadras para cada lado.

Retângulo de recorte **aproximado** (conferir no openstreetmap.org antes de gerar):

| Limite | Valor |
|---|---|
| Norte | latitude -23,5500 |
| Sul | latitude -23,5760 |
| Oeste | longitude -46,6700 |
| Leste | longitude -46,6400 |

Isso dá uns 3 × 3 km, cerca de 12 × 12 blocos de 256 m.

## Ruas que precisam estar dentro

- Av. Paulista (eixo principal, ~2,8 km)
- Rua da Consolação
- Rua Augusta (com a descida forte para o centro: boa para testar ladeira)
- Rua Haddock Lobo
- Rua Bela Cintra
- Rua Frei Caneca
- Alameda Santos e Alameda Jaú (paralelas à Paulista)
- Rua Peixoto Gomide
- Av. Brigadeiro Luís Antônio
- Av. Bernardino de Campos / região do Paraíso

## Por que é uma boa área de teste

- Avenida larga e reta, para velocidade, e ruas estreitas com ladeiras ao redor.
- Muito prédio alto, que testa o desempenho do carregamento e do desenho.
- Pisos variados, cruzamentos e trânsito denso.
- Pontos marcantes que ajudam o jogador a se localizar. Serão representações próprias, simplificadas, geradas a partir do contorno do mapa.

## Fontes de dados (gratuitas)

| Dado | Fonte | Licença / crédito |
|---|---|---|
| Ruas, calçadas, prédios (contorno, altura, andares) | OpenStreetMap (extração do recorte ou arquivo do estado de SP) | ODbL: "© colaboradores do OpenStreetMap" |
| Relevo | SRTM ou Copernicus DEM (30 m) | Domínio público / crédito Copernicus |

O arquivo bruto do OSM (`.osm`/`.osm.pbf`) fica fora do git; o `osm-import` baixa ou lê o recorte e gera os blocos em `generated/`.

## Limitações esperadas

- Altura de prédio nem sempre vem no OSM; o gerador estima por tipo e região quando faltar.
- Relevo de 30 m é grosso: as ladeiras saem certas, mas meio-fio e degraus são feitos pelo gerador.
