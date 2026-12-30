//! What sticks out of the walls and roofs: balconies, ledges, canopies,
//! awnings, air conditioners, lift houses and water tanks. Drawn only near the
//! camera and never solid.

use dc_world::Surface;

use crate::buildings::{Body, Buildings, Front, GROUND_FLOOR_M, Kind, Side};
use crate::geo::{P2, add, dist, dot, draw, inside, lerp, mul, right, sub, unit};
use crate::mesh::{BlockBuilder, Vertex, quad};
use crate::poly;
use crate::storefront;
use crate::streets::Network;
use crate::style::{Guard, Style};
use crate::trades::Sells;
use crate::typology_dress;

/// `g` channel of `Surface::Trim`: what it is made of.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum Trim {
    /// The plaster of the building it belongs to.
    Wall = 0,
    /// The lighter tone of its mouldings.
    Moulding = 1,
    Concrete = 2,
    Glass = 3,
    Conditioner = 4,
    Tank = 5,
    Awning = 6,
    /// A slab over the sidewalk, with lamps under it.
    Canopy = 7,
    Plaster = 8,
    Blocks = 9,
    Brick = 10,
    Stone = 11,
    Slats = 12,
    Sheet = 13,
    Wood = 14,
    Metal = 15,
    Hoarding = 16,
    Hedge = 17,
    /// A band of dark glass.
    Window = 18,
    /// Steep roofs of slate, domes of copper and curved tiles of clay.
    Slate = 19,
    Copper = 20,
    Clay = 21,
    /// A name of shop_signs.gd over the whole face, UV from 0 to 1. The kind of
    /// building gives way to the colours of the board.
    Sign = 22,
    /// The hour of the game in lamps, UV from 0 to 1.
    Clock = 23,
    Lamp = 24,
    /// A flight of stairs going down, seen through the pavement. UV is metres
    /// across and in.
    Stairs = 25,
    /// The sheet of a newsstand: 0 plain, 1 pasted over, 2 the words below its
    /// roof (UV from 0 to 1), 3 the inside, 4 its ceiling.
    Kiosk = 26,
    /// What it sells: 0 covers side by side, 1 newspapers in piles, 3 stickers on
    /// the counter, 4 a front page (UV from 0 to 1). With 2 in the low three bits, a thing that hangs, and its
    /// colour above them.
    Rack = 27,
    /// 0 the lit door, 1 the steel round it.
    Fridge = 28,
    /// Rolls up by day. UV is metres along it and below its top.
    Shutter = 29,
    /// UV from -1 to 1 over it: 0 the round window of the cathedral, 1 a door under
    /// a pointed arch, 2 the flag of the state.
    Rose = 30,
    /// The striped pole of a barber. UV goes once round it, from 0 to 1, and up
    /// in metres.
    Pole = 33,
    /// A square with the symbol of a brand (`Shops::brands`), or the cross of a
    /// pharmacy, `CROSS`. UV from 0 to 1.
    Emblem = 34,
    /// The advert of a brand, four times as wide as tall. UV in metres from its
    /// lower left corner; the kind of building gives way to its width, of 16 m.
    Advert = 35,
    /// Tesserae of two centimetres: 0 white, 1 grey, 2 dark, 3 the bare render of
    /// where they never were.
    Mosaic = 36,
    /// What is between the stones of a church window, by its number in
    /// `landmarks/cathedral.rs`.
    Tracery = 37,
    /// Blocks of cut stone. 1 is where people walk.
    Ashlar = 38,
    /// Plain colours of the landmarks of the avenue: 0 still water, 1 graphite.
    Paint = 60,
    /// `detail` of these is in landmarks/masonry.rs.
    Masonry = 61,
    Joinery = 62,
    Ornament = 63,
    /// The monuments and pavilions of the Parque Ibirapuera: a `Finish` of
    /// `landmarks/park.rs`.
    Park = 39,
    /// The mast of the cable-stayed bridge, by the numbers of `stayed.rs`. UV is
    /// metres from the middle of a face and above the foot of the mast.
    Stayed = 44,
    /// Railways: 0 the bed, with its sleepers, 1 the rails, 2 galvanised steel. UV is
    /// metres from the middle of the track and along it.
    Rail = 45,
    /// The green boards over the avenues: the number of the words in road_boards.gd,
    /// or 253 the steel, 254 the arrow, 255 the board. UV is 0 to 1 on the words.
    Board = 46,
    // From here on, what is under ordinary buildings: see `typology_dress.rs`.
    /// Where helicopters land, UV from -1 to 1.
    Helipad = 70,
    /// The name of a shop over a whole face eight times as wide as tall, UV from
    /// 0 to 1, in its own colours. The kind of building gives way to the way the
    /// letters are made, `Letters`.
    Fascia = 71,
    /// The metal faces of old shops, by a number that chooses their pattern.
    Cladding = 72,
    /// Corrugated plastic over a door.
    Sheeting = 73,
    /// What a shop puts out by its door, hidden while it is closed. The seed gives
    /// way to what it is (`storefront::Good`), the number to the name of the shop,
    /// which knows the hours, and the kind of building to its colours.
    Goods = 74,
    // From here on, the railways: see `tracks.rs`.
    /// Between the rails. UV is metres from the middle of the track and along it;
    /// 1 on a slab of concrete, plus 2 for the metro.
    Track = 80,
    /// 0 a rail, 1 the cover of the one with the power, 2 the steel of a gantry.
    Steelwork = 81,
    /// Crushed stone, UV in metres of the map.
    Ballast = 82,
    /// A wall painted by an artist: which picture, 24 m of it.
    Mural = 83,
    /// The blind wall of a building painted from side to side: which picture, how
    /// tall in 1/4 m in the seed and how wide in 1/8 m in the kind.
    Gable = 84,
    /// The slabs on the banks of the Tietê. UV is metres along the canal and away
    /// from the water.
    Lining = 85,
    /// A painting on a wall by the pavement: which picture plus 16 times its luck, how
    /// tall in 1/16 m in the seed and how wide in 1/16 m in the kind.
    StreetArt = 96,
    /// The crowns of a closed wood, one surface: see `canopy.rs`. UV is how far a
    /// corner stands out of the others, 0 to 1, and metres over the ground; 1 is
    /// the side of the wood.
    Forest = 120,
}

