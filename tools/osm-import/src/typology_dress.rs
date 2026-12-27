//! What sticks out of the walls and roofs of each `Typology`: gables, crowns,
//! columns of windows that come forward, cornices, sheds like a saw. Only near
//! the camera and never solid, as in `dressing.rs`, but for the crowns, which
//! change the skyline.

use dc_world::Surface;

use crate::buildings::{Body, Front, GROUND_FLOOR_M, Kind, Side};
use crate::dressing::{
    self, BACK, BALUSTERS, BOTTOM, ENDS, FRONT, Letters, Place, Shelf, TOP, Trim, WHITE,
};
use crate::geo::{P2, add, dist, dot, draw, lerp, mul, right, sub, unit};
use crate::ground::sidewalk_width;
use crate::mesh::{BlockBuilder, Vertex, Wall, quad};
use crate::poly;
use crate::style::Style;
use crate::typology::{Built, Typology};

/// Seeds for the draws of one building.
const CROWN: u64 = 820;
const CHIMNEY: u64 = 821;
const VERANDA: u64 = 830;
const ROOF: u64 = 840;
/// A style of bars.gdshader.
const PLAIN_BARS: u8 = 0;
/// A room of a roof is not smaller than this, m2.
const CROWN_M2: f64 = 45.0;
/// The most of these on one roof.
const MOST_STUBS: usize = 7;

/// A building with its typology.
struct Site<'a> {
    place: &'a Place<'a>,
    body: &'a Body,
    built: Built,
}

/// The part of a side between two bays, seen from above.
#[derive(Clone, Copy)]
struct Span<'a> {
    side: &'a Side,
    a: P2,
    b: P2,
    u: [f64; 2],
}

