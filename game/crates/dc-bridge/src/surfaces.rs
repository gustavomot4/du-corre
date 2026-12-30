//! Hands the drawn surfaces of walls and roads, and the leaves of trees, to the
//! graphics card.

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
        self.begin(side, dc_surfaces::sheets);
    }

    /// Starts to draw the leaves instead, one picture for each `Cell` of foliage.gd.
    #[func]
    fn start_leaves(&mut self, side: i32) {
        self.begin(side, dc_surfaces::leaves::cutouts);
    }

    /// Whether `take` would answer without waiting.
    #[func]
    fn is_drawn(&self) -> bool {
        self.pending.as_ref().is_none_or(JoinHandle::is_finished)
    }

    /// The pictures in their order, each with its smaller copies.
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

impl Drop for DcSurfaces {
    fn drop(&mut self) {
        // Quitting unloads this library: see DcCarSound.
        if let Some(pending) = self.pending.take() {
            let _ = pending.join();
        }
    }
}

/// The colours of the finished picture (`dc_surfaces::film`).
#[derive(GodotClass)]
#[class(init, base = RefCounted)]
pub struct DcFilm {}

#[godot_api]
impl DcFilm {
    /// The pictures of an `ImageTexture3D` for `adjustment_color_correction`, from the
    /// day (0) to the night (1).
    #[func]
    fn table(night: f32) -> Array<Gd<Image>> {
        const SIDE: i32 = dc_surfaces::film::SIDE as i32;
        dc_surfaces::film::table(night)
            .iter()
            .filter_map(|square| {
                let bytes = PackedByteArray::from(square.as_slice());
                Image::create_from_data(SIDE, SIDE, false, Format::RGB8, &bytes)
            })
            .collect()
    }
}

impl DcSurfaces {
    fn begin(&mut self, side: i32, draw: fn(usize) -> Vec<Vec<u8>>) {
        let Some(texels) = usize::try_from(side).ok().filter(|n| n.is_power_of_two()) else {
            godot_error!("DcSurfaces: {side} is not a power of two");
            return;
        };
        self.side = side;
        self.pending = Some(std::thread::spawn(move || draw(texels)));
    }
}