/// How `Trim::Fascia` shows a name.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum Letters {
    /// A box with light inside.
    Box = 0,
    /// Letters that stand on the wall behind and shine by themselves.
    Loose = 1,
    /// Tubes of light on a black board.
    Tubes = 2,
    /// Painted sheet, with its ends in the other colour.
    Slanted = 3,
}

/// `Trim::Emblem` of a pharmacy without a brand.
pub const CROSS: u8 = 255;

/// Colour channels of a trim: seed, material, one number of its own and the
/// kind of building it hangs on.
pub fn paint(seed: u8, trim: Trim, detail: u8, kind: Kind) -> [u8; 4] {
    [seed, trim as u8, detail, kind as u8]
}

/// Something with straight edges that leans on a wall: from `a` to `b` along
/// it, `out` metres away from it and between two heights.
#[derive(Debug, Clone, Copy)]
pub struct Shelf {
    pub a: P2,
    pub b: P2,
    pub outward: P2,
    pub out: [f64; 2],
    pub y: [f64; 2],
    /// Height that counts as v = 0.
    pub v0: f64,
}

/// Which faces of a shelf are drawn.
pub const FRONT: u8 = 1;
pub const ENDS: u8 = 2;
pub const TOP: u8 = 4;
pub const BOTTOM: u8 = 8;
pub const BACK: u8 = 16;

impl Shelf {
    pub fn emit(&self, block: &mut BlockBuilder, surface: Surface, faces: u8, color: [u8; 4]) {
        for t in self.triangles(faces, color) {
            block.draw(surface, t);
        }
    }

    pub fn triangles(&self, faces: u8, color: [u8; 4]) -> Vec<[Vertex; 3]> {
        let along = unit(sub(self.b, self.a));
        let length = dist(self.a, self.b);
        let [near, far] = self.out;
        let [low, high] = self.y;
        // `s` along, `o` out, `y` up.
        let point = |s: f64, o: f64, y: f64| {
            let p = add(add(self.a, mul(along, s)), mul(self.outward, o));
            [p[0], y, p[1]]
        };
        let mut out = Vec::new();
        let mut face = |n: [f64; 3], v: [([f64; 3], [f64; 2]); 4]| {
            out.extend(quad(v.map(|(at, uv)| Vertex {
                at,
                normal: n,
                uv,
                color,
            })));
        };
        let flat = |d: P2, k: f64| [d[0] * k, 0.0, d[1] * k];
        let (lo, hi) = (low - self.v0, high - self.v0);
        let upright = |o: f64| {
            [
                (point(0.0, o, low), [0.0, lo]),
                (point(length, o, low), [length, lo]),
                (point(length, o, high), [length, hi]),
                (point(0.0, o, high), [0.0, hi]),
            ]
        };
        if faces & FRONT != 0 {
            face(flat(self.outward, 1.0), upright(far));
        }
        if faces & BACK != 0 {
            face(flat(self.outward, -1.0), upright(near));
        }
        if faces & ENDS != 0 {
            for (s, k) in [(0.0, -1.0), (length, 1.0)] {
                face(
                    flat(along, k),
                    [
                        (point(s, near, low), [near, lo]),
                        (point(s, far, low), [far, lo]),
                        (point(s, far, high), [far, hi]),
                        (point(s, near, high), [near, hi]),
                    ],
                );
            }
        }
        for (bit, y, k) in [(TOP, high, 1.0), (BOTTOM, low, -1.0)] {
            if faces & bit != 0 {
                face(
                    [0.0, k, 0.0],
                    [
                        (point(0.0, near, y), [0.0, near]),
                        (point(length, near, y), [length, near]),
                        (point(length, far, y), [length, far]),
                        (point(0.0, far, y), [0.0, far]),
                    ],
                );
            }
        }
        out
    }
}

