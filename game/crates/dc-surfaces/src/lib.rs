//! What walls and roads look like from up close, drawn from rules instead of
//! photographs: render, brick, tile, concrete, granite, asphalt and cement, with the
//! relief, the joints and the wear that belong to them.
//!
//! Each [`Finish`] is a square picture that joins itself on every side. A texel is
//! four bytes: how light it is (half of it, so 128 leaves a colour alone), the
//! slope of the surface across and up it (as in a normal map) and whether it is the
//! material itself or one of its joints and holes. The colour is the shader's.
//!
//! [`leaves`] draws the leaves of trees and bushes the same way.
//! [`film`] is the table of colours for the picture as a whole.

pub mod film;
pub mod leaves;
mod noise;
mod recipes;

use recipes::Point;

/// The surfaces, in the order of the layers in game/godot/world/grain.gdshaderinc.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Finish {
    Paint,
    Scratched,
    Brick,
    Block,
    Tile,
    Boards,
    Granite,
    Asphalt,
    Worn,
    Cracks,
    Cement,
    /// Not a surface but a map of the long cracks of a road: how far the nearest is,
    /// up to [`SPLIT_REACH_M`], how wide it is and how thick its tar, 0..1.
    Splits,
}

impl Finish {
    pub const ALL: [Finish; 12] = [
        Finish::Paint,
        Finish::Scratched,
        Finish::Brick,
        Finish::Block,
        Finish::Tile,
        Finish::Boards,
        Finish::Granite,
        Finish::Asphalt,
        Finish::Worn,
        Finish::Cracks,
        Finish::Cement,
        Finish::Splits,
    ];

    /// Width and height of the sheet on the wall, m. Tiles are drawn for 5 cm.
    pub fn size_m(self) -> [f32; 2] {
        match self {
            Finish::Brick => [1.84, 1.80],
            Finish::Block | Finish::Scratched => [1.6, 1.6],
            Finish::Tile => [0.05 * recipes::TILES as f32; 2],
            Finish::Boards => [2.4, 2.4],
            Finish::Granite => [1.0, 1.0],
            Finish::Cracks => [4.0, 4.0],
            Finish::Splits => [12.0, 12.0],
            Finish::Paint | Finish::Cement => [2.0, 2.0],
            Finish::Asphalt | Finish::Worn => [1.4, 1.4],
        }
    }

    fn at(self, u: f32, v: f32) -> Point {
        match self {
            Finish::Paint => recipes::paint(u, v),
            Finish::Scratched => recipes::scratched(u, v),
            Finish::Brick => recipes::brick(u, v),
            Finish::Block => recipes::block(u, v),
            Finish::Tile => recipes::tile(u, v),
            Finish::Boards => recipes::boards(u, v),
            Finish::Granite => recipes::granite(u, v),
            Finish::Asphalt => recipes::asphalt(u, v),
            Finish::Worn => recipes::worn(u, v),
            Finish::Cracks => recipes::cracks(u, v),
            Finish::Cement => recipes::cement(u, v),
            Finish::Splits => recipes::splits(u, v),
        }
    }
}

pub const TEXEL: usize = 4;
/// How far from a long crack its distance is still written down, m.
pub const SPLIT_REACH_M: f32 = 0.25;

