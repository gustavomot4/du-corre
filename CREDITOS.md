# Créditos

Obras de terceiros usadas no Du Corre, com autor e licença. Toda dependência nova entra aqui no mesmo commit em que entra no projeto (D-033). A avaliação de cada uma está em [repositorios.md](docs/repositorios.md).

## Dados

- **Mapa:** © colaboradores do OpenStreetMap, sob a [Open Database License](https://www.openstreetmap.org/copyright) (ODbL). Ruas, prédios, árvores e semáforos da cidade gerada por `tools/osm-import`.
- **Relevo:** Copernicus DEM GLO-30. © DLR e.V. 2010-2014 e © Airbus Defence and Space GmbH 2014-2018, fornecido no âmbito do Copernicus pela União Europeia e pela ESA; todos os direitos reservados.

O jogo mostra os dois créditos na abertura da cidade. Os textos vêm do `world.toml` do mapa.

## Fontes

| Fonte | Autor | Licença | Onde |
|---|---|---|---|
| Archivo | The Archivo Project Authors (Omnibus-Type) | SIL Open Font License 1.1 | `art/brand/fonts/` (texto da interface) |

A fonte **Du Corre Vão** é própria e faz parte da identidade reservada (D-026).

## Bibliotecas e ferramentas

| Projeto | Licença | Onde |
|---|---|---|
| [Three.js](https://github.com/mrdoob/three.js) 0.147 | MIT | Protótipos web do hatch, carregado por CDN |
| [godot-rust/gdext](https://github.com/godot-rust/gdext) 0.5.6 (crate `godot`) e dependências travadas em `Cargo.lock` | MPL-2.0 (gdext); dependências MIT, Apache-2.0 e Unicode-3.0 (esta só na compilação) | `game/crates/dc-bridge`, compilado na biblioteca do jogo |
| [Godot Engine](https://github.com/godotengine/godot) 4.8, com o [Jolt Physics](https://github.com/jrouwe/JoltPhysics) embutido | MIT (Godot e Jolt) | O motor do jogo; o Jolt faz colisões e o corpo rígido do carro desde a fase 1 |
| [serde](https://github.com/serde-rs/serde) 1.0 e [toml](https://github.com/toml-rs/toml) 1.2, com as dependências travadas em `Cargo.lock` | MIT ou Apache-2.0; `winnow` MIT; `unicode-ident` também Unicode-3.0 (só na compilação) | `game/crates/dc-vehicle`, lê as fichas dos carros em `game/data/` |
| [i_overlay](https://github.com/iShape-Rust/iOverlay) 9.4 e [i_triangle](https://github.com/iShape-Rust/iTriangle) 0.53, [rayon](https://github.com/rayon-rs/rayon) 1.12, [roxmltree](https://github.com/RazrFalcon/roxmltree) 0.21, [thiserror](https://github.com/dtolnay/thiserror) 2.0, [png](https://github.com/image-rs/image-png) 0.18 e [tiff](https://github.com/image-rs/image-tiff) 0.11, com as dependências travadas em `Cargo.lock` | MIT ou Apache-2.0; tiff só MIT; indiretas também BSD-2-Clause, 0BSD, Zlib, Unlicense e Unicode-3.0 | `tools/osm-import`, gera o mapa; não vai no executável do jogo |
| [kokoro-onnx](https://github.com/thewh1teagle/kokoro-onnx) 0.6.1 e o modelo de voz [Kokoro](https://huggingface.co/hexgrad/Kokoro-82M) v1.0, com [ONNX Runtime](https://github.com/microsoft/onnxruntime) 1.32, [phonemizer](https://github.com/bootphon/phonemizer) e [eSpeak NG](https://github.com/espeak-ng/espeak-ng) | MIT (kokoro-onnx e ONNX Runtime), Apache-2.0 (modelo), GPL-3.0-or-later (phonemizer e eSpeak NG) | `tools/music`, canta as músicas; não vai no executável do jogo |
| [misaki](https://github.com/hexgrad/misaki) 0.9.4, [pyopenjtalk-plus](https://github.com/tsukumijima/pyopenjtalk-plus) 0.4, [fugashi](https://github.com/polm/fugashi) 1.5, [jaconv](https://github.com/ikegami-yukino/jaconv) 0.5 e [unidic-lite](https://github.com/polm/unidic-lite) 1.0 | Apache-2.0 (misaki), MIT, BSD-3-Clause | `tools/music`, lê os versos em japonês |
| [piper-tts](https://github.com/OHF-Voice/piper1-gpl) 1.9.2, com as vozes [cadu e faber](https://huggingface.co/rhasspy/piper-voices/tree/main/pt/pt_BR) | GPL-3.0-or-later, vozes CC0-1.0 | `tools/music`, palavras curtas em português |
| Vozes do Freesound: [CAT-FOX_ALEX](https://freesound.org/people/CAT-FOX_ALEX/) (sons 868430, 833678, 881811 e 868417) e [blainksaint](https://freesound.org/people/blainksaint/sounds/738227/) (738227, "Blaink Saint") | CC0-1.0 | `tools/music`, recortes de voz da trilha |
| [pedalboard](https://github.com/spotify/pedalboard) 0.9.26 | GPL-3.0 | `tools/music`, efeitos e mixagem |
| [chickensoft-games/setup-godot](https://github.com/chickensoft-games/setup-godot) v2 | MIT | Integração contínua, instala o Godot nos três sistemas |
| [gdtoolkit](https://github.com/Scony/godot-gdscript-toolkit) 4.8.0 | MIT | Integração contínua, formata e confere o GDScript |
| [Swatinem/rust-cache](https://github.com/Swatinem/rust-cache) v2 | MIT | Integração contínua, cache da compilação |

Para reproduzir os estudos de imagem no Blender, o pós-processamento usa [NumPy](https://github.com/numpy/numpy) (BSD-3-Clause e avisos dos componentes) e [Pillow](https://github.com/python-pillow/Pillow) (MIT-CMU). O gerador opcional da marca usa também [fontTools](https://github.com/fonttools/fonttools) (MIT), [Brotli](https://github.com/google/brotli) (MIT) e [Shapely](https://github.com/shapely/shapely) (BSD-3-Clause). São ferramentas locais, externas ao executável do jogo.

As demais bibliotecas adotadas para o jogo (osm2streets, meshoptimizer e as demais de [arquitetura.md](docs/arquitetura.md#bibliotecas-de-fora-d-033)) entram nesta tabela quando forem instaladas.

## Laboratório visual da Noite Paulista

- [Godot Engine 4.8](https://godotengine.org/license/), Godot Engine contributors, licença MIT e avisos de terceiros. Ferramenta de execução local. Incluir os textos de licença aplicáveis ao distribuir uma versão com o motor.
- [Asphalt 02](https://polyhaven.com/a/asphalt_02), Rob Tuytel, [Poly Haven CC0](https://polyhaven.com/license).
- [Pavement 02](https://polyhaven.com/a/pavement_02) e [Concrete Wall 004](https://polyhaven.com/a/concrete_wall_004), fotografia de Charlotte Baglioni e processamento de Dario Barresi, [Poly Haven CC0](https://polyhaven.com/license).

Os mapas de cor, normal OpenGL e rugosidade estão identificados no [manifesto de texturas](art/lab/materials.json).
