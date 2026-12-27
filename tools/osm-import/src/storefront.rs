//! What makes one shop different from the next, over the front that the shader
//! paints: boxes with light inside, blades, awnings of many kinds and what each
//! trade puts out by its door. Only near the camera and never solid. The goods go
//! in when the shop closes, by the hours of `shops.toml`: see `Trim::Goods` in
//! `game/godot/world/trim.gdshader`.

use dc_world::Surface;

use crate::buildings::{Body, Front, Side};
use crate::dressing::{self, BACK, BOTTOM, ENDS, FRONT, Letters, Place, Shelf, TOP, Trim, paint};
use crate::geo::{P2, add, dist, dot, draw, lerp, mul, right, sub, unit};
use crate::mesh::{BlockBuilder, Vertex, quad};
use crate::streets::Network;
use crate::style::Style;
use crate::trades::Sells;
use crate::walks;

/// Seeds for the draws of one front.
const BOX: u64 = 900;
const BLADE: u64 = 910;
const AWNING: u64 = 920;
const GOODS: u64 = 930;
/// Where the shader paints the name, over the pavement and from the ends.
const SIGN_M: [f64; 2] = [2.92, 3.72];
const SIGN_IN_M: f64 = 0.12;
/// How far goods come out of the wall.
const REACH_M: f64 = 0.52;

/// What stands by a door: `r` of `Trim::Goods`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
enum Good {
    /// Fruit in open crates.
    Fruit = 0,
    Shirts = 1,
    Steel = 2,
    /// Buckets, basins and brooms.
    Plastic = 3,
    Tyre = 4,
    /// A board with the dish of the day.
    Easel = 5,
    Freezer = 6,
    Lantern = 7,
    Boxes = 8,
    Speaker = 9,
    /// Balls and dolls, in bags that hang.
    Toys = 10,
    /// Rolls of cloth.
    Rolls = 11,
    Plants = 12,
    /// Bags of cement, of feed or of coal.
    Sacks = 13,
}

/// One front and where it is.
struct Door<'a> {
    front: &'a Front,
    side: &'a Side,
    /// From its first end to its last.
    along: P2,
    from: P2,
    width: f64,
    seed: u64,
    /// Of its name.
    cell: u8,
}