/// A name of shop_signs.gd, read from the first end to the second. `crop` is the
/// share of the cell that shows, for short names.
pub fn board(
    block: &mut BlockBuilder,
    [a, b]: [P2; 2],
    y: [f64; 2],
    crop: [f64; 2],
    cell: u8,
    colors: u8,
    turned: bool,
) {
    let color = [0, Trim::Sign as u8, cell, colors];
    let uv = |s: f64, t: f64| {
        if turned {
            [t, 1.0 - s]
        } else {
            [crop[0] + s * (crop[1] - crop[0]), t]
        }
    };
    upright(block, [a, b], y, color, uv);
}

/// A flat face read from `a` to `b`. `uv` takes shares of its width and height.
pub fn upright(
    block: &mut BlockBuilder,
    [a, b]: [P2; 2],
    y: [f64; 2],
    color: [u8; 4],
    uv: impl Fn(f64, f64) -> [f64; 2],
) {
    let n = right(unit(sub(b, a)));
    let v = [(a, 0.0, 0), (b, 1.0, 0), (b, 1.0, 1), (a, 0.0, 1)].map(|(p, s, j)| Vertex {
        at: [p[0], y[j], p[1]],
        normal: [n[0], 0.0, n[1]],
        uv: uv(s, j as f64),
        color,
    });
    for t in quad(v) {
        block.draw(Surface::Trim, t);
    }
}

/// The advert of a brand over a face, read from `a` to `b`, or upwards when
/// turned.
pub fn advert(block: &mut BlockBuilder, ends: [P2; 2], y: [f64; 2], brand: u8, turned: bool) {
    let across = dist(ends[0], ends[1]);
    let rise = y[1] - y[0];
    let wide = if turned { rise } else { across };
    // Whole decimetres first, so that no size falls on either side of a half.
    let share = ((wide * 10.0).round() / 160.0 * 255.0).round();
    let share = share.clamp(1.0, 255.0) as u8;
    let color = [0, Trim::Advert as u8, brand, share];
    upright(block, ends, y, color, |s, t| {
        if turned {
            [t * rise, (1.0 - s) * across]
        } else {
            [s * across, t * rise]
        }
    });
}

/// How many pictures there are for a whole wall: `GABLES` of gable_looks.gdshaderinc.
pub const GABLES: u8 = 5;

/// A picture that fills a wall, read from `ends[0]`.
pub fn gable(block: &mut BlockBuilder, ends: [P2; 2], y: [f64; 2], picture: u8) {
    let across = dist(ends[0], ends[1]);
    let rise = y[1] - y[0];
    let color = [
        (rise * 4.0).round().clamp(1.0, 255.0) as u8,
        Trim::Gable as u8,
        picture,
        (across * 8.0).round().clamp(1.0, 255.0) as u8,
    ];
    upright(block, ends, y, color, |s, t| [s * across, t * rise]);
}

/// What a shop is called over a face, seen from `outward`: its name, in the
/// middle of it and as large as it fits, or the advert of its brand.
pub fn name_on(
    block: &mut BlockBuilder,
    ends: [P2; 2],
    outward: P2,
    y: [f64; 2],
    sells: Sells,
    letters: Letters,
) {
    let [a, b] = ends;
    let [a, b] = if dot(right(sub(b, a)), outward) > 0.0 {
        [a, b]
    } else {
        [b, a]
    };
    match sells {
        Sells::Brand(brand) => {
            let grow = (y[1] - y[0]) / 2.0;
            let half = mul(unit(sub(b, a)), (y[1] - y[0]) * 4.0);
            let middle = lerp(a, b, 0.5);
            let ends = [sub(middle, half), add(middle, half)];
            advert(block, ends, [y[0] - grow, y[1] + grow], brand, false);
        }
        Sells::Name(cell) => {
            let color = [0, Trim::Fascia as u8, cell, letters as u8];
            // The letters are eight times as wide as tall: UV goes beyond 0 and 1
            // where the board does.
            let (wide, tall) = (dist(a, b), y[1] - y[0]);
            let name = (wide * 0.97).min(tall * 8.0);
            let grow = [wide / name, tall * 8.0 / name];
            upright(block, [a, b], y, color, |s, t| {
                [0.5 + (s - 0.5) * grow[0], 0.5 + (t - 0.5) * grow[1]]
            });
        }
    }
}

/// The symbol of a brand, or `CROSS`, over a square face.
pub fn emblem(block: &mut BlockBuilder, ends: [P2; 2], y: [f64; 2], which: u8, kind: Kind) {
    let color = [0, Trim::Emblem as u8, which, kind as u8];
    upright(block, ends, y, color, |s, t| [s, t]);
}

/// The two faces of a blade that stands out of a wall, each read from the left:
/// `at` is on the wall, `out` where the blade begins and ends, `half` its
/// thickness.
fn blade(at: P2, along: P2, outward: P2, out: [f64; 2], half: f64) -> [[P2; 2]; 2] {
    [1.0, -1.0].map(|k| {
        let face = mul(along, half * k);
        let ends = out.map(|o| add(at, add(mul(outward, o), face)));
        if dot(right(sub(ends[1], ends[0])), face) > 0.0 {
            ends
        } else {
            [ends[1], ends[0]]
        }
    })
}