impl Site<'_> {
    fn style(&self) -> Style {
        self.body.style()
    }

    fn paint(&self, trim: Trim, detail: u8) -> [u8; 4] {
        let style = self.style();
        dressing::paint(style.seed, trim, detail, style.kind)
    }

    fn luck(&self, n: u64) -> f64 {
        draw(self.body.seed, n)
    }

    /// Of the walls, with what rises above the roof.
    fn top(&self) -> f64 {
        self.body.top + self.place.parapet
    }

    /// Of the floor of a storey that has windows, counted from the first.
    fn floor(&self, level: u32) -> f64 {
        self.body.street + self.body.first_floor() + f64::from(level) * self.style().storey()
    }

    /// Storeys with windows.
    fn levels(&self) -> u32 {
        u32::from(self.body.floors) - u32::from(self.body.first_floor() > 0.0)
    }

    /// The walls with windows that look at a street.
    fn street_sides(&self) -> impl Iterator<Item = &Side> {
        let seen = |s: &&Side| s.front && s.bay.is_some() && dist(s.p, s.q) > 2.0;
        self.place.sides.iter().filter(seen)
    }

    /// The one that is the face of the house.
    fn face(&self) -> Option<&Side> {
        let toward = |s: &Side| dist(s.p, s.q) * dot(s.outward, self.built.facing);
        self.street_sides()
            .max_by(|a, b| toward(a).total_cmp(&toward(b)))
    }

    /// The same, when no shop is in the way of what hangs out of it.
    fn bare_face(&self) -> Option<&Side> {
        self.face().filter(|s| s.shop.is_none())
    }

    /// Bays from `from` to `to`, cut where the side ends.
    fn span<'a>(&self, side: &'a Side, from: f64, to: f64) -> Option<Span<'a>> {
        let (first, last) = (side.u[0].min(side.u[1]), side.u[0].max(side.u[1]));
        let u = [from.max(first), to.min(last)];
        if u[1] - u[0] < 0.05 {
            return None;
        }
        let at = |u: f64| lerp(side.p, side.q, (u - side.u[0]) / (side.u[1] - side.u[0]));
        Some(Span {
            side,
            a: at(u[0]),
            b: at(u[1]),
            u,
        })
    }

    fn whole<'a>(&self, side: &'a Side) -> Span<'a> {
        Span {
            side,
            a: side.p,
            b: side.q,
            u: side.u,
        }
    }

    /// Whether there is air `out` metres before a stretch of wall, over the
    /// sidewalk or a garden.
    fn free(&self, span: &Span, out: f64) -> bool {
        [0.08, 0.5, 0.92].iter().all(|t| {
            let p = add(lerp(span.a, span.b, *t), mul(span.side.outward, out));
            !self.place.houses.blocked(p, 0.1) && !self.place.net.on_carriageway(p, 0.3, false)
        })
    }

    /// Metres between a wall and the sidewalk before it.
    fn garden(&self, side: &Side) -> f64 {
        let middle = lerp(side.p, side.q, 0.5);
        let ahead = add(middle, mul(side.outward, 1.0));
        let away = |i: usize| {
            let e = &self.place.net.edges[i];
            let (s, d) = e.nearest(middle);
            (!e.bridge).then(|| d - e.at(s).2 - sidewalk_width(e))
        };
        let near = self
            .place
            .net
            .near(ahead, 30.0)
            .into_iter()
            .filter_map(away);
        near.fold(30.0, f64::min)
    }

    /// Something straight on a stretch of wall.
    fn shelf(&self, span: &Span, out: [f64; 2], y: [f64; 2]) -> Shelf {
        Shelf {
            a: span.a,
            b: span.b,
            outward: span.side.outward,
            out,
            y,
            v0: self.body.street,
        }
    }

    /// Rows of mouldings round every wall seen from the street: bottom, top and
    /// how far they come out.
    fn mouldings(&self, rows: &[(f64, f64, f64)], block: &mut BlockBuilder) {
        let color = self.paint(Trim::Moulding, 0);
        for side in self.street_sides() {
            let d = unit(sub(side.q, side.p));
            for (low, high, out) in rows {
                Shelf {
                    a: sub(side.p, mul(d, *out)),
                    b: add(side.q, mul(d, *out)),
                    ..self.shelf(&self.whole(side), [0.0, *out], [*low, *high])
                }
                .emit(block, Surface::Trim, FRONT | ENDS | TOP | BOTTOM, color);
            }
        }
    }

    /// Railings on a stretch of wall, `out` metres from it.
    fn railing(&self, span: &Span, out: f64, y: [f64; 2], bars: u8, block: &mut BlockBuilder) {
        let color = if bars == BALUSTERS {
            dressing::paint(WHITE, Trim::Metal, bars, Kind::House)
        } else {
            self.paint(Trim::Metal, bars)
        };
        let shelf = Shelf {
            v0: y[0],
            ..self.shelf(span, [0.0, out], y)
        };
        let faces = if out > 0.1 { FRONT | ENDS } else { FRONT };
        shelf.emit(block, Surface::Bars, faces, color);
    }

    /// A balcony with a railing over a few bays.
    fn balcony(&self, span: &Span, deep: f64, y: f64, bars: u8, block: &mut BlockBuilder) {
        let floor = self.paint(Trim::Concrete, 0);
        let slab = Shelf {
            v0: y,
            ..self.shelf(span, [0.0, deep], [y - 0.16, y + 0.03])
        };
        slab.emit(block, Surface::Trim, FRONT | ENDS | TOP | BOTTOM, floor);
        self.railing(span, deep, [y + 0.03, y + 1.0], bars, block);
    }

    /// Bays that come forward together from one height to another, windows and
    /// all.
    fn shaft(&self, span: &Span, deep: f64, y: [f64; 2], block: &mut BlockBuilder) {
        let out = |p: P2| add(p, mul(span.side.outward, deep));
        let color = self.body.data(span.side.bay, true);
        let front = Wall {
            a: out(span.a),
            b: out(span.b),
            bottom: [y[0]; 2],
            top: [y[1]; 2],
            normal: span.side.outward,
            u: span.u,
            v0: [self.body.street; 2],
            color,
        };
        for t in front.triangles() {
            block.draw(Surface::Facade, t);
        }
        let shelf = self.shelf(span, [0.0, deep], y);
        let wall = self.paint(Trim::Wall, 0);
        shelf.emit(block, Surface::Trim, ENDS | TOP, wall);
        shelf.emit(block, Surface::Trim, BOTTOM, self.paint(Trim::Concrete, 0));
    }

    /// Shafts on every group of bays that `on` picks, given the first bay.
    fn shafts(&self, deep: f64, low: f64, on: impl Fn(u32) -> bool, block: &mut BlockBuilder) {
        for side in self.street_sides() {
            for span in self.groups(side, &on) {
                if self.free(&span, deep + 0.4) {
                    self.shaft(&span, deep, [low, self.top()], block);
                }
            }
        }
    }

    /// The neighbouring bays of a side that `on` picks, as one stretch each.
    fn groups<'a>(&self, side: &'a Side, on: impl Fn(u32) -> bool) -> Vec<Span<'a>> {
        let (first, last) = (side.u[0].min(side.u[1]), side.u[0].max(side.u[1]));
        let mut out: Vec<[f64; 2]> = Vec::new();
        for k in first.max(0.0).ceil() as u32..last.max(0.0).floor() as u32 {
            if !on(k) {
                continue;
            }
            let k = f64::from(k);
            match out.last_mut() {
                Some(s) if s[1] > k - 1e-6 => s[1] = k + 1.0,
                _ => out.push([k, k + 1.0]),
            }
        }
        let spans = out.into_iter();
        spans.filter_map(|[a, b]| self.span(side, a, b)).collect()
    }

    /// Floors that stand back on the roof, with the windows of the rest.
    fn crown(&self, inset: f64, storeys: u32, block: &mut BlockBuilder) -> Option<Body> {
        let crown = crown_of(self.body, inset, storeys)?;
        raise(&crown, self.body.top, true, block);
        let rim = self.paint(Trim::Moulding, 0);
        let ring = &crown.rings[0];
        for k in 0..ring.len() {
            let (a, b) = (ring[k], ring[(k + 1) % ring.len()]);
            let outward = mul(right(unit(sub(b, a))), -1.0);
            Shelf {
                a,
                b,
                outward,
                out: [0.0, 0.35],
                y: [crown.top - 0.05, crown.top + 0.2],
                v0: crown.street,
            }
            .emit(block, Surface::Trim, FRONT | BOTTOM | TOP, rim);
        }
        Some(crown)
    }

    /// A post, a stub of a column or a chimney: `sides` faces round it, thinner
    /// at the top.
    fn post(
        &self,
        at: P2,
        radius: [f64; 2],
        y: [f64; 2],
        color: [u8; 4],
        block: &mut BlockBuilder,
    ) {
        let sides = if radius[0] > 0.4 { 10 } else { 4 };
        let corner = |k: usize, j: usize| {
            let turn = (k as f64 + 0.5) * std::f64::consts::TAU / sides as f64;
            let (s, c) = turn.sin_cos();
            Vertex {
                at: [at[0] + c * radius[j], y[j], at[1] + s * radius[j]],
                normal: [c, 0.0, s],
                uv: [k as f64 * radius[0] * 6.3 / sides as f64, y[j] - y[0]],
                color,
            }
        };
        for k in 0..sides {
            for t in quad([
                corner(k, 0),
                corner(k + 1, 0),
                corner(k + 1, 1),
                corner(k, 1),
            ]) {
                block.draw(Surface::Trim, t);
            }
        }
    }
}