impl Door<'_> {
    fn luck(&self, n: u64) -> f64 {
        draw(self.seed, n)
    }

    /// `s` metres from its first end and `out` from the wall.
    fn at(&self, s: f64, out: f64) -> P2 {
        add(
            add(self.from, mul(self.along, s)),
            mul(self.side.outward, out),
        )
    }

    fn good(&self, what: Good, detail: u8) -> [u8; 4] {
        [what as u8, Trim::Goods as u8, self.cell, detail]
    }

    /// A box between two distances along the front, from the wall and up.
    fn block(
        &self,
        s: [f64; 2],
        out: [f64; 2],
        y: [f64; 2],
        color: [u8; 4],
        block: &mut BlockBuilder,
    ) {
        let sill = self.front.sill;
        Shelf {
            a: self.at(s[0], 0.0),
            b: self.at(s[1], 0.0),
            outward: self.side.outward,
            out,
            y: [sill + y[0], sill + y[1]],
            v0: sill,
        }
        .emit(block, Surface::Trim, FRONT | ENDS | TOP, color);
    }

    /// A face with corners given as metres along, out and up, seen from both
    /// sides if it is cloth.
    fn face(&self, corners: [[f64; 3]; 4], color: [u8; 4], both: bool, block: &mut BlockBuilder) {
        let place = |c: [f64; 3]| {
            let p = self.at(c[0], c[1]);
            [p[0], self.front.sill + c[2], p[1]]
        };
        let at = corners.map(place);
        let n = crate::mesh::face_normal([at[0], at[1], at[2]]);
        let l = n.iter().map(|c| c * c).sum::<f64>().sqrt().max(1e-9);
        let n = n.map(|c| c / l);
        let down = dist(
            [corners[0][1], corners[0][2]],
            [corners[3][1], corners[3][2]],
        );
        let uv = [
            [corners[0][0], 0.0],
            [corners[1][0], 0.0],
            [corners[2][0], down],
            [corners[3][0], down],
        ];
        for k in if both { &[1.0, -1.0][..] } else { &[1.0][..] } {
            let v: [Vertex; 4] = std::array::from_fn(|i| Vertex {
                at: at[i],
                normal: n.map(|c| c * k),
                uv: uv[i],
                color,
            });
            for t in quad(v) {
                block.draw(Surface::Trim, t);
            }
        }
    }

    /// Something round: `sides` faces between two heights.
    fn round(
        &self,
        at: [f64; 2],
        radius: [f64; 2],
        y: [f64; 2],
        color: [u8; 4],
        block: &mut BlockBuilder,
    ) {
        const SIDES: usize = 7;
        let middle = self.at(at[0], at[1]);
        let corner = |k: usize, j: usize| {
            let turn = k as f64 * std::f64::consts::TAU / SIDES as f64;
            let (s, c) = turn.sin_cos();
            Vertex {
                at: [
                    middle[0] + c * radius[j],
                    self.front.sill + y[j],
                    middle[1] + s * radius[j],
                ],
                normal: [c, 0.1, s],
                uv: [k as f64 * radius[0] * 0.9, y[j]],
                color,
            }
        };
        for k in 0..SIDES {
            let wall = [
                corner(k, 0),
                corner(k + 1, 0),
                corner(k + 1, 1),
                corner(k, 1),
            ];
            for t in quad(wall) {
                block.draw(Surface::Trim, t);
            }
            let top = [corner(k, 1), corner(k + 1, 1)];
            let middle = Vertex {
                at: [middle[0], self.front.sill + y[1], middle[1]],
                ..top[0]
            };
            let lid = [top[0], top[1], middle].map(|v| Vertex {
                normal: [0.0, 1.0, 0.0],
                ..v
            });
            block.draw(Surface::Trim, lid);
        }
    }
}

pub fn dress(place: &Place, block: &mut BlockBuilder) {
    for (side, fronts) in place.sides.iter().zip(place.fronts) {
        let along = unit(sub(side.q, side.p));
        for (k, front) in fronts.iter().enumerate() {
            let Sells::Name(cell) = front.sells else {
                continue;
            };
            if !front.open || front.night {
                continue;
            }
            let door = Door {
                front,
                side,
                along,
                from: lerp(side.p, side.q, front.share[0]),
                width: front.width(side),
                seed: place.body.seed ^ (k as u64 + 1) << 40,
                cell,
            };
            sign(place, &door, block);
            goods(place, &door, block);
        }
    }
}

