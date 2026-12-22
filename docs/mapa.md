# O mapa do jogo

> Estado: a lista de lugares e o tamanho reduzido foram escolhidos pelo dono em 22/12/2026 (D-071), e no mesmo dia ele gostou de mais cinco (D-072). Guarulhos ficou de fora por agora. O desenho das ligações abaixo é proposta e espera o aceite dele. O recorte que já existe está em [mapa-prototipo.md](mapa-prototipo.md).

## A regra da redução

**Os lugares ficam em tamanho real. O que encolhe é o caminho entre eles.** Rua, prédio e carro encolhidos estragam a direção, porque a faixa fica estreita e a curva fecha demais. Por isso o mapa é feito de recortes reais do OpenStreetMap, aproximados uns dos outros e ligados por trechos curtos das avenidas que já os ligam de verdade.

O mapa fica com uns 68 km², sete vezes o de hoje, contando as faixas estreitas das marginais e da rodovia, e com nada a mais de 8 km do meio em cada eixo. Para isso a origem sai do MASP e vai para o centro do mapa novo. Assim a precisão das posições continua boa sem a origem flutuante.

## Os lugares

| Recorte | O que entra | Distância real do MASP | No jogo, dirigindo |
|---|---|---|---|
| Paulista e Augusta | O recorte de hoje, com mais detalhe | 0 | 0 |
| Sé e Liberdade | Praça e catedral, prédios antigos, lanternas e portal | 2 a 3 km | sem redução |
| Ibirapuera | Lago, marquise, obelisco e as avenidas em volta | 2,9 km | sem redução |
| Radial Leste | Pistas, metrô e trem correndo ao lado, estações | 3 a 19 km | 4 km de avenida |
| Estádio e quebrada | O estádio da zona leste e a quebrada em volta, com ladeira, viela e casa de laje | 19 km | 9 km |
| Rio Tietê | Um trecho da marginal, com o rio e as pontes | 5 km | 7 km de marginal |
| Marginal Pinheiros | O rio, a ponte estaiada e a avenida que chega nela | 7 km | 8 km |
| Autódromo de Interlagos | A pista no traçado e no relevo reais, 4,3 km | 16 km | 10 km |
| Aeroporto de Congonhas | Pista de quase 1,9 km, avião pousando por cima da avenida, entrega no terminal | 7 km | 6 km |
| Pico do Jaraguá | A subida em serra, o lugar do drift, com a cidade embaixo | 16 km | 10 km até o pé da serra |
| Sambódromo | Reta de 530 m para arrancada, ao lado do Tietê | 5 km | 5 km |
| Minhocão | A via elevada entre os prédios, perto do fim da Augusta | 2 km | sem redução |
| Rua do som e acessório | Duque de Caxias, no Centro, com as lojas de peça do jogo | 3 km | sem redução |

Detalhes de um ou dois quarteirões, no caminho dos outros: Mercadão, Estação da Luz, o beco dos grafites da Vila Madalena e os galpões da Mooca e do Brás.

**Guarulhos, de fora por agora.** Em tamanho real ocupa uns 11 km², mais que o mapa de hoje, com pistas de 3,7 e 3 km. Ficaria a nordeste, depois da Marginal Tietê, a uns 12 km de avenida do MASP.

O parque é o Ibirapuera, porque quase encosta no mapa de hoje. O Villa-Lobos fica a 7 km, para o outro lado.

## As ligações

- **Volta do leste:** Paulista, 23 de Maio, Sé, Radial Leste, estádio, Jacu-Pêssego, Marginal Tietê, Tiradentes e de volta. A Salim Farah Maluf corta a volta no meio.
- **Volta do oeste:** Paulista, Rebouças, Marginal Pinheiros, ponte estaiada, Roberto Marinho, Ibirapuera, 23 de Maio e de volta. O autódromo fica na ponta sul da marginal.
- **Vias rápidas:** Marginal Tietê (11,5 km) e Marginal Pinheiros (9 km) se encontram no Cebolão e fazem um corredor só, do autódromo até perto do estádio. A 23 de Maio corta a cidade pelo meio.
- **Rodovia:** a dos Bandeirantes sai da Marginal Tietê, passa pelo Jaraguá e vai até um retorno, com 5,6 km. É o lugar da velocidade máxima. Proposta, espera o aceite do dono.
- **Trilhos:** o metrô e o trem correm juntos ao lado da Radial, do estádio ao Brás. Dali o metrô entra debaixo da terra até a Sé, e o trem segue por cima até a Estação da Luz e a Barra Funda. O dono apontou o erro: o primeiro desenho levava os dois para a Sé.
- **As bordas são coisas da cidade:** rio, muro de trilho, barranco e prédio. Ninguém cai do mapa.

## Paulista e Augusta

A Paulista já está inteira, 2,7 km da Consolação ao Paraíso, com 240 prédios na beira. Endereço e altura vêm do OpenStreetMap. Hoje só o MASP tem forma própria. Falta dar forma a:

| Prédio | Número | Altura no mapa |
|---|---|---|
| Casa das Rosas | 37 | 9 m |
| Prédio da Gazeta, com a escadaria | 900 | 85 m |
| Pirâmide da indústria | 1313 | a conferir |
| Casarão da lanchonete | 1811 | 9 m |
| Casarão Franco de Melo | 1919 | 8 m |
| Conjunto Nacional | 2073 | 25 andares |
| Prédio do banco na esquina da Augusta | 2100 | 90 m |

Também entram a ciclovia do canteiro central com gente de bicicleta, as entradas do metrô e o Parque Trianon mais fechado.

A Augusta à noite é a rua mais acesa do mapa: bar com mesa na calçada, letreiro de neon, fila na porta e trânsito lento.

## Nomes

Rua, bairro, praça, parque e estação usam o nome real. **Lanchonete, banco, clube de futebol e emissora são inventados**, com a mesma arquitetura e outro letreiro, como já é com as lojas.

## Ordem

1. Ensinar o gerador a colar recortes: cada um com a sua posição, relevo que casa na emenda e avenida que continua.
2. Sé e Liberdade com Minhocão e Duque de Caxias, depois Ibirapuera e Congonhas. Quase todos encostam no mapa de hoje.
3. Leste e norte: Radial, metrô e trem, estádio, quebrada, Tietê, sambódromo e Jaraguá.
4. Sul: Marginal Pinheiros, ponte estaiada e autódromo. O dia de pista da carreira passa para lá.
5. Detalhe da Paulista e a noite da Augusta.

## O que o gerador ainda não faz

Rio, linha de trem, túnel, muro e portão, barranco com grama, casa de laje, ponte com cabos, via elevada longa, estrada de serra e pista de aeroporto. Cada um entra com o primeiro recorte que precisa dele.
