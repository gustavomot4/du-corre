# Noite Paulista | Laboratório visual 02

Cena de inspeção em Godot 4.8, separada de `godot/`. A avenida é inventada. O carro está parado. Chuva, giroflex e passeio usam recursos do motor. O script monta a cena e liga os controles, sem simulação por quadro. [Plano de arte](../../../brain/plano-visual.md) · [Frente do Claude](../../../brain/claude-demo.md).

## Abrir

Na raiz, com Python 3.12 e Node disponível caso falte o GLB, execute um comando por vez.

```powershell
python design/visual/lab/run.py --prepare
python design/visual/lab/run.py
```

No Windows, também é possível abrir `iniciar.cmd` nesta pasta. O primeiro comando é opcional. No Windows x64 o programa baixa o Godot padrão portátil oficial 4.8 e verifica o ZIP por SHA-512 e os executáveis contra o ZIP. Em Linux e macOS use Godot 4.8 no PATH como `godot`, ou defina a variável `GODOT` com o caminho do executável. Só Windows foi testado. Use uma GPU compatível com Forward+. Não é preciso instalar plugins nem alterar o PATH do Windows.

O programa busca os nove mapas listados em [materials.json](materials.json) e verifica SHA-256 inclusive no reuso. Com o cache completo funciona sem internet. Se um hash mudar, preserve o arquivo divergente e confira a origem antes de aceitar outro. O GLB vem de [Hatch 03](../../direcoes/teste-modelo-forte/hatch-v3/README.md). Se faltar, o lançador chama `node build.cjs`. Ferramentas, cópia do carro, materiais e imagens ficam em `gerado/lab/`. Para abrir no editor, prepare primeiro e importe este `project.godot`. A geometria aparece ao executar. Esta demo depende do cache externo e não foi empacotada para distribuição.

| Tecla | Efeito |
|---|---|
| 1, 2, 3 | Traseira, lateral baixa, padaria |
| Espaço | Passeio de câmera de cinco segundos com retorno |
| 4, 5 | Alvos no chão a 3 e 30 m horizontais da mesma câmera |
| 6 | Vista elevada do cruzamento |
| R | Alterna chuva e seco. Quando úmido, retorna à chuva |
| U | Piso úmido sem chuva |
| S | Liga ou desliga SSR para comparação |
| F | Alterna tela cheia |
| F12 | Salva a vista atual em `gerado/lab/<vista>-manual.png`, substituindo a anterior |
| Esc | Sai |

O giroflex alterna luzes. Para ver sem pulsação, use as capturas. A chuva pode demorar um instante para sumir depois de desligada.

## Reproduzir a prova

```powershell
python design/visual/lab/run.py --smoke
python design/visual/lab/run.py --capture --view chase
python design/visual/lab/run.py --capture --view street
python design/visual/lab/run.py --capture --view shop
```

A captura grava `chase.png`, `street.png` ou `shop.png` em `gerado/lab/`. Cada execução substitui a vista homônima. Guarde as anteriores em uma pasta com o número da rodada antes de comparar. A captura usa uma janela gráfica com viewport de 1920 × 1080, passo de tempo fixo e espera 36 quadros. Luzes de emergência e partículas ficam congeladas. O passo fixo não mede FPS. A semente 34 fixa a disposição da geometria. Driver, GPU e efeitos temporais podem alterar pixels.

O teste usa entradas simuladas no manipulador da cena, verifica trocas de vista, estado da chuva e do material, movimento e retorno. Não valida teclado físico, tela cheia, F12 nem desempenho. Para registrar o custo ver [protocolo do Claude](../../../brain/claude-demo.md).

## O que rever

- A V02 mistura três amostras dos mesmos mapas em escala de 3 m. A transversal de mão única segue −X. O shader inclui desgaste, trilhas, cortes, sarjetas e película de água. As tampas e grelhas estão em drainage.gd.
- A sonda, a rugosidade e os reflexos aproximados das 14 fontes sustentam os brilhos. A máscara sob o hatch está fixa nesta bancada. SSR ficou desligado após produzir faixas na vista da padaria. Comparar de novo em movimento.
- Há cópias do carro de estúdio no trânsito, inclusive na viatura. Não há rodas independentes, física, colisões nem navegação.
- A rua é um cenário de estudo. A padaria, a copa das árvores e os módulos de fachada precisam de acabamento de perto. As luzes distantes têm sombras simplificadas.
- A interface, as colisões e os controles de condução pertencem ao projeto principal. Evitar copiar este montador inteiro para o jogo.

## Provas de piso V02

```powershell
python design/visual/lab/run.py --capture --view near
python design/visual/lab/run.py --capture --view far
python design/visual/lab/run.py --capture --view junction
python design/visual/lab/run.py --capture --surface dry
python design/visual/lab/run.py --capture --surface damp
python design/visual/lab/run.py --capture --view shop --ssr
```

O padrão é `wet` com SSR desligado. Outros estados acrescentam `-dry`, `-damp` e/ou `-ssr` antes de `.png` ou `-manual.png`. A bancada escolhe um estado instantâneo. Os pares da primeira revisão ficam em `gerado/lab/rodadas/V02/comparar.html`. As capturas são locais e não entram no Git.
