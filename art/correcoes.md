# Correções deste projeto

Toda reprovação do dono entra aqui **antes** de corrigir a tela. Leia este arquivo antes de criar ou alterar qualquer tela: ele prevalece sobre `art/brand/DESIGN.md`.

Uma linha por correção:

`- AAAA-MM-DD | tela | o que foi reprovado, nas palavras da pessoa | regra geral | onde mais foi corrigido`

A escolha entre propostas também entra, porque vira calibração do gosto:

`- AAAA-MM-DD | escolha | o que foi escolhido e o que a escolha cega apontou | sinal, ainda não regra | nenhum`

<!-- kit-frontend:correcoes -->
- 2026-12-20 | visual do jogo | "o visual que eu quero não é cartunesco é algo mais pro realista" (antes: "estilo need for speed mais antigos não precisa ser um ultra realista, mas vou querer sombras, iluminação, climas dinâmicos") | Realista sem ser ultrarrealista: material, luz e proporção de verdade, nada de contorno, cor chapada ou exagero de desenho animado. A atmosfera dos jogos de corrida de meados dos anos 2000 é referência de sensação, não de conteúdo | docs/graficos.md, art/lab/ e art/blender/
- 2026-12-20 | escolha | Direção Vão (teste-modelo-forte): "sim vamos seguir ele", depois de gostar do Giroflex da rodada 3. A avaliação cega com dois agentes tinha apontado Lastro | sinal: prefere a noite sombria com contraluz vermelho e azul de giroflex à energia quente do pincel; a escolha contrariou a avaliação cega | art/brand/
- 2026-12-20 | carro, hatch 02 | "procure imagens reais do corsa hatch 2009/2010 de frente, lateral e traseira e use como referência para deixar a modelagem o mais fiel possível, principalmente a frente que ainda está bem diferente" | Comparar as vistas da mesma geração e corrigir a forma da lente, da grade e do para-choque sob luz neutra | teste-modelo-forte/hatch-v3
- 2026-12-20 | escolha | "gostei vamos seguir a o modelos dos carros vamos evoluir aos poucos" | Hatch 03 aceito como referência de exterior. Sem escolha cega entre carros. A direção de marca segue aberta | docs/carros.md e D-028
- 2026-12-20 | marca (promessa, personalidade, voz) | "vamos puxar mais a rua, seu tom esta muito de alguem tentando ser rua, melhore a promessa, a personalidade tem que ser algo mais jovem, alguem que vive a vida adoidado que não liga pra nada briguento" | A voz é de quem é da rua, não de quem imita: frases curtas, gíria que sai natural, sem explicar nem pedir desculpa, sem tom de marketing nem de sermão. A personalidade é jovem, inconsequente, provocadora e briguenta | MARCA.md: promessa, personalidade, tom, frases e "o que nunca seria"
- 2026-12-20 | escolha | Nome Du Corre; promessa A ("de dia é trampo, de noite é racha"); personalidade C (sem neurose, pavio curto, fechado com os seus); voz C (marra). O agente tinha recomendado a personalidade A; sem escolha cega nesta etapa (só texto) | sinal: prefere personalidade de lealdade e pavio curto a uma só de marra | nenhum
- 2026-12-20 | marca (logo, rodada 1: Pixo, Adesivo, Sódio) | "não gostei de nenhuma logo, lembrese de tudo que o du corre quer passar crie uma fonte propria para o jogo use cores mais vibrantes algo mais moderno" | O logo precisa carregar a mensagem inteira (rua de verdade, trampo de dia, racha de noite, fuga, marra), não só uma referência. Letra própria do jogo, não fonte pronta com um detalhe. Cor viva em área grande, nada de tom apagado. Visual atual, não retrô | rodada 2 no histórico `pre-reorg` em `design/direcoes/`
- 2026-12-20 | marca (logo, rodada 2: Fuga, Trampo, Racha) | "eu quero passar um ar mais sombrio de a noite paulista algo mais obscuro pode ter duas versões de logo uma versão clara para o dia a dia o corre e a versão noturna" | A marca tem dois turnos: dia (o corre, claro) e noite (sombria, obscura, a noite paulista). A versão noturna é a que dá o tom; vivo só onde a noite de SP tem luz de verdade. Não reprovou a fonte Corre nem o R que risca | rodada 3 no histórico `pre-reorg` em `design/direcoes/`

- 2026-12-20 | gráficos | "a noite paulista vai ser a principal" | Estudo 02 com luz fria e giroflex como referência principal. Natural e âmbar variam conforme a rua e o horário | D-034
- 2026-12-21 | HUD provisório | "esses hud não são os hud finais né? pois estao estremamente feios" | Painel de diagnóstico não vai para a tela do jogador: nada de caixa genérica com barrinhas nem bloco de texto sobre a cena. O HUD passa por propostas em imagem antes do código | propostas em art/hud/, aguardando escolha
- 2026-12-21 | HUD (escolha) | "sou muito fa do B copo tanto do maps como do velocimetro o mapa do cerco e o velocimentro gosto bastante tambem no lamina achei interessante o velocimetro mas como padrão vamos usar o B copo o resto pode deixar nas configurações? para o usuario modificar?" | Gosta de instrumento com corpo e luz, peça de carro preparado, mais que de painel plano. Oferecer variações como ajuste do jogador em vez de descartar | D-043, `game/godot/hud/`
