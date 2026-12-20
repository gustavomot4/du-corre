# Arquitetura

> Proposta inicial, ainda sem código. Os nomes de crates e pastas viram definitivos na fase 0.

## Visão geral em camadas

A ideia central é a mesma do MVVM: a lógica não sabe nada da tela.

```
┌──────────────────────────────────────────────────────────────┐
│ Apresentação (Godot)                                          │  ≈ View
│ cenas, malhas, shaders, câmera, áudio, entrada, interface     │
├──────────────────────────────────────────────────────────────┤
│ Ponte (crate godot-bridge, Rust + gdext)                      │  ≈ ViewModel
│ nós Godot escritos em Rust; traduz estado ↔ objetos da cena   │
├──────────────────────────────────────────────────────────────┤
│ Núcleo de simulação (crates Rust puras, sem Godot)            │  ≈ Model
│ veículo, peças, dano, economia, carreira, trânsito, salvamento│
└──────────────────────────────────────────────────────────────┘
        ▲ dados (TOML)                     ▲ conteúdo gerado (glTF, blocos)
        │                                  │
   dados/                            tools/ (pipeline em Rust)
```

**Regra de ouro:** dependências só descem. O núcleo não importa `godot`. Assim ele é testável com `cargo test`, roda sem abrir o jogo e pode, no futuro, rodar num servidor de multiplayer.

O BFF não se aplica: não há servidor. Se o multiplayer chegar um dia, o núcleo vira a base do servidor.

## Workspace Rust (planejado)

| Crate | Papel | Depende de |
|---|---|---|
| `sim-core` | Tipos comuns, relógio, barramento de eventos, salvamento, matemática | — |
| `vehicle` | Modelo do carro: motor, câmbio, diferencial, suspensão, pneu, ajudas, dano mecânico | `sim-core` |
| `tuning` | Peças, encaixes, como cada peça altera os parâmetros do `vehicle` | `sim-core`, `vehicle` |
| `career` | Economia, reputação, missões (corridas, rachas, entregas) | `sim-core`, `tuning` |
| `traffic` | Grafo de ruas, IA de trânsito simples e em massa | `sim-core` |
| `world` | Formato dos blocos do mapa, índice espacial, regras de carregamento | `sim-core` |
| `godot-bridge` | Única crate que usa `godot` (gdext). Expõe nós como `CarNode`, `WorldStreamer` | todas |
| `tools/osm-import` | OpenStreetMap + relevo → blocos do mapa | `world` |
| `tools/car-gen` | Gera carros por código (herdeiro do protótipo `car.js`, com o [Hatch 03 como referência externa](carros.md)) | — |

## O laço do jogo

- **Física em passo fixo:** 120 Hz para o mundo, com subpassos de pneu (4× → 480 Hz). Passo fixo deixa a física estável e reproduzível: mesma entrada, mesmo resultado. Isso ajuda em replays, testes e, um dia, multiplayer.
- **Desenho em taxa livre** (60 fps ou mais), interpolando entre dois passos de física para não tremer.
- **Lógica de jogo** (missões, economia) roda devagar, em eventos ou poucas vezes por segundo.

## Física do carro

- Colisões e corpos rígidos: **Jolt**, o motor de física que já vem integrado ao Godot 4.
- O comportamento do carro é **modelo próprio em Rust** (crate `vehicle`). A cada passo:
  1. A ponte faz os raycasts das rodas no Godot (onde está o chão, qual o material do piso).
  2. O `vehicle` recebe contato, velocidade e comandos e devolve forças: suspensão, pneu, arrasto, freio.
  3. A ponte aplica essas forças no corpo rígido do Jolt.
- O pneu usa um modelo tipo Pacejka simplificado, com aderência por material do piso (asfalto, paralelepípedo, terra, molhado).
- Ajudas (ABS, controle de tração, estabilidade) são camadas opcionais sobre os comandos.

O núcleo fica como função pura (entrada → forças), testável sem o Godot, enquanto colisão com o mundo fica com o Jolt, que já é bom nisso.

## Peças e modificação