/// Seeds for the draws of one building.
const LEDGE: u64 = 40;
const CANOPY: u64 = 41;
const ROOFTOP: u64 = 43;
const UNITS: u64 = 1000;
const NEON: u64 = 60;
const BLADE: u64 = 47;
/// The square blade of a brand: from the wall, and over the pavement.
const BLADE_OUT_M: [f64; 2] = [0.12, 0.77];
const BLADE_M: [f64; 2] = [2.5, 3.15];
/// Left at the ends of a wall for the plates with the names of the streets.
const CORNER_FREE_M: f64 = 1.5;
/// From the edge of a front to the pole, on the pillar beside the door.
const POLE_IN_M: f64 = 0.14;
/// First of the four neon colours of a sign, in trim.gdshader.
const FIRST_NEON: u8 = 4;
/// A style of bars.gdshader.
const BULBS: u8 = 6;
/// Another, and the seed that makes them white.
pub const BALUSTERS: u8 = 4;
pub const WHITE: u8 = 9;
const CANOPY_M: f64 = 1.5;
/// Above this storey nobody sees the floor of a balcony.
const UNSEEN_FLOOR: u32 = 5;
const MOST_UNITS: usize = 36;

/// A building and what is around it.
pub struct Place<'a> {
    pub houses: &'a Buildings,
    pub body: &'a Body,
    pub sides: &'a [Side],
    pub fronts: &'a [Vec<Front>],
    pub net: &'a Network,
    pub parapet: f64,
    /// No panel stands on its roof.
    pub free_roof: bool,
}

pub fn dress(place: &Place, block: &mut BlockBuilder) {
    let &Place {
        houses,
        body,
        sides,
        fronts,
        net,
        parapet,
        ..
    } = place;
    if body.floating || matches!(body.kind, Kind::Painted | Kind::Gallery) {
        return;
    }
    let style = body.style();
    if style.built.is_none() {
        ledges(body, sides, parapet, style, block);
    }
    for (side, fronts) in sides.iter().zip(fronts) {
        if side.front && body.floors > 3 {
            balconies(houses, body, side, style, block);
        }
        trade_marks(houses, body, side, fronts, net, block);
        shelter(houses, body, side, fronts, net, block);
    }
    storefront::dress(place, block);
    units(body, sides, style, block);
    match style.built {
        Some(built) => typology_dress::dress(place, built, block),
        None => rooftop(body, style, block),
    }
}

/// The cap of the parapet, and the mouldings of the buildings that have them.
fn ledges(body: &Body, sides: &[Side], parapet: f64, style: Style, block: &mut BlockBuilder) {
    if parapet <= 0.0 {
        return;
    }
    let classic = style.kind == Kind::Apartments && style.family() == 3;
    let old = style.kind == Kind::Shop && style.family() == 0;
    let plain = style.kind == Kind::Office && style.family() == 0;
    let top = body.top + parapet;
    let mut rows: Vec<(f64, f64, f64)> = Vec::new();
    if classic || old {
        rows.push((top - 0.42, top, 0.42));
        rows.push((top - 0.62, top - 0.42, 0.2));
        if classic {
            let floors = f64::from(body.floors) - 1.0;
            for level in [1.0, floors - 1.0] {
                let y = body.street + GROUND_FLOOR_M + level * style.storey();
                rows.push((y - 0.16, y + 0.1, 0.22));
            }
        }
    } else if !plain && draw(body.seed, LEDGE) < 0.8 {
        rows.push((top - 0.18, top, 0.1));
    }
    let color = paint(style.seed, Trim::Moulding, 0, style.kind);
    for side in sides {
        let d = unit(sub(side.q, side.p));
        for (low, high, out) in &rows {
            let shelf = Shelf {
                a: sub(side.p, mul(d, *out)),
                b: add(side.q, mul(d, *out)),
                outward: side.outward,
                out: [0.0, *out],
                y: [*low, *high],
                v0: body.street,
            };
            shelf.emit(block, Surface::Trim, FRONT | TOP | BOTTOM, color);
        }
    }
}