/// The picture of a surface, `side` texels a side, followed by its halves down to
/// one texel. `side` is a power of two.
pub fn sheet(finish: Finish, side: usize) -> Vec<u8> {
    let points: Vec<Point> = (0..side * side)
        .map(|k| {
            let place = |i: usize| (i as f32 + 0.5) / side as f32;
            finish.at(place(k % side), place(k / side))
        })
        .collect();
    if finish == Finish::Splits {
        let mut out = Vec::with_capacity(side * side * TEXEL * 4 / 3 + TEXEL);
        for point in &points {
            let far = point.height_m / SPLIT_REACH_M;
            out.extend([byte(far), byte(point.tone), byte(point.body), 255]);
        }
        halve(&mut out, side);
        return out;
    }
    // Far away it is its own average, which has to leave the colour alone.
    let mean = points.iter().map(|p| f64::from(p.tone)).sum::<f64>() / points.len() as f64;
    let step_m = finish.size_m().map(|size| 2.0 * size / side as f32);
    let mut out = Vec::with_capacity(side * side * TEXEL * 4 / 3 + TEXEL);
    for (k, point) in points.iter().enumerate() {
        let (i, j) = (k % side, k / side);
        let height = |i: usize, j: usize| points[(j % side) * side + i % side].height_m;
        let across = (height(i + side - 1, j) - height(i + 1, j)) / step_m[0];
        let up = (height(i, j + side - 1) - height(i, j + 1)) / step_m[1];
        let long = (across * across + up * up + 1.0).sqrt();
        out.extend([
            byte(point.tone / mean as f32 * 0.5),
            byte(across / long * 0.5 + 0.5),
            byte(up / long * 0.5 + 0.5),
            byte(point.body),
        ]);
    }
    halve(&mut out, side);
    out
}

fn byte(x: f32) -> u8 {
    (x.clamp(0.0, 1.0) * 255.0 + 0.5) as u8
}

/// Adds the smaller copies a graphics card reads from afar.
fn halve(out: &mut Vec<u8>, mut side: usize) {
    let mut start = 0;
    while side > 1 {
        let end = out.len();
        let half = side / 2;
        for k in 0..half * half {
            let corner = start + ((k / half) * 2 * side + (k % half) * 2) * TEXEL;
            for channel in 0..TEXEL {
                let sum: u32 = [0, TEXEL, side * TEXEL, (side + 1) * TEXEL]
                    .iter()
                    .map(|next| u32::from(out[corner + next + channel]))
                    .sum();
                out.push(((sum + 2) / 4) as u8);
            }
        }
        start = end;
        side = half;
    }
}

/// Every surface, in the order of [`Finish::ALL`], drawn on all the cores.
pub fn sheets(side: usize) -> Vec<Vec<u8>> {
    on_all_cores(&Finish::ALL, |finish| sheet(finish, side))
}

