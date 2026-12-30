//! Streets below the ground: down between two walls that are open to the sky, in
//! through a portal and on in a tube with a floor, walls, a ceiling and lamps.
//! They are decks like those of a bridge, only that the ground stays above them.

use super::*;
use crate::buildings::Kind;
use crate::dressing::{self, Trim};
use crate::landmarks::Landmark;
use crate::landmarks::park::Finish;
use crate::streets::Sunk;

/// From the road to the ceiling, m.
const HEAD_M: f64 = 5.0;
/// From the road of a tube up to the ground above it, m.
const DEPTH_M: f64 = 6.4;
/// Between a wall and what it holds back.
const LEDGE_M: f64 = 0.25;
/// Thickness of the beam over a portal, m.
const BEAM_M: f64 = 0.6;
/// This much of a tube is drawn in the blocks far away, m.
const GLIMPSE_M: f64 = 30.0;
/// Two decks that touch are this near to each other, m.
const SHARED_M: f64 = 0.1;

/// The part of a tunnel with a roof.
#[derive(Debug)]
pub struct Tube {
    shape: Shapes,
    rings: Vec<Vec<Vec<P2>>>,
    /// Where one drives in or out: the middle of the road, the way in and half
    /// of the opening.
    portals: Vec<(P2, P2, f64)>,
    /// What one can see of it from afar, through the portals.
    glimpse: Shapes,
    walls: Outline,
    kerbs: Outline,
}

/// The outline of something that several decks share, as where one tube leaves
/// another. Each deck draws a part of it.
#[derive(Debug, Default)]
struct Outline {
    all: Shapes,
    own: Vec<Vec<Vec<P2>>>,
    /// Of the decks that come first and take what is on both.
    before: Vec<Vec<Vec<P2>>>,
}

impl Outline {
    fn of(parts: &[Shapes], k: usize) -> Self {
        let near = |shapes: &Shapes| poly::offset(shapes, SHARED_M);
        let rings = |shapes: &Shapes| near(shapes).iter().map(poly::to_rings).collect();
        Self {
            all: match parts {
                [alone] => alone.clone(),
                _ => poly::close(&poly::union(&parts.concat()), SHARED_M),
            },
            own: rings(&parts[k]),
            before: parts[..k].iter().flat_map(rings).collect(),
        }
    }

    fn is_mine(&self, p: P2) -> bool {
        let on = |list: &[Vec<Vec<P2>>]| list.iter().any(|r| crate::geo::inside(p, r));
        on(&self.own) && !on(&self.before)
    }
}

impl Tube {
    pub fn holds(&self, p: P2) -> bool {
        self.rings.iter().any(|r| crate::geo::inside(p, r))
    }

    fn at_a_portal(&self, p: P2) -> bool {
        self.portals.iter().any(|(at, way, half)| {
            let v = sub(p, *at);
            let along = v[0] * way[0] + v[1] * way[1];
            along.abs() < 0.08 && dist(p, *at) < half + 0.5
        })
    }
}

/// Edges below the ground that touch each other.
pub fn systems(net: &Network, map: &Rect) -> Vec<Vec<usize>> {
    let mut left: Vec<usize> = (0..net.edges.len())
        .filter(|i| net.edges[*i].sunk.is_some())
        .filter(|i| Rect::around(&net.edges[*i].points).overlaps(map))
        .collect();
    let mut out = Vec::new();
    while let Some(first) = left.pop() {
        let mut own = vec![first];
        let mut k = 0;
        while k < own.len() {
            let e = &net.edges[own[k]];
            let ends = [e.start, e.end];
            let touches = |i: &usize| {
                let o = &net.edges[*i];
                ends.contains(&o.start) || ends.contains(&o.end)
            };
            let (more, rest): (Vec<_>, Vec<_>) = left.into_iter().partition(touches);
            own.extend(more);
            left = rest;
            k += 1;
        }
        own.sort_unstable();
        out.push(own);
    }
    out
}