fn balconies(houses: &Buildings, body: &Body, side: &Side, style: Style, block: &mut BlockBuilder) {
    let Some(bay) = side.bay else { return };
    let depth = style.balcony_depth();
    let (first, last) = (side.u[0].min(side.u[1]), side.u[0].max(side.u[1]));
    // Neighbouring bays share one balcony, cut only where the wall bends.
    let mut spans: Vec<[f64; 2]> = Vec::new();
    let mut k = first.floor().max(0.0) as u32;
    while f64::from(k) < last {
        if style.balcony(k) {
            let (a, b) = (f64::from(k).max(first), f64::from(k + 1).min(last));
            match spans.last_mut() {
                Some(s) if (s[1] - a).abs() < 1e-6 => s[1] = b,
                _ => spans.push([a, b]),
            }
        }
        k += 1;
    }
    let at = |u: f64| lerp(side.p, side.q, (u - side.u[0]) / (side.u[1] - side.u[0]));
    let floors = u32::from(body.floors) - 1;
    for [a, b] in spans {
        if (b - a) * bay < 1.4 {
            continue;
        }
        let gap = 0.1 / bay;
        let (p, q) = (at(a + gap), at(b - gap));
        // No room for it when another building stands in front.
        let ahead = |t: f64| add(lerp(p, q, t), mul(side.outward, depth + 0.6));
        if [0.1, 0.5, 0.9]
            .iter()
            .any(|t| houses.blocked(ahead(*t), 0.2))
        {
            continue;
        }
        for level in 0..floors {
            let y = body.street + GROUND_FLOOR_M + f64::from(level) * style.storey();
            let shelf = |out: [f64; 2], low: f64, high: f64| Shelf {
                a: p,
                b: q,
                outward: side.outward,
                out,
                y: [y + low, y + high],
                v0: y,
            };
            let floor = if level < UNSEEN_FLOOR { TOP } else { 0 };
            let concrete = paint(style.seed, Trim::Concrete, 0, style.kind);
            shelf([0.0, depth], -0.14, 0.0).emit(block, Surface::Trim, BOTTOM | TOP, concrete);
            match style.guard() {
                Guard::Solid => {
                    let tone = if style.family() == 1 {
                        Trim::Concrete
                    } else {
                        Trim::Moulding
                    };
                    let color = paint(style.seed, tone, 1, style.kind);
                    let guard = shelf([0.0, depth], -0.14, 1.02);
                    guard.emit(block, Surface::Trim, FRONT | ENDS, color);
                    if floor != 0 {
                        let rim = shelf([depth - 0.1, depth], 1.0, 1.02);
                        rim.emit(block, Surface::Trim, TOP, color);
                    }
                }
                Guard::Glass => shelf([0.0, depth], -0.14, 1.08).emit(
                    block,
                    Surface::Trim,
                    FRONT | ENDS,
                    paint(style.seed, Trim::Glass, 0, style.kind),
                ),
                Guard::Bars | Guard::Turned => {
                    let rim = shelf([0.0, depth], -0.14, 0.02);
                    rim.emit(block, Surface::Trim, FRONT | ENDS, concrete);
                    let bars = shelf([0.0, depth], 0.02, 1.04);
                    bars.emit(
                        block,
                        Surface::Bars,
                        FRONT | ENDS,
                        if style.guard() == Guard::Turned {
                            paint(WHITE, Trim::Metal, BALUSTERS, Kind::House)
                        } else {
                            paint(style.seed, Trim::Metal, 0, style.kind)
                        },
                    );
                }
            }
        }
    }
}

/// What hangs out of the wall to be seen from afar instead of a sign.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Mark {
    Pole,
    Emblem(u8),
}

fn mark_of(houses: &Buildings, front: &Front) -> Option<Mark> {
    match front.sells {
        _ if !front.open || front.night => None,
        Sells::Brand(brand) => Some(Mark::Emblem(brand)),
        Sells::Name(cell) => match houses.shops.trade_of(cell)?.id.as_str() {
            "barbearia" => Some(Mark::Pole),
            "farmacia" => Some(Mark::Emblem(CROSS)),
            _ => None,
        },
    }
}

/// The striped pole of every barber, and a square blade for the pharmacies and
/// for most shops of the brands.
pub fn trade_marks(
    houses: &Buildings,
    body: &Body,
    side: &Side,
    fronts: &[Front],
    net: &Network,
    block: &mut BlockBuilder,
) {
    let along = unit(sub(side.q, side.p));
    let length = dist(side.p, side.q);
    for (k, front) in fronts.iter().enumerate() {
        let span = front.share.map(|t| t * length);
        let at = |s: f64| add(side.p, mul(along, s));
        match mark_of(houses, front) {
            Some(Mark::Pole) => {
                let s = (span[0] + POLE_IN_M).min(span[1]);
                pole(at(s), side.outward, front, body, block);
            }
            Some(Mark::Emblem(which)) => {
                let brand = which != CROSS;
                if brand && draw(body.seed ^ (k as u64 + 1) << 40, BLADE) > 0.9 {
                    continue;
                }
                let free = |s: &f64| {
                    let tip = add(at(*s), mul(side.outward, BLADE_OUT_M[1]));
                    (CORNER_FREE_M..=length - CORNER_FREE_M).contains(s)
                        && !net.on_carriageway(tip, 0.25, false)
                        && !houses.blocked(tip, 0.1)
                };
                let spots = [span[0] + 0.3, span[1] - 0.3, (span[0] + span[1]) / 2.0];
                let Some(s) = spots.into_iter().find(free) else {
                    continue;
                };
                let y = [front.sill + BLADE_M[0], front.sill + BLADE_M[1]];
                Shelf {
                    a: at(s - 0.04),
                    b: at(s + 0.04),
                    outward: side.outward,
                    out: BLADE_OUT_M,
                    y,
                    v0: y[0],
                }
                .emit(
                    block,
                    Surface::Trim,
                    FRONT | BACK | TOP | BOTTOM,
                    paint(0, Trim::Metal, 0, Kind::Shop),
                );
                for ends in blade(at(s), along, side.outward, BLADE_OUT_M, 0.042) {
                    emblem(block, ends, y, which, body.kind);
                }
            }
            None => {}
        }
    }
}

