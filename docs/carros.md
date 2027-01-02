# Como vamos evoluir os carros

## Base de comparação

Em 20/12/2026, o dono gostou do **Hatch 03** e pediu evolução gradual ([D-028](decisoes.md)). O que fica aprovado é a direção visual do exterior. A dianteira com lentes contínuas, grade baixa e para-choque pintado, o perfil de cinco portas e a placa no para-choque traseiro são os detalhes que queremos preservar quando simplificarmos o carro.

- A [ficha do estudo](../art/cars/hatch-v3/README.md) contém fotos de referência por vista, origem e comandos de reprodução. O veículo do jogo segue fictício, sem sinais de montadoras reais (D-014).
- O [gerador do Hatch 03](../art/cars/hatch-v3/hatch.js) é a fonte da geometria usada no estudo. O [protótipo web](../art/cars/hatch-web/car.js) é anterior. O futuro gerador de produção em Rust deve aproveitar os aprendizados dos dois.
- Para ver a evolução, abra localmente **revisao-03.html** na pasta do estudo. As imagens e o GLB são saídas regeneráveis. A seção de reprodução abaixo recria a comparação.
- A malha de estúdio tem 440.566 triângulos e 24 grupos por material. O GLB abriu no Blender. Esse agrupamento não garante que as quatro rodas possam girar separadamente. Importação no Godot, colisões, direção, interior e desempenho ainda precisam de prova.

## Prova de bancada V08

