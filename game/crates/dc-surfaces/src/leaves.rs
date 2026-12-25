//! The leaves of trees and bushes: pictures of a branch end, cut out along the
//! leaves. A texel is how light it is, two numbers that each leaf has of its own
//! and how much of the texel it covers. The colour is the shader's.
//!
//! The smaller copies of a cut-out lose leaves until a tree far away is bare, so
//! each one here keeps the share of leaf of the largest.

use crate::noise::{hash, mix, smoothstep};
use crate::{TEXEL, byte, on_all_cores};

/// The pictures, in the order of `Cell` in game/godot/world/foliage.gd.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Leaf {
    /// A twig full of oval leaves.
    Sprig,
    /// Leaves made of two rows of leaflets, like a sibipiruna's.
    Feather,
    /// The whole leaf of a palm.
    Frond,
    /// One leaf split between its ribs, like a philodendron's.
    Broad,
}

impl Leaf {
    pub const ALL: [Leaf; 4] = [Leaf::Sprig, Leaf::Feather, Leaf::Frond, Leaf::Broad];

    fn blades(self) -> Vec<Blade> {
        match self {
            Leaf::Sprig => sprig(),
            Leaf::Feather => feather(),
            Leaf::Frond => frond(),
            Leaf::Broad => Vec::new(),
        }
    }
}

/// The least cover that still shows, as in leaves.gdshader.
pub const CUT: f32 = 0.4;

/// One leaf, in sides of the picture, with v growing down.
struct Blade {
    foot: [f32; 2],
    way: [f32; 2],
    /// Half of its width where it is widest.
    half: f32,
    /// How far its tip falls to one side.
    sag: f32,
    tone: f32,
    luck: [f32; 2],
}

impl Blade {
    /// How much of a texel at (`u`, `v`) it covers, and how light it is there.
    fn at(&self, u: f32, v: f32, side: f32) -> (f32, f32) {
        let from = [u - self.foot[0], v - self.foot[1]];
        let long = self.way[0].hypot(self.way[1]).max(1e-6);
        let t = (from[0] * self.way[0] + from[1] * self.way[1]) / (long * long);
        if !(0.0..=1.0).contains(&t) {
            return (0.0, 0.0);
        }
        let across = (self.way[0] * from[1] - self.way[1] * from[0]) / long - self.sag * t * t;
        let wide = self.half
            * (std::f32::consts::PI * t.powf(0.8))
                .sin()
                .max(0.0)
                .powf(0.75);
        let cover = ((wide - across.abs()) * side + 0.5).clamp(0.0, 1.0);
        // One half catches more light, and the rib between them the most.
        let half = if across > 0.0 { 0.13 } else { 0.0 };
        let rib = 0.12 * (1.0 - smoothstep(0.0, 0.16 * self.half, across.abs()));
        let vein = (t * 44.0 - across.abs() / self.half * 5.0).sin() * 0.03;
        (cover, self.tone * (0.64 + 0.16 * t + half + rib + vein))
    }

    /// First and last texel it may touch on each axis.
    fn reach(&self, side: usize, shift: f32) -> [std::ops::Range<usize>; 2] {
        [0, 1].map(|axis| {
            let (a, b) = (self.foot[axis], self.foot[axis] + self.way[axis]);
            let room = self.half + self.sag.abs() + shift + 0.004;
            let texel = |x: f32| (x * side as f32).clamp(1.0, side as f32 - 1.0) as usize;
            texel(a.min(b) - room)..texel(a.max(b) + room)
        })
    }
}