/// Eight sides between two caps that hold it to the wall.
fn pole(at: P2, outward: P2, front: &Front, body: &Body, block: &mut BlockBuilder) {
    const SIDES: usize = 8;
    const RADIUS_M: f64 = 0.08;
    const OUT_M: f64 = 0.18;
    let along = right(outward);
    let middle = add(at, mul(outward, OUT_M));
    let y = [front.sill + 1.55, front.sill + 2.25];
    let color = paint(body.style().seed, Trim::Pole, front.sells.byte(), body.kind);
    let corner = |k: usize, j: usize| {
        let share = k as f64 / SIDES as f64;
        let (s, c) = (share * std::f64::consts::TAU).sin_cos();
        let p = add(middle, [c * RADIUS_M, s * RADIUS_M]);
        Vertex {
            at: [p[0], y[j], p[1]],
            normal: [c, 0.0, s],
            uv: [share, y[j] - y[0]],
            color,
        }
    };
    for k in 0..SIDES {
        for t in quad([
            corner(k, 0),
            corner(k + 1, 0),
            corner(k + 1, 1),
            corner(k, 1),
        ]) {
            block.draw(Surface::Trim, t);
        }
    }
    for low in [y[0] - 0.05, y[1]] {
        Shelf {
            a: sub(at, mul(along, 0.1)),
            b: add(at, mul(along, 0.1)),
            outward,
            out: [0.0, OUT_M + 0.1],
            y: [low, low + 0.05],
            v0: low,
        }
        .emit(
            block,
            Surface::Trim,
            FRONT | ENDS | TOP | BOTTOM,
            paint(0, Trim::Metal, 0, Kind::Shop),
        );
    }
}

/// Canopies of concrete over whole rows of shops, or an awning for each.
fn shelter(
    houses: &Buildings,
    body: &Body,
    side: &Side,
    fronts: &[Front],
    net: &Network,
    block: &mut BlockBuilder,
) {
    if fronts.is_empty() {
        return;
    }
    let style = body.style();
    let slab = draw(body.seed, CANOPY) < if body.floors > 2 { 0.55 } else { 0.25 };
    // As deep as the sidewalk allows.
    let middle = lerp(side.p, side.q, 0.5);
    let mut depth = CANOPY_M;
    while depth > 0.4 && net.on_carriageway(add(middle, mul(side.outward, depth)), 0.5, false) {
        depth -= 0.2;
    }
    if depth < 0.6 {
        return;
    }
    for (k, front) in fronts.iter().enumerate() {
        if !front.open {
            continue;
        }
        if front.night {
            let below = if slab { depth - 0.15 } else { 0.3 };
            night_life(body, side, front, k as u64, below, block);
        }
        let (a, b) = (
            lerp(side.p, side.q, front.share[0]),
            lerp(side.p, side.q, front.share[1]),
        );
        if slab {
            if front.lintel < front.sill + 3.9 {
                continue;
            }
            Shelf {
                a,
                b,
                outward: side.outward,
                out: [0.0, depth],
                y: [front.sill + 3.76, front.sill + 3.98],
                v0: front.sill,
            }
            .emit(
                block,
                Surface::Trim,
                FRONT | ENDS | TOP | BOTTOM,
                paint(style.seed, Trim::Canopy, 0, style.kind),
            );
        } else if let Some(kind) = storefront::awning_of(body, k)
            // Cloth would hide the blade.
            && !matches!(mark_of(houses, front), Some(Mark::Emblem(_)))
        {
            let depth = depth.min(1.2);
            if kind == storefront::Awning::Cloth {
                awning(front, [a, b], side.outward, depth, style, k, block);
            } else {
                let which = (style, k);
                storefront::awning(kind, front, [a, b], side.outward, depth, which, block);
            }
        }
    }
}

/// A blade sign in neon and a string of bulbs, `below` metres from the wall.
fn night_life(
    body: &Body,
    side: &Side,
    front: &Front,
    k: u64,
    below: f64,
    block: &mut BlockBuilder,
) {
    let luck = |n: u64| draw(body.seed ^ (k + 1) << 40, NEON + n);
    let at = |t: f64, out: f64| {
        let share = front.share[0] + (front.share[1] - front.share[0]) * t;
        add(lerp(side.p, side.q, share), mul(side.outward, out))
    };
    let low = front.sill + 4.15;
    let tall = (body.top - low - 0.3).min(3.4);
    if luck(0) < 0.6 && tall > 1.6 {
        let along = unit(sub(side.q, side.p));
        let colors = FIRST_NEON + (luck(3) * 4.0) as u8;
        let (near, far) = (0.12, 0.12 + tall / 8.0 + 0.1);
        let y = [low, low + tall];
        Shelf {
            a: sub(at(0.12, 0.0), mul(along, 0.06)),
            b: add(at(0.12, 0.0), mul(along, 0.06)),
            outward: side.outward,
            out: [near - 0.02, far + 0.02],
            y: [y[0] - 0.02, y[1] + 0.02],
            v0: low,
        }
        .emit(
            block,
            Surface::Trim,
            FRONT | BACK | TOP | BOTTOM,
            paint(0, Trim::Metal, 0, Kind::Shop),
        );
        let name = front.sells.byte();
        for ends in blade(at(0.12, 0.0), along, side.outward, [near, far], 0.065) {
            board(block, ends, y, [0.0, 1.0], name, colors, true);
        }
    }
    if luck(4) < 0.7 {
        let (a, b) = (at(0.0, below), at(1.0, below));
        let spans = (dist(a, b) / 3.0).round().max(1.0);
        let y = [front.sill + 3.0, front.sill + 3.7];
        let color = paint(0, Trim::Metal, BULBS, Kind::Shop);
        let v = [(a, 0.0, 0), (b, spans, 0), (b, spans, 1), (a, 0.0, 1)].map(|(p, u, j)| Vertex {
            at: [p[0], y[j], p[1]],
            normal: [side.outward[0], 0.0, side.outward[1]],
            uv: [u, j as f64],
            color,
        });
        for t in quad(v) {
            block.draw(Surface::Bars, t);
        }
    }
}