/// The body of the floors that stand back on the roof of another.
fn crown_of(body: &Body, inset: f64, storeys: u32) -> Option<Body> {
    let room = poly::offset(&vec![body.shape.clone()], -inset);
    let largest = room
        .into_iter()
        .max_by(|a, b| poly::shape_area(a).total_cmp(&poly::shape_area(b)))
        .filter(|s| poly::shape_area(s) > CROWN_M2)?;
    // One ring, with no more corners than it takes.
    let ring = poly::simplify_ring(&largest[0], 0.6);
    let ring: Vec<P2> = ring.iter().map(|p| poly::p2(*p)).collect();
    if ring.len() < 3 {
        return None;
    }
    let shape = poly::piece(&ring);
    Some(Body {
        rings: poly::to_rings(&shape),
        bounds: poly::bounds(&shape),
        shape,
        floors: body.floors.saturating_add(storeys as u8),
        top: body.top + f64::from(storeys) * body.style().storey() + 0.3,
        ..body.clone()
    })
}

/// Walls and roof of a crown, from `low` up. Near ones have a wall inside too.
fn raise(crown: &Body, low: f64, near: bool, block: &mut BlockBuilder) {
    let ring = &crown.rings[0];
    for k in 0..ring.len() {
        let (a, b) = (ring[k], ring[(k + 1) % ring.len()]);
        let length = dist(a, b);
        let bay = crown.bay_for(length);
        let wall = Wall {
            a,
            b,
            bottom: [low; 2],
            top: [crown.top; 2],
            normal: mul(right(unit(sub(b, a))), -1.0),
            u: [0.0, length / bay.unwrap_or(1.0)],
            v0: [crown.street; 2],
            color: crown.data(bay, near),
        };
        for t in wall.triangles() {
            block.draw(Surface::Facade, t);
        }
    }
    crown.slab(crown.top, 1.0, crown.flat_data(), &mut |t| {
        block.draw(Surface::Roof, t);
    });
}

/// How far the floors on the roof stand back and how many they are, or `None`
/// for a flat top.
fn crowned(body: &Body, built: Built) -> Option<(f64, u32)> {
    let luck = draw(body.seed, CROWN);
    if body.floors < 8 {
        return None;
    }
    match built.typology {
        Typology::Ribbed => Some((2.2, if luck < 0.5 { 2 } else { 3 })),
        Typology::Neoclassic => Some((2.4, 2)),
        Typology::Band if luck < 0.7 => Some((2.8, 1)),
        Typology::Veranda if luck < 0.6 => Some((3.0, 2)),
        Typology::Studio if luck < 0.4 => Some((2.4, 1)),
        Typology::Shafted if luck < 0.5 => Some((2.6, 1)),
        Typology::Mirror => Some((3.2, if luck < 0.5 { 1 } else { 2 })),
        Typology::Finned if luck < 0.6 => Some((3.4, 1)),
        Typology::Brise if luck < 0.5 => Some((3.0, 1)),
        _ => None,
    }
}

/// The crown alone, for the blocks seen from afar.
pub fn skyline(body: &Body, block: &mut BlockBuilder) {
    let crown = body.built.and_then(|built| crowned(body, built));
    let crown = crown.and_then(|(inset, storeys)| crown_of(body, inset, storeys));
    // The simplest only: far blocks have few triangles to spend.
    if let Some(crown) = crown.filter(|c| c.rings[0].len() <= 6) {
        raise(&crown, body.top, false, block);
    }
}

pub fn dress(place: &Place, built: Built, block: &mut BlockBuilder) {
    let body = place.body;
    let site = &Site { place, body, built };
    let style = body.style();
    let crown = crowned(body, built)
        .filter(|_| site.place.free_roof)
        .and_then(|(inset, storeys)| site.crown(inset, storeys, block));
    match built.typology {
        Typology::Gable => gable(site, block),
        Typology::Row => row(site, block),
        Typology::Palacete => palacete(site, block),
        Typology::SelfBuilt => self_built(site, block),
        Typology::Modern => modern(site, block),
        Typology::Seventies => seventies(site, block),
        Typology::Deco => deco(site, block),
        Typology::Eclectic => eclectic(site, block),
        Typology::Clad => clad(site, block),
        Typology::Steel => steel(site, block),
        Typology::Brickworks => brickworks(site, block),
        Typology::Shed => vault(site, block),
        Typology::WalkUp => walk_up(site, block),
        Typology::Ribbed => ribbed(site, block),
        Typology::Band => band(site, block),
        Typology::Neoclassic => neoclassic(site, block),
        Typology::Veranda => veranda(site, block),
        Typology::Studio => {}
        Typology::Shafted => {
            let on = |k: u32| (1..3).contains(&(k % 4));
            site.shafts(0.7, body.street + GROUND_FLOOR_M, on, block);
            cap(site, 0.25, 0.12, block);
        }
        Typology::Housing => {
            let on = |k: u32| k % 6 == 3;
            site.shafts(1.1, body.street, on, block);
            cap(site, 0.3, 0.3, block);
        }
        Typology::Mirror => cap(site, 0.7, 0.18, block),
        Typology::Finned => cap(site, 0.35, 0.45, block),
        Typology::Brise => cap(site, 0.9, 0.5, block),
        Typology::CarPark => car_park(site, block),
    }
    if matches!(
        built.typology,
        Typology::Brickworks | Typology::Shed | Typology::SelfBuilt
    ) || !site.place.free_roof
    {
        return;
    }
    match crown {
        Some(crown) => {
            if built.typology == Typology::Mirror && site.luck(ROOF) < 0.45 {
                helipad(site, &crown, block);
            } else {
                dressing::rooftop(&crown, style, block);
            }
        }
        None => dressing::rooftop(body, style, block),
    }
}