/// Heights along each edge: from the ground down, below everything in the tube.
pub fn profile(net: &Network, terrain: &Terrain, edges: &[usize]) -> BTreeMap<usize, Vec<f64>> {
    let mut unknowns = Unknowns::new(net, terrain, edges, -DEPTH_M);
    let level = abreast(net, &courses(net, edges), &unknowns.index);
    unknowns.fixed.extend(level);
    let mut limits: BTreeMap<usize, f64> = BTreeMap::new();
    for (i, list) in &unknowns.index {
        let e = &net.edges[*i];
        if e.sunk != Some(Sunk::Tube) {
            continue;
        }
        for (k, unknown) in list.iter().enumerate() {
            let (p, d, half) = e.at(e.along[k]);
            let across = mul(right(d), half + side_strip(e));
            let lowest = [-1.0, 0.0, 1.0]
                .map(|t| terrain.height(add(p, mul(across, t))))
                .into_iter()
                .fold(f64::MAX, f64::min);
            let limit = limits.entry(*unknown).or_insert(f64::MAX);
            *limit = limit.min(lowest - DEPTH_M);
        }
    }
    let mut heights = vec![0.0; unknowns.places.len()];
    let mut active: BTreeMap<usize, bool> = limits.keys().map(|k| (*k, false)).collect();
    for _ in 0..40 {
        let mut system = Small::new(heights.len());
        for (parts, target, weight) in &unknowns.fixed {
            system.term(parts, *target, *weight);
        }
        for (k, _) in active.iter().filter(|(_, on)| **on) {
            system.term(&[(*k, 1.0)], limits[k], 300.0);
        }
        heights = system.solve();
        let mut changed = false;
        for (k, on) in &mut active {
            let wanted = heights[*k] > limits[k] + if *on { 0.0 } else { 0.05 };
            changed |= wanted != *on;
            *on = wanted;
        }
        if !changed {
            break;
        }
    }
    unknowns
        .index
        .into_iter()
        .map(|(i, list)| (i, list.iter().map(|k| heights[*k]).collect()))
        .collect()
}

/// Puts the roofs on the decks of one system. Where one leaves another they have
/// one road and one wall around both.
pub fn cover(net: &Network, decks: &mut [Deck]) {
    let all: Shapes = decks.iter().flat_map(|d| d.road.clone()).collect();
    let all = poly::close(&poly::union(&all), SHARED_M);
    for deck in decks.iter_mut() {
        // The bends of a road closed that much are not worth a triangle.
        let more = poly::intersect(&deck.walk, &all);
        let more = poly::keep_larger_than(more, 0.5);
        if !more.is_empty() {
            deck.road = poly::simplify(&poly::join(&deck.road, &more), 0.02);
            deck.walk = poly::subtract(&deck.walk, &deck.road);
        }
        deck.cover(net);
    }
    let roads: Vec<Shapes> = decks.iter().map(|d| d.road.clone()).collect();
    let roofed = |d: &Deck| d.tube.as_ref().map(|t| t.shape.clone()).unwrap_or_default();
    let roofed: Vec<Shapes> = decks.iter().map(roofed).collect();
    for (k, deck) in decks.iter_mut().enumerate() {
        if let Some(tube) = &mut deck.tube {
            tube.walls = Outline::of(&roofed, k);
            tube.kerbs = Outline::of(&roads, k);
        }
    }
}

