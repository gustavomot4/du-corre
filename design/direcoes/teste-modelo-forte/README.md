# Du Corre · três propostas para escolha

Abra [a prancha](prancha.png) ou as telas [Vão](a-vao.html), [Plantão](b-plantao.html) e [Lastro](c-lastro.html) no Chrome. Use as setas e Enter ou direcional, analógico e A de um controle padrão. Confirmar mostra a escolha. As ações terminam ali. O saldo é fictício.

## Luz e função

Os tons interpretam luzes de rua. Não houve coleta fotométrica. A prancha mostra, da esquerda para a direita, superfície, divisor, apoio, texto, ação, fundo de destaque e perigo. Cada arquivo de tema traz os valores e as razões de contraste calculadas pelo kit.

| Tema | Luz e uso | Texto da ação à noite e de dia |
|---|---|---|
| Vão · [noite](vao/escuro.md) e [dia](vao/claro.md) | Azul do giroflex na seleção, vermelho de lanterna na borda oposta. O centro do nome fica em sombra. | 6,49 e 4,65 para 1 |
| Plantão · [noite](plantao/escuro.md) e [dia](plantao/claro.md) | Verde do letreiro da oficina conduz até a seleção. O poste âmbar marca a rua lá fora. | 8,59 e 7,83 para 1 |
| Lastro · [noite](lastro/escuro.md) e [dia](lastro/claro.md) | Cobre do poste no capô, coral no foco e no risco do nome. Vermelho de freio para risco, com símbolo e aviso escrito. | 6,18 e 4,63 para 1 |

Em cada paleta, background é o chão, surface o plano de menu e line a separação ou o terceiro nível de elevação. A leitura usa on-background ou on-surface e o apoio usa muted. Border-control delimita controles. Primary identifica a seleção, primary-hover a passagem do ponteiro e primary-text uma ação sobre a base. Focus é o anel proposto sobre superfícies neutras. O teclado acrescenta um contorno claro ao botão. Primary-soft é o destaque secundário. Os nomes on- indicam a tinta sobre a respectiva superfície. Para HUD futuro, info identifica trampo e corridas legais, danger identifica racha e risco, warning avisa e success confirma. Cada situação tem fundo soft e precisa de rótulo. As telas ilustram só a noite.

## Arquivos

Dentro de vao, plantao e lastro ficam tela.png, app.ico com oito resoluções, app.png e marca/. Cada marca contém dia.svg, noite.svg, as duas variantes -chapa, icone.svg, simbolo.svg e a prova do kit em prancha-marca.png. Para monocromia use a chapa adequada ao fundo e o símbolo transparente. A máscara de uma cor do ícone com fundo vira um quadrado. Prefira o ícone a 16 px e a chapa abaixo de 48 px de altura.

As três fontes são de caixa alta. Minúsculas acionam os mesmos desenhos. As letras compartilham uma estrutura inicial e recebem construção em bloco, tubo ou pincel. Veja [amostras](fontes.png). O nome nos SVGs usa só contornos. Archivo, já presente em ../fontes sob SIL OFL 1.1, serve ao saldo e às instruções. A licença das fontes próprias permanece em aberto. Identidade reservada conforme D-026.

## Reprodução nesta pasta

Use Python com fontTools, Brotli, Shapely, Pillow, NumPy e Playwright, Chrome instalado e Node 22 ou posterior. Passe o caminho do kit como argumento de palettes.py. Para o render, cars.py usa o renderizador existente em ../carro/render.html e o hatch de prototipos/hatch-web/car.js. A etapa 3D requer acesso ao Three.js 0.147.0 via CDN, sob MIT. As telas prontas funcionam localmente.

```powershell
$kit = "$HOME/Desktop/kit-frontend/skill/kit-frontend"
python palettes.py $kit
python typefaces.py
python samples.py
python marks.py
python cars.py
python scenes.py
python proof.py
foreach ($name in 'vao','plantao','lastro') {
  node "$kit/scripts/prancha-marca.mjs" "$name/marca" --nome "Du Corre"
}
node "$kit/scripts/comparar-direcoes.mjs" .
node "$kit/scripts/verificar.mjs" a-vao.html b-plantao.html c-lastro.html --saida verificacao
node "$kit/scripts/prancha.mjs" . --verificacao verificacao --saida verificacao/prancha-kit --titulo "Du Corre"
```

As saídas dc-vao, dc-plantao e dc-lastro ficam em ../../../gerado/fontes/ em TTF e WOFF2. O código de geração acompanha os arquivos, sem commit. As cenas têm sementes fixas. A rasterização pode variar com GPU e navegador.

## Conferência

[Resultado do kit](resultado.txt). Em 1440 × 900, cor em 31,7% para A, 18% para B e 26,9% para C. Nenhuma falha automática e dois avisos por direção. O menu já recebe foco em Bora, sem link para pulá-lo. O contraste sobre a ilustração foi avaliado visualmente, sem medir cada pixel. As paletas passaram pelos testes numéricos nos seis temas.

Dois avaliadores de IA viram as imagens com letras sorteadas antes dos últimos ajustes. Ambos escolheram T, correspondente a Lastro. O primeiro deu parecer direto e o segundo registrou [duas etapas](escolha-2.md). Não houve teste com jogadores, leitor de tela, Godot, controle físico ou instalação no sistema. O teste de navegador simula a Gamepad API e aciona o teclado. Os painéis de referências externos são só material de estudo.

O dono escolheu **Vão** em 20/12/2026 (D-029). A marca final está em [design/marca/](../../marca/manual.html) e no [DESIGN.md](../../../DESIGN.md).