/// One moulding round the top of the walls.
fn cap(site: &Site, tall: f64, out: f64, block: &mut BlockBuilder) {
    site.mouldings(&[(site.top() - tall, site.top() + 0.02, out)], block);
}

/// The porch of a house: half its front comes forward under a roof of its own.
fn gable(site: &Site, block: &mut BlockBuilder) {
    let Some(side) = site.bare_face() else {
        return;
    };
    let y = site.body.street;
    let bays = (side.u[1] - side.u[0]).abs();
    let garden = site.garden(side);
    let half = site.span(side, 0.0, (bays / 2.0).floor().max(1.0));
    let porch = half.filter(|s| {
        site.body.floors >= 2
            && bays >= 2.0
            && garden > 1.6
            && dist(s.a, s.b) > 2.4
            && site.free(s, 1.3)
    });
    if let Some(span) = porch {
        const DEEP_M: f64 = 1.0;
        site.shaft(&span, DEEP_M, [y - 0.4, site.body.top], block);
        let out = |p: P2, by: f64| add(p, mul(side.outward, by));
        // From the front of the porch to well inside the roof behind it.
        let corners = [
            out(span.b, DEEP_M),
            out(span.b, -1.6),
            out(span.a, -1.6),
            out(span.a, DEEP_M),
        ];
        site.body.gable_over(corners, 0.24, block);
        return;
    }
    // A hood over the door instead, in the first bay.
    hood(site, side, 0.0, y + 2.3, block);
}

/// A little roof over a door, in the bay that begins at `u`.
fn hood(site: &Site, side: &Side, u: f64, y: f64, block: &mut BlockBuilder) {
    let bay = side.bay.unwrap_or(3.0);
    let inset = ((bay - 1.5) / 2.0 / bay).max(0.0);
    let Some(span) = site.span(side, u + inset, u + 1.0 - inset) else {
        return;
    };
    if site.free(&span, 0.8) {
        let shelf = site.shelf(&span, [0.0, 0.7], [y, y + 0.12]);
        let color = site.paint(Trim::Moulding, 0);
        shelf.emit(block, Surface::Trim, FRONT | ENDS | TOP | BOTTOM, color);
    }
}

/// Of each twin house, the hood of its door.
fn row(site: &Site, block: &mut BlockBuilder) {
    for side in site.street_sides() {
        let bays = (side.u[1] - side.u[0]).abs().round() as u32;
        for k in (0..bays.min(16)).step_by(2) {
            hood(site, side, f64::from(k), site.body.street + 2.3, block);
        }
    }
}

fn palacete(site: &Site, block: &mut BlockBuilder) {
    let top = site.top();
    let y = site.body.street;
    let mut rows = vec![(top - 0.3, top, 0.42), (top - 0.55, top - 0.3, 0.2)];
    for level in 1..site.levels() {
        let floor = site.floor(level);
        rows.push((floor - 0.12, floor + 0.1, 0.12));
    }
    rows.push((y - 0.3, y + 0.5, 0.06));
    site.mouldings(&rows, block);
    let sides: Vec<&Side> = site.street_sides().collect();
    for side in sides {
        site.railing(&site.whole(side), 0.05, [top, top + 0.85], BALUSTERS, block);
    }
    let Some(side) = site.bare_face().filter(|_| site.levels() > 1) else {
        return;
    };
    // Before the three arches in the middle.
    let bays = (side.u[1] - side.u[0]).abs().floor();
    let first = ((bays - 3.0) / 2.0).floor().max(0.0);
    let span = site.span(side, first, (first + 3.0).min(bays));
    if let Some(span) = span.filter(|s| site.free(s, 1.0)) {
        site.balcony(&span, 0.75, site.floor(1), BALUSTERS, block);
        let color = site.paint(Trim::Moulding, 0);
        for t in [0.12, 0.88] {
            // What holds it.
            let at = lerp(span.a, span.b, t);
            let d = mul(unit(sub(span.b, span.a)), 0.1);
            Shelf {
                a: sub(at, d),
                b: add(at, d),
                ..site.shelf(
                    &span,
                    [0.0, 0.5],
                    [site.floor(1) - 0.55, site.floor(1) - 0.16],
                )
            }
            .emit(block, Surface::Trim, FRONT | ENDS | BOTTOM, color);
        }
    }
}