/// Twigs that leave a middle one to both sides, each with leaves along it.
fn sprig() -> Vec<Blade> {
    let foot = [0.5, 0.985];
    let mut twigs = vec![(foot, [0.01, -0.80])];
    for i in 0..8 {
        let side = if i % 2 == 0 { 1.0 } else { -1.0 };
        let t = 0.10 + 0.095 * i as f32;
        let turn = side * mix(1.12, 0.62, t) + 0.2 * (hash(i, 0, 3) - 0.5);
        let long = 0.50 - 0.34 * t * t - 0.10 * (1.0 - t) * hash(i, 1, 3);
        let from = [foot[0] + 0.01 * t, foot[1] - 0.80 * t];
        twigs.push((from, [long * turn.sin(), -long * turn.cos()]));
    }
    let mut out = Vec::new();
    for (k, (from, way)) in twigs.iter().enumerate() {
        let seed = 20 + k as u32;
        let count = if k == 0 { 13 } else { 12 };
        for i in 0..count {
            let dice = |s: i32| hash(i, s, seed);
            let t = mix(0.22, 1.0, (i as f32 + 0.6 * dice(0)) / count as f32);
            let side = if i % 2 == 0 { 1.0 } else { -1.0 };
            let turn = side * mix(0.45, 1.25, dice(1)) * mix(1.0, 0.35, t);
            let heading = way[0].atan2(-way[1]) + turn;
            let long = mix(0.085, 0.125, dice(2));
            out.push(Blade {
                foot: [from[0] + way[0] * t, from[1] + way[1] * t],
                way: [long * heading.sin(), -long * heading.cos()],
                half: long * mix(0.19, 0.25, dice(3)),
                sag: 0.012 * (dice(4) - 0.5),
                tone: mix(0.80, 1.08, dice(5)),
                luck: [dice(6), dice(7)],
            });
        }
    }
    shuffle(out)
}

/// Seven leaves of paired leaflets, fanned out from the end of a twig.
fn feather() -> Vec<Blade> {
    const LEAVES: i32 = 9;
    const PAIRS: i32 = 15;
    let mut out = Vec::new();
    for k in 0..LEAVES {
        let fan = k as f32 / (LEAVES - 1) as f32 * 2.0 - 1.0;
        let turn = fan * 1.35 + 0.16 * (hash(k, 0, 41) - 0.5);
        let from = [0.5, 0.97 - 0.42 * (1.0 - fan.abs()) - 0.05 * hash(k, 1, 41)];
        let long = mix(0.47, 0.44, fan.abs());
        let luck = [hash(k, 2, 41), hash(k, 3, 41)];
        let tone = mix(0.84, 1.05, hash(k, 4, 41));
        for i in 0..PAIRS * 2 {
            let t = (i / 2) as f32 / PAIRS as f32;
            let side = if i % 2 == 0 { 1.0 } else { -1.0 };
            // The stem bends under its own weight, away from the middle.
            let bent = turn + fan * 0.55 * t;
            let place = [
                from[0] + long * t * (turn + fan * 0.25 * t).sin(),
                from[1] - long * t * (turn + fan * 0.25 * t).cos(),
            ];
            let size = 0.088 * (std::f32::consts::PI * mix(0.16, 0.86, t)).sin().powf(0.6);
            let heading = bent + side * mix(1.2, 0.7, t);
            out.push(Blade {
                foot: place,
                way: [size * heading.sin(), -size * heading.cos()],
                half: 0.0125,
                sag: 0.0,
                tone: tone * mix(0.92, 1.08, hash(k, 10 + i, 42)),
                luck,
            });
        }
    }
    out
}

/// Leaflets on both sides of a stem that goes up the picture.
fn frond() -> Vec<Blade> {
    const PAIRS: i32 = 38;
    let mut out: Vec<Blade> = (0..PAIRS * 2)
        .map(|i| {
            let dice = |s: i32| hash(i, s, 61);
            let t = ((i / 2) as f32 + 0.5) / PAIRS as f32;
            let side = if i % 2 == 0 { 1.0 } else { -1.0 };
            let long = 0.46 * (std::f32::consts::PI * (0.1 + 0.86 * t)).sin().powf(0.6);
            let turn = side * mix(1.05, 0.52, t);
            let long = long * mix(0.86, 1.0, dice(0));
            Blade {
                foot: [0.5, 0.965 - t * 0.87],
                way: [long * turn.sin(), -long * turn.cos()],
                half: 0.0105,
                sag: side * 0.09 * long / 0.46 * mix(0.6, 1.2, dice(1)),
                tone: mix(0.78, 1.05, dice(2)),
                luck: [dice(3), dice(4)],
            }
        })
        .collect();
    out.push(Blade {
        foot: [0.5, 1.0],
        way: [0.0, -0.96],
        half: 0.007,
        sag: 0.0,
        tone: 1.25,
        luck: [0.9, 0.5],
    });
    out
}

