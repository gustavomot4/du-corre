//! A street with one building of each typology, side by side.
//! `TYPOLOGIES=folder cargo test one_of_each` leaves it there as a map, to be
//! photographed.

#![allow(clippy::unwrap_used)]

use std::sync::LazyLock;

use dc_world::Surface;

use crate::build::{self, World};
use crate::buildings::Kind;
use crate::geo::P2;
use crate::shop_tests::Sketch;
use crate::tests::painted;
use crate::typology::{Quarters, Typology};

/// Low ones by one street and tall ones by another, from the west, all of them
/// with the sun on their face.
struct Lot {
    typology: Typology,
    /// Corners of the plan.
    from: P2,
    to: P2,
    levels: u32,
}

const STREETS_Z: [f64; 2] = [60.0, -130.0];

fn lots() -> Vec<Lot> {
    let mut out = Vec::new();
    let mut x = [-215.0, -238.0];
    for typology in Typology::ALL {
        let (side, wide, deep, levels) = match typology {
            Typology::Gable => (0, 9.0, 13.0, 2),
            Typology::Row => (0, 20.0, 11.0, 2),
            Typology::Palacete => (0, 16.0, 13.0, 2),
            Typology::SelfBuilt => (0, 10.0, 12.0, 3),
            Typology::Modern => (0, 18.0, 13.0, 2),
            Typology::Seventies => (0, 13.0, 12.0, 2),
            Typology::Deco => (0, 16.0, 16.0, 2),
            Typology::Eclectic => (0, 16.0, 16.0, 3),
            Typology::Clad => (0, 18.0, 16.0, 3),
            Typology::Steel => (0, 14.0, 16.0, 3),
            Typology::Brickworks => (0, 34.0, 24.0, 2),
            Typology::Shed => (0, 26.0, 24.0, 2),
            Typology::WalkUp => (0, 24.0, 14.0, 5),
            Typology::Housing => (1, 28.0, 13.0, 9),
            Typology::CarPark => (1, 30.0, 20.0, 9),
            Typology::Mirror | Typology::Finned => (1, 28.0, 24.0, 22),
            Typology::Brise => (1, 28.0, 20.0, 15),
            _ => (1, 25.0, 18.0, 17),
        };
        let back = if side == 0 && typology.kind() == Kind::House {
            13.0
        } else {
            11.0
        };
        let near = STREETS_Z[side] + back;
        out.push(Lot {
            typology,
            from: [x[side], near],
            to: [x[side] + wide, near + deep],
            levels,
        });
        x[side] += wide + if side == 0 { 5.0 } else { 10.0 };
    }
    assert!(x[0] < 250.0 && x[1] < 250.0, "{x:?}");
    out
}

fn tag(typology: Typology) -> &'static str {
    match typology.kind() {
        Kind::House => "house",
        Kind::Shop => "retail",
        Kind::Apartments => "apartments",
        Kind::Office => "office",
        _ => "warehouse",
    }
}

fn make() -> World {
    let mut s = Sketch::new();
    // The names are those of the places where the first area starts.
    for (z, name) in STREETS_Z
        .into_iter()
        .zip(["Avenida Paulista", "Rua Haddock Lobo"])
    {
        let tags = [("name", name), ("highway", "tertiary")];
        s.way(&[[-255.0, z], [255.0, z]], &tags);
    }
    let corner = [("name", "Rua Augusta"), ("highway", "residential")];
    s.way(&[[253.0, -240.0], [253.0, -180.0]], &corner);
    let mut places = Vec::new();
    for lot in lots() {
        // Whole metres, so that no storey is rounded away.
        let metres = format!("{:.1}", f64::from(lot.levels) * 3.1 + 0.6);
        let tags = [("building", tag(lot.typology)), ("height", &metres)];
        s.house(lot.from, lot.to, &tags);
        let across = |k: usize| [lot.from[k], lot.to[k]];
        places.push((lot.typology, across(0), across(1)));
    }
    s.world(|_| 780.0, &Quarters::one_each(&places))
}

static WORLD: LazyLock<World> = LazyLock::new(make);

#[test]
fn one_of_each_stands_in_its_lot() {
    /// Eaves, cornices and balconies over the garden.
    const OUT_M: f64 = 2.6;
    /// Over the walls: chimneys, crowns and tanks.
    const UP_M: f64 = 26.0;
    const FENCE_M: f64 = 3.9;
    if let Some(folder) = std::env::var_os("TYPOLOGIES") {
        let files = build::files(&WORLD).unwrap();
        build::write(&files, std::path::Path::new(&folder)).unwrap();
    }
    let surfaces = [Surface::Facade, Surface::Trim, Surface::Roof, Surface::Bars];
    for lot in lots() {
        let of = |blocks, surface| {
            let mine = |c: [u8; 4]| match surface {
                // Trims tell the kind in the last channel, but for names.
                Surface::Trim | Surface::Bars => c[3] == lot.typology.code() as u8,
                _ => c[1] & 15 == lot.typology.code() as u8,
            };
            let number = lot.typology as u8 % 8;
            let all = painted(blocks, surface).into_iter();
            all.filter(move |(at, _, c)| {
                let x = (at[0][0] + at[1][0] + at[2][0]) / 3.0;
                mine(*c) && c[0] >> 5 == number && x > lot.from[0] - 5.0 && x < lot.to[0] + 5.0
            })
            .collect::<Vec<_>>()
        };
        let id = lot.typology.id();
        assert!(
            !of(&WORLD.full, Surface::Facade).is_empty(),
            "no walls: {id}"
        );
        assert!(!of(&WORLD.full, Surface::Roof).is_empty(), "no roof: {id}");
        let mut near = 0;
        for surface in surfaces {
            for (at, _, _) in of(&WORLD.full, surface) {
                near += 1;
                for p in at {
                    let away = (0..2).map(|k| {
                        let p = [p[0], p[2]][k];
                        (lot.from[k] - p).max(p - lot.to[k])
                    });
                    let away = away.fold(f64::MIN, f64::max);
                    // The wall of its garden stands by the sidewalk.
                    let fence = away > 1.0 && p[1] < FENCE_M;
                    assert!(away < OUT_M || fence, "{id}: {p:?} is {away:.1} m out");
                    let top = f64::from(lot.levels) * 3.1 + UP_M;
                    assert!(p[1].is_finite() && p[1] < top, "{id}: {p:?}");
                }
            }
        }
        // As heavy as a building of the plain ways, at most.
        let floor = f64::from(lot.levels) * (lot.to[0] - lot.from[0]);
        assert!(
            (near as f64) < 500.0 + 14.0 * floor,
            "{id}: {near} triangles"
        );
        let far: usize = surfaces.map(|s| of(&WORLD.far, s).len()).iter().sum();
        assert!(far <= 60, "{id}: {far} triangles from afar");
    }
}