/// Stubs of columns with their steel, a tank and half a roof on posts.
fn self_built(site: &Site, block: &mut BlockBuilder) {
    let body = site.body;
    let concrete = site.paint(Trim::Concrete, 0);
    let steel = site.paint(Trim::Metal, 0);
    let ring = &body.rings[0];
    let inwards = poly::offset(&vec![body.shape.clone()], -0.25);
    let corners = inwards.first().map(poly::to_rings).unwrap_or_default();
    let corners = corners.first().map_or(&[][..], Vec::as_slice);
    let covered = site.luck(ROOF) < 0.45;
    let rise = if covered { 2.35 } else { 0.55 };
    let step = (corners.len() / MOST_STUBS).max(1);
    for p in corners.iter().step_by(step).take(MOST_STUBS) {
        site.post(
            *p,
            [0.16, 0.16],
            [body.top, body.top + rise],
            concrete,
            block,
        );
        if !covered {
            let y = [body.top + rise, body.top + rise + 0.7];
            site.post(*p, [0.05, 0.07], y, steel, block);
        }
    }
    if covered && ring.len() < 9 {
        // Fibre cement that throws the rain to the back.
        let fall = mul(site.built.facing, -1.0);
        let high = ring.iter().map(|p| dot(*p, fall)).fold(f64::MAX, f64::min);
        let color = body.flat_data();
        poly::triangulate(&body.shape, |t| {
            for up in [1.0, -1.0] {
                let corners = t.map(|p| {
                    let p = poly::p2(p);
                    let y = body.top + 2.75 - 0.09 * (dot(p, fall) - high);
                    Vertex {
                        at: [p[0], y, p[1]],
                        normal: [fall[0] * 0.09 * up, up, fall[1] * 0.09 * up],
                        uv: p,
                        color,
                    }
                });
                block.draw(Surface::Roof, corners);
            }
        });
    } else if let Some(p) = corners.first() {
        let middle = lerp(body.bounds.min, body.bounds.max, 0.5);
        let at = lerp(*p, middle, 0.4);
        dressing::tank(at, body.top, site.style(), block);
    }
    // The slab of each floor shows outside.
    let rows: Vec<_> = (1..=site.levels())
        .map(|level| site.floor(level))
        .map(|y| (y - 0.2, y + 0.02, 0.1))
        .collect();
    let color = concrete;
    for side in site.street_sides() {
        for (low, high, out) in &rows {
            let shelf = site.shelf(&site.whole(side), [0.0, *out], [*low, *high]);
            shelf.emit(block, Surface::Trim, FRONT | TOP | BOTTOM, color);
        }
    }
    let Some(side) = site.bare_face().filter(|_| site.levels() > 1) else {
        return;
    };
    let bays = (side.u[1] - side.u[0]).abs().floor();
    let span = site.span(side, 0.0, bays.min(2.0));
    if let Some(span) = span.filter(|s| site.built.pick(3) > 0 && site.free(s, 1.2)) {
        site.balcony(&span, 0.95, site.floor(1), PLAIN_BARS, block);
    }
}

fn modern(site: &Site, block: &mut BlockBuilder) {
    let top = site.top();
    site.mouldings(&[(top - 0.32, top, 0.55)], block);
    let Some(side) = site.bare_face().filter(|_| site.levels() > 1) else {
        return;
    };
    // The upper floor comes forward over the garage.
    let bays = (side.u[1] - side.u[0]).abs().floor();
    let span = site.span(side, 0.0, (bays * 0.6).ceil());
    if let Some(span) = span.filter(|s| bays >= 2.0 && site.free(s, 1.3)) {
        let y = [site.floor(1) - 0.35, top - 0.32];
        site.shaft(&span, 0.95, y, block);
    }
}

fn seventies(site: &Site, block: &mut BlockBuilder) {
    let Some(side) = site.bare_face().filter(|_| site.levels() > 1) else {
        return;
    };
    let bays = (side.u[1] - side.u[0]).abs().floor();
    let wide = if site.built.pick(2) == 0 { bays } else { 2.0 };
    let span = site.span(side, 0.0, wide.min(bays).min(6.0));
    if let Some(span) = span.filter(|s| site.free(s, 1.2)) {
        site.balcony(&span, 1.0, site.floor(1), PLAIN_BARS, block);
    }
}

fn deco(site: &Site, block: &mut BlockBuilder) {
    let top = site.top();
    let wall = site.paint(Trim::Wall, 0);
    let pale = site.paint(Trim::Moulding, 0);
    let faces = FRONT | BACK | ENDS | TOP;
    for side in site.street_sides() {
        let length = dist(side.p, side.q);
        if length < 4.0 {
            continue;
        }
        let part = |t: [f64; 2]| Shelf {
            a: lerp(side.p, side.q, t[0]),
            b: lerp(side.p, side.q, t[1]),
            ..site.shelf(&site.whole(side), [-0.25, 0.07], [top, top + 0.5])
        };
        let steps = [([0.2, 0.8], 0.45), ([0.34, 0.66], 0.95)];
        for (n, (t, rise)) in steps.into_iter().enumerate() {
            let low = if n == 0 { top } else { top + 0.45 };
            Shelf {
                y: [low, top + rise],
                ..part(t)
            }
            .emit(block, Surface::Trim, faces, wall);
        }
        // Three fins that climb over the last step.
        let low = site.body.street + 4.0;
        if site.built.pick(3) == 0 || top - low < 1.0 {
            continue;
        }
        for k in [-1.0, 0.0, 1.0] {
            let middle = 0.5 + k * 0.55 / length;
            let half = 0.11 / length;
            Shelf {
                out: [0.0, 0.24],
                y: [low, top + 1.35 - 0.2 * f64::abs(k)],
                ..part([middle - half, middle + half])
            }
            .emit(block, Surface::Trim, FRONT | ENDS | TOP | BOTTOM, pale);
        }
    }
    cap(site, 0.16, 0.14, block);
}

