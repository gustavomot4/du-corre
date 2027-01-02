# Gráficos e desempenho

> O que o dono quer ver na tela e como medimos se o jogo aguenta. Leia antes de mexer em luz, material, shader, clima, câmera ou opção gráfica.

## Meta visual (D-032)

- **Realista, não cartunesco.** O dono pediu nas palavras dele: "não é cartunesco, é algo mais pro realista". Nada de contorno, cor chapada, proporção exagerada ou textura pintada à mão.
- **Não é ultrarrealista.** A referência é a *sensação* dos jogos de corrida em cidade aberta de meados dos anos 2000: noite com asfalto molhado refletindo luz, brilho forte de farol e letreiro, sombra marcada, névoa. Pegar o clima e o tipo de luz, nunca copiar cena, carro, interface ou marca de outro jogo.
- **O que não pode faltar:** sombras, iluminação dinâmica (dia e noite), climas dinâmicos (garoa, chuva, neblina, céu nublado).
- **Combina com a marca:** a noite paulista sombria do [DESIGN.md](../art/brand/DESIGN.md), com luz de giroflex, poste e letreiro.
- **Tratamento de cor:** **Noite Paulista** (D-034). Sombras frias, luz de LED, garoa e reflexos localizados. Luz quente de lojas e postes antigos varia por região. Preservar as cores naturais de dia. A luz da viatura só aparece quando ela está na cena. Ver [prévia em câmera de perseguição](../art/blender/README.md).

## Recursos do Godot para isso

Todos vêm no Godot 4, de graça, no renderizador Forward+ (Vulkan no Windows e Linux, Metal no macOS).

| Queremos | Recurso |
|---|---|
| Sombras | Luz direcional com sombras em cascata: nítidas perto, suaves longe |
| Luz dinâmica, dia e noite | Sol e céu pela hora, com luz rebatida em espaço de tela (SSIL) nos níveis altos. A iluminação global (SDFGI) ficou de fora (D-099). Lightmap pré-calculado não serve: não acompanha o horário |
| Asfalto molhado | Reflexo em espaço de tela (SSR) e um shader de piso com poças e umidade controlada pelo clima |
| Farol, neon, letreiro | Brilho (glow) e luzes pontuais e de foco |
| Garoa, chuva, neblina | Partículas na GPU e névoa volumétrica, que também mostra os raios do sol baixo (D-145) |
| Céu | Céu físico com sol e horário; nuvens por shader |
| Placas fracas | FSR: desenha em resolução menor e amplia com boa qualidade |

## CPU e GPU

A cada quadro as duas trabalham em paralelo, como linha de montagem. A **CPU decide** o que acontece e o que desenhar; a **GPU desenha**. O quadro sai no tempo da mais lenta: se a CPU leva 10 ms e a GPU 14 ms, o jogo é limitado pela GPU (cerca de 70 fps), e melhorar a CPU não muda nada.

**Teste rápido:** baixe a resolução. Se o fps sobe, quem segura é a GPU; se não muda, é a CPU. O profiler do Godot mostra o tempo de cada uma.

| Pesa na CPU | Pesa na GPU |
|---|---|
| Física do carro (120 Hz, pneu a 480 Hz) | Resolução |
| Trânsito e IA | Sombras |
| Carregar blocos do mapa | Iluminação global |
| Quantidade de objetos: cada *draw call* custa CPU | Reflexos, névoa volumétrica, chuva |

