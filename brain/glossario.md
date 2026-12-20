# Glossário

Termos de desenvolvimento de jogos usados neste projeto, com a comparação mais próxima de sistemas comuns quando existe.

| Termo | O que é | Paralelo em sistemas |
|---|---|---|
| **Laço do jogo** (game loop) | Ciclo que se repete a cada quadro: ler entrada, atualizar a simulação, desenhar | O loop de eventos de uma aplicação |
| **Quadro** (frame) | Uma imagem desenhada. 60 fps = um quadro a cada 16,6 ms | — |
| **Passo fixo** (fixed timestep) | A física avança sempre o mesmo intervalo (ex.: 1/120 s), independente dos fps | Um job agendado em intervalo fixo |
| **Interpolação** | Desenhar entre dois passos de física para o movimento ficar suave | — |
| **Núcleo de simulação** | A lógica do jogo sem nada de gráfico | O Model do MVVM / a camada de domínio |
| **Ponte** | Código que liga o núcleo ao motor | O ViewModel |
| **Nó** (node) | Unidade básica do Godot: tudo na cena é um nó numa árvore | Um componente de interface |
| **Cena** (`.tscn`) | Um conjunto de nós salvo em texto, reutilizável | Um componente composto |
| **gdext** | Biblioteca que permite escrever nós do Godot em Rust | Um binding/SDK |
| **Jolt** | Motor de física integrado ao Godot (colisões, corpos rígidos) | Uma biblioteca de infraestrutura |
| **Corpo rígido** | Objeto que a física move por forças, sem se deformar | — |
| **Raycast** | "Raio" lançado para saber onde ele bate (usado para achar o chão sob cada roda) | Uma consulta espacial |
| **Pacejka** | Família de fórmulas que descrevem quanto um pneu agarra conforme escorrega | Um modelo de cálculo |
| **Simcade** | Meio-termo entre simulador e arcade | — |
| **Bloco** (chunk) | Pedaço do mapa (aqui 256 × 256 m) carregado e descarregado conforme o jogador anda | Paginação / lazy loading |
| **LOD** | Versões mais simples de um objeto para quando está longe | Thumbnails em vez da imagem cheia |
| **HLOD** | LOD de um grupo inteiro (um quarteirão vira uma malha só lá longe) | Agregação |
| **Culling** | Não desenhar o que está fora da tela ou escondido | Filtrar antes de buscar |
| **Draw call** | Cada pedido de desenho à placa de vídeo; muitos deixam o jogo lento | Uma requisição de rede: melhor agrupar |
| **Origem flutuante** | Deslocar o mundo de volta para perto do zero quando o jogador vai longe, para não perder precisão numérica | — |
| **Barramento de eventos** | Sistemas publicam eventos e outros escutam, sem se conhecerem | Pub/sub, filas de mensagens |
| **Pipeline de conteúdo** | Ferramentas que transformam dados brutos (mapa, definições) em arquivos prontos para o jogo | ETL |
| **Gerador determinístico** | Mesma entrada e semente produzem sempre o mesmo resultado | Função pura / build reproduzível |
| **glTF / GLB** | Formato aberto de modelos 3D, lido pelo Godot | O "JSON" dos modelos 3D |
| **Profiler** | Ferramenta que mede onde o tempo e a memória são gastos | APM / tracing |
| **Integração contínua** (CI) | Compilar e testar automaticamente a cada envio ao GitHub | O mesmo de sistemas |
