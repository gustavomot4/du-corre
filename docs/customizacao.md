# Customização de cada carro

Proposta do Claude para conversar com o dono, de 25/12/2026. **Nada daqui foi decidido ainda.** O pedido dele: cada carro tem uma custom um pouco diferente do outro.

## A ideia

- **Catálogo comum.** Mecânica, rodas, pintura, película, neon e interior servem em todos os carros, como hoje (D-109).
- **Peças da casa.** Cada carro ganha de três a cinco peças que só ele tem. São as que fazem alguém olhar e dizer "esse é daquela turma".
- **Dois estilos por carro.** São montagens prontas, tiradas do que se vê na rua. O jogador compra o conjunto de uma vez ou peça a peça, e pode misturar tudo.
- **Peça que não combina sai da loja daquele carro.** Um difusor de pista na Saveiro ou um quebra-mato no Celta só poluem a lista. Isso também deixa o menu mais curto.

## Carro por carro

| Carro | Estilo 1 | Estilo 2 | Peças só dele | Sai da loja |
|---|---|---|---|---|
| **Seta** (Celta) | **Rebaixado de bairro.** Mola cortada, beiço, vidro escuro e ponteira larga | **Popular de pista.** Banco de corrida, roda leve e adesivo | calota esportiva, lanterna fumê inteira, som na tampa do porta-malas | para-choque de pista, alargador caixote, blower, quebra-mato |
| **Corça** (Corsa) | **Tuning anos 2000.** Para-choque aberto, tribal, neon e quatro ponteiras | **SS discreto.** Uma cor só, roda aro 17 e aerofólio baixo | farol de máscara negra, aro 17 da época, som no porta-malas | quebra-mato, blower, bagageiro |
| **Gole** (Gol quadrado) | **Turbo de arrancada.** Capô com ressalto, cano reto e pneu largo na frente | **GTI de colecionador.** Tudo de época, só mais baixo | turbina aparecendo na grade, capô e para-choque de arrancada, rodas de época, faixa lateral | difusor, para-choque de pista, quatro ponteiras |
| **Saideira** (Saveiro) | **Praia com som.** Suspensão a ar, faróis no teto e neon | **De trabalho.** Alta, estribo e quebra-mato | paredão de som na caçamba, capota marítima, estribo, caçamba que baixa até o chão | difusor, asa grande na caçamba, lâmina no teto |
| **Charrete** (Chevette) | **Anda de lado.** Alargador, bazuca, farol amarelo e roda larga atrás | **Do tio.** Para-choque cromado, faixa branca no pneu e interior xadrez | persiana no vidro de trás, para-choque cromado, roda larga só atrás, volante de madeira | para-choque de pista, difusor, lâmina de hatch |
| **Topázio** (Opala SS) | **Arrancada.** Blower, pneu largo atrás, frente erguida e escape lateral | **De garagem fechada.** Tudo de época, pintura funda e cromado novo | seis bocas de carburador para fora do capô, teto de vinil, persiana, rodas de época, faixas de outras cores | para-choque de pista, difusor, lâmina de hatch |

As fotos dos cinco primeiros estilos usam só peças que já existem no jogo. Elas saem em `generated/fotos/customizacao/`, fora do Git.

## O que já dá para usar

As 26 peças de lataria e os oito escapes encaixam nos seis carros, e a [régua](../art/cars/coachwork/encaixe.cjs) confere (D-117). O varal, que é a asa mais alta, continua em todos como piada.

## O que falta fazer, em ordem

1. Uma lista por carro do que ele aceita, na ficha dele. É pouco código e já encurta o menu.
2. Os estilos prontos, com preço de conjunto.
3. As peças só dele, um carro por vez, começando pelo que o dono escolher. O paredão de som da Saideira é o que mais muda a cara do jogo, porque pode tocar a rádio na rua.

## Para o dono decidir

- Os estilos da tabela são os certos? Falta algum que ele vê na rua?
- Peça que não combina some da loja, ou fica com um aviso de brincadeira?
- Qual carro ganha as peças próprias primeiro?
