# Prompt para refazer a marca do Du Corre em outro modelo

Feito em 2026-12-20 para testar a criação do logo do zero em um modelo mais forte, com o mesmo contexto. Cole o bloco inteiro como primeira mensagem, com o agente aberto na pasta `C:\Users\gusta\Desktop\game`.

```text
Você vai criar a identidade visual (logo, fonte e cor) do meu jogo. Trabalhe em português do Brasil.

## O jogo
Du Corre é um jogo original de carros em mundo aberto, ambientado em São Paulo, para PC (Godot 4 + Rust).
O jogador é piloto e mecânico: monta o próprio carro peça a peça, faz entregas de dia, rachas de noite e
foge da polícia. Os carros são de marcas fictícias, inspirados nos brasileiros de 1980 a 2010.
O jogo é gratuito, de código aberto (GPL-3.0), mas o nome, as marcas e os logos são reservados.

## Leia antes de começar, nesta ordem
1. AGENTS.md e brain/handoff.md (regras e estado do projeto).
2. MARCA.md (mensagem aprovada) e design/correcoes.md (tudo que eu já reprovei, nas minhas palavras).
3. Meu kit de frontend, em C:\Users\gusta\Desktop\kit-frontend\skill\kit-frontend: SKILL.md, e depois
   references/gosto/perfil.md, references/marca/criar-marca.md, simbolo-e-icone.md, cores.md,
   anti-generico.md, criatividade.md, references/padroes/tema-escuro.md e references/recursos/fontes.md.
   Siga o método do kit. Não edite nada dentro do kit.

## A marca (aprovada, não mude)
- Nome: Du Corre ("ser do corre": quem vive disso).
- Promessa: "De dia é trampo, de noite é racha. Se os home colar, é fuga."
- Personalidade: Sem neurose (não alienado), Pavio curto (não descontrolado), Fechado com os seus (não puxa-saco).
- Voz: marra, de quem é da rua, sem imitar a rua. Exemplo de erro: "Tá duro? Vai fazer corre. Faltam R$ 350."
- Botão principal: "Bora".

## O que eu pedi ao longo das rodadas (minhas palavras)
- Rodada 1 (fontes prontas com um detalhe; cores apagadas): "não gostei de nenhuma logo, lembre-se de tudo
  que o du corre quer passar, crie uma fonte própria para o jogo, use cores mais vibrantes, algo mais moderno".
- Rodada 2 (fonte própria e cores vivas): "eu quero passar um ar mais sombrio, a noite paulista, algo mais
  obscuro; pode ter duas versões de logo, uma versão clara para o dia a dia, o corre, e a versão noturna".
- Rodada 3: gostei bastante da direção em que o nome aparece em silhueta, quase sumindo no escuro,
  recortado pela luz vermelha e azul de um giroflex ao longe. Use isso como sinal do meu gosto, não como
  resposta pronta.

## O que eu quero agora
Três direções de identidade, diferentes de verdade entre si (ideia, letra, composição e cor), cada uma com:
1. Uma letra própria do jogo, desenhada por você: não use fonte pronta no logo. Gere a fonte por um script
   versionado (por exemplo Python com fontTools), com A a Z, números, acentos do português, R$ e pontuação,
   saindo em TTF (para o Godot) e WOFF2, em gerado/fontes/.
2. Duas versões do logo: NOITE (sombria, a noite paulista, é a que dá o tom) e DIA (clara, para o dia a dia,
   o corre). Mais uma versão chapada de cada, para tamanho pequeno e uma cor só.
3. Um ícone do jogo (executável e barra de tarefas), legível com 16 px.
4. A tela inicial do jogo aplicada, em 1440 × 900: logo, menu (Bora, Garagem, Mapa, Opções, navegável por
   controle), saldo, e o carro. Para o carro, pode usar o protótipo em prototipos/hatch-web/car.js.
5. A paleta de noite e a de dia, gerada com o scripts/paleta.mjs do kit, com o papel de cada cor.

Cor: venha das luzes reais da noite de São Paulo (poste de LED, lanterna traseira, giroflex, garoa, asfalto
molhado, letreiro), não de uma paleta qualquer. No escuro, siga a regra de tema escuro do kit.

## Regras
- Jogo original: nenhum nome, logo, letra ou arte de jogo, montadora ou marca real.
- Custo zero: fontes e bibliotecas só com licença livre compatível com a GPL-3.0 (OFL, MIT, Apache, CC0).
- Tudo em texto: logo em SVG em curvas (sem <text>), gerado por script versionado.
- Grave tudo em design/direcoes/teste-modelo-forte/, sem apagar nada das rodadas anteriores.
- Não faça commit.

## Antes de me mostrar
- Rode scripts/prancha-marca.mjs do kit nos logos e olhe as imagens de verdade: 16, 24, 48 e 96 px, fundo
  claro, escuro e uma cor. Corrija o que estiver feio ou quebrado antes de mostrar.
- Monte uma prancha única em PNG com as três direções (tela de noite, logos de noite e de dia, ícone, paleta).
- Me diga em poucas linhas o conceito de cada direção, o que você conferiu e o que não conferiu, e pare
  esperando a minha escolha.
```

## Versão curta, para gerador de imagem

Modelos de imagem respondem melhor em inglês (regra do kit, `assets/modelos/prompt-logo.md`). O resultado volta para um agente redesenhar em vetor.

```text
Create the logo for an original open-world street racing video game called "Du Corre", set in São Paulo,
Brazil, at night. The player builds their own car part by part, does deliveries by day, illegal street
races by night, and escapes the police. Tagline (Portuguese): "De dia é trampo, de noite é racha.
Se os home colar, é fuga."

Personality: unbothered but not careless, short-fused but not out of control, loyal to their crew.
Mood: dark, gritty São Paulo night: wet asphalt, cold LED street lights, drizzle, tail lights, and the red
and blue of a police light far away. Modern, not retro.

Requirements:
- Exact spelling: "DU CORRE". Custom lettering, not an existing font.
- Two versions: a dark NIGHT version (the main one) and a clean light DAY version.
- Must work as a 16 px app icon, on light, on dark, and in one color.
- Avoid: neon synthwave sun, purple-to-blue gradients, graffiti clichés, real car brands or logos,
  any existing game's logo style.

Deliver 3 clearly different proposals. For each one show the night logo, the day logo and the app icon,
plus one sentence about the idea.
```
