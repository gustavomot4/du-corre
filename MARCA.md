# Marca: Du Corre

**Brief:** curto

> Feito pelo método do kit-frontend (`references/marca/criar-marca.md`). Estado: **mensagem aprovada** em 2026-12-20 (nome, promessa, personalidade e voz escolhidos pelo usuário). Falta a identidade visual: três direções de logotipo, cor e fonte. Quando o jogo for para lojas, este brief passa a "completo", com concorrentes medidos.

## Essência

- **Nome:** Du Corre. "Ser do corre" é identidade de quem vive disso; a grafia "Du" é a fala da rua e deixa o nome único. Repositório: `du-corre`.
- **Promessa, em uma frase:** de dia é trampo, de noite é racha. Se os home colar, é fuga.
- **Por que existe:** quem curte carro preparado e vive São Paulo não se vê nos jogos de corrida estrangeiros: as ruas, os carros e o jeito de falar são de outro lugar. *(hipótese)*
- **O que nunca seria:** um jogo que fala da quebrada como quem olha de fora, que tenta imitar a rua ou que manda sermão. O risco do racha (multa, apreensão, reputação) é jogo, não lição de moral.

## Público e personas

### Rafa, 19 anos, apaixonado por carro rebaixado

- **Base:** hipótese
- **Objetivo:** montar o carro dos sonhos e mostrar para os amigos.
- **Medo:** um jogo que parece tradução de jogo gringo, com carros e ruas que não são daqui.
- **Contexto de uso:** PC de casa de configuração média, à noite, com controle ou teclado.
- **Familiaridade com tecnologia:** alta; vê vídeos de carro preparado e joga online com os amigos.
- **Como validar:** mostrar capturas e um vídeo curto em grupos e canais de carro rebaixado e de jogos brasileiros, e anotar o que chama atenção e o que soa falso.

### Bia, 26 anos, joga mundo aberto para relaxar

- **Base:** hipótese
- **Objetivo:** rodar pela cidade, fazer corridas e ver o carro melhorar, sem precisar entender de mecânica.
- **Medo:** menus de oficina complicados, cheios de número.
- **Contexto de uso:** fim de semana, sessões longas, controle.
- **Familiaridade com tecnologia:** média; joga os grandes lançamentos de mundo aberto.
- **Como validar:** teste da garagem com 5 pessoas que jogam mundo aberto mas não mexem em carro: conseguem trocar uma peça e dizer o que mudou?

## Personalidade

*(escolhida pelo usuário em 2026-12-20)*

- **Sem neurose**, não alienado
- **Pavio curto**, não descontrolado
- **Fechado com os seus**, não puxa-saco

Exemplo: "Fechou com nóis, tá fechado. Vacilou, tá fora."

### Tom

| Formal ou casual | Sério ou engraçado | Respeitoso ou irreverente | Neutro ou entusiasmado |
| --- | --- | --- | --- |
| Casual, de rua | Marra com zoeira | Irreverente, provoca o jogador | Acelerado |

## Mensagem e voz

- **Em 5 segundos, a pessoa precisa sentir:** que esse jogo é da rua de verdade, de São Paulo, e que ninguém vai segurar ela.
- **E lembrar:** cada peça que ela troca, ela sente no volante.

### Frases

Voz escolhida: **marra** ("Tá duro? Vai fazer corre."). Curta, direta, provoca.

- Botão: "Bora"
- Vazio: "Garagem vazia. Vai fazer corre."
- Erro: "Tá duro? Vai fazer corre. Faltam R$ 350."
- Sucesso: "Peça na nave. Agora vai lá e humilha."

## O que isso muda na tela

| Do brief | Decisão de design |
| --- | --- |
| O carro é do jogador e o centro do jogo | A garagem é a tela inicial; o carro ocupa a maior área, com as peças em volta dele |
| Joga com controle ou teclado, à noite | Todo menu funciona sem mouse, com foco sempre visível; alvos de pelo menos 48 px em 1080p; tema escuro estudado, não invertido |
| A voz é de quem é da rua, sem imitar | Frases de no máximo uma linha, sem explicar; a gíria entra onde sai natural. Avisos técnicos (salvar, travar) ficam secos e claros |
| Emoção é o produto (perfil G22) | Menus com animação, som de motor e imagem do carro; nenhuma tela só de texto |
| Para todos (perfil G23) | Legendas, modo para daltonismo nas linhas de corrida e no mapa, texto escalável até 200% |
| Duas vidas: trampo de dia, racha de noite | Dois papéis de cor fixos, um para trabalho e corridas legais e outro para rachas e risco, usados igual no HUD, no mapa e nos menus |
| Racha tem consequência | Multa, apreensão e reputação aparecem com o mesmo peso visual da vitória |