/// A box over the painted name, or a blade that is read from down the street.
fn sign(place: &Place, door: &Door, block: &mut BlockBuilder) {
    let sill = door.front.sill;
    let steel = paint(0, Trim::Metal, 0, place.body.kind);
    if door.luck(BOX) < 0.36 && door.front.lintel > sill + SIGN_M[1] + 0.05 {
        let out = 0.14 + 0.14 * door.luck(BOX + 1);
        let s = [SIGN_IN_M, door.width - SIGN_IN_M];
        let y = SIGN_M.map(|y| sill + y);
        let shelf = Shelf {
            a: door.at(s[0], 0.0),
            b: door.at(s[1], 0.0),
            outward: door.side.outward,
            out: [0.0, out],
            y,
            v0: sill,
        };
        shelf.emit(block, Surface::Trim, ENDS | TOP | BOTTOM, steel);
        let letters = match (door.luck(BOX + 2) * 3.0) as u32 {
            0 => Letters::Tubes,
            1 => Letters::Slanted,
            _ => Letters::Box,
        };
        let ends = s.map(|s| door.at(s, out));
        dressing::name_on(block, ends, door.side.outward, y, door.front.sells, letters);
    }
    // Over the ground floor, where no window of a shop is.
    let low = sill + 4.2;
    let tall = (place.body.top - low - 0.2).min(3.0);
    let s = door.width - 0.25;
    let tip = door.at(s, 0.75);
    if door.luck(BLADE) < 0.2
        && tall > 1.8
        && !place.houses.blocked(tip, 0.1)
        && !place.net.on_carriageway(tip, 0.25, false)
    {
        let wide = tall / 8.0;
        let y = [low, low + tall];
        let near = 0.42;
        Shelf {
            a: door.at(s - 0.07, 0.0),
            b: door.at(s + 0.07, 0.0),
            outward: door.side.outward,
            out: [near - 0.03, near + wide + 0.03],
            y: [y[0] - 0.03, y[1] + 0.03],
            v0: low,
        }
        .emit(block, Surface::Trim, FRONT | BACK | TOP | BOTTOM, steel);
        let color = [0, Trim::Fascia as u8, door.cell, Letters::Box as u8];
        for k in [1.0, -1.0] {
            let face = mul(door.along, 0.072 * k);
            let ends = [near, near + wide].map(|o| add(door.at(s, o), face));
            let ends = if dot(right(sub(ends[1], ends[0])), face) > 0.0 {
                ends
            } else {
                [ends[1], ends[0]]
            };
            dressing::upright(block, ends, y, color, |s, t| [t, 1.0 - s]);
        }
    }
}

/// Ways to keep the sun off a door.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Awning {
    Cloth,
    /// Cloth over hoops.
    Hooped,
    /// Corrugated sheet that lets some light through.
    Sheet,
}

/// The one of front `k`, if it has any.
pub fn awning_of(body: &Body, k: usize) -> Option<Awning> {
    let luck = |n: u64| draw(body.seed, AWNING + n + 100 * (k as u64 + 1));
    (luck(0) < 0.42).then(|| match luck(1) {
        x if x < 0.45 => Awning::Cloth,
        x if x < 0.72 => Awning::Hooped,
        _ => Awning::Sheet,
    })
}

