# Visão do jogo

> Nome: **Du Corre** (D-027). Promessa: "De dia é trampo, de noite é racha. Se os home colar, é fuga." Documento vivo: muda quando o usuário decide algo novo.

## A ideia

Um jogo original de mundo aberto em São Paulo em que você é piloto e mecânico. Começa com um carro velho, conserta e prepara o carro com as próprias mãos, ganha dinheiro com entregas e corridas, legais e ilegais, e vai subindo de carro e de reputação. A cidade é real no traçado (OpenStreetMap), e os carros são de marcas fictícias com a cara dos carros que marcaram as ruas do Brasil, dos anos 1960 até hoje.

## Pilares

Toda funcionalidade nova precisa servir a pelo menos um destes.

1. **O carro é seu.** Cada peça trocada muda o comportamento de um jeito que se sente na direção. Modificação mecânica e visual.
2. **Dirigir é gostoso.** Física "simcade": base realista (peso, transferência de carga, pneu), com controle acessível. A referência de sensação é a direção solta e divertida dos jogos de mundo aberto em terceira pessoa.
3. **São Paulo de verdade.** Ruas reais, ladeiras, paralelepípedo, garoa, trânsito e o clima da cidade.
4. **O mundo reage.** Colisões, objetos que quebram, dano no carro, pisos com aderências diferentes, chuva que muda tudo.

## O que o jogador faz

- **Carreira de piloto:** corridas legais (eventos, autódromo, track days) e ilegais (rachas de rua), com reputação nos dois lados.
- **Mecânico:** ele mesmo desmonta, conserta e prepara o carro na garagem. Peças novas, usadas e do ferro-velho.
- **Entregas:** trabalho que paga as contas no começo e ensina a cidade.
- **Economia:** dinheiro, compra e venda de carros e peças.

## O que o jogo NÃO tem (por decisão)

- Andar a pé. O jogador está sempre no carro; garagem e lojas são menus.
- Multiplayer pela internet. Só num futuro distante (a arquitetura deixa a porta aberta). No mesmo computador, até quatro pessoas vão correr em [circuitos com tela dividida](circuitos.md) (D-132).
- Marcas, logotipos e modelos reais de montadoras.
- Conteúdo copiado de qualquer jogo existente.

## Sistemas confirmados

| Sistema | Situação |
|---|---|
| Física simcade com ajudas opcionais (ABS, controle de tração) | confirmado |
| Dano visual (amassados, peças que soltam) e mecânico (desgaste, quebra) | confirmado |
| Ciclo de dia e noite, garoa e chuva afetando a aderência | confirmado |
| Câmeras em terceira pessoa e no capô | confirmado |
| Câmera de dentro do carro (interior modelado) | confirmado, **logo depois do básico**, não pode ficar para muito longe |
| Trânsito | confirmado desde a primeira versão jogável |
| Polícia e perseguições | segunda fase |

## Mundo

- Protótipo: Avenida Paulista e arredores (Augusta, Haddock Lobo, Consolação, Bela Cintra...). Ver [mapa-prototipo.md](mapa-prototipo.md).
- O mapa cresce aos poucos, rodando o pipeline em áreas novas. Crescer o mapa não é a prioridade do começo.
- Sem paredes invisíveis dentro da área gerada.

## Plataformas

Windows, Linux e macOS. Máquina de referência: Ryzen 5 5500, RX 6600 (8 GB), 16 GB de RAM, com alvo de 1080p a 60 fps. O jogo pode ser pesado, mas tem que ser bem otimizado.