impl Deck {
    /// Puts the roof on, where the edges say so.
    fn cover(&mut self, net: &Network) {
        let mut open = Shapes::new();
        let mut portals = Vec::new();
        for i in &self.edges {
            let e = &net.edges[*i];
            if e.sunk != Some(Sunk::Tube) {
                ribbon(e, 0.0, e.length(), side_strip(e) + 1.0, &mut open);
                continue;
            }
            for (slot, node) in [e.start, e.end].into_iter().enumerate() {
                let opens = |(j, _): &(usize, bool)| net.edges[*j].sunk == Some(Sunk::Open);
                if net.nodes[node].ends.iter().any(opens) {
                    let (p, d, half) = e.at(if slot == 0 { 0.0 } else { e.length() });
                    let way = if slot == 0 { d } else { mul(d, -1.0) };
                    portals.push((p, way, half + side_strip(e)));
                }
            }
        }
        let whole = poly::join(&self.road, &self.walk);
        let shape = poly::subtract(&whole, &poly::close(&poly::union(&open), 2.0));
        let mouths: Shapes = portals
            .iter()
            .map(|(p, ..)| {
                let [x, z] = *p;
                let r = GLIMPSE_M;
                poly::piece(&[
                    [x - r, z - r],
                    [x + r, z - r],
                    [x + r, z + r],
                    [x - r, z + r],
                ])
            })
            .collect();
        let tube = Tube {
            glimpse: poly::intersect(&shape, &poly::union(&mouths)),
            rings: shape.iter().map(poly::to_rings).collect(),
            shape,
            portals,
            walls: Outline::default(),
            kerbs: Outline::default(),
        };
        self.tube = Some(tube);
        // For everybody else there is only the part they can see from above.
        self.outline = self
            .in_the_open(&whole)
            .iter()
            .map(poly::to_rings)
            .collect();
    }

    /// What of a piece of this deck has no roof.
    pub(super) fn in_the_open(&self, shapes: &Shapes) -> Shapes {
        match &self.tube {
            Some(tube) => poly::subtract(shapes, &tube.shape),
            None => shapes.clone(),
        }
    }