/// What `draw` makes of each of `all`, in their order.
fn on_all_cores<T: Copy + Sync>(all: &[T], draw: impl Fn(T) -> Vec<u8> + Sync) -> Vec<Vec<u8>> {
    let mut out = vec![Vec::new(); all.len()];
    let cores = std::thread::available_parallelism().map_or(1, usize::from);
    let next = std::sync::atomic::AtomicUsize::new(0);
    let slots: Vec<_> = out.iter_mut().map(std::sync::Mutex::new).collect();
    std::thread::scope(|scope| {
        for _ in 0..cores.min(all.len()) {
            scope.spawn(|| {
                loop {
                    let turn = next.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                    let (Some(&one), Some(slot)) = (all.get(turn), slots.get(turn)) else {
                        return;
                    };
                    let drawn = draw(one);
                    if let Ok(mut slot) = slot.lock() {
                        **slot = drawn;
                    }
                }
            });
        }
    });
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    const SIDE: usize = 128;

    fn mean(of: &[u8], channel: usize) -> f32 {
        let texels = of
            .as_chunks::<TEXEL>()
            .0
            .iter()
            .map(|t| f32::from(t[channel]));
        texels.sum::<f32>() / (of.len() / TEXEL) as f32
    }

    #[test]
    fn every_surface_has_all_its_sizes() {
        let made = sheets(SIDE);
        assert_eq!(made.len(), Finish::ALL.len());
        let texels: usize = (0..=7).map(|n| (1_usize << n).pow(2)).sum();
        for one in &made {
            assert_eq!(one.len(), texels * TEXEL);
        }
        // In the order of the shader, and the same every time.
        for (one, finish) in made.iter().zip(Finish::ALL) {
            assert_eq!(*one, sheet(finish, SIDE), "{finish:?}");
        }
    }

    #[test]
    fn from_afar_a_surface_leaves_the_colour_alone() {
        for finish in Finish::ALL.into_iter().filter(|f| *f != Finish::Splits) {
            let made = sheet(finish, SIDE);
            let whole = &made[..SIDE * SIDE * TEXEL];
            assert!((mean(whole, 0) - 127.5).abs() < 2.0, "{finish:?} tone");
            assert!(
                (mean(whole, 1) - 127.5).abs() < 2.0,
                "{finish:?} leans across"
            );
            assert!((mean(whole, 2) - 127.5).abs() < 2.0, "{finish:?} leans up");
            let last = &made[made.len() - TEXEL..];
            assert!((f32::from(last[0]) - 127.5).abs() < 5.0, "{finish:?} last");
        }
    }

    /// The first column follows the last one as any column follows the one before.
    #[test]
    fn the_sheets_join_themselves() {
        for finish in Finish::ALL {
            let made = sheet(finish, 512);
            let jump = |a: usize, b: usize, turned: bool| -> f32 {
                let texel = |line: usize, k: usize| {
                    let (i, j) = if turned { (k, line) } else { (line, k) };
                    f32::from(made[(j * 512 + i) * TEXEL])
                };
                (0..512).map(|k| (texel(a, k) - texel(b, k)).abs()).sum()
            };
            for turned in [false, true] {
                let usual = (0..511).map(|k| jump(k, k + 1, turned)).fold(0.0, f32::max);
                assert!(jump(511, 0, turned) <= usual * 1.15, "{finish:?} {turned}");
            }
        }
    }

    #[test]
    fn joints_are_not_the_material() {
        for finish in [Finish::Brick, Finish::Block, Finish::Tile] {
            let made = sheet(finish, 512);
            let joint = made[..512 * 512 * TEXEL]
                .as_chunks::<TEXEL>()
                .0
                .iter()
                .filter(|t| t[3] < 60)
                .count() as f32
                / (512.0 * 512.0);
            assert!((0.03..0.30).contains(&joint), "{finish:?} {joint}");
        }
    }

    /// The slabs are metres apart: little of the road is next to a crack.
    #[test]
    fn long_cracks_are_lines() {
        let made = sheet(Finish::Splits, 512);
        let near = |reach_m: f32| {
            let most = byte(reach_m / SPLIT_REACH_M);
            let whole = made[..512 * 512 * TEXEL].as_chunks::<TEXEL>().0;
            whole.iter().filter(|t| t[0] <= most).count() as f32 / (512.0 * 512.0)
        };
        assert!((0.01..0.06).contains(&near(0.03)), "{}", near(0.03));
        assert!(near(0.2) < 0.4, "{}", near(0.2));
    }

    #[test]
    fn the_shader_knows_the_same_layers() {
        let shader = include_str!("../../../godot/world/grain.gdshaderinc");
        let sizes: Vec<Vec<f32>> = shader
            .split("vec2 grain_size(int i) {")
            .nth(1)
            .unwrap_or_default()
            .split("return")
            .next()
            .unwrap_or_default()
            .split("= ")
            .filter_map(|line| line.split("vec2(").nth(1))
            .map(|one| {
                let inside = one.split(')').next().unwrap_or_default();
                inside
                    .split(',')
                    .filter_map(|n| n.trim().parse().ok())
                    .collect()
            })
            .collect();
        assert_eq!(sizes.len(), Finish::ALL.len());
        for (layer, finish) in Finish::ALL.into_iter().enumerate() {
            let name = format!("{finish:?}").to_uppercase();
            let line = format!("const int GRAIN_{name} = {layer};");
            assert!(shader.contains(&line), "{line}");
            let [wide, tall] = finish.size_m();
            let written = &sizes[layer];
            let last = written.last().copied().unwrap_or_default();
            assert!((written[0] - wide).abs() < 1e-4, "{finish:?} {written:?}");
            assert!((last - tall).abs() < 1e-4, "{finish:?} {written:?}");
        }
        let reach = format!("const float SPLIT_REACH = {SPLIT_REACH_M};");
        assert!(shader.contains(&reach), "{reach}");
    }
}
