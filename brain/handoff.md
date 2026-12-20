# Handoff

> Atualize ao fim de cada sessão. O próximo agente começa por aqui.

## Estado atual (2026-12-20)

- **Fase:** pré-fase 0. Ainda conversando sobre o jogo e a arquitetura; nenhum código do jogo foi escrito.
- **Repositório:** público no GitHub (D-025). Imagens de estudo em `design/direcoes/` ficam fora do git: são saída de script.
- **Pasta:** `C:\Users\gusta\Desktop\game`, local, fora do OneDrive (D-024). Repositório git ligado a https://github.com/gustavomot4/du-corre (público, ramo `main`).
- **Existe:** o cérebro (`brain/`), `AGENTS.md`, `CLAUDE.md`, `README.md`, `LICENSE` (GPL-3.0), `.gitignore` e o protótipo web do hatch em `prototipos/hatch-web/`.

## Última sessão

- O dono escolheu a direção **Vão** (D-029). A marca está consolidada em `design/marca/`: logos de noite, de dia e de uma cor, símbolo, ícone e [manual](../design/marca/manual.html). As cores, a letra e as regras de interface estão em [DESIGN.md](../DESIGN.md). `design/marca/gerar.py` gera a fonte Du Corre Vão, os SVGs e o ícone em PNG e ICO. O kit conferiu: `conferir-marca` sem falha nem aviso, prancha de tamanhos revista, manual sem falha no `verificar`.
- O dono aceitou o exterior do [Hatch 03](../design/direcoes/teste-modelo-forte/hatch-v3/README.md) como base visual e quer evoluir os carros aos poucos (D-028). A [ficha de evolução](carros.md) orienta as próximas rodadas. Manter o protótipo web e as versões anteriores.
- O kit-frontend local 3.6.0 inclui revisão por referências e o comando `comparar-3d`. Na pasta do Hatch 03, `revisao-03.html` compara o 02 com o 03 sob a mesma câmera e luz, com duas vistas. Saída local regenerável. O modelo de estúdio ainda precisa de rodas independentes, colisões, importação e medição no Godot.
- O dono gostou das telas de [Vão, Plantão e Lastro](../design/direcoes/teste-modelo-forte/README.md). Escolheu o Vão (D-029); a avaliação cega das telas tinha favorecido Lastro.

## Histórico

- Protótipo web de um hatch compacto procedural (Three.js), com exportação GLB, OBJ e STL.
- Escolha do motor: Unreal descartado, **Godot 4 + Rust** escolhido (D-002).
- Definidos com o usuário: carreira de piloto e mecânico com entregas, sem andar a pé, um jogador, física simcade, marcas fictícias, dano, clima, câmeras e interior logo cedo, trânsito (D-010 a D-018).
- Plataformas Windows, Linux e macOS (D-007). Protótipo na Av. Paulista e arredores (D-009).
- Arquitetura em camadas proposta em `arquitetura.md`.

## Próximo passo

1. **Marca.** Pronta (D-029). A fonte Du Corre Vão é identidade reservada, como os logos (D-026). As rodadas anteriores ficam em `design/direcoes/` como histórico.
2. **Fundação.** Seguir a fase 0 do [roadmap](roadmap.md) com workspace Rust, projeto Godot, ponte e integração contínua. A decisão pelo repositório público não autoriza uma publicação automática.
3. **Carro.** Na fase 1, testar o hatch na pista com rodas separadas e câmeras de perseguição e capô. Comparar com o exterior aceito antes de ampliar a frota. Ver [critérios da prova](carros.md).

## Em aberto

- As decisões D-020 a D-023 estão confirmadas. Repositório público (D-025), código GPL-3.0-or-later e identidade reservada (D-026).

## Atenção

- O Hatch 03 foi modelado o mais perto possível do Corsa Maxx. Tirar emblema não basta para um jogo público: o desenho do carro também é protegido. Antes de publicar, ele precisa se afastar do original (frente, grade, lanternas), mantendo as proporções.
- O macOS só pode ser testado de verdade pela integração contínua (GitHub Actions) ou numa máquina Mac; o usuário usa Windows.
- Distribuir no macOS sem a conta paga da Apple funciona, mas o jogador precisa liberar o app nas configurações.


