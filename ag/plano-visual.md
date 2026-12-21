# Plano de trabalho visual do Du Corre

Versão 1 · 20/12/2026 · Responsável pela arte e pela demonstração visual: Codex

**Objetivo.** Fazer a rua parecer São Paulo pela escala, pelos materiais, pelo uso e pela luz. A referência principal é a Noite Paulista do estudo 02, com câmera atrás do Hatch 03. O resultado precisa continuar convincente quando a câmera anda, a chuva para, a viatura vai embora e o dia amanhece.

[Rodar a demo](../art/lab/README.md) · [Trabalho do Claude](claude-demo.md) · [Decisões](../docs/decisoes.md) · [Gráficos](../docs/graficos.md) · [Carros](../docs/carros.md) · [Fases do jogo](../docs/roadmap.md)

## Estado e próximo trabalho

| Parte | Situação | Evidência ou próxima ação |
|---|---|---|
| Referência e exterior | Aprovados | D-028 e D-034. V01 aprovada pelo dono |
| V00 e V01 | Primeira versão executada | Godot 4.8, Vulkan Forward+, RX 6600. Três vistas Full HD e teste de controles |
| V02 | Primeira rodada para avaliação | Três níveis de umidade, desgaste, reparos, drenagem e travessias. Pendente custo e revisão em movimento |
| C1 e C2 | Claude concluiu C1 sobre V02. C2 em andamento | As oito opções de diagnóstico estão disponíveis. A próxima medição fica para o fim da fase 1, com o carro na avenida (D-041) |
| V03 | Primeira versão para avaliação | Quatro curvas, oito rebaixos, duas garagens, piso e ladeira. [Planta, passeio e testes](../art/lab/README.md) |
| V04 | Aprovada pelo dono | [Padaria](../art/lab/README.md#padaria-v04) com três estados, cinco detalhes e visita até o balcão. Medição pendente |
| V05 | Primeira versão para avaliação | [Arquitetura e comércio](../art/lab/README.md#arquitetura-v05) com 32 lotes e revisão de dia e à noite. Medição pendente |
| V05.1 | Concluída em 21/12 | [Biblioteca de referências](references/README.md) com 18 clones em seis grupos e instruções para o Swarm (D-042) |
| V06 | Primeira versão para avaliação | [Mobiliário e vegetação](../art/lab/README.md#mobiliário-e-vegetação-v06) em 24 vistas com passeio de 12 s. Custo pendente |
| V07 | Primeira versão para avaliação | [Noite Paulista](../art/lab/README.md#noite-paulista-v07) com três esquemas, travessia de teste e revisão de 32 fotos |
| V08 | Primeira versão para avaliação | [Hatch 03 na avenida](../art/lab/README.md#hatch-03-na-avenida-v08), prova de folga e [mapa para C3](references/carro.md#montagem-v08) |
| V09 a V16 | Planejadas | Dependem das entregas indicadas abaixo |

A demonstração atual testa uma rua fictícia de cerca de 200 m. O quadro frontal cobre o trecho de maior detalhe. Os veículos ficam parados. A fundação do jogo já passou no CI em Windows, Linux e macOS. A demo visual avança em paralelo e não substitui as provas de física, cidade ou desempenho.

## Como trabalhar em partes pequenas

1. Abrir o handoff, conferir o estado local e escolher a primeira linha pendente que possa ser testada de forma independente. Não alterar uma aprovação antiga só para facilitar a nova tarefa.
2. Registrar a hipótese e a variável que muda. Exemplo: as áreas de água estão grandes demais porque a máscara acompanha o ruído de alta frequência do asfalto.
3. Copiar as três imagens atuais para `generated/lab/rounds/Vnn/before/` antes de gerar novas. Guardar comando, versão do motor e parâmetros da rodada. A fonte da verdade fica nos arquivos de texto.
4. Fazer a menor alteração útil. Quando o trabalho virar um conjunto de objetos, criar um recurso reutilizável com escala, origem, materiais e limites definidos. Consultar [componentes](../docs/componentes.md) antes.
5. Executar o teste funcional, refazer as três vistas e guardar `after/`. Rever em tamanho real e reduzido. Observar o passeio em movimento quando a mudança afetar reflexo, transparência ou distância.
6. Apresentar uma comparação direta, a alteração que mais ajudou, um defeito residual e o próximo passo. Usar o comparador do kit para pares de mesma resolução. Não pedir ao dono que avalie dez assuntos de uma vez.
7. Registrar resultado, pendências e regressões. Distinguir feito, verificado, aprovado pelo dono e medido. Aceitação de imagem não prova desempenho. Atualizar este plano quando uma hipótese cair e registrar decisões de projeto em decisoes.md.

## Critérios permanentes

- **Composição.** No enquadramento principal, o hatch ocupa aproximadamente um quarto da largura. Manter pista, cruzamento e horizonte legíveis. O carro não pode esconder a sinalização próxima.
- **Luz.** Direção principal fria, com preto ainda legível. A luz âmbar vem de uma fonte identificável. A viatura traz vermelho e azul localmente. Avaliar a rua também sem viatura.
- **Cidade.** Referências reais orientam escala e desgaste. Nenhuma marca real, publicidade copiada ou fotografia sem permissão entra como textura.
- **Movimento.** Procurar brilho instável, reflexo que desaparece abruptamente, transparência ordenada errado, repetição e troca de malha perceptível. Testar em ambos os sentidos.
- **Orçamento.** Meta do jogo em 1080p no alto, 60 FPS na RX 6600 8 GB com Ryzen 5 5500 e 16 GB. A referência temporal é 16,67 ms por quadro. Comparar p95 e p99 e registrar travadas. A bancada estática precisa deixar margem para física, áudio e tráfego. Definir a margem com C1.
- **Reprodução.** Metros, eixo Y para cima, transformações explícitas e semente documentada. Downloads e derivados em generated/. Código, manifestos, cenas, materiais e decisões em texto. Não carregar caminhos pessoais no código do jogo.

## Ferramentas e fontes

| Recurso | Uso e estado | Limite |
|---|---|---|
| Godot 4.8 padrão | Instalado localmente para o laboratório. Renderização Forward+ | A combinação com gdext será validada pelo Claude |
| Blender 5.3 e Hatch 03 | Modelagem, comparação neutra e estudo EEVEE existente | A medida de jogo vem do Godot |
| Python 3.12 e Node | Cache com verificação de integridade e gerador do carro | Sem nova dependência Python na demo |
| [Poly Haven](https://polyhaven.com/license) | Três conjuntos CC0 em 2K, nove mapas, hashes em materials.json | Registrar autor, escala e procedência antes de ampliar |
| [ambientCG](https://docs.ambientcg.com/license/) | Segunda fonte CC0 avaliada para muros, metal, ladrilho e solo | Selecionar pelo uso local, sem baixar o catálogo inteiro |
| Sky3D, Terrain3D, Road Generator | Candidatos nas etapas de clima, terreno e pista | Verificar versão e medir numa cópia temporária antes de integrar |
| glTF Transform e meshoptimizer | Candidatos para redução de malha e verificação de LOD | Preservar pivôs, materiais e a versão de estúdio |
| osm2streets, geo, rstar, Tracy | Integração no fluxo do Claude | Não duplicar importador nem profiler na arte |

As fontes e respectivas licenças ficam em [Créditos](../CREDITOS.md) e [repositórios](../docs/repositorios.md). Para cada material novo guardar a página do ativo, autoria, licença, resolução, tamanho real coberto, canais e hash dos arquivos. Cor usa sRGB, relevo e rugosidade usam dados lineares. Verificar que a normal é OpenGL. Antes de comprar detalhe com mais resolução, comparar no enquadramento de jogo.

## Roteiro de entregas

### V00 · Ambiente e isolamento — primeira versão concluída

- Confirmar GPU, espaço, Python, Node, Blender e Godot. Verificar a origem do executável e separar materiais do repositório.
- Manter lançamento por um comando, possibilidade de rodar sem internet com cache completo e saída em pasta ignorada. Não instalar extensões globais.
- Validar a abertura do GLB original sem gravar sobre ele. Repetir a preparação para provar que reutiliza os arquivos.
- Reabrir esta etapa se mudar a versão do motor, o método de entrega dos assets ou a licença de uma fonte.

### V01 · Cena de controle — primeira versão para avaliação

- Fixar uma avenida, uma esquina, sinalização, padaria, formação de prédios, seis árvores, trânsito provisório, viatura e câmera traseira. Usar as vistas lateral e de calçada para detectar o que o enquadramento principal esconde.
- Disponibilizar garoa, piso seco, giroflex, passeio e capturas. Os testes não exigem projeto Rust.
- A prova atual alcança o objetivo de execução. Repetição, reflexos, ausência de relevo e fachada rasa são problemas conhecidos. A V01 foi aprovada como ponto de partida.

### V02 · Piso e água — prioridade imediata

**V02a.** Fotografar no motor uma área de 3 m e uma distância de 30 m. Corrigir a escala da textura e o sentido das faixas da transversal. Aplicar máscara de tinta quebrada nas áreas de maior passagem. Evitar uma fissura idêntica a cada três metros.

**V02b.** Introduzir remendos, cortes de manutenção, tampas, sarjetas e bocas de lobo com distribuição controlada. Construir a diferença entre asfalto novo, gasto e reparado. Separar tinta, borracha, poça e sujeira para que não pareçam uma estampa.

**V02c.** Calibrar três estados de umidade. Acumular água onde há depressões e junto às guias. Preservar áreas secas sob a cobertura. Avaliar reflexo com e sem SSR, incluindo a saída da fonte de luz da tela.

**Aceite.** Duas capturas alinhadas por condição e uma passagem rasante. A faixa deve continuar legível sob luz de farol. O reflexo se rompe em áreas ásperas. Não há faixas horizontais evidentes, poça vertical ou padrão óbvio no primeiro plano.

### V03 · Quarteirão e escala

- Medir a rua com referências em metros. Definir módulos de guia, rebaixo, rampa, recuo de loja, entradas de garagem, esquina curva e travessia. Resolver a transição entre pista e calçada.
- Introduzir uma pequena variação de inclinação e demonstrar a ligação com a transversal. Conferir o contato dos quatro pneus antes de ampliar.
- Gerar planta técnica com posição e tamanho dos módulos. Informar ao Claude volumes sólidos e elementos apenas visuais.
- **Aceite.** Câmera baixa percorre os dois lados da esquina sem ver piso aberto ou peças flutuantes. Caminho do carro permanece livre.

**Rodada de 20/12/2026.** A guia reta cortava a travessia, a grade atravessava uma entrada e faltava ligação com a transversal. Recuamos quatro prédios e reposicionamos postes e árvores. As cotas são de estudo. A faixa de alerta e as juntas agora têm geometria. O shader reaproveita concreto e varia piso de pedra, abrigo, marcas de roda e umidade.

**Evidência local.** Em `generated/lab/rounds/V03/`, consulte `planta.svg`, `passeio.mp4`, `comparar.html` e as 13 vistas em `after/`. Godot 4.8 Forward+ na RX 6600, 1920 × 1080, semente 34, chuva ligada e SSR desligado. As quatro comparações mantêm câmera, exposição e carro. A posição de dois postes mudou e as garagens ganharam luz local. A primeira captura de uma revisão saiu sem o piso lateral. A espera inicial resolveu na repetição local. A viatura recebeu sombra aproximada e o fundo da ladeira ganhou volumes de referência.

**Limites.** O teste cobriu 40.409 pontos da malha, incluindo 20 contatos. O percurso baixo contorna as duas esquinas de aproximação. Inspeção por vistas e amostras do vídeo, sem teste dirigindo. Ainda há repetição nas janelas, pouca variação nos muros e luz simplificada. Custo da V03 pendente com o Claude.

### V04 · A esquina da padaria

- Trabalhar primeiro uma única fachada com escala convincente. Criar esquadrias, caixa de luz, forro, toldo com costura, vitrines recuadas, fundos, balcão e azulejo. Variar mesas, embalagens e luminárias. Evitar um interior completo nos andares distantes.
- Testar vidro na diagonal, iluminação sob o toldo e sombras de contato. Prevenir reflexos duplicados e letreiro branco estourado.
- Fazer variantes aberta, fechada e parcialmente iluminada a partir da mesma estrutura.
- **Aceite.** Em 1, 2 e 3 a loja tem profundidade, o texto é legível e o piso recebe luz coerente. A troca de estado não deixa objetos atravessando a porta.

**V04 · 21/12/2026.** O térreo agora tem 8 m de frente e 4,52 m de profundidade útil atrás do vidro. A luz quente da vitrine separa o pão do fundo e contrasta com a calçada molhada. A pastilha verde, o latão, a espiga iluminada e o toldo identificam a loja nas vistas 1 a 3. A porta, as três persianas, as mesas, o letreiro e os reflexos da loja na pista seguem o expediente. A câmera V percorre a rua, a vitrine e a entrada em 12 segundos.

**Evidência local.** Em `generated/lab/rounds/V04/`, 13 vistas em `after/`, quatro pares com V03 em `comparar.html` e 360 quadros em `passeio.mp4`. Inspeção das vistas e de amostras das três tomadas no Godot 4.8 Forward+ na RX 6600, Full HD, chuva ligada e SSR desligado. O teste confirma a faixa livre de 1,36 m com a porta aberta e cobre os três estados. A malha das xícaras foi corrigida antes da captura final. A projeção da fachada oposta no vidro é aproximada. A troca de expediente é instantânea. Aprovada pelo dono. Medição do custo da V04 pendente com o Claude.

### V05 · Arquitetura e sinais de uso

- Criar três famílias iniciais: comércio térreo, sobrado de uso misto e edifício residencial. Variar altura, recuo, revestimento, sacada, portão, janela e cobertura.
- Distribuir medidores, tubos de queda, grades, condensadoras e marcas de umidade com regras físicas. Infiltração parte de juntas ou escoamento. Sujeira aumenta perto do chão.
- Gerar interiores distantes com planos e iluminação por unidade. Compartilhar materiais. Alternar módulos e conferir repetições ao longo dos 200 m.
- **Aceite.** Os dois lados são reconhecíveis pelo desenho, mesmo em cinza. Nenhuma sequência de fachada idêntica domina a vista. Conferir também de dia.

**V05 · 21/12/2026.** O desenho dos lotes passou a alternar sobrados, edifícios residenciais e térreos comerciais. Foram usadas como referências de tipologia a [fachada de uso misto na Mooca](https://www.chavesnamao.com.br/imovel/casa-comercial-a-venda-1-sala-sp-sao-paulo-mooca-RS1200000/id-22281241/) e as [sacadas e lojas de esquina na região de Santa Cecília](https://www.quintoandar.com.br/condominio/sao-luiz-republica-sao-paulo-rp0gs2o00k). Nenhuma fotografia ou marca desses locais entra na cena. A fachada do bar, o box da borracharia e o mural da esquina marcam três pontos de orientação. Ao fundo, janelas com cortinas e iluminação independente usam uma projeção de interior. O material dos prédios reaproveita o concreto da bancada.

**Evidência.** Godot 4.8 Forward+ na RX 6600, Full HD, SSR desligado. A pasta local `generated/lab/rounds/V05/` reúne 30 imagens, comparador com a V04, passeio de 12 segundos e cotas. As quatro câmeras comuns mantêm enquadramento e carro. Mudaram iluminação ambiente, sondas e posição de árvores e de um poste. Compare aparência geral. Para medir custo por componente, use diagnósticos separados. Foram conferidas as seis variantes residenciais e os 32 lotes até Z −210, os dois sentidos, as fachadas em cinza, a inspeção diurna e amostras do passeio.

**Limites.** Uma gravação gerou superfícies pretas e halos brancos no alcance da sonda da avenida. Desativamos essa sonda na V05, mantivemos a da padaria e passamos a testar amostras dos pixels extremos nas capturas. A nova gravação passou. O fundo ainda repete janelas, as copas são angulosas e a rua não tem pessoas. O modo diurno é uma luz de inspeção, com os estabelecimentos ativos. Custo e aprovação do dono pendentes.

### V05.1 · Referências antes de implementar

As revisões fixadas no [manifesto](../tools/references/sources.toml) foram conferidas no projeto de origem e em uma reconstrução completa. Consulte o [guia por tarefa](references/README.md) e rode `python tools/references/sync.py --check` na raiz. O Swarm registra fonte, arquivo, licença, escolha e prova. O jogo e a bancada funcionam sem os clones. Esta entrega preserva a cena da V05 e sua avaliação continua aberta.

### V06 · Mobiliário e vegetação

**Rodada de 21/12/2026.** A hipótese era que copas mais abertas junto aos cabos e espaço livre diante das portas melhorariam a leitura da rua sem deslocar fachadas. Na vista `avenue`, a nova poda deixa visível o acesso ao Duas Bicas. O gradil saiu da passagem em frente ao bar. As medidas da V05 e da V06 coincidem byte a byte.

- A [rede](../art/lab/power_grid.gd) usa 20 postes, quatro transformadores, caixas, isoladores e 120 pontos para seis fios por lado. Os 108 vãos internos seguem a diferença de altura e a flecha. O maior desvio entre peças ou nas extremidades foi de 0,00769 mm para tolerância de 1 mm. Nenhum fio segue para um apoio inexistente.
- Na Praça do Regato, a cobertura protege o banco, o mapa e a calçada da chuva. A faixa iluminada reflete na pista. O teste conferiu o abrigo e quatro unidades de cada tipo de peça (lixeiras, placas e gradis) contra os acessos e canteiros reservados.
- Seis árvores usam duas podas e mantêm os galhos afastados dos carros e fios. Mudar uma poda preservou os outros cinco exemplares. A 32 m, os recortes de folhas passam de 10.126 para 3.373. A área estimada de folhas no nível base passa de 1.272 para 1.136 m². Essa soma inclui sobreposições. O custo em pixels depende da câmera e fica para a D-041.

**Revisão.** Em `generated/lab/rounds/V06/`, abra `comparar.html` para quatro pares V05/V06 e dez pares dia/noite. Os originais estão em `before/` e `after/`. A V05 veio da RX 6600 e a V06 foi capturada na Iris Xe com Godot 4.8 Forward+. O [comando da rodada](../art/lab/README.md#mobiliário-e-vegetação-v06) guarda 360 quadros em `frames/`. Nesta rodada o FFmpeg codificou `passeio.mp4` a 30 quadros por segundo. Foram revistas nove amostras do passeio e as 24 fotos, incluindo a correção da borda que cobria o letreiro.

**Limites.** Na vista de baixo, os recortes escondem os retângulos das folhas. De perto ainda se percebe repetição dos ramos. A prova geométrica mede o volume nas duas distâncias. A transição aos 32 m merece nova revisão com o carro em movimento. Pendente avaliação do dono.

### V07 · Assinatura da Noite Paulista

**Rodada de 21/12/2026.** Para testar se a rua continuava legível sem viatura e padaria, fixamos a exposição em 1,08 nas vistas noturnas. Compare `chase-led`, `chase-sodium` e `chase-mixed` com ambas desligadas. O esquema misto mantém luz fria junto ao hatch e âmbar na outra calçada. As luminárias continuam nos 20 apoios da V06. O alcance dos fachos varia com o vão entre postes, inclusive onde a avenida cruza a transversal.

- `chase-quiet` acrescenta a padaria. Em `chase` volta a viatura, com a luz limitada à esquina. Na imagem de 1920 × 1080, 38.033 pixels variaram mais de 12 níveis em pelo menos um canal de 8 bits nesse último passo. A contagem inclui as diferenças temporais do motor. `patrol-red` e `patrol-blue` mostram a mudança de cor no para-brisa, no piso e na parede da oficina.
- Em `driver-quiet` distinguem-se o foco verde, o guarda-chuva ocre, o hatch grafite e a entrada da transversal. `turn` aproxima a curva. `drizzle` mostra a garoa no facho. O pedestre avança a 1,12 m/s durante as duas primeiras tomadas do passeio. Os veículos estão parados. H fixa a luz da viatura.
- As imagens mostram maior mudança ao desligar a névoa volumétrica que ao retirar o brilho ou a oclusão ambiente. As quatro sombras próximas ajudam a separar árvore e fachada. Mantivemos a sonda da padaria e deixamos SSR opcional. A sonda ampla continua desativada desde a V05. A medição separada do custo da iluminação indireta dinâmica fica para o marco da D-041.

**Evidência.** Em `generated/lab/rounds/V07/`, veja `comparar.html` com 20 pares e nove detalhes, `after/` com 32 imagens, `passeio.mp4` com três tomadas e `medidas.json` idêntico ao da V06. [Comandos](../art/lab/README.md#noite-paulista-v07). Foram verificadas as imagens e amostras do movimento em Godot 4.8 Forward+ no Windows, Iris Xe. O vídeo foi codificado com FFmpeg a 30 quadros por segundo.

**Limites.** Na volta, o reflexo dos faróis ainda é muito claro junto à faixa. Rever esse sentido com o veículo dirigível. O pedestre usa um percurso de demonstração. A interação entre pedestres, sinal e trânsito fica para o jogo. Pendente avaliação do dono.

### V08 · Veículo de demonstração e materiais automotivos

- Preservar o GLB de estúdio. Comparar frente, perfil, traseira e três quartos com lente e luz neutras fixas. Separar carroceria, vidros, rodas, pneus, lentes e luzes.
- Criar pivôs de roda, origem no eixo combinado com o Claude, escala real e encaixes. Conferir o contato com a pista, esterço e curso da suspensão no veículo de teste.
- Simular tinta base, verniz, borracha, plástico, refletores nas lanternas, desembaçador, gotas e sujeira de rodagem. Diferenciar lanterna, freio, seta e ré.
- **Aceite.** A malha leve conserva a silhueta do Hatch 03. As rodas podem girar sem mover a carroceria. O carro é reconhecível de dia, à noite e a média distância. Entregar o mapa de pivôs e materiais a C3.

**Rodada de 21/12.** O GLB de estúdio foi reproduzido byte a byte. A variante de pista passou de 440.566 para 89.758 triângulos. Rodas e pinças separadas, quatro vistas alinhadas com abertura de 28° e onze imagens de rua. O carro dirigível completou o desvio e a conversão no teste a 120 Hz. A revisão gravou três tomadas em 12 segundos na avenida com chuva. [Comandos](../art/lab/README.md#hatch-03-na-avenida-v08).

**Evidência e limites.** Em `generated/lab/rounds/V08/`, abra `comparar.html`, `passeio.mp4` e `encaixe.json`. Os 80 mm de compressão da ficha atual causam contato. Só a cópia de teste usa 48 mm e os centros do GLB. A sombra de contato é aproximada e os vidros fumê cobrem a cabine sem interior. A sonda de reflexos acompanha trechos da avenida à noite. A integração de produção, a avaliação do dono e a medição de fim de fase continuam pendentes.

### V09 · Clima, céu e horário

- Avaliar Sky3D em cópia descartável. Verificar licença dos arquivos incluídos, versão, custo e consistência com neblina. Comparar com o céu nativo antes da escolha.
- Definir tempo seco, garoa fina, chuva e recuperação. Separar precipitação instantânea de água retida. Produzir respingos nas rodas, ondulações pontuais e proteção de coberturas.
- Usar manhã nublada, tarde, crepúsculo, noite e madrugada como horários de prova. Luzes de loja e postes seguem faixas de horário.
- **Aceite.** Nenhum salto de exposição ou chuva atravessando a oficina. O asfalto seca gradualmente. A identidade quente e fria depende da rua.

### V10 · Trânsito visual e vida

- Substituir clones por silhuetas de classes distintas, começando por compacto, sedã, utilitário e ônibus fictício. Definir variações de cor, rodas, altura e estado de uso.
- Criar uma viatura própria com sinais legíveis a distância, sem emblemas reais. Reservar o giroflex para situações de serviço. O Claude fornece estados e movimento.
- Adicionar indícios de atividade em fachadas e pontos de ônibus. Priorizar silhuetas que ajudam a leitura sem poluir a pista.
- **Aceite.** A via tem escala humana e variedade em movimento. Luzes de freio e seta respondem à simulação e permanecem legíveis no LOD distante.

### V11 · Níveis de detalhe e orçamento técnico

- Depende de C1. Capturar o custo da cena base e isolar sombras, transparências, reflexos, névoa, árvores e veículos. Comparar o custo com o ganho visual em três vistas.
- Medir LOD nativo antes de gerar níveis externos. Agrupar por quarteirão, testar ocultação e simplificar superfícies fora da vista. Avaliar mapas combinados e reduzir resolução em ativos pequenos.
- Estabelecer limites de geometria, memória, luzes com sombra e distância por classe somente depois de medir. Registrar custo de cada mudança e hipótese de reversão.
- **Aceite.** Relatório antes/depois e inspeção de aproximação veloz. Sem troca evidente de silhueta ou iluminação. As perdas de qualidade ficam documentadas por preset.

### V12 · Fragmento dirigível

- Depende de C3, V03 e V08. Entregar o cenário por recursos modulares. O Claude conecta o carro, colisões, câmeras e física. Manter pontos de referência para alinhar bancada e versão integrada.
- Testar saída, frenagem, ré, curva, calçada, faróis em parede, aproximação da padaria e retorno. Rever câmera e oclusão por postes com controle e teclado.
- **Aceite.** Percurso repetível a partir do mesmo ponto e comparação com a vista estática. Sem colisores invisíveis, iluminação presa à câmera ou carro atravessando o chão.

### V13 · Primeiro trecho real de São Paulo

- Depende de C4. Escolher uma esquina do recorte Paulista e Augusta. Usar eixos, cotas e lotes da importação. Testar Terrain3D apenas se resolver o encaixe das vias com o relevo.
- Substituir a avenida inventada por um trecho de teste. Manter um quarteirão manual de referência e um gerado com as mesmas peças. Registrar exceções, origem dos dados e atribuição.
- **Aceite.** Fachadas não bloqueiam cruzamentos, guias se encontram, rampas não formam degraus e a passagem entre blocos não abre fendas.

### V14 · Oficina, peças e interior

- Alinhar com fases 3 e 4. Criar bancada, piso manchado, elevador, iluminação de manutenção e pontos de encaixe. Reutilizar materiais do hatch. Exibir diferenças visuais entre peças sem alterar a física pela arte.
- Montar painel, volante, bancos, espelhos, para-brisa, limpadores e iluminação de instrumentos. Definir posição de olho e legibilidade em diferentes proporções de tela.
- **Aceite.** Uma troca de roda se mantém entre garagem e rua. Câmera interna permite ler instrumentos, enxergar a pista sob chuva e entender os estados do veículo.

### V15 · Demonstração completa

- Unir um trajeto curto de entrega, passagem pela oficina, mudança de horário e trecho noturno. Portas, tráfego e perseguição entram conforme as fases do jogo. Não apresentar uma sequência roteirizada como física pronta.
- Revisar os presets baixo, médio e alto em máquinas disponíveis. Registrar percentis, memória, tempo de abertura, transições e falhas por sistema operacional. Testar pelo menos uma execução em cache frio.
- **Aceite.** Entregar vídeo ou sequência de capturas reais, versão do código, comandos, créditos, limitações, resultado medido e lista curta de ajustes. Publicar os fontes conforme D-038. A distribuição de builds é separada.

### V16 · Expansão controlada

- Só ampliar o catálogo de carros e bairros depois de existir um exemplo integrado e medido. Para cada nova família, registrar referências, dimensões, variações regionais, LOD, manutenção e comportamento com clima.
- Manter a bancada anterior para detectar regressões. Nenhum novo bairro deve exigir uma cópia completa da lógica de iluminação.
- **Aceite.** Um segundo bairro e um segundo veículo reutilizam as peças e o fluxo sem destruir o primeiro conjunto.

## Verificação e decisões de continuidade

| Prova | Onde olhar | Se falhar |
|---|---|---|
| Traseira com chuva | Faixas, sinal, luz do freio, leitura de perigo | Ajustar exposição e intensidade antes de acrescentar brilho |
| Lateral baixa | Contato de pneus, reflexo, silhueta e movimento de câmera | Corrigir pivô ou material e repetir com luz neutra |
| Padaria | Escala humana, transparência, piso, repetição | Corrigir a peça de perto antes de replicar |
| Percurso seco | Repetição, sombras e troca de nível | Isolar um trecho e medir distância |
| Percurso molhado | Reflexos instáveis, custo de neblina e chuva | Desligar um efeito por vez e comparar |
| Travessia de bloco | Picos de tempo e memória | Reproduzir na mesma velocidade e enviar a C4 |

Se o custo exceder a meta, atacar primeiro o que o relatório apontar. Se a cena estiver rápida e artificial, melhorar materiais e escala antes de adicionar pós-processamento. Se a referência for inviável em movimento, apresentar ao dono a diferença e alternativas medidas. Não redefinir o objetivo silenciosamente.

## Registro de rodada

| Campo | Preenchimento |
|---|---|
| Rodada, hipótese e responsável | Vnn, objeto alterado e razão |
| Condições | Motor, GPU, driver, horário, chuva, câmera e resolução |
| Evidência | Caminhos locais antes e depois, comando e teste |
| Custo | CPU, GPU, memória, p99 ou explicitamente sem medição |
| Avaliação | Melhorou, piorou, ficou igual e por quê |
| Aprovação | Pendente, aceita ou revisar conforme palavras do dono |
| Continuação | Próxima alteração independente e solicitação ao Claude |

**V01 · 20/12/2026.** Executada na RX 6600 em Vulkan Forward+. Teste funcional concluído. A primeira tentativa de captura teve a janela reduzida pelo Windows. O viewport interno fixo resolveu as três saídas. Reflexos em faixas na vitrine motivaram a retirada temporária de SSR. Três conjuntos PBR ativos. Sem medição formal de desempenho ou aprovação final da cena. Próxima rodada V02a.

**V02 · 20/12/2026.** V01 aprovada. Swarm nativo com GPT-6.3 Astra para o shader, GPT-6.2 Astra para a geometria de drenagem e GPT-6.1 Terra para revisão visual da base. O coordenador integrou as partes, câmeras e reflexos das luminárias, rodou a prova e registrou as limitações. Mesmas luzes principais, carro e enquadramentos da V01. Em `generated/lab/rounds/V02/`, antes e depois em PNG e cinco pares no comparador offline. As vistas novas da V01 foram reproduzidas com o código anterior e as câmeras de inspeção.

A transversal fictícia tem três faixas no sentido −X. O shader usa uma aproximação do reflexo de 14 fontes em função da câmera, do relevo e da água. Funciona com SSR desligado. A máscara de sombra sob o hatch assume posição fixa. A versão dirigível exige posição atualizada, controle de oclusão e medição do custo. SSR opcional ainda pode criar faixas. A cobertura do toldo sobre a calçada e a secagem ao longo do tempo dependem dos materiais de calçada e do clima de V03/V09. Pendente inspeção de estabilidade em movimento e aprovação visual.
