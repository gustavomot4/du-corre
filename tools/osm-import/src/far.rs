//! Blocks for the distance: the same surfaces, coarser and without detail.

use dc_world::Surface;

use crate::geo::{P2, Rect};
use crate::ground::{KERB_M, Partition, drape, vertex};
use crate::mesh::{BlockBuilder, Vertex, WHITE, Wall};
use crate::paving::MURKY;
use crate::poly::{self, Shapes};
use crate::terrain::Terrain;

const CELL_M: f64 = 32.0;
/// Hides the cracks against a neighbour with other detail.
const SKIRT_M: f64 = 4.0;

/// `hole` is made by somebody else.
pub fn ground(
    block: &mut BlockBuilder,
    part: &Partition,
    hole: &Shapes,
    bounds: &Rect,
    terrain: &Terrain,
) {
    ground_by(CELL_M, block, part, hole, bounds, terrain);
}

/// The same with triangles of another size.
pub fn ground_by(
    cell: f64,
    block: &mut BlockBuilder,
    part: &Partition,
    hole: &Shapes,
    bounds: &Rect,
    terrain: &Terrain,
) {
    let road = poly::simplify(&part.road, 0.7);
    let rest = poly::subtract(&poly::subtract(&poly::rect(bounds), &road), hole);
    let green = if part.wood.is_empty() {
        part.grass.clone()
    } else {
        // The paths of a forest do not show from afar.
        poly::join(&poly::join(&part.grass, &part.wood), &part.path)
    };
    let green = poly::keep_larger_than(poly::simplify(&green, 2.0), 150.0);
    // A river, not the ponds.
    let water = poly::keep_larger_than(poly::simplify(&part.water, 1.0), 900.0);
    let water = poly::intersect(&poly::subtract(&rest, &green), &water);
    let lining = poly::keep_larger_than(poly::simplify(&part.lining, 1.0), 150.0);
    let lining = poly::intersect(&poly::subtract(&rest, &green), &lining);
    let plain = poly::subtract(&poly::subtract(&rest, &green), &poly::join(&water, &lining));
    let layers = [
        (Surface::Asphalt, road, 0.0),
        (Surface::Grass, poly::intersect(&rest, &green), KERB_M),
        (Surface::Lot, plain, KERB_M),
        (Surface::Water, water, KERB_M),
        (Surface::Concrete, lining, KERB_M),
    ];
    for (surface, shapes, raise) in &layers {
        drape(shapes, bounds, cell, |t| {
            let mut t = t.map(|p| vertex(terrain, p, *raise));
            if *surface == Surface::Water {
                t = t.map(|v| Vertex { color: MURKY, ..v });
            }
            block.draw(*surface, t);
        });
    }
    let corners: [P2; 4] = [
        bounds.min,
        [bounds.max[0], bounds.min[1]],
        bounds.max,
        [bounds.min[0], bounds.max[1]],
    ];
    for k in 0..4 {
        let (a, b) = (corners[k], corners[(k + 1) % 4]);
        let outward = [[0.0, -1.0], [1.0, 0.0], [0.0, 1.0], [-1.0, 0.0]][k];
        let steps = 8;
        for s in 0..steps {
            let at = |s: usize| crate::geo::lerp(a, b, s as f64 / steps as f64);
            let (p, q) = (at(s), at(s + 1));
            let top = [terrain.height(p) + KERB_M, terrain.height(q) + KERB_M];
            let wall = Wall {
                a: p,
                b: q,
                bottom: top.map(|h| h - SKIRT_M),
                top,
                normal: outward,
                u: [0.0, CELL_M],
                v0: top,
                color: WHITE,
            };
            for t in wall.triangles() {
                block.draw(Surface::Lot, t);
            }
        }
    }
}
