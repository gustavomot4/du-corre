# Créditos

Obras de terceiros usadas no Du Corre, com autor e licença. Toda dependência nova entra aqui no mesmo commit em que entra no projeto (D-033). A avaliação de cada uma está em [brain/repositorios.md](brain/repositorios.md).

## Dados

- **Mapa:** © colaboradores do OpenStreetMap, sob a Open Database License (ODbL). *(a partir da fase 2)*

## Fontes

| Fonte | Autor | Licença | Onde |
|---|---|---|---|
| Archivo | The Archivo Project Authors (Omnibus-Type) | SIL Open Font License 1.1 | `design/marca/fontes/` (texto da interface) e `design/direcoes/` |
| Big Shoulders Display | Google Inc. | SIL Open Font License 1.1 | `design/direcoes/` (estudos de logo, fora do jogo) |
| Unbounded | The Unbounded Project Authors | SIL Open Font License 1.1 | `design/direcoes/` (estudos de logo, fora do jogo) |

A fonte **Du Corre Vão** é própria e faz parte da identidade reservada (D-026).

## Bibliotecas e ferramentas

| Projeto | Licença | Onde |
|---|---|---|
| [Three.js](https://github.com/mrdoob/three.js) 0.147 | MIT | Protótipos web do hatch, carregado por CDN |
| [godot-rust/gdext](https://github.com/godot-rust/gdext) 0.5.6 (crate `godot`) e dependências travadas em `Cargo.lock` | MPL-2.0 (gdext); dependências MIT, Apache-2.0 e Unicode-3.0 (esta só na compilação) | `crates/dc-bridge`, compilado na biblioteca do jogo |
| [chickensoft-games/setup-godot](https://github.com/chickensoft-games/setup-godot) v2 | MIT | Integração contínua, instala o Godot nos três sistemas |
| [gdtoolkit](https://github.com/Scony/godot-gdscript-toolkit) 4.8.0 | MIT | Integração contínua, formata e confere o GDScript |
| [Swatinem/rust-cache](https://github.com/Swatinem/rust-cache) v2 | MIT | Integração contínua, cache da compilação |

Para reproduzir os estudos de imagem no Blender, o pós-processamento usa [NumPy](https://github.com/numpy/numpy) (BSD-3-Clause e avisos dos componentes) e [Pillow](https://github.com/python-pillow/Pillow) (MIT-CMU). O gerador opcional da marca usa também [fontTools](https://github.com/fonttools/fonttools) (MIT), [Brotli](https://github.com/google/brotli) (MIT) e [Shapely](https://github.com/shapely/shapely) (BSD-3-Clause). São ferramentas locais, externas ao executável do jogo.

As demais bibliotecas adotadas para o jogo (Jolt, osm2streets, meshoptimizer e as demais de [brain/arquitetura.md](brain/arquitetura.md#bibliotecas-de-fora-d-033)) entram nesta tabela quando forem instaladas.

## Laboratório visual da Noite Paulista

- [Godot Engine 4.8](https://godotengine.org/license/), Godot Engine contributors, licença MIT e avisos de terceiros. Ferramenta de execução local. Incluir os textos de licença aplicáveis ao distribuir uma versão com o motor.
- [Asphalt 02](https://polyhaven.com/a/asphalt_02), Rob Tuytel, [Poly Haven CC0](https://polyhaven.com/license).
- [Pavement 02](https://polyhaven.com/a/pavement_02) e [Concrete Wall 004](https://polyhaven.com/a/concrete_wall_004), fotografia de Charlotte Baglioni e processamento de Dario Barresi, [Poly Haven CC0](https://polyhaven.com/license).

Os mapas de cor, normal OpenGL e rugosidade estão identificados no [manifesto de texturas](design/visual/lab/materials.json).