fn eclectic(site: &Site, block: &mut BlockBuilder) {
    let top = site.top();
    let rows = [
        (top - 0.24, top, 0.5),
        (top - 0.46, top - 0.24, 0.32),
        (top - 0.62, top - 0.46, 0.14),
    ];
    site.mouldings(&rows, block);
    let wall = site.paint(Trim::Wall, 0);
    for side in site.street_sides() {
        let bays = (side.u[1] - side.u[0]).abs().floor() as u32;
        for level in 1..site.levels() {
            for k in 0..bays.min(14) {
                let k = f64::from(k);
                let Some(span) = site.span(side, k + 0.16, k + 0.84) else {
                    continue;
                };
                if site.free(&span, 0.5) {
                    site.balcony(&span, 0.34, site.floor(level) + 0.90, PLAIN_BARS, block);
                }
            }
        }
        // A pediment over the middle, or a balustrade from side to side.
        if site.built.pick(2) == 0 {
            site.railing(&site.whole(side), 0.05, [top, top + 0.8], BALUSTERS, block);
            continue;
        }
        let length = dist(side.p, side.q);
        let half = (length * 0.22).min(2.6);
        let middle = lerp(side.p, side.q, 0.5);
        let d = unit(sub(side.q, side.p));
        let base = Shelf {
            a: sub(middle, mul(d, half)),
            b: add(middle, mul(d, half)),
            ..site.shelf(&site.whole(side), [-0.2, 0.1], [top, top + 0.7])
        };
        base.emit(block, Surface::Trim, FRONT | BACK | ENDS | TOP, wall);
        let corner = |s: f64, y: f64| {
            let p = add(add(middle, mul(d, s)), mul(side.outward, 0.1));
            Vertex {
                at: [p[0], y, p[1]],
                normal: [side.outward[0], 0.0, side.outward[1]],
                uv: [s, y - site.body.street],
                color: wall,
            }
        };
        let peak = top + 0.7 + half * 0.38;
        let front = [
            corner(-half, top + 0.7),
            corner(half, top + 0.7),
            corner(0.0, peak),
        ];
        block.draw(Surface::Trim, front);
        let back = mul(side.outward, -1.0);
        block.draw(
            Surface::Trim,
            front.map(|v| Vertex {
                normal: [back[0], 0.0, back[1]],
                ..v
            }),
        );
    }
}

/// The new face of an old shop, from over the doors to above the roof.
fn clad(site: &Site, block: &mut BlockBuilder) {
    let color = site.paint(Trim::Cladding, site.built.variant);
    for (side, fronts) in site.place.sides.iter().zip(site.place.fronts) {
        if !side.front || dist(side.p, side.q) < 2.0 {
            continue;
        }
        let lintel = fronts.iter().map(|f| f.lintel).fold(f64::MIN, f64::max);
        let low = lintel.max(site.body.street + 3.0);
        let high = site.top() + 0.55;
        if high - low < 1.2 {
            continue;
        }
        let whole = site.whole(side);
        Shelf {
            v0: low,
            ..site.shelf(&whole, [0.0, 0.22], [low, high])
        }
        .emit(block, Surface::Trim, FRONT | ENDS | TOP | BOTTOM, color);
        let widest = |a: &&Front, b: &&Front| a.width(side).total_cmp(&b.width(side));
        let shop = fronts.iter().filter(|f| f.open && !f.night).max_by(widest);
        if let Some(shop) = shop {
            let length = dist(side.p, side.q);
            let wide = (length * 0.84).min((high - low) * 0.62 * 8.0).min(13.0);
            let share = [0.5 - wide / length / 2.0, 0.5 + wide / length / 2.0];
            let middle = (low + high) / 2.0;
            let letters = if site.built.pick(2) == 0 {
                Letters::Loose
            } else {
                Letters::Box
            };
            let ends = share.map(|t| {
                let p = lerp(side.p, side.q, t);
                add(p, mul(side.outward, 0.27))
            });
            let y = [middle - wide / 16.0, middle + wide / 16.0];
            dressing::name_on(block, ends, side.outward, y, shop.sells, letters);
        }
    }
}

fn steel(site: &Site, block: &mut BlockBuilder) {
    let top = site.top();
    let metal = site.paint(Trim::Metal, 0);
    let leaves = site.paint(Trim::Hedge, 1);
    for side in site.street_sides() {
        let whole = site.whole(side);
        let beam = site.shelf(&whole, [0.0, 0.3], [top - 0.3, top + 0.02]);
        beam.emit(block, Surface::Trim, FRONT | ENDS | TOP | BOTTOM, metal);
        let bays = (side.u[1] - side.u[0]).abs().round() as u32;
        let half = 0.06 / side.bay.unwrap_or(3.0);
        for k in 0..=bays.min(12) {
            let k = f64::from(k);
            if let Some(span) = site.span(side, k - half, k + half) {
                let post = site.shelf(&span, [0.0, 0.16], [site.body.street + 4.0, top - 0.3]);
                if post.y[1] > post.y[0] {
                    post.emit(block, Surface::Trim, FRONT | ENDS, metal);
                }
            }
        }
        if site.built.pick(3) != 0 {
            let hedge = site.shelf(&whole, [-0.45, 0.2], [top + 0.02, top + 0.5]);
            hedge.emit(block, Surface::Trim, FRONT | BACK | ENDS | TOP, leaves);
        }
    }
}