Cidade grande tende a pesar na CPU pela quantidade de objetos. Por isso a arquitetura tem LOD, HLOD e blocos ([arquitetura.md](arquitetura.md#mundo-e-carregamento-em-blocos)).

## Distância de desenho: o que está longe custa menos

É a técnica que os grandes jogos de mundo aberto usam: perto, o objeto tem todos os triângulos; longe, uma versão mais simples; muito longe, um quarteirão inteiro vira uma peça só, e o que está escondido nem é desenhado. O Godot 4 já traz as quatro peças, sem extensão:

| Técnica | O que faz | No Godot 4 | No Du Corre |
|---|---|---|---|
| **LOD automático** | Cada malha ganha versões com menos triângulos, trocadas pela distância | Gerado na importação, com o meshoptimizer | Carros, postes, mobiliário de rua: de graça ao importar o glTF |
| **HLOD** (faixas de visibilidade) | Longe, um grupo inteiro (um quarteirão) é trocado por uma malha única e simples | `visibility_range` e `visibility_parent` ([documentação](https://docs.godotengine.org/en/stable/tutorials/3d/visibility_ranges.html)) | O `osm-import` gera, para cada bloco de 256 m, a versão completa e a versão de longe |
| **Oclusão** | Não desenha o que um prédio na frente esconde | `OccluderInstance3D`, com oclusores calculados | Os próprios prédios gerados viram oclusores: numa avenida, quase tudo atrás das fachadas some |
| **Blocos** (streaming) | Só existe na memória o que está perto; o resto é carregado e descartado conforme o carro anda | Feito por nós, na `dc-world` | Anéis em volta do jogador ([arquitetura.md](arquitetura.md#mundo-e-carregamento-em-blocos)) |

As distâncias de troca entram nos presets: no "baixo", as versões simples aparecem mais cedo. A transição pode ser por esmaecimento (custa um pouco de GPU) ou por pontilhado no shader.

## Como a otimização é definida

1. **Meta:** a máquina do dono (Ryzen 5 5500, RX 6600 8 GB, 16 GB) em 1080p a 60 fps, preset "alto", tudo ligado. São 16,6 ms por quadro para a CPU e para a GPU.
2. **Orçamento por quadro**, como orçamento de dinheiro. Ponto de partida na CPU: física 4 ms, trânsito 2 ms, mapa 2 ms, preparo do desenho 5 ms, folga 3,6 ms. Na GPU, o orçamento por recurso sai das primeiras medições. Quem estoura a sua parte se ajusta.
3. **Benchmark de pior caso, sempre igual:** um percurso fixo de câmera na Paulista à noite, com chuva e trânsito, rodado por comando, que grava o tempo de cada quadro (média e os 1% piores). Toda mudança de desempenho é medida nele. Entra já na fase 1, com o primeiro carro na pista, e cresce junto com o jogo.
4. **Níveis de qualidade**, cada um com custo conhecido, na seção abaixo.

## Níveis do jogo (D-099)

A linha GRÁFICOS de AJUSTES escolhe um dos quatro. A tabela que manda é `LEVELS`, em [graphics.gd](../game/godot/shared/graphics/graphics.gd).

| O que muda | Leve | Normal | Alto | Máximo |
|---|---|---|---|---|
| Reflexo da rua na pintura | parado | aos poucos | aos poucos | ao vivo |
| Reflexo no asfalto (SSR) | não | não | sim | sim, inteiro |
| Luz rebatida (SSIL) | não | não | sim | sim |
| Sombra de contato (SSAO) e neblina com volume | não | sim | sim | sim |
| Sombra dos postes | não | não | até 24 m | até 48 m |
| Vitrines que iluminam a calçada | 0 | 0 | 6 | 14 |
| Sombra do trânsito e das pessoas | não | não | sim | sim |
| Fumaça com volume | não | não | sim | sim, mais fina |
| Desfoque de movimento (D-140) | não | 8 amostras | 14 | 20 |
| Pontos da névoa por lado (D-145) | sem névoa | 64 | 96 | 128 |
| Borda da sombra do sol, em pontos do mapa de sombra (D-146) | 1 | 1,5 | 2 | 3 |
| Reflexo no piso da garagem (D-140) | não | metade dos pontos | metade | três quartos |
| Pontos desenhados por lado da tela | 1 | 1 | 1 | 1,4 |
| **Placa por quadro, noite com chuva** | 5,0 ms | 7,2 ms | 9,6 ms | 24,3 ms |
| **Placa por quadro, tarde de sol** | não medido | 5,2 ms | 6,4 ms | 13,8 ms |

Medido em 24/12 na RX 6600, em 1080p, com trechos curtos e uma janela por vez. Serve de guia, não é a bancada (D-041). O jogo anterior gastava 7,1 ms na mesma noite e 5,0 ms na mesma tarde. Em 60 quadros por segundo cabem 16,6 ms.

**Com as texturas da D-100**, medidas em quatro pontos parados da Paulista e da Augusta, antes e depois:

| Placa por quadro | Leve | Normal | Alto | Máximo |
|---|---|---|---|---|
| Noite com chuva, antes | 4,4 ms | 6,4 ms | 10,5 ms | 24,0 ms |
| Noite com chuva, com as texturas | 4,6 ms | 6,9 ms | 11,3 ms | 29,1 ms |
| Tarde de sol, antes | não medido | 5,1 ms | 6,3 ms | não medido |
| Tarde de sol, com as texturas | não medido | 5,6 ms | 6,8 ms | não medido |

O máximo varia até 3 ms de uma medida para outra. Quase metade do custo novo das paredes é o relevo.

O que aprendemos ao montar os níveis:
- **SSR e SSIL saem listrados com MSAA.** Por isso o alto e o máximo usam SMAA, e o máximo desenha mais pontos que a tela tem.
- **`light_angular_distance` no sol vaza luz para dentro da sombra dos prédios altos, e fica em zero (D-146).** O motor achata o que passa de 20 m acima da câmera, e a torre perde a distância até o chão. `directional_shadow_pancake_size` de 400 m resolve o vazamento, mas a sombra do carro fica serrilhada e com pontinhos, porque o motor não tem uma maciez mínima.
- **`shadow_blur` também aumenta o `shadow_bias`.** Com 2,5 a sombra do carro sumia inteira. O `_light_sun` encolhe um quando o outro cresce.
- **Shader grande aparece preto ou quebrado enquanto a versão final compila.** A abertura espera a fila acabar ([shader_queue.gd](../game/godot/shared/graphics/shader_queue.gd)). Só demora na primeira vez.
- **Cada tipo de luz pede outra versão de cada shader.** O primeiro farol com desenho ou a primeira vitrine que ilumina deixava a rua preta por até 6 s. O [ensaio das luzes](../game/godot/world/light_rehearsal.gd) prepara todas atrás da cortina.
- **Relevo tirado da diferença entre pontos vizinhos vira pontinhos no asfalto molhado** quando a inclinação é pequena. O `leaning` de [grain.gdshaderinc](../game/godot/world/grain.gdshaderinc) ignora as menores.
- **O reflexo em espaço de tela não vê o que fica embaixo do carro.** O raio que entrava sob a soleira se perdia e trazia o céu, e uma faixa clara aparecia no asfalto molhado entre o pneu e o reflexo dele. Agora `ssr_depth_tolerance` tem a largura de um carro (`MIRROR_DEPTH_M`, em [graphics.gd](../game/godot/shared/graphics/graphics.gd)).
- **Brilho que só soma luz precisa ignorar a neblina.** Num material `blend_add`, o Godot soma a cor da neblina em todo ponto do plano, mesmo onde a luz é zero, e o plano aparece como um retângulo claro. Foi o quadrado em volta do neon. Use `fog_disabled` e faça a luz acabar antes da borda. A gota de chuva (`raindrop.gdshader`) ainda não usa.

**Raios de sol e névoa da tarde (D-145), medidos em 27/12 numa placa simulada na nuvem:** somam cerca de 11 % ao quadro no alto, em 720p. Falta medir na RX 6600.

**Reflexo da rua (D-149), medido em 27/12 numa placa simulada na nuvem:** soma cerca de 20 % ao quadro no alto, na noite com chuva em 720p, já descontado o SSR que ele desliga. É metade dos pontos da tela por lado e vai até 90 m. Na primeira vez que liga, a cortina espera os shaders. Fora da tela dividida, que não tem rua molhada. Falta medir na RX 6600.

**Sombra macia do sol (D-146), medida em 27/12 numa placa simulada na nuvem:** de 0 a 2 % a mais no alto, dentro do ruído da medida. Falta medir na RX 6600.

**Desfoque de movimento, medido em 27/12 numa placa simulada na nuvem:** soma cerca de 4 % ao quadro no alto, na noite com chuva em 720p. Falta medir na RX 6600.

- **O obturador fica aberto 0,01 s** (`SHUTTER_S`), 0,6 de um quadro a 60 por segundo. Com mais quadros por segundo, cada um borra menos, e a sensação não muda.
- **A projeção que o Godot entrega ao efeito já vem com a profundidade invertida.** `Projection.get_z_near()` devolve lixo nela. A distância sai de `w.z / (profundidade + z.z)`.

### Quando a placa não dá conta (D-170)

O jogo alivia a imagem sozinho para ficar em 60 quadros, e volta ao normal quando sobra folga ([frame_keeper.gd](../game/godot/shared/graphics/frame_keeper.gd)). Só tira o que o nível tem a mais do que a tela: primeiro os pontos extras, depois o reflexo ao vivo na pintura. Nunca desenha menos pontos que a tela. Por isso vale na prática para o MÁXIMO.

- **Só age se a culpa for da placa.** Se ela leva menos de 60 % de um quadro atrasado, o peso é do jogo, e uma imagem mais simples não ajudaria.
- **Desce em 1,5 s e sobe devagar**, depois de 8 s de folga. A espera dobra a cada descida, até 2 min, para a imagem não ficar indo e voltando numa rua que cabe por pouco.
- **Foto, teste e editor não mudam** (`gives_way`). Eles querem sempre a mesma imagem.

### Árvore tem uma sombra só dela (D-170)

Na mata, a sombra do sol redesenhava folha por folha, quatro vezes por quadro. Agora cada árvore leva uma segunda malha, só para a sombra: tronco e três triângulos por folha, sem textura recortada (`MeshTools.shade`). As árvores de um bloco se dividem em pedaços de 64 m (`PATCH_M`, em `world.rs`), e o que está fora da vista não é desenhado.

## O que trava o quadro

Média boa não garante jogo liso: um quadro de 200 ms no meio de mil rápidos é o que se sente. Regras que saíram da medição de 30/12 (D-154):

- **Ler de volta da placa de vídeo faz tudo esperar.** `surface_get_arrays` e `get_image` param o jogo até a placa terminar o que estava fazendo. Os carros guardam uma cópia da malha (`ARRAYS`, em `models.gd`), e as folhas de letreiro voltam por `texture_get_data_async`.
- **Recurso pode nascer em outra linha de execução:** `ArrayMesh`, `Image`, `ImageTexture` e `ResourceLoader.load_threaded_request`. Classe da ponte em Rust, não: ela só pode ser chamada na principal, e por isso faz a parte pesada numa linha própria.
- **A linha principal nunca espera por outra que fale com a placa de vídeo**, ou as duas ficam paradas. Quem precisa esperar chama `RenderingServer.force_sync()` no laço.
- **Trabalho que fala com a placa de vídeo não vai para o `WorkerThreadPool`.** A física (Jolt) usa as mesmas linhas, e a principal espera por ela: as duas travavam. Vai para `shared/side_work.gd`, que tem linhas próprias.
- **Entrar na árvore custa.** Corpo com malha de colisão é montado nessa hora. O `DcWorld` põe as peças dos blocos aos poucos (`put` e `bring_in`).
- **Ninguém percorre a cidade inteira durante o jogo.** O mapa tem 58 mil faixas. O trânsito passava por todas a cada 50 m andados, 10 ms por vez, então as paradas aumentavam com a velocidade. Quem procura por lugar usa a grade (`Grid`, em `dc-world`), que `LaneNet::around` e `Roads` já têm.
- **O que é grande chega em pedaços, um por quadro:** a música do violeiro (`DcGuitar.piece`), os 46 sons de um carro (`DcCarSound`) e os postes e grades de um bloco (`POSTS_AT_ONCE`).
- **As versões completas dos shaders ocupam todas as linhas do `WorkerThreadPool` enquanto compilam.** Se a principal pedir algo ali e esperar, para junto. Mapa, música e fotos do filme passaram para o `side_work.gd`.
- **Shader da cidade não leva tabela escrita dentro (D-163).** Em `const vec3 TONS[16] = {...}` com índice que só se sabe na hora, o driver da placa copia a tabela a cada leitura e carrega a cópia por todos os caminhos seguintes. Com 40 tabelas, uma única versão de `facade.gdshader` passava de 9 GB de memória e não terminava: o jogo parava na abertura. Sem elas, as seis versões ficam prontas em 14 s. Escreva uma função que escolhe (`found = i == 1 ? a : found`), como `plaster_tone_tones`. `res://tests/loading.gd` reprova tabela nova em `world/`.
- **Ajustar a sombra macia joga fora todos os desenhos prontos**, mesmo com o valor igual ao anterior. `graphics.gd` só chama quando muda.
- **O ensaio das luzes prepara um olhar por vez**, com o 3D desligado entre eles, e só segue quando a fila de shaders esvazia.
- **O tocador de vídeo do Godot trabalha na linha principal**, e cada pulo levava 0,25 s.

### Medir no computador do dono

**IMAGEM, MOSTRAR FPS** põe os quadros por segundo no canto de cima ([frame_counter.gd](../game/godot/shared/frame_counter.gd)). No DETALHADO aparecem também o tempo da placa de vídeo e o pior quadro do último meio segundo. Se a placa leva quase o quadro inteiro, o peso é da imagem. Se ela está folgada, é do jogo.

F9 grava `du-corre-medicao.txt` na Área de Trabalho, com tudo desde que o jogo abriu ([frame_log.gd](../game/godot/shared/frame_log.gd)). Um quadro de mais de 25 ms entra na lista dos longos, dividido em quatro partes:

- **jogo:** os scripts e a ponte;
- **desenho:** preparar o quadro e entregar à placa de vídeo;
- **espera e física:** o Jolt e a sincronia com a tela;
- **placa:** o tempo da placa de vídeo no quadro 3D.

`desenhos novos` conta o que a placa teve de compilar. Se um quadro longo no meio da rua tem esse número alto, falta esse desenho no ensaio da cortina ([light_rehearsal.gd](../game/godot/world/light_rehearsal.gd)).

## Requisito mínimo

Só se descobre medindo: rodar o benchmark no preset "baixo" em máquinas mais fracas (amigos, testadores da comunidade quando o jogo for público) e anotar onde ainda dá 30 e 60 fps.

**Hipótese a confirmar**, não prometer a ninguém: 4 núcleos, 8 GB de RAM, placa da geração GTX 1060 ou RX 580, em 1080p no baixo com FSR.

## Prova de imagem no motor

[Plano do Codex](../ag/plano-visual.md) e [protocolo de medição do Claude](../ag/claude-demo.md). A V01 usa uma sonda de reflexão e SSR desligado. O defeito em faixas foi visível perto da vitrine. Esse ajuste é local à demo.
