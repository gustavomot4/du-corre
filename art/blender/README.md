# Referência visual do jogo

## Noite Paulista (D-034)

A direção principal vem do estudo conceitual 02 com giroflex. A letra B da prancha antiga identifica outro teste de cor. O script monta a avenida em 3D e usa o Hatch 03 em câmera de perseguição. O trânsito e a viatura reutilizam a mesma malha provisoriamente.

Em um clone novo, gere o GLB com `node build.cjs` em [hatch-v3](../cars/hatch-v3/README.md). Para a placa opcional, veja as dependências de [gerar.py](../brand/gerar.py). O tratamento dos estudos antigos usa NumPy e Pillow (`python -m pip install numpy pillow` em um ambiente virtual). O [laboratório Godot](../lab/README.md) funciona sem esses pacotes.

Com o Blender 5.3 e o GLB, execute na raiz do jogo.

```powershell
& "C:\Program Files\Blender Foundation\Blender 5.3\blender.exe" -b --factory-startup --python-exit-code 1 -P art/blender/paulista.py
```

A saída é `generated/visual/paulista.png` em 1920 × 1080. Acrescente `-- teste` para gerar `paulista-teste.png` em 960 × 540. O EEVEE gera uma imagem estática. O desempenho no Godot ainda precisa ser medido. Para a placa, gere a fonte com `python art/brand/gerar.py`.

## Estudos anteriores

Imagens para comparar o visual do Du Corre (D-032). Regras e metas em [graficos.md](../../docs/graficos.md).

## O que as imagens são

- O Hatch 03 numa avenida inventada, renderizado no **EEVEE**, o motor em tempo real do Blender. Ele usa as mesmas técnicas do Godot: sombras, reflexo em espaço de tela, névoa volumétrica. O resultado fica perto do que o jogo consegue, sem a vantagem de um render de cinema.
- Prédios, postes e chuva são caixas e planos de teste. O que se julga aqui é **luz, cor, reflexo e clima**, não a modelagem da cidade, que vem da fase 2 (OpenStreetMap).
- A, B e C são o **mesmo render da noite** com tratamentos de cor diferentes, o pós-processamento que o Godot faz na tela.

| Imagem | O que mostra |
|---|---|
| A: noite natural | Realista e neutra: a cor de cada luz como ela é |
| B: noite cinema | Mais contraste, sombra fria, luz quente, brilho forte nas luzes |
| C: noite sombria | Fria e dessaturada, puxada para a marca |
| Fim de tarde | O mesmo mundo com o sol baixo: dia dinâmico |
| Garoa | Céu fechado, chão molhado, névoa: clima dinâmico |

## Como gerar

Na raiz do projeto, com o Blender 5.3 e o `hatch.glb` do [Hatch 03](../cars/hatch-v3/README.md):

```powershell
& "C:\Program Files\Blender Foundation\Blender 5.3\blender.exe" -b --factory-startup -P art/blender/cena.py -- noite tarde garoa
python art/blender/tratar.py
```

Os renders brutos ficam em `generated/visual/raw/`. O tratamento grava uma imagem por variante e `prancha.png` em `generated/visual/`. A cena tem semente fixa. Os três renders levam menos de um minuto numa RX 6600.

## Escolha do dono

Noite Paulista aprovada como direção principal (D-034). Ver [histórico](../correcoes.md) e [metas](../../docs/graficos.md).

## Execução no motor

A [bancada Godot](../lab/README.md) é a prova atual. As imagens do Blender permanecem como histórico.