/// A roof like a saw, glass to one side, over a plan that is nearly a box, and
/// a chimney by the big ones.
fn brickworks(site: &Site, block: &mut BlockBuilder) {
    let body = site.body;
    cap(site, 0.2, 0.1, block);
    let brick = dressing::paint(site.style().seed, Trim::Brick, 0, site.style().kind);
    let area = poly::shape_area(&body.shape);
    if area > 500.0 && site.luck(CHIMNEY) < 0.35 {
        let at = lerp(
            body.rings[0][0],
            lerp(body.bounds.min, body.bounds.max, 0.5),
            0.22,
        );
        let tall = 13.0 + 9.0 * site.luck(CHIMNEY + 1);
        let y = [body.top - 0.5, body.top + tall];
        site.post(at, [1.15, 0.72], y, brick, block);
        let ring = [body.top + tall - 1.1, body.top + tall - 0.6];
        site.post(at, [0.95, 0.95], ring, brick, block);
    }
    let Some(corners) = body.frame() else {
        dressing::rooftop(body, site.style(), block);
        return;
    };
    let (long, short) = (sub(corners[1], corners[0]), sub(corners[2], corners[1]));
    let (d, w) = (unit(long), unit(short));
    let length = dist(corners[0], corners[1]) - 0.8;
    let teeth = (length / 5.2).round().clamp(1.0, 14.0);
    let each = length / teeth;
    let rise = 1.9;
    let from = add(corners[0], add(mul(d, 0.4), mul(w, 0.4)));
    let across = mul(w, dist(corners[1], corners[2]) - 0.8);
    let glass = site.paint(Trim::Window, 0);
    let mut roof = body.flat_data();
    roof[3] = 1;
    for k in 0..teeth as u32 {
        let foot = add(from, mul(d, each * f64::from(k)));
        let end = add(foot, mul(d, each));
        let l = each.hypot(rise);
        let slope = [d[0] * rise / l, each / l, d[1] * rise / l];
        let corner = |p: P2, y: f64, uv: [f64; 2]| Vertex {
            at: [p[0], y, p[1]],
            normal: slope,
            uv,
            color: roof,
        };
        let wide = crate::geo::len(across);
        for t in quad([
            corner(foot, body.top + rise, [0.0, l]),
            corner(add(foot, across), body.top + rise, [wide, l]),
            corner(add(end, across), body.top, [wide, 0.0]),
            corner(end, body.top, [0.0, 0.0]),
        ]) {
            block.draw(Surface::Roof, t);
        }
        Shelf {
            a: foot,
            b: add(foot, across),
            outward: mul(d, -1.0),
            out: [0.0, 0.0],
            y: [body.top, body.top + rise],
            v0: body.top - 0.4,
        }
        .emit(block, Surface::Trim, FRONT, glass);
        for (base, k) in [(foot, -1.0), (add(foot, across), 1.0)] {
            let v = |p: P2, y: f64, u: f64| Vertex {
                at: [p[0], y, p[1]],
                normal: [w[0] * k, 0.0, w[1] * k],
                uv: [u, y - body.street],
                color: brick,
            };
            block.draw(
                Surface::Trim,
                [
                    v(base, body.top, 0.0),
                    v(add(base, mul(d, each)), body.top, each),
                    v(base, body.top + rise, 0.0),
                ],
            );
        }
    }
}

/// The round roof of a shed.
fn vault(site: &Site, block: &mut BlockBuilder) {
    const PIECES: usize = 7;
    let body = site.body;
    let Some(corners) = body.frame() else {
        dressing::rooftop(body, site.style(), block);
        return;
    };
    let (long, short) = (sub(corners[1], corners[0]), sub(corners[2], corners[1]));
    let d = unit(long);
    let w = unit(short);
    let half = dist(corners[1], corners[2]) / 2.0 + 0.3;
    let rise = (half * 0.42).min(5.0);
    // Of the circle through the eaves and the ridge.
    let radius = (half * half + rise * rise) / (2.0 * rise);
    let open = (half / radius).asin();
    let y0 = site.top();
    let middle = [
        lerp(corners[0], corners[3], 0.5),
        lerp(corners[1], corners[2], 0.5),
    ];
    let mut color = body.flat_data();
    color[3] = 1;
    let gable = site.paint(Trim::Sheet, 1);
    let rib = |k: usize| {
        let turn = open * (2.0 * k as f64 / PIECES as f64 - 1.0);
        let (s, c) = turn.sin_cos();
        (radius * s, y0 + radius * (c - 1.0) + rise, turn, s, c)
    };
    for k in 0..PIECES {
        let corner = |k: usize, end: usize| {
            let (s, y, turn, n, up) = rib(k);
            let p = add(middle[end], mul(w, s));
            let along = dist(middle[0], middle[1]) * end as f64;
            Vertex {
                at: [p[0], y, p[1]],
                normal: [w[0] * n, up, w[1] * n],
                uv: [along, turn * radius],
                color,
            }
        };
        for t in quad([
            corner(k, 0),
            corner(k, 1),
            corner(k + 1, 1),
            corner(k + 1, 0),
        ]) {
            block.draw(Surface::Roof, t);
        }
        for (end, way) in [(0, -1.0), (1, 1.0)] {
            let at = |s: f64, y: f64| {
                let p = add(middle[end], mul(w, s));
                Vertex {
                    at: [p[0], y, p[1]],
                    normal: [d[0] * way, 0.0, d[1] * way],
                    uv: [s, y - body.street],
                    color: gable,
                }
            };
            let ((s0, y1, ..), (s1, y2, ..)) = (rib(k), rib(k + 1));
            for t in quad([at(s0, y0), at(s1, y0), at(s1, y2), at(s0, y1)]) {
                block.draw(Surface::Trim, t);
            }
        }
    }
}

fn walk_up(site: &Site, block: &mut BlockBuilder) {
    // A slab for a hat, and one over the entrance.
    cap(site, 0.22, 0.5, block);
    let y = site.body.street + 2.85;
    let concrete = site.paint(Trim::Concrete, 0);
    for (side, fronts) in site.place.sides.iter().zip(site.place.fronts) {
        if !side.front || side.bay.is_none() || !fronts.is_empty() {
            continue;
        }
        for span in site.groups(side, |k| k % 8 == 0) {
            if site.free(&span, 1.3) {
                let slab = site.shelf(&span, [0.0, 1.2], [y, y + 0.16]);
                slab.emit(block, Surface::Trim, FRONT | ENDS | TOP | BOTTOM, concrete);
            }
        }
    }
}

