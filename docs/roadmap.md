# Roadmap

Cada fase termina em algo jogável ou verificável. Só se passa para a próxima quando a atual estiver boa.

**Ponto de partida dos carros.** O exterior do Hatch 03 é a referência visual aceita (D-028). A [evolução dos carros](carros.md) acompanha as fases abaixo. A malha leve dele já é o carro do jogador (D-044). O estudo de estúdio fica preservado para comparação.

| Fase | Entrega | Pronto quando |
|---|---|---|
| **0. Fundação** | Repositório no GitHub, workspace Rust, projeto Godot, ponte gdext com um nó de teste, integração contínua compilando nas 3 plataformas | Um cubo controlado por código Rust aparece no Godot em Windows, Linux e macOS |
| **1. Carro dirigível** ✓ | Modelo de veículo em Rust (motor, câmbio, suspensão, pneu), pista de teste plana, câmeras 3ª pessoa e capô, controle e teclado, fumaça, marcas de pneu e som | Dirigir é gostoso numa pista vazia; física estável a 120 Hz |
| **2. A Paulista** ✓ | `osm-import` gerando ruas, prédios e relevo da área do protótipo, carregamento em blocos, pisos diferentes | Dá para rodar a Paulista e a Augusta inteiras sem travadas, a 60 fps na máquina de referência |
| **3. Garagem e peças** ✓ | Peças em TOML, encaixes, tela de garagem (MVVM), troca de peças mudando a física e o visual, carro gerado por código | Trocar escape, suspensão e pneu muda o carro de um jeito que se sente |
| **4. Interior** ✓ | Interior dos carros gerado por código, câmera de dentro do carro, painel funcionando (velocímetro, conta-giros) | Dá para dirigir a Paulista só pela visão de dentro |
| **5. Carreira** ✓ | Dinheiro, reputação, entregas, rachas e corridas legais, salvamento com migração | Um ciclo completo: entregar, ganhar, comprar peça, vencer um racha |
| **6. Cidade viva** ✓ | Trânsito, dia e noite, garoa e chuva, dano visual e mecânico, objetos destrutíveis | A Paulista parece habitada e reage ao jogador |
| **7. Expansão** (em andamento) | Polícia e perseguições, mais bairros, mais carros e marcas fictícias | Contínua |

As fases 1 e 2 fecharam em 22/12/2026, com as [medidas](decisoes.md) na D-049. O trânsito, a noite e a garoa da fase 6 já entraram na fase 2. O dano, os objetos que voam, a luz por hora e o trânsito que amassa e reage entraram em 22/12 (D-059 a D-065). Com isso a fase 6 tem tudo da lista. O dono aprovou as fases 3 a 6 por enquanto em 23/12 (D-091). Na fase 7, a polícia entrou em 22/12 (D-066 a D-068). Em 23/12 entraram a trilha sonora, os faróis em onda, os jeitos de dirigir, a vida nas calçadas, os níveis de procurado com prisão, o ponto de encontro da Augusta e o Parque Trianon (D-078 a D-088). No mesmo dia a polícia passou a cercar, fechar rua e fazer vista grossa para quem só corre (D-089 e D-090). Ainda em 23/12 o mapa ganhou o Centro e a Liberdade, com os bairros reduzidos, lojas e marcas de sátira, placas e bancas, e a trilha passou a ser a do dono (D-092 a D-094). **Próximo:** a parte de melhorar o carro, antes de qualquer modelo novo (D-095). Depois, os próximos carros e bairros, em conversa com o dono (D-070 e [plano do mapa](mapa.md)). As [corridas em circuito com tela dividida](circuitos.md) entram em circuitos de teste enquanto o mapa cresce, e os circuitos definitivos vêm depois dele (D-132).

O interior (fase 4) vem logo depois da garagem, como o usuário pediu, e antes da carreira.
