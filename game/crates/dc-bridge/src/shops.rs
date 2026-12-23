//! What the shops of the city are called and look like, for whoever draws them.

use dc_world::{Shops, Tone};
use godot::classes::Image;
use godot::classes::image::Format;
use godot::prelude::*;

/// Reads `game/data/shops.toml` for the signs and the shaders of the shops.
#[derive(GodotClass)]
#[class(init, base = RefCounted)]
pub struct DcShops {}

/// Texels of `DcShops.table()` across: one for each name or brand.
const ACROSS: usize = 256;
/// Three rows of names, then three rows of brands.
const ROWS: usize = 6;

fn shops() -> Option<Shops> {
    Shops::shipped().inspect_err(|e| godot_error!("{e}")).ok()
}

fn color(tone: Tone) -> Color {
    let [r, g, b] = tone.0;
    Color::from_rgba8(r, g, b, 255)
}

#[godot_api]
impl DcShops {
    /// Every name, in the order of the byte a shop front keeps.
    #[func]
    fn names() -> PackedStringArray {
        shops()
            .iter()
            .flat_map(|s| s.names().map(GString::from).collect::<Vec<_>>())
            .collect()
    }

    /// The place of a name in `names()`, or -1.
    #[func]
    fn cell(name: GString) -> i64 {
        shops()
            .and_then(|s| s.cell(&name.to_string()))
            .map_or(-1, i64::from)
    }

    /// `id`, `name`, `slogan`, `about`, `board`, `ink` and `accent` of every
    /// brand, in the order of the byte of a front, an advert or a blade sign.
    #[func]
    fn brands() -> Array<VarDictionary> {
        shops()
            .iter()
            .flat_map(|s| &s.brands)
            .map(|b| {
                vdict! {
                    "id" => b.id.as_str(),
                    "name" => b.name.as_str(),
                    "slogan" => b.slogan.as_str(),
                    "about" => b.about.as_str(),
                    "board" => color(b.board),
                    "ink" => color(b.ink),
                    "accent" => color(b.accent),
                }
            })
            .collect()
    }

    /// The same for shaders, colours as light. Column = name, rows: board and
    /// room, letters and opening hour, closing hour and trade. Column = brand,
    /// rows from 3: board and room, letters and opening hour, accent and
    /// closing hour.
    #[func]
    fn table() -> Option<Gd<Image>> {
        let shops = shops()?;
        let mut texels = vec![0.0f32; ACROSS * ROWS * 4];
        let mut set = |x: usize, y: usize, rgb: [f32; 3], a: f32| {
            let at = (y * ACROSS + x) * 4;
            texels[at..at + 4].copy_from_slice(&[rgb[0], rgb[1], rgb[2], a]);
        };
        for (t, trade) in shops.trades.iter().enumerate() {
            for cell in shops.cells_of(t) {
                let x = usize::from(cell);
                set(x, 0, trade.board.linear(), f32::from(trade.room as u8));
                set(x, 1, trade.ink.linear(), trade.open);
                set(x, 2, [trade.close, t as f32, 0.0], 0.0);
            }
        }
        for (x, brand) in shops.brands.iter().enumerate().take(ACROSS) {
            set(x, 3, brand.board.linear(), f32::from(brand.room as u8));
            set(x, 4, brand.ink.linear(), brand.open);
            set(x, 5, brand.accent.linear(), brand.close);
        }
        let bytes: Vec<u8> = texels.iter().flat_map(|v| v.to_le_bytes()).collect();
        Image::create_from_data(
            ACROSS as i32,
            ROWS as i32,
            false,
            Format::RGBAF,
            &PackedByteArray::from(bytes),
        )
    }
}