fn awning(
    front: &Front,
    [a, b]: [P2; 2],
    outward: P2,
    depth: f64,
    style: Style,
    k: usize,
    block: &mut BlockBuilder,
) {
    let d = unit(sub(b, a));
    let (a, b) = (add(a, mul(d, 0.12)), sub(b, mul(d, 0.12)));
    let length = dist(a, b);
    let (high, low) = (front.sill + 2.9, front.sill + 2.42);
    let color = paint(style.seed, Trim::Awning, k as u8, style.kind);
    let slope = high - low;
    let l = (depth * depth + slope * slope).sqrt();
    let normal = [outward[0] * slope / l, depth / l, outward[1] * slope / l];
    let corner = |s: f64, o: f64, y: f64, v: f64, normal: [f64; 3]| {
        let p = add(add(a, mul(d, s)), mul(outward, o));
        Vertex {
            at: [p[0], y, p[1]],
            normal,
            uv: [s, v],
            color,
        }
    };
    let cloth = [
        corner(0.0, 0.02, high, l, normal),
        corner(length, 0.02, high, l, normal),
        corner(length, depth, low, 0.0, normal),
        corner(0.0, depth, low, 0.0, normal),
    ];
    let front = [outward[0], 0.0, outward[1]];
    let hem = [
        corner(0.0, depth, low, 0.0, front),
        corner(length, depth, low, 0.0, front),
        corner(length, depth, low - 0.2, -0.2, front),
        corner(0.0, depth, low - 0.2, -0.2, front),
    ];
    for t in quad(cloth).into_iter().chain(quad(hem)) {
        block.draw(Surface::Trim, t);
    }
}

fn units(body: &Body, sides: &[Side], style: Style, block: &mut BlockBuilder) {
    if !style.conditioned() {
        return;
    }
    let base = body.first_floor();
    let floors = u32::from(body.floors) - u32::from(base > 0.0);
    let color = paint(style.seed, Trim::Conditioner, 0, style.kind);
    let mut placed = 0;
    for side in sides {
        let Some(bay) = side.bay else { continue };
        let columns = side.u[0].max(side.u[1]).floor() as u32;
        for k in side.u[0].min(side.u[1]).ceil() as u32..columns {
            if side.front && style.balcony(k) {
                continue;
            }
            for level in 0..floors.min(16) {
                let id = UNITS + u64::from(k) * 64 + u64::from(level) + (side.p[0] * 8.0) as u64;
                let low = level == 0 && base == 0.0;
                if draw(body.seed, id) > 0.13 || low || placed >= MOST_UNITS {
                    continue;
                }
                placed += 1;
                let middle = f64::from(k) + 0.5;
                let at = |m: f64| {
                    let u = middle + m / bay;
                    lerp(side.p, side.q, (u - side.u[0]) / (side.u[1] - side.u[0]))
                };
                let y = body.street + base + f64::from(level) * style.storey() + 0.28;
                Shelf {
                    a: at(-0.4),
                    b: at(0.4),
                    outward: side.outward,
                    out: [0.05, 0.36],
                    y: [y, y + 0.54],
                    v0: y,
                }
                .emit(block, Surface::Trim, FRONT | ENDS | TOP | BOTTOM, color);
            }
        }
    }
}

/// A box standing on a roof, `half` as [along, across].
fn crate_on(
    middle: P2,
    along: P2,
    half: P2,
    y: [f64; 2],
    color: [u8; 4],
    block: &mut BlockBuilder,
) {
    let across = right(along);
    let (dx, dz) = (mul(along, half[0]), mul(across, half[1]));
    Shelf {
        a: sub(sub(middle, dx), dz),
        b: sub(add(middle, dx), dz),
        outward: across,
        out: [0.0, 2.0 * half[1]],
        y,
        v0: y[0],
    }
    .emit(block, Surface::Trim, FRONT | BACK | ENDS | TOP, color);
}

