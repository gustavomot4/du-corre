//! Hands the drawn surfaces of walls and roads to the graphics card.

use std::thread::JoinHandle;

use godot::classes::Image;
use godot::classes::image::Format;
use godot::prelude::*;

/// Draws every surface of `dc_surfaces` away from the main thread.
#[derive(GodotClass)]
#[class(init, base = RefCounted)]
pub struct DcSurfaces {
    side: i32,
    pending: Option<JoinHandle<Vec<Vec<u8>>>>,
}

#[godot_api]
impl DcSurfaces {
    /// Starts to draw them, `side` texels a side, a power of two.
    #[func]
    fn start(&mut self, side: i32) {
        let Some(texels) = usize::try_from(side).ok().filter(|n| n.is_power_of_two()) else {
            godot_error!("DcSurfaces: {side} is not a power of two");
            return;
        };
        self.side = side;
        self.pending = Some(std::thread::spawn(move || dc_surfaces::sheets(texels)));
    }

    /// One picture for each layer of grain.gdshaderinc, with its smaller copies.
    /// Waits for what is still being drawn; empty when nothing was started.
    #[func]
    fn take(&mut self) -> Array<Gd<Image>> {
        let Some(drawn) = self.pending.take().and_then(|work| work.join().ok()) else {
            return Array::new();
        };
        drawn
            .iter()
            .filter_map(|texels| {
                Image::create_from_data(
                    self.side,
                    self.side,
                    true,
                    Format::RGBA8,
                    &PackedByteArray::from(texels.as_slice()),
                )
            })
            .collect()
    }
}