/// The other two kinds of awning, between two points of the wall.
pub fn awning(
    kind: Awning,
    front: &Front,
    [a, b]: [P2; 2],
    outward: P2,
    depth: f64,
    (style, k): (Style, usize),
    block: &mut BlockBuilder,
) {
    let d = unit(sub(b, a));
    let (a, b) = (add(a, mul(d, 0.10)), sub(b, mul(d, 0.10)));
    let length = dist(a, b);
    let corner = |s: f64, o: f64, y: f64, v: f64, n: [f64; 2], color: [u8; 4]| {
        let p = add(add(a, mul(d, s)), mul(outward, o));
        Vertex {
            at: [p[0], front.sill + y, p[1]],
            normal: [outward[0] * n[0], n[1], outward[1] * n[0]],
            uv: [s, v],
            color,
        }
    };
    if kind == Awning::Sheet {
        let color = paint(style.seed, Trim::Sheeting, k as u8, style.kind);
        let (high, low) = (2.88, 2.66);
        let up = [(high - low) / depth, 1.0];
        for turn in [1.0, -1.0] {
            let n = up.map(|c| c * turn);
            let v = [
                corner(0.0, 0.0, high, 0.0, n, color),
                corner(length, 0.0, high, 0.0, n, color),
                corner(length, depth, low, depth, n, color),
                corner(0.0, depth, low, depth, n, color),
            ];
            for t in quad(v) {
                block.draw(Surface::Trim, t);
            }
        }
        // The iron it rests on.
        Shelf {
            a,
            b,
            outward,
            out: [depth - 0.04, depth],
            y: [front.sill + low - 0.09, front.sill + low - 0.01],
            v0: front.sill,
        }
        .emit(
            block,
            Surface::Trim,
            FRONT | BACK,
            paint(0, Trim::Metal, 0, style.kind),
        );
        return;
    }
    // A quarter of a circle, and what closes its ends.
    const HOOPS: usize = 4;
    let color = paint(style.seed, Trim::Awning, k as u8, style.kind);
    let (low, tall) = (2.30, 0.62);
    let rib = |j: usize| {
        let turn = j as f64 / HOOPS as f64 * std::f64::consts::FRAC_PI_2;
        let (s, c) = turn.sin_cos();
        (depth * c, low + tall * s, [c, s])
    };
    for j in 0..HOOPS {
        let ((o0, y0, n0), (o1, y1, n1)) = (rib(j), rib(j + 1));
        let run = |j: usize| j as f64 * 0.3;
        let v = [
            corner(0.0, o0, y0, run(j), n0, color),
            corner(length, o0, y0, run(j), n0, color),
            corner(length, o1, y1, run(j + 1), n1, color),
            corner(0.0, o1, y1, run(j + 1), n1, color),
        ];
        for t in quad(v) {
            block.draw(Surface::Trim, t);
        }
        for (s, k) in [(0.0, -1.0), (length, 1.0)] {
            let end = [corner(s, 0.0, low, 0.0, n0, color)]
                .into_iter()
                .chain([(o0, y0), (o1, y1)].map(|(o, y)| corner(s, o, y, o, n0, color)));
            let mut end: Vec<Vertex> = end.collect();
            for v in &mut end {
                v.normal = [d[0] * k, 0.0, d[1] * k];
            }
            block.draw(Surface::Trim, [end[0], end[1], end[2]]);
        }
    }
    let hem = [
        corner(0.0, depth, low - 0.16, -0.16, [1.0, 0.0], color),
        corner(length, depth, low - 0.16, -0.16, [1.0, 0.0], color),
        corner(length, depth, low, 0.0, [1.0, 0.0], color),
        corner(0.0, depth, low, 0.0, [1.0, 0.0], color),
    ];
    for t in quad(hem) {
        block.draw(Surface::Trim, t);
    }
}

/// Metres from the wall to the kerb, if a street with a sidewalk is right there.
fn pavement(net: &Network, door: &Door) -> Option<f64> {
    let middle = door.at(door.width / 2.0, 0.0);
    let ahead = add(middle, mul(door.side.outward, 1.0));
    let near = net.near(ahead, 12.0).into_iter().filter_map(|i| {
        let e = &net.edges[i];
        let (s, d) = e.nearest(middle);
        (!e.bridge).then(|| d - e.at(s).2)
    });
    near.min_by(f64::total_cmp).filter(|w| *w > REACH_M)
}

/// What stands on the two sides of the door, so that nobody who walks by has to
/// step aside.
fn goods(place: &Place, door: &Door, block: &mut BlockBuilder) {
    let Some(trade) = place.houses.shops.trade_of(door.cell) else {
        return;
    };
    let free = pavement(place.net, door).is_some_and(|wide| walks::leaves_lanes(wide, REACH_M));
    if !free || door.width < 3.0 {
        return;
    }
    // The middle is left to who comes in.
    let room = ((door.width - 1.3) / 2.0).min(1.7);
    let both = [
        [0.2, 0.2 + room - 0.25],
        [door.width - room + 0.05, door.width - 0.2],
    ];
    for (n, s) in both.into_iter().enumerate() {
        let n = GOODS + 10 * n as u64;
        let luck = door.luck(n);
        let of = |list: &[Good], share: f64| {
            (luck < share).then(|| list[(door.luck(n + 1) * list.len() as f64) as usize])
        };
        let good = match trade.id.as_str() {
            "hortifruti" => of(&[Good::Fruit], 0.95),
            "mercadinho" => of(&[Good::Fruit, Good::Freezer, Good::Sacks, Good::Boxes], 0.7),
            "roupas" => of(&[Good::Shirts], 0.85),
            "material" => of(&[Good::Plastic, Good::Sacks, Good::Boxes], 0.85),
            "oficina" => of(&[Good::Tyre], 0.8),
            "som" => of(&[Good::Speaker], 0.8),
            "padaria" | "lanchonete" => of(&[Good::Easel, Good::Freezer], 0.6),
            "quilo" | "pizzaria" | "churrascaria" => of(&[Good::Easel, Good::Plants], 0.6),
            "oriental" => of(&[Good::Lantern, Good::Lantern, Good::Fruit], 0.85),
            "pet" => of(&[Good::Sacks, Good::Toys], 0.75),
            "papelaria" => of(&[Good::Toys, Good::Boxes], 0.7),
            "vitrine" => of(&[Good::Toys, Good::Rolls, Good::Plastic, Good::Plants], 0.7),
            "celular" => of(&[Good::Boxes, Good::Easel], 0.4),
            "arte" | "salao" | "manicure" => of(&[Good::Plants, Good::Easel], 0.4),
            "loterica" | "farmacia" | "lavanderia" => of(&[Good::Easel], 0.3),
            _ => None,
        };
        if let Some(good) = good {
            put(door, good, s, (door.luck(n + 2) * 256.0) as u8, block);
        }
    }
}

