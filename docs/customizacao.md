# Customização de cada carro

Proposta do Claude de 25/12/2026, **aceita pelo dono em 27/12/2026 (D-122).** O pedido dele: cada carro tem uma custom um pouco diferente do outro.

## A ideia

- **Catálogo comum.** Mecânica, rodas, pintura, película, neon e interior servem em todos os carros, como hoje (D-109).
- **Peças da casa.** Cada carro ganha de três a cinco peças que só ele tem. São as que fazem alguém olhar e dizer "esse é daquela turma".
- **Dois estilos por carro.** São montagens prontas, tiradas do que se vê na rua. O jogador compra o conjunto de uma vez ou peça a peça, e pode misturar tudo.
- **Peça que não combina sai da loja daquele carro.** Um difusor de pista na Saveiro ou um quebra-mato no Celta só poluem a lista. Isso também deixa o menu mais curto. Quem já comprou a peça continua com ela.

## Carro por carro

| Carro | Estilo 1 | Estilo 2 | Peças só dele | Sai da loja |
|---|---|---|---|---|
| **Seta** (Celta) | **Rebaixado de bairro.** Mola cortada, beiço, vidro escuro e ponteira larga | **Popular de pista.** Banco de corrida, roda leve e adesivo | calota esportiva, lanterna fumê inteira, som na tampa do porta-malas | para-choque de pista, alargador caixote, blower, quebra-mato |
| **Corça** (Corsa) | **Tuning anos 2000.** Para-choque aberto, tribal, neon e quatro ponteiras | **SS discreto.** Uma cor só, roda aro 17 e aerofólio baixo | farol de máscara negra, aro 17 da época, som no porta-malas | quebra-mato, blower, bagageiro |
| **Gole** (Gol quadrado) | **Turbo de arrancada.** Capô com ressalto, cano reto e pneu largo na frente | **GTI de colecionador.** Tudo de época, só mais baixo | turbina aparecendo na grade, capô e para-choque de arrancada, rodas de época, faixa lateral | difusor, para-choque de pista, quatro ponteiras |
| **Saideira** (Saveiro) | **Praia com som.** Suspensão a ar, faróis no teto e neon | **De trabalho.** Alta, estribo e quebra-mato | paredão de som na caçamba, capota marítima, estribo, caçamba que baixa até o chão | difusor, asa grande na caçamba, lâmina no teto |
| **Charrete** (Chevette) | **Anda de lado.** Alargador, bazuca, farol amarelo e roda larga atrás | **Do tio.** Para-choque cromado, faixa branca no pneu e interior xadrez | persiana no vidro de trás, para-choque cromado, roda larga só atrás, volante de madeira | para-choque de pista, difusor, lâmina de hatch |
| **Topázio** (Opala SS) | **Arrancada.** Blower, pneu largo atrás, frente erguida e escape lateral | **De garagem fechada.** Tudo de época, pintura funda e cromado novo | seis bocas de carburador para fora do capô, teto de vinil, persiana, rodas de época, faixas de outras cores | para-choque de pista, difusor, lâmina de hatch |
| **Único** (Uno Mille), proposta | **Firma na estrada.** Bagageiro, para-choque preto e roda de ferro | **Mil envenenado.** Turbo de fundo de quintal, mola cortada e banco de corrida | escada no teto, calota de plástico, adesivo de firma na porta | para-choque de pista, difusor, alargador caixote, blower |
| **Fuzuê** (Fusca), proposta | **Praia de domingo.** Bagageiro, faixa branca no pneu e som | **Fuscão envenenado.** Traseira baixa, roda larga atrás e cano duplo cromado | bagageiro de madeira, saia de roda, tampa do motor aberta, escape de corneta | para-choque de pista, difusor, alargador caixote, blower |
| **Bolota** (Gol bolinha), proposta | **Encontro de sábado.** Mola cortada, vidro escuro, neon e roda aro 17 | **Turbo de semáforo.** Capô com ressalto, para-choque aberto e cano reto | som no vidro de trás, calota esportiva, lanterna fumê, aerofólio de época | quebra-mato, difusor, blower, bagageiro |
| **Páreo** (Palio), proposta | **Sedutor de shopping.** Saia, para-choque aberto, roda de liga e vidro escuro | **Firma de sábado.** Mola cortada, bagageiro, faróis no teto e roda dourada | calota esportiva, som no vidro de trás, lanterna de cristal, adesivo de firma na porta | quebra-mato, difusor, alargador caixote, blower |
| **Firula** (206), proposta | **Rali de fim de semana.** Faróis no teto, para-barro, mola alta e roda branca | **Xênon e chiclete.** Saia, para-choque aberto, aerofólio de hatch e roda aro 17 | lanterna fumê, farol de máscara negra, pedaleira de alumínio, som no vidro de trás | quebra-mato, difusor, blower, bagageiro |

As fotos dos cinco primeiros estilos usam só peças que já existem no jogo. Elas saem em `generated/fotos/customizacao/`, fora do Git.

## O que já dá para usar

As peças comuns de lataria e os oito escapes encaixam em todos os carros, e a [régua](../art/cars/coachwork/encaixe.cjs) confere (D-117). O varal, que é a asa mais alta, continua em todos como piada.

### Aerofólio por formato (D-166)

Cada carro diz as linhas e a traseira dele em `body`, no [showroom.toml](../game/data/cars/showroom.toml). O aerofólio diz o que pede, em [parts/wing](../game/data/parts/wing/).

| Carro | Aerofólios dele |
|---|---|
| **Redondo de duas caixas** (Seta, Corça, Bolota, Páreo, Firula) | rabo de pato, aerofólio de tampa, viseira de teto, bolha de teto, dois andares |
| **Fuzuê** | rabo de pato, aerofólio de tampa, bolha de teto, rabo de baleia |
| **Redondo com porta-malas** (Cívico, Lança) | rabo de pato, aerofólio de tampa, arco de sedã |
| **Quadrado de duas caixas** (Gole, Único) | beiço de borracha, caixa de teto, asa de arrancada |
| **Quadrado com porta-malas** (Charrete, Topázio, Moleza) | beiço de borracha, tampa virada, asa de arrancada |
| **Saideira** | beiço de borracha, santantônio com asa |

A asa de pista e o varal continuam em todos, menos a de pista na Saideira.

## O que falta fazer, em ordem

1. ~~Uma lista por carro do que ele aceita.~~ Pronta: é o campo `without` do carro em [showroom.toml](../game/data/cars/showroom.toml).
2. Os estilos prontos, com preço de conjunto. Falta o dono dizer se o conjunto tem desconto.
3. ~~As peças só dele, um carro por vez.~~ Prontas (D-124 e D-126):

| Carro | Peças só dele no jogo |
|---|---|
| **Seta** | calota esportiva, som no vidro de trás |
| **Corça** | aro 17 da época, som no vidro de trás |
| **Gole** | turbina na grade com radiador de ar, capô de arrancada, rodas de gota, tala larga na frente |
| **Saideira** | paredão, capota marítima, estribo, caçamba no chão |
| **Charrete** | lâmina cromada na frente e atrás, persiana, tala larga atrás, faixa branca |
| **Topázio** | seis bocas, teto de vinil, persiana, rodas de cinco pétalas, faixa de fábrica em outra cor, frente erguida, tala larga atrás, faixa branca |

Volante de madeira, farol de máscara negra e lanterna fumê aparecem na tabela como peças de um carro só, mas já estão no catálogo comum. Ficam lá para todos.