/// Leaves cross each other in no order.
fn shuffle(mut of: Vec<Blade>) -> Vec<Blade> {
    for i in (1..of.len()).rev() {
        of.swap(i, (hash(i as i32, 0, 77) * (i as f32 + 0.999)) as usize);
    }
    of
}

/// A heart as large as the picture, split between its ribs.
fn broad(u: f32, v: f32, side: f32) -> [f32; TEXEL] {
    let from = [u - 0.5, v - 0.72];
    let angle = from[0].atan2(-from[1]).abs();
    let mut reach = mix(0.68, 0.27, (angle / std::f32::consts::PI).powf(0.62));
    if angle > 2.5 {
        reach *= 1.0 - (angle - 2.5) * 1.1;
    }
    let long = from[0].hypot(from[1]);
    let away = long / reach.max(1e-3);
    // Cuts between the ribs, deeper towards the rim.
    let cut = mix(0.62, 1.0, (angle * 4.6 + 0.35).sin().abs().powf(0.35));
    let cover = ((cut - away) * reach * side + 0.5).clamp(0.0, 1.0);
    let rib = smoothstep(0.93, 1.0, (angle * 4.6 + 0.35).cos().abs()) * (1.0 - away).max(0.0);
    let vein = (long * 160.0 - angle * 9.0).sin() * 0.02;
    let light = (0.74 + 0.12 * away) * if from[0] > 0.0 { 1.0 } else { 0.86 };
    let stem = from[0].abs() < 0.012 && from[1] > 0.0;
    if stem {
        return [0.8, 0.5, 0.5, 1.0];
    }
    [light + 0.22 * rib + vein, 0.5, 0.5, cover]
}

/// The picture of a leaf, `side` texels a side, followed by its halves down to
/// one texel. `side` is a power of two.
pub fn cutout(leaf: Leaf, side: usize) -> Vec<u8> {
    let mut canvas = vec![[0.0_f32; TEXEL]; side * side];
    let place = |i: usize| (i as f32 + 0.5) / side as f32;
    if leaf == Leaf::Broad {
        for (k, texel) in canvas.iter_mut().enumerate() {
            let (i, j) = (k % side, k / side);
            if (1..side - 1).contains(&i) && (1..side - 1).contains(&j) {
                *texel = broad(place(i), place(j), side as f32);
            }
        }
    }
    for blade in leaf.blades() {
        // What is under it falls into its shadow.
        const SHADOW: f32 = 0.009;
        let [us, vs] = blade.reach(side, SHADOW);
        for j in vs {
            for i in us.clone() {
                let (u, v) = (place(i), place(j));
                let texel = &mut canvas[j * side + i];
                let (dark, _) = blade.at(u - SHADOW * 0.7, v - SHADOW, side as f32);
                texel[0] *= 1.0 - 0.34 * dark;
                let (cover, light) = blade.at(u, v, side as f32);
                if cover > 0.0 {
                    let whole = cover + texel[3] * (1.0 - cover);
                    let own = [light, blade.luck[0], blade.luck[1]];
                    for (old, new) in texel.iter_mut().zip(own) {
                        *old = mix(*old, new, cover / whole);
                    }
                    texel[3] = whole;
                }
            }
        }
    }
    shrink(canvas, side)
}