/// One lot of goods between two distances along the front.
fn put(door: &Door, good: Good, [s0, s1]: [f64; 2], dice: u8, block: &mut BlockBuilder) {
    let color = door.good(good, dice);
    let steel = door.good(Good::Steel, 0);
    let middle = (s0 + s1) / 2.0;
    match good {
        Good::Fruit => {
            // Two steps of crates, leaning to who passes.
            door.block([s0, s1], [0.04, REACH_M], [0.0, 0.42], steel, block);
            for (out, y) in [([0.26, REACH_M], 0.42), ([0.04, 0.27], 0.72)] {
                door.face(
                    [
                        [s0, out[1], y],
                        [s1, out[1], y],
                        [s1, out[0], y + 0.16],
                        [s0, out[0], y + 0.16],
                    ],
                    color,
                    false,
                    block,
                );
            }
            door.block([s0, s1], [0.04, 0.28], [0.42, 0.72], steel, block);
        }
        Good::Shirts => {
            for s in [s0 + 0.03, s1 - 0.03] {
                door.block(
                    [s - 0.02, s + 0.02],
                    [0.28, 0.32],
                    [0.0, 1.55],
                    steel,
                    block,
                );
            }
            door.block([s0, s1], [0.285, 0.315], [1.52, 1.55], steel, block);
            for (out, lean) in [(0.40, 0.10), (0.20, -0.08)] {
                door.face(
                    [
                        [s0 + 0.08, out, 0.62],
                        [s1 - 0.08, out, 0.62],
                        [s1 - 0.08, out - lean, 1.50],
                        [s0 + 0.08, out - lean, 1.50],
                    ],
                    color,
                    true,
                    block,
                );
            }
        }
        Good::Plastic => {
            for (n, s) in [s0 + 0.2, middle + 0.05, s1 - 0.2].into_iter().enumerate() {
                let tall = [0.95, 0.55, 0.75][(n + usize::from(dice)) % 3];
                let color = door.good(good, dice.wrapping_add(37 * n as u8));
                door.round([s, 0.27], [0.15, 0.21], [0.0, tall], color, block);
            }
        }
        Good::Tyre => {
            for (n, s) in [s0 + 0.32, s1 - 0.32].into_iter().enumerate() {
                let tall = 0.2 * (3 + (usize::from(dice) + n) % 3) as f64;
                door.round([s, 0.32], [0.30, 0.30], [0.0, tall], color, block);
            }
        }
        Good::Easel => {
            let s = if dice.is_multiple_of(2) {
                s0 + 0.32
            } else {
                s1 - 0.32
            };
            for (foot, top) in [(0.50, 0.32), (0.10, 0.28)] {
                door.face(
                    [
                        [s - 0.3, foot, 0.02],
                        [s + 0.3, foot, 0.02],
                        [s + 0.3, top, 1.02],
                        [s - 0.3, top, 1.02],
                    ],
                    color,
                    true,
                    block,
                );
            }
        }
        Good::Freezer => {
            let wide = (s1 - s0).min(1.15);
            door.block(
                [middle - wide / 2.0, middle + wide / 2.0],
                [0.04, REACH_M],
                [0.0, 0.88],
                color,
                block,
            );
        }
        Good::Lantern => {
            let many = (door.width / 0.9).floor().clamp(2.0, 6.0);
            // Only once: they hang along the whole front.
            if s0 > 1.0 {
                return;
            }
            for n in 0..many as u32 {
                let s = (f64::from(n) + 0.5) * door.width / many;
                door.round([s, 0.42], [0.13, 0.19], [2.42, 2.58], color, block);
                door.round([s, 0.42], [0.19, 0.12], [2.58, 2.78], color, block);
            }
        }
        Good::Boxes => {
            let wide = (s1 - s0).min(1.2);
            let from = middle - wide / 2.0;
            door.block(
                [from, from + wide * 0.55],
                [0.05, 0.45],
                [0.0, 0.42],
                color,
                block,
            );
            let color = door.good(good, dice ^ 0x55);
            door.block(
                [from + wide * 0.58, from + wide],
                [0.05, 0.48],
                [0.0, 0.62],
                color,
                block,
            );
            door.block(
                [from + 0.08, from + wide * 0.45],
                [0.05, 0.38],
                [0.42, 0.76],
                color,
                block,
            );
        }
        Good::Speaker => {
            let wide = (s1 - s0).min(0.62);
            door.block(
                [middle - wide / 2.0, middle + wide / 2.0],
                [0.05, 0.45],
                [0.0, 1.35],
                color,
                block,
            );
        }
        Good::Toys => {
            // Hang from a bar under the sign.
            door.block([s0, s1], [0.36, 0.38], [2.34, 2.36], steel, block);
            door.face(
                [
                    [s0, 0.37, 1.55],
                    [s1, 0.37, 1.55],
                    [s1, 0.37, 2.34],
                    [s0, 0.37, 2.34],
                ],
                color,
                true,
                block,
            );
        }
        Good::Rolls => {
            for n in 0..4_u8 {
                let s = s0 + 0.14 + f64::from(n) * 0.24;
                if s < s1 {
                    let color = door.good(good, dice.wrapping_add(53 * n));
                    let tall = 1.05 + 0.1 * f64::from((n + dice) % 4);
                    door.round([s, 0.24], [0.10, 0.10], [0.0, tall], color, block);
                }
            }
        }
        Good::Plants => {
            for s in [s0 + 0.22, s1 - 0.22] {
                let pot = door.good(Good::Plastic, 3);
                door.round([s, 0.28], [0.15, 0.20], [0.0, 0.38], pot, block);
                door.round([s, 0.28], [0.24, 0.10], [0.38, 1.05], color, block);
            }
        }
        Good::Sacks => {
            let wide = (s1 - s0).min(1.1);
            let from = middle - wide / 2.0;
            door.block([from, from + wide], [0.05, 0.48], [0.0, 0.34], color, block);
            door.block(
                [from + 0.1, from + wide - 0.16],
                [0.07, 0.45],
                [0.34, 0.66],
                color,
                block,
            );
        }
        Good::Steel => {}
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn goods_stay_clear_of_the_lines_people_walk_on() {
        // The first line is 2.05 m from the kerb and shoulders take 0.34 m.
        assert!(!walks::leaves_lanes(2.4, REACH_M));
        assert!(!walks::leaves_lanes(2.8, REACH_M));
        assert!(walks::leaves_lanes(3.2, REACH_M));
        // The second one, at 3.2 m, would go right through them.
        assert!(!walks::leaves_lanes(3.8, REACH_M));
        assert!(walks::leaves_lanes(4.5, REACH_M));
    }
}