/// Ribs between the windows, from over the shops to above the roof.
fn ribbed(site: &Site, block: &mut BlockBuilder) {
    let top = site.top();
    let low = site.body.street + GROUND_FLOOR_M + 0.35;
    let wall = site.paint(Trim::Wall, 0);
    for side in site.street_sides() {
        let bays = (side.u[1] - side.u[0]).abs().round() as u32;
        let half = 0.2 / side.bay.unwrap_or(2.4);
        for k in 0..=bays.min(40) {
            let tall = if k % 4 == 0 { 0.9 } else { 0.35 };
            let k = f64::from(k);
            if let Some(span) = site.span(side, k - half, k + half) {
                site.shelf(&span, [-0.1, 0.3], [low, top + tall]).emit(
                    block,
                    Surface::Trim,
                    FRONT | ENDS | TOP,
                    wall,
                );
            }
        }
    }
    let y = site.body.street + GROUND_FLOOR_M;
    site.mouldings(&[(y - 0.1, y + 0.35, 0.42)], block);
}

/// Slabs against the sun, one to a floor.
fn band(site: &Site, block: &mut BlockBuilder) {
    /// Above this storey nobody sees the top of one.
    const UNSEEN: u32 = 4;
    let color = site.paint(Trim::Moulding, 0);
    let deep = 0.35 + 0.1 * f64::from(site.built.pick(4));
    for side in site.street_sides() {
        let whole = site.whole(side);
        if !site.free(&whole, deep + 0.3) {
            continue;
        }
        for level in 1..=site.levels() {
            let y = site.floor(level);
            let shelf = site.shelf(&whole, [0.0, deep], [y - 0.14, y]);
            let faces = FRONT | BOTTOM | ENDS | if level < UNSEEN { TOP } else { 0 };
            shelf.emit(block, Surface::Trim, faces, color);
        }
    }
}

fn neoclassic(site: &Site, block: &mut BlockBuilder) {
    let top = site.top();
    let base = site.body.street + GROUND_FLOOR_M;
    let storey = site.style().storey();
    let last = f64::from(site.levels().saturating_sub(2)) * storey;
    let rows = [
        (top - 0.35, top, 0.6),
        (top - 0.7, top - 0.35, 0.3),
        (base + last - 0.18, base + last + 0.16, 0.32),
        (base + 2.0 * storey - 0.16, base + 2.0 * storey + 0.12, 0.28),
        (base - 0.15, base + 0.15, 0.3),
    ];
    site.mouldings(&rows, block);
}

/// Glass from the railing to the slab above, in the flats that closed theirs.
fn veranda(site: &Site, block: &mut BlockBuilder) {
    let deep = site.built.balcony_depth();
    for side in site.street_sides() {
        for span in site.groups(side, |k| site.built.balcony(k)) {
            if !site.free(&span, deep + 0.5) {
                continue;
            }
            for level in 0..site.levels() {
                let which = VERANDA + 100 * (span.u[0] as u64 + 1) + u64::from(level);
                if site.luck(which) > 0.45 {
                    continue;
                }
                let y = site.floor(level);
                // Each has lamps of its own.
                let glass = site.paint(Trim::Window, 1 + (site.luck(which + 7) * 254.0) as u8);
                Shelf {
                    v0: y,
                    ..site.shelf(&span, [0.1, deep - 0.06], [y + 1.08, y + 2.96])
                }
                .emit(block, Surface::Trim, FRONT | ENDS, glass);
            }
        }
    }
    cap(site, 0.3, 0.1, block);
}

/// The edge of each floor of cars.
fn car_park(site: &Site, block: &mut BlockBuilder) {
    let concrete = site.paint(Trim::Concrete, 0);
    for side in site.street_sides() {
        let whole = site.whole(side);
        for level in 0..site.levels() {
            let y = site.floor(level);
            let shelf = site.shelf(&whole, [0.0, 0.18], [y - 0.25, y + 0.85]);
            shelf.emit(block, Surface::Trim, FRONT | ENDS | TOP | BOTTOM, concrete);
        }
    }
}

/// A square on legs with a letter on it.
fn helipad(site: &Site, crown: &Body, block: &mut BlockBuilder) {
    let bounds = crown.bounds;
    let middle = lerp(bounds.min, bounds.max, 0.5);
    let room = (bounds.max[0] - bounds.min[0]).min(bounds.max[1] - bounds.min[1]);
    let half = (room * 0.42).clamp(4.0, 8.0);
    let along = crown.longest_side();
    let across = right(along);
    let y = crown.top + 2.4;
    let color = site.paint(Trim::Helipad, 0);
    let steel = site.paint(Trim::Metal, 0);
    let point = |i: f64, j: f64| add(middle, add(mul(along, i * half), mul(across, j * half)));
    let v = |i: f64, j: f64| {
        let p = point(i, j);
        Vertex {
            at: [p[0], y, p[1]],
            normal: [0.0, 1.0, 0.0],
            uv: [i, j],
            color,
        }
    };
    for t in quad([v(-1.0, -1.0), v(1.0, -1.0), v(1.0, 1.0), v(-1.0, 1.0)]) {
        block.draw(Surface::Trim, t);
    }
    Shelf {
        a: point(-1.0, -1.0),
        b: point(1.0, -1.0),
        outward: across,
        out: [0.0, 2.0 * half],
        y: [y - 0.35, y - 0.01],
        v0: y,
    }
    .emit(block, Surface::Trim, FRONT | BACK | ENDS | BOTTOM, steel);
    for (i, j) in [(-0.7, -0.7), (0.7, -0.7), (0.7, 0.7), (-0.7, 0.7)] {
        site.post(
            point(i, j),
            [0.18, 0.18],
            [crown.top, y - 0.3],
            steel,
            block,
        );
    }
}