- Cada carro é um **chassi com encaixes**: motor, admissão, escape, câmbio, embreagem, diferencial, suspensão, freios, rodas, pneus, carroceria, pintura.
- Cada peça é um arquivo TOML em `dados/` que **modifica parâmetros** do `vehicle` (curva de torque, relações, rigidez, massa, aderência) e aponta para o visual (malha, encaixe).
- `tuning` calcula o carro final = base do chassi + soma ordenada das peças. Os números são todos validados (sem torque negativo, massa mínima...).
- Desgaste e dano são estado por peça, salvos no jogo.

## Mundo e carregamento em blocos

- O mapa é dividido em **blocos de 256 × 256 m**, gerados pelo `tools/osm-import` e guardados em `gerado/`.
- Anéis de detalhe em volta do jogador: perto, completo com física; médio, só visual; longe, versão simplificada (HLOD).
- O carregamento roda em threads de trabalho, nunca na thread principal. Orçamento de memória fixo; os blocos mais distantes saem primeiro.
- **Origem flutuante:** quando o jogador se afasta uns 2 km da origem, o mundo inteiro é deslocado de volta. Assim usamos o Godot padrão (precisão simples) em qualquer tamanho de mapa, sem compilar o motor.

## Eventos

O núcleo publica eventos tipados (`Collision`, `PartInstalled`, `RaceFinished`, `MoneyChanged`...) num barramento. A ponte converte em sinais do Godot para a interface e o áudio. Nenhum sistema chama outro diretamente só para avisar algo.

## Interface

- Menus e telas são nós `Control` do Godot.
- A garagem usa MVVM de verdade: um ViewModel em Rust expõe propriedades e sinais (peças disponíveis, números antes e depois), e a tela só exibe e envia comandos.

## Salvamento

- O estado do núcleo é serializável com `serde`, num formato de texto versionado.
- Cada versão do formato tem migração da anterior, então o save nunca quebra entre atualizações.

## Threads (máquina de referência: 6 núcleos / 12 threads)

| Thread | Faz |
|---|---|
| Principal (Godot) | Entrada, cena, interface |
| Física | Jolt + modelo do carro, 120 Hz |
| Trabalho (2 a 4) | Carregar e montar blocos do mapa, trânsito distante |
| Áudio | Mixagem (Godot) |

## Desempenho: orçamentos iniciais

Metas para a máquina de referência, a revisar quando houver medições:
- **Quadro:** 16,6 ms (60 fps) em 1080p.
- **Física:** até 4 ms por quadro.
- **RAM do jogo:** até 6 GB. **VRAM:** até 6 GB, dos 8 GB da placa.
- Sem travadas ao carregar blocos: todo carregamento é assíncrono.

## Multiplataforma

- Windows e Linux renderizam com Vulkan (Forward+); o macOS com Metal.
- A crate `godot-bridge` é compilada para cada alvo (Windows x64, Linux x64, macOS universal x64 + ARM).
- Integração contínua no GitHub Actions com as três plataformas. Para repositório público, os minutos são gratuitos. Para privado, há uma cota mensal, e minutos de macOS gastam mais da cota.
- **Ressalva do macOS:** distribuir sem a conta paga de desenvolvedor da Apple faz o sistema avisar que o app não é verificado, e o jogador precisa liberar nas configurações. Funciona de graça, com esse passo a mais.

## Pipeline de conteúdo

| Entrada | Ferramenta | Saída (em `gerado/`) |
|---|---|---|
| OpenStreetMap (recorte da área) | `osm-import` | Ruas como malhas e curvas, calçadas, prédios por contorno e altura, grafo de trânsito |
| Modelo de elevação (SRTM/Copernicus) | `osm-import` | Relevo por bloco |
| Definições em TOML + código | `car-gen` | Carros em glTF, com rodas e portas separadas |
| Texturas CC0 (Poly Haven, ambientCG) | script de importação | Materiais do Godot |

Os geradores são determinísticos: a mesma versão com a mesma semente gera o mesmo arquivo. Por isso a saída não precisa ir para o git.