/// Every size of a picture. Each smaller texel is the average of the leaves in
/// it, and shows if as much leaf shows as in the largest copy.
fn shrink(canvas: Vec<[f32; TEXEL]>, side: usize) -> Vec<u8> {
    let shown = |of: &[[f32; TEXEL]], grow: f32| {
        of.iter().filter(|t| t[3] * grow >= CUT).count() as f32 / of.len() as f32
    };
    let target = shown(&canvas, 1.0);
    let mut sizes = vec![canvas];
    let mut wide = side;
    while wide > 1 {
        let half = wide / 2;
        let above = &sizes[sizes.len() - 1];
        let next = (0..half * half)
            .map(|k| {
                let corner = (k / half) * 2 * wide + (k % half) * 2;
                let four = [0, 1, wide, wide + 1].map(|next| above[corner + next]);
                let cover: f32 = four.iter().map(|t| t[3]).sum();
                let mut out = [0.0; TEXEL];
                for t in four {
                    // Without any leaf the average of the four still counts.
                    let share = if cover > 0.0 { t[3] / cover } else { 0.25 };
                    for channel in 0..3 {
                        out[channel] += t[channel] * share;
                    }
                }
                out[3] = cover * 0.25;
                out
            })
            .collect();
        sizes.push(next);
        wide = half;
    }
    // Between the leaves goes the colour of the nearest ones, or their edges would
    // turn dark: each size asks the next smaller one, from the smallest up.
    for level in (0..sizes.len() - 1).rev() {
        let (large, small) = sizes.split_at_mut(level + 1);
        let (large, small) = (&mut large[level], &small[0]);
        let wide = side >> level;
        for (k, texel) in large.iter_mut().enumerate() {
            if texel[3] <= 0.0 {
                let near = small[(k / wide / 2) * (wide / 2) + k % wide / 2];
                texel[..3].copy_from_slice(&near[..3]);
            }
        }
    }
    let mut out = Vec::with_capacity(side * side * TEXEL * 4 / 3 + TEXEL);
    let mut grow = 1.0;
    for (level, texels) in sizes.iter().enumerate() {
        // A handful of texels says little: the last sizes keep what the others found.
        if level > 0 && texels.len() >= 256 {
            let (mut low, mut high) = (0.25, 8.0);
            for _ in 0..12 {
                grow = (low + high) * 0.5;
                if shown(texels, grow) < target {
                    low = grow;
                } else {
                    high = grow;
                }
            }
        }
        for t in texels {
            out.extend([byte(t[0]), byte(t[1]), byte(t[2]), byte(t[3] * grow)]);
        }
    }
    out
}

/// Every picture, in the order of [`Leaf::ALL`], drawn on all the cores.
pub fn cutouts(side: usize) -> Vec<Vec<u8>> {
    on_all_cores(&Leaf::ALL, |leaf| cutout(leaf, side))
}

#[cfg(test)]
mod tests {
    use super::*;

    const SIDE: usize = 256;

    fn shown(texels: &[u8]) -> f32 {
        let whole = texels.as_chunks::<TEXEL>().0;
        let least = byte(CUT);
        whole.iter().filter(|t| t[3] >= least).count() as f32 / whole.len() as f32
    }

    #[test]
    fn every_picture_has_all_its_sizes() {
        let made = cutouts(SIDE);
        let texels: usize = (0..=8).map(|n| (1_usize << n).pow(2)).sum();
        for (one, leaf) in made.iter().zip(Leaf::ALL) {
            assert_eq!(one.len(), texels * TEXEL);
            assert_eq!(*one, cutout(leaf, SIDE), "{leaf:?}");
        }
    }

    #[test]
    fn a_tree_far_away_keeps_its_leaves() {
        for leaf in Leaf::ALL {
            let made = cutout(leaf, SIDE);
            let near = shown(&made[..SIDE * SIDE * TEXEL]);
            assert!((0.25..0.75).contains(&near), "{leaf:?} {near}");
            let mut start = 0;
            let mut side = SIDE;
            while side >= 16 {
                let end = start + side * side * TEXEL;
                let here = shown(&made[start..end]);
                assert!((here - near).abs() < 0.03, "{leaf:?} {side} {here} {near}");
                start = end;
                side /= 2;
            }
        }
    }

    /// Or the leaf of the next card would show at its rim.
    #[test]
    fn nothing_touches_the_rim_but_the_stem() {
        for leaf in Leaf::ALL {
            let made = cutout(leaf, SIDE);
            let cover = |i: usize, j: usize| made[(j * SIDE + i) * TEXEL + 3];
            for k in 0..SIDE {
                assert_eq!(cover(0, k), 0, "{leaf:?} left {k}");
                assert_eq!(cover(SIDE - 1, k), 0, "{leaf:?} right {k}");
                assert_eq!(cover(k, 0), 0, "{leaf:?} top {k}");
            }
        }
    }

    #[test]
    fn the_shader_cuts_at_the_same_place() {
        let shader = include_str!("../../../godot/world/leaves.gdshader");
        assert!(shader.contains(&format!("ALPHA_SCISSOR_THRESHOLD = {CUT:?};")));
        let names = include_str!("../../../godot/world/foliage.gd");
        let order = Leaf::ALL.map(|leaf| format!("{leaf:?}").to_uppercase());
        assert!(names.contains(&format!("enum Cell {{ {} }}", order.join(", "))));
    }
}