O [Hatch 03 de pista](../art/lab/README.md#hatch-03-na-avenida-v08) usa o mesmo gerador e tem 89.758 triângulos e quatro pivôs independentes. A bancada em Godot 4.8 usa o carro Rust na avenida, com bitola, entre-eixos, raio e curso específicos da cópia. A prova geométrica encontrou contato aos 80 mm de compressão da ficha original. A montagem de ensaio usa 48 mm. Veja o [mapa de integração](../ag/references/carro.md#montagem-v08).

Em 21/12 a malha de pista entrou no jogo, com as cotas dela na [ficha do hatch](../game/data/cars/hatch.toml). A física manteve os 80 mm e só a roda desenhada para em 48 mm ([D-044](decisoes.md)).

Em 25/12 o carro ganhou peças de verdade: kits por fora, interior trocável, acabamentos e adesivos (D-101 e D-104). Um carro novo precisa das suas próprias versões, pelo mesmo caminho do [hatch](../art/cars/hatch-v3/README.md#peças-e-interior-do-jogo).

Também em 25/12 o hatch do jogo passou a ser o [Rolê Corça](../art/cars/coachwork/README.md#rolê-corça-maxi) (D-110). O Hatch 03 continua na V08, para comparar.

## Próxima prova do carro

Depois da fundação, colocar **um hatch na pista plana**, com chassi e quatro rodas independentes. A primeira pergunta é se o jogador ainda reconhece o carro da câmera de perseguição enquanto dirige.

1. Criar uma versão de teste separada. Preservar escala em metros, eixos, centros das rodas e silhueta do estudo. Conferir frente, cima e lado direito após a importação.
2. Separar chassi, quatro rodas com pivôs locais e formas simples de colisão. Conferir contato com o piso, rotação, esterço e curso da suspensão sem atravessar os para-lamas.
3. Ligar o teste às câmeras de terceira pessoa e capô e aos comandos de teclado e controle. A simulação continua em Rust. Usar a pista e o modelo de veículo da fase 1.
4. Comparar a mesma curva e frenagem com o modelo parado e em movimento. Guardar duas capturas alinhadas, a configuração do teste, o tempo de quadro e a estabilidade da física. Medir com o profiler antes de escolher onde reduzir geometria. Os alvos de projeto são 1080p a 60 fps na máquina de referência e física a 120 Hz.

A prova fecha quando o hatch conserva a leitura externa, dirige de forma estável e as rodas respondem sem atravessar a carroceria. Registrar o que foi medido e os defeitos restantes. Uma pista vazia não comprova o desempenho da cidade.

## Como isso acompanha o roteiro

| Fase do [roadmap](roadmap.md) | Trabalho no carro | Evidência esperada |
|---|---|---|
| 0 · Fundação | Preparar Godot, Rust e a ponte antes do carro | Nó de teste nas plataformas previstas |
| 1 · Carro dirigível | Fazer a prova descrita acima | Volta na pista, vistas de capô e perseguição, perfil de desempenho |
| 2 · Paulista | Reavaliar escala e leitura à distância na cidade | Percurso medido, com registro de onde o tempo de quadro aumenta |
| 3 · Garagem | Levar o gerador ao pipeline Rust, definir encaixes e peças em TOML | Trocar pneu, escape e suspensão, comparar o visual e o efeito ao dirigir |
| 4 · Interior | Construir cabine e painel para a câmera interna | Dirigir usando velocímetro e conta-giros |
| 5 e 6 · Carreira e cidade viva | Verificar persistência da preparação, iluminação, chuva e dano | Restaurar o carro salvo e conferir faróis, lanternas e peças após dano |
| 7 · Expansão | Reaproveitar o processo em novas carrocerias fictícias | Cada modelo tem referências próprias, ficha, teste dirigível e comparação |

## A lista de carros

Fechada em conversa com o dono em 25/12/2026 (D-106 e D-107). Os nomes reais são só referência de forma e de comportamento. No jogo, o carro é reconhecível na hora, e só marca, emblema e nome são inventados (D-014 e D-108). As versões foram citadas de memória: conferir ano, medidas e fotos antes de modelar.

| Grupo | Referência | Situação |
|---|---|---|
| **Primeira leva** | Celta, Gol quadrado GTI, Corsa Hatch Maxx, Saveiro quadrada, Chevette, Opala SS seis cilindros | [os seis prontos](../art/cars/coachwork/README.md) (D-108, D-110, D-114, D-118 e D-119) |
| **Primeira leva, polícia** | Spin, na viatura comum | [pronta](../art/cars/coachwork/README.md#rolê-giro) (D-120) |
| **Populares, jogáveis** | Uno, Fusca, Gol bolinha, Palio, 206 | nesta ordem (D-123). [Uno](../art/cars/coachwork/README.md#xodó-único-mil) (D-125), [Fusca](../art/cars/coachwork/README.md#folga-fuzuê-1600) (D-128), [Gol bolinha](../art/cars/coachwork/README.md#folga-gole-bolota-16) (D-129), [Palio](../art/cars/coachwork/README.md#xodó-páreo-fogo-13) (D-130) e [206](../art/cars/coachwork/README.md#firula-26-16v) (D-133) prontos |
| **Esportivos** | Golf GTI 1.8 turbo, Civic Si, Lancer Evo, Monza | em obras (D-164). [Golf GTI](../art/cars/coachwork/README.md#folga-galope-gti-turbo), [Civic Si](../art/cars/coachwork/README.md#marra-cívico-sim-20), [Monza](../art/cars/coachwork/README.md#rolê-moleza-20) e [Lancer Evo](../art/cars/coachwork/README.md#treta-lança-dez) prontos |
| **Trabalho, família e utilitários** | Kombi, D20, Hilux, Doblò, Corolla, Toro, Nivus, Jeep, Dolphin Mini | todos jogáveis, e o Jeep é o Renegade (D-164). Nomes e ordem em [carros-novos.md](../ag/carros-novos.md). [Kombi](../art/cars/coachwork/README.md#folga-comboio-1600), [D20](../art/cars/coachwork/README.md#rolê-de-vinte-40), [Doblò](../art/cars/coachwork/README.md#xodó-dobro-trilha-18), [Hilux](../art/cars/coachwork/README.md#toca-hilário-30) e [Corolla](../art/cars/coachwork/README.md#toca-coroa-20) prontas |
| **Sugestões do Claude** | Omega 4.1, Marea Turbo, Escort XR3, Kadett GSi, Maverick V8, Santana, Blazer | aceitas, na mesma lista (D-164) |

## Como revisar uma versão ou começar outro modelo

Escolher uma mudança observável por rodada. Para um carro novo, começar por silhueta, entre-eixos e volumes. Depois trabalhar recortes, encaixes, materiais e iluminação. Documentar medidas conhecidas e estimativas separadamente. Ao usar fotos, conferir geração, ano e acabamento. Guardar links e observações, sem incorporar fotos de terceiros ao jogo.

| Campo da rodada | O que registrar |
|---|---|
| Base e objetivo | Versão aceita, diferença relatada e detalhe a preservar |
| Referências | Frente, perfil, traseira e três quartos, com a fonte de cada observação |
| Prova visual | Antes e depois sob a mesma lente, posição, luz, cor, escala e resolução. Conferir novamente na cena do jogo |
| Prova técnica | Versão do gerador, semente quando houver, contagem de triângulos, materiais, escala e testes executados |
| Resultado | O que melhorou, o que falta e qual versão vira a próxima referência após a escolha do dono |

Uma revisão do veículo preserva as decisões de interface que não fazem parte do pedido. A interface dos estudos segue a direção Vão (D-029).

## Reproduzir a comparação com o kit-frontend

Na raiz do jogo, com o kit ao lado e os renders do [estudo](../art/cars/hatch-v3/README.md) disponíveis, rode em PowerShell. O comando cria um arquivo novo. Se o arquivo já existir, abra-o ou escolha outro nome para uma nova rodada.

```powershell
$kit = (Resolve-Path '../kit-frontend/bin/kit.mjs').Path
Push-Location 'art/cars/hatch-v3'
try {
    node $kit comparar-3d revisao-03.html Frente old-frente.png frente.png 'Três quartos' old-perspectiva.png perspectiva.png
} finally {
    Pop-Location
}
```

Use **Sobrepor imagens** e mova a divisão sobre o farol, a grade e o para-choque. A ferramenta mantém o quadro original e exige resolução igual por par. O autor da cena confere câmera, luz e pose. O fluxo geral está em `skill/kit-frontend/references/recursos/graficos.md` no kit.