/// Lift engines, water tanks and coolers.
pub fn rooftop(body: &Body, style: Style, block: &mut BlockBuilder) {
    if body.pitched() {
        return;
    }
    let luck = |n: u64| draw(body.seed, ROOFTOP + n * 7);
    let along = body.longest_side();
    let across = right(along);
    let tall = body.floors > 3;
    let margin = if tall { 2.6 } else { 1.4 };
    let room = poly::offset(&vec![body.shape.clone()], -margin);
    let Some(largest) = room
        .iter()
        .max_by(|a, b| poly::shape_area(a).total_cmp(&poly::shape_area(b)))
    else {
        return;
    };
    let rings = poly::to_rings(largest);
    let (mut low, mut high) = ([f64::MAX; 2], [f64::MIN; 2]);
    for p in &rings[0] {
        for (k, axis) in [along, across].into_iter().enumerate() {
            low[k] = low[k].min(dot(*p, axis));
            high[k] = high[k].max(dot(*p, axis));
        }
    }
    let size = [high[0] - low[0], high[1] - low[1]];
    let place = |s: f64, t: f64| {
        add(
            mul(along, low[0] + s * size[0]),
            mul(across, low[1] + t * size[1]),
        )
    };
    let fits = |c: P2, half: P2| {
        [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)]
            .iter()
            .all(|(i, j)| {
                let p = add(c, add(mul(along, i * half[0]), mul(across, j * half[1])));
                inside(p, &rings)
            })
    };
    let roof = body.top;
    if tall {
        // The lift engines, with the water tank on top of them.
        let half = [
            (size[0] * 0.2).clamp(1.6, 5.0),
            (size[1] * 0.27).clamp(1.4, 3.6),
        ];
        let middle = place(0.35 + 0.3 * luck(1), 0.5);
        if fits(middle, half) {
            let color = paint(style.seed, Trim::Wall, 0, style.kind);
            let rise = 2.7 + 0.8 * luck(2);
            crate_on(middle, along, half, [roof, roof + rise], color, block);
            let small = [half[0] * 0.62, half[1] * 0.7];
            let shift = mul(along, half[0] * 0.25);
            let color = paint(style.seed, Trim::Concrete, 0, style.kind);
            crate_on(
                add(middle, shift),
                along,
                small,
                [roof + rise, roof + rise + 1.9],
                color,
                block,
            );
        }
        if style.usage() == Kind::Office {
            let color = paint(style.seed, Trim::Conditioner, 1, style.kind);
            for n in 0..4 {
                let c = place(
                    0.08 + 0.24 * f64::from(n),
                    if luck(3) < 0.5 { 0.15 } else { 0.85 },
                );
                if fits(c, [1.1, 0.8]) && luck(10 + n as u64) < 0.7 {
                    crate_on(c, along, [1.1, 0.8], [roof, roof + 1.5], color, block);
                }
            }
        }
    } else if luck(4) < 0.42 {
        let c = place(0.15 + 0.7 * luck(5), 0.2 + 0.6 * luck(6));
        if fits(c, [0.7, 0.7]) {
            tank(c, roof, style, block);
        }
    }
}

/// The round water tank of every other house, on two rows of blocks.
pub fn tank(at: P2, roof: f64, style: Style, block: &mut BlockBuilder) {
    const SIDES: usize = 10;
    let color = paint(style.seed, Trim::Tank, 0, style.kind);
    let rim = |k: usize, r: f64| {
        let (s, c) = (k as f64 * std::f64::consts::TAU / SIDES as f64).sin_cos();
        ([c, s], add(at, [c * r, s * r]))
    };
    let (low, high) = (roof + 0.35, roof + 1.15);
    for k in 0..SIDES {
        let corner = |k: usize, r: f64, y: f64| {
            let (n, p) = rim(k, r);
            Vertex {
                at: [p[0], y, p[1]],
                normal: [n[0], 0.15, n[1]],
                uv: [k as f64 * 0.4, y - low],
                color,
            }
        };
        let wall = [
            corner(k, 0.55, low),
            corner(k + 1, 0.55, low),
            corner(k + 1, 0.68, high),
            corner(k, 0.68, high),
        ];
        let lid = [
            corner(k, 0.72, high),
            corner(k + 1, 0.72, high),
            Vertex {
                at: [at[0], high + 0.16, at[1]],
                normal: [0.0, 1.0, 0.0],
                uv: [0.0, 1.0],
                color,
            },
        ];
        for t in quad(wall) {
            block.draw(Surface::Trim, t);
        }
        block.draw(
            Surface::Trim,
            lid.map(|v| Vertex {
                normal: [v.normal[0] * 0.3, 1.0, v.normal[2] * 0.3],
                ..v
            }),
        );
    }
    let foot = paint(style.seed, Trim::Blocks, 0, style.kind);
    crate_on(at, [1.0, 0.0], [0.5, 0.5], [roof, roof + 0.35], foot, block);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_shelf_is_as_big_as_asked() {
        let shelf = Shelf {
            a: [0.0, 0.0],
            b: [4.0, 0.0],
            outward: [0.0, 1.0],
            out: [0.0, 1.0],
            y: [2.0, 2.5],
            v0: 0.0,
        };
        let area = |faces: u8| -> f64 {
            shelf
                .triangles(faces, [0; 4])
                .iter()
                .map(|t| {
                    let n = crate::mesh::face_normal(t.map(|v| v.at));
                    n.iter().map(|c| c * c).sum::<f64>().sqrt() / 2.0
                })
                .sum()
        };
        assert!((area(FRONT) - 2.0).abs() < 1e-9);
        assert!((area(ENDS) - 1.0).abs() < 1e-9);
        assert!((area(TOP | BOTTOM) - 8.0).abs() < 1e-9);
    }
}