    pub(super) fn emit_sunk(
        &self,
        tube: &Tube,
        paving: &Paving,
        block: &mut BlockBuilder,
        cell: &Rect,
        terrain: &Terrain,
        detail: bool,
    ) {
        let clip = poly::rect(cell);
        let coarse = |s: Shapes| if detail { s } else { poly::simplify(&s, 0.2) };
        let step = if detail { CELL_M } else { 32.0 };
        let put = |block: &mut BlockBuilder, surface: Surface, solid: Surface, t: [Vertex; 3]| {
            block.draw(surface, t);
            if detail {
                block.collide(solid, t);
            }
        };
        let paint = |finish: Finish| {
            dressing::paint(
                Landmark::Tunnel as u8,
                Trim::Park,
                finish as u8,
                Kind::Landmark,
            )
        };
        let road = coarse(poly::intersect(&self.road, &clip));
        let walk = coarse(poly::intersect(&self.walk, &clip));
        for (surface, shapes, raise) in [
            (Surface::Asphalt, &road, 0.0),
            (Surface::Sidewalk, &walk, KERB_M),
        ] {
            let seen = if detail { &tube.shape } else { &tube.glimpse };
            let roofed = poly::intersect(shapes, seen);
            let open = poly::subtract(shapes, &tube.shape);
            for (shapes, inside) in [(&open, false), (&roofed, true)] {
                drape(shapes, cell, step, |t| {
                    let laid = if surface == Surface::Asphalt {
                        paving.road(t, true)
                    } else {
                        paving.walk(t, None, true)
                    };
                    let finish = if surface == Surface::Asphalt {
                        Finish::TubeRoad
                    } else {
                        Finish::TubeSide
                    };
                    let corner = |k: usize| Vertex {
                        uv: laid[k].0,
                        color: if inside { paint(finish) } else { laid[k].1 },
                        ..vertex(&self.surface, t[k], raise)
                    };
                    let shown = if inside { Surface::Trim } else { surface };
                    put(block, shown, surface, [corner(0), corner(1), corner(2)]);
                    if inside {
                        let above = |k: usize| Vertex {
                            normal: [0.0, -1.0, 0.0],
                            uv: laid[k].0,
                            color: paint(Finish::TubeTop),
                            ..vertex(&self.surface, t[k], HEAD_M)
                        };
                        let ceiling = [above(0), above(1), above(2)];
                        put(block, Surface::Trim, Surface::Concrete, ceiling);
                    }
                });
            }
        }
        if detail {
            let road = poly::intersect(&tube.kerbs.all, &clip);
            kerbs(&road, cell, &self.surface, true, |wall| {
                let middle = lerp(wall.a, wall.b, 0.5);
                if tube.kerbs.is_mine(middle) && !self.on_landing(middle) {
                    for t in along_street(wall, paving, true).triangles() {
                        block.both(Surface::Kerb, Surface::Sidewalk, t);
                    }
                }
            });
        }
        let whole = poly::join(&road, &walk);
        let roofed = coarse(poly::intersect(&tube.walls.all, &clip));
        let roofed = if detail {
            roofed
        } else {
            poly::intersect(&roofed, &tube.glimpse)
        };
        kerbs(&roofed, cell, &self.surface, detail, |edge| {
            let middle = lerp(edge.a, edge.b, 0.5);
            if tube.at_a_portal(middle) || !tube.walls.is_mine(middle) {
                return;
            }
            let wall = Wall {
                bottom: edge.bottom.map(|h| h - 0.1),
                top: edge.bottom.map(|h| h + HEAD_M),
                v0: edge.bottom,
                color: paint(Finish::TubeWall),
                ..edge
            };
            for t in wall.triangles() {
                put(block, Surface::Trim, Surface::Concrete, t);
            }
        });
        let open = poly::subtract(&whole, &tube.shape);
        kerbs(&open, cell, &self.surface, detail, |edge| {
            let middle = lerp(edge.a, edge.b, 0.5);
            if tube.at_a_portal(middle) || self.on_seam(middle) {
                return;
            }
            let ground = [edge.a, edge.b].map(|p| terrain.height(p) + KERB_M);
            let top: [f64; 2] =
                std::array::from_fn(|k| ground[k].max(edge.bottom[k] + KERB_M) + RAIL_M);
            let shift = |p: P2| add(p, mul(edge.normal, LEDGE_M));
            let (ia, ib) = (shift(edge.a), shift(edge.b));
            let inner = Wall {
                a: ia,
                b: ib,
                bottom: edge.bottom.map(|h| h - 0.1),
                top,
                v0: edge.bottom,
                ..edge
            };
            let outer = Wall {
                bottom: std::array::from_fn(|k| ground[k].min(edge.bottom[k]) - 0.6),
                top,
                normal: mul(edge.normal, -1.0),
                v0: ground,
                ..edge
            };
            for t in inner.triangles().into_iter().chain(outer.triangles()) {
                put(block, Surface::Concrete, Surface::Concrete, t);
            }
            let cap = |p: P2, y: f64| Vertex {
                at: [p[0], y, p[1]],
                normal: [0.0, 1.0, 0.0],
                uv: p,
                color: WHITE,
            };
            for t in quad([
                cap(edge.a, top[0]),
                cap(edge.b, top[1]),
                cap(ib, top[1]),
                cap(ia, top[0]),
            ]) {
                put(block, Surface::Concrete, Surface::Concrete, t);
            }
        });
        for (p, way, half) in tube.portals.iter().filter(|(p, ..)| cell.contains(*p)) {
            let across = mul(right(*way), *half);
            let sides = [sub(*p, across), add(*p, across)];
            let ground = sides.map(|q| terrain.height(q) + KERB_M);
            let low = sides.map(|q| self.surface.height(q) + HEAD_M);
            let top = [ground[0].max(ground[1]) + RAIL_M; 2];
            let back = sides.map(|q| add(q, mul(*way, BEAM_M)));
            let wall = |[a, b]: [P2; 2], bottom: [f64; 2], normal: P2| Wall {
                a,
                b,
                bottom,
                top,
                normal,
                u: [0.0, 2.0 * half],
                v0: low,
                color: WHITE,
            };
            let face = wall(sides, low, mul(*way, -1.0));
            let rear = wall(back, ground.map(|h| h - 0.6), *way);
            for t in face.triangles().into_iter().chain(rear.triangles()) {
                put(block, Surface::Concrete, Surface::Concrete, t);
            }
            let cap = |p: P2| Vertex {
                at: [p[0], top[0], p[1]],
                normal: [0.0, 1.0, 0.0],
                uv: p,
                color: WHITE,
            };
            for t in quad([cap(sides[0]), cap(sides[1]), cap(back[1]), cap(back[0])]) {
                put(block, Surface::Concrete, Surface::Concrete, t);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tests::sketch;

    #[test]
    fn no_wall_stands_where_a_tube_leaves_another() {
        let street = "highway=trunk lanes=2 oneway=yes";
        let tube = "highway=trunk lanes=2 oneway=yes bridge=yes sunk=tube";
        let open = "highway=trunk lanes=2 oneway=yes bridge=yes sunk=open";
        let link = "highway=trunk_link lanes=2 oneway=yes bridge=yes sunk=tube";
        let net = sketch(&[
            (street, &[[-420.0, 0.0], [-340.0, 0.0]]),
            (open, &[[-340.0, 0.0], [-160.0, 0.0]]),
            (tube, &[[-160.0, 0.0], [0.0, 0.0]]),
            (tube, &[[0.0, 0.0], [160.0, 0.0]]),
            (link, &[[0.0, 0.0], [60.0, 12.0], [160.0, 60.0]]),
        ]);
        let map = Rect::around(&[[-420.0, -90.0], [420.0, 90.0]]);
        let decks = Decks::build(&net, &Terrain::sample(&map, |_| 0.0));
        assert_eq!(decks.list.len(), 2);
        // Both are open to each other, and at one height there.
        assert!(decks.list.iter().all(|d| !d.forks.is_empty()));
        let step = decks.top(0, [20.0, 3.0]) - decks.top(1, [20.0, 3.0]);
        assert!(step.abs() < 0.1, "{step}");
    }

    /// Down, below a street that stays where it is, and up again.
    fn tunnel() -> (Network, Terrain) {
        let street = "highway=trunk lanes=2 oneway=yes";
        let open = "highway=trunk lanes=2 oneway=yes bridge=yes sunk=open";
        let tube = "highway=trunk lanes=2 oneway=yes bridge=yes sunk=tube";
        let net = sketch(&[
            (street, &[[-420.0, 0.0], [-340.0, 0.0]]),
            (open, &[[-340.0, 0.0], [-160.0, 0.0]]),
            (tube, &[[-160.0, 0.0], [160.0, 0.0]]),
            (open, &[[160.0, 0.0], [340.0, 0.0]]),
            (street, &[[340.0, 0.0], [420.0, 0.0]]),
            ("highway=primary lanes=2", &[[0.0, -90.0], [0.0, 90.0]]),
        ]);
        let map = Rect::around(&[[-420.0, -90.0], [420.0, 90.0]]);
        (net, Terrain::sample(&map, |_| 0.0))
    }

    #[test]
    fn a_tunnel_goes_down_gently_and_stays_below_everything() {
        let (net, terrain) = tunnel();
        let decks = Decks::build(&net, &terrain);
        assert!(decks.needs.is_empty());
        let deck = decks.list.iter().find(|d| d.tube.is_some());
        let height = |x: i32| deck.map_or(0.0, |d| d.surface.height([f64::from(x), 0.0]));
        for x in -335..335 {
            assert!((height(x + 1) - height(x)).abs() < 0.12, "steep at {x}");
        }
        for x in -160..=160 {
            assert!(height(x) < 0.2 - DEPTH_M, "{} at {x}", height(x));
        }
    }

    #[test]
    fn the_ground_is_open_above_the_ramp_and_whole_above_the_tube() {
        let (net, terrain) = tunnel();
        let decks = Decks::build(&net, &terrain);
        let mouths = decks.mouths(&net, &terrain);
        let open = |p: P2| {
            mouths
                .iter()
                .any(|s| crate::geo::inside(p, &poly::to_rings(s)))
        };
        assert!(open([-200.0, 0.0]) && open([200.0, 2.0]));
        assert!(!open([-150.0, 0.0]) && !open([0.0, 0.0]) && !open([-200.0, 9.0]));
        assert!(decks.covers([-200.0, 0.0], 0.0) && !decks.covers([0.0, 0.0], 0.0));
    }
}
