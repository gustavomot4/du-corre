//! Streets of shops over a made-up neighbourhood: an avenue with rows of them, a
//! street for people only, and a street of houses.

#![allow(clippy::unwrap_used)]

use std::collections::{BTreeSet, HashMap};
use std::fmt::Write;
use std::sync::LazyLock;

use dc_world::{Block, Shops, Surface};

use crate::build::{self, World};
use crate::buildings::{BRAND, Kind, NIGHT_LIFE, SHOP};
use crate::dem::Raster;
use crate::dressing::{CROSS, Trim};
use crate::geo::{P2, Projection, Region, add, dist, dot, mul, right, sub, unit};
use crate::osm::Osm;
use crate::tests::{AS_IS, facades, hillside, painted};
use crate::trades::{SAME_ADVERT_M, SAME_BRAND_M};
use crate::typology::Quarters;
use crate::verify::Probe;

const REGION: Region = Region::new(-1, 0, -1, 0);

/// Writes streets and buildings in the format of the map.
pub struct Sketch {
    projection: Projection,
    xml: String,
    next: i64,
}

impl Sketch {
    pub fn new() -> Self {
        Self {
            projection: Projection::new(build::ORIGIN.0, build::ORIGIN.1),
            xml: "<osm>".into(),
            next: 1,
        }
    }

    /// The world over a ground as high as `height` says.
    pub fn world(mut self, height: impl Fn(P2) -> f64, quarters: &Quarters) -> World {
        self.xml += "</osm>";
        let osm = Osm::parse(&self.xml, self.projection).unwrap();
        let (origin, n) = ([-600.0, -600.0], 41);
        let at = |k: usize, i: usize| origin[i] + 30.0 * k as f64;
        let values = (0..n * n).map(|k| height([at(k % n, 0), at(k / n, 1)]));
        let raster = Raster {
            origin,
            step: [30.0, 30.0],
            nx: n,
            nz: n,
            values: values.collect(),
        };
        build::assemble_for_tests(osm, &raster, self.projection, REGION, &AS_IS, quarters).unwrap()
    }

    pub fn way(&mut self, points: &[P2], tags: &[(&str, &str)]) {
        let first = self.next;
        for p in points {
            let (lat, lon) = self.projection.to_geographic(*p);
            let id = self.next;
            write!(
                self.xml,
                r#"<node id="{id}" lat="{lat:.9}" lon="{lon:.9}"/>"#
            )
            .unwrap();
            self.next += 1;
        }
        let id = self.next;
        self.next += 1;
        write!(self.xml, r#"<way id="{id}">"#).unwrap();
        let closed = tags.iter().any(|t| t.0 == "building").then_some(first);
        for n in (first..id).chain(closed) {
            write!(self.xml, r#"<nd ref="{n}"/>"#).unwrap();
        }
        for (k, v) in tags {
            write!(self.xml, r#"<tag k="{k}" v="{v}"/>"#).unwrap();
        }
        self.xml += "</way>";
    }

    /// From a corner to the opposite one.
    pub fn house(&mut self, a: P2, b: P2, tags: &[(&str, &str)]) {
        self.way(&[a, [b[0], a[1]], b, [a[0], b[1]]], tags);
    }
}

fn make() -> World {
    let mut s = Sketch::new();
    let street = |name: &'static str, kind: &'static str| [("name", name), ("highway", kind)];
    s.way(
        &[[-250.0, 0.0], [250.0, 0.0]],
        &street("Avenida Paulista", "primary"),
    );
    s.way(
        &[[-250.0, 100.0], [250.0, 100.0]],
        &street("Rua Haddock Lobo", "residential"),
    );
    s.way(
        &[[-250.0, -100.0], [250.0, -100.0]],
        &street("Rua Direita", "pedestrian"),
    );
    s.way(
        &[[246.0, -60.0], [246.0, 60.0]],
        &street("Rua Augusta", "tertiary"),
    );
    // What the map knows of some of the shops of the avenue.
    let kinds = [
        ("amenity", "pharmacy"),
        ("shop", "hairdresser"),
        ("amenity", "bank"),
        ("shop", "hairdresser"),
        ("amenity", "place_of_worship"),
    ];
    for k in 0..12 {
        let x = -240.0 + 40.0 * f64::from(k);
        let mut tags = vec![("building", "retail"), ("building:levels", "2")];
        tags.extend(kinds.get(k as usize));
        s.house([x, -30.0], [x + 14.0, -14.0], &tags);
        // A tower with a low neighbour, across the avenue.
        let low = [("building", "retail"), ("building:levels", "1")];
        s.house([x, 14.0], [x + 16.0, 30.0], &low);
        let tall = [("building", "apartments"), ("building:levels", "12")];
        s.house([x + 16.5, 14.0], [x + 32.0, 34.0], &tall);
        let old = [("building", "commercial"), ("building:levels", "3")];
        s.house([x, -92.0], [x + 14.0, -80.0], &old);
    }
    for k in 0..48 {
        let x = -240.0 + 10.0 * f64::from(k);
        let tags = [("building", "house"), ("building:levels", "2")];
        s.house([x, 108.0], [x + 9.0, 118.0], &tags);
        s.house([x, 82.0], [x + 9.0, 92.0], &tags);
    }
    s.world(hillside, &Quarters::default())
}

static WORLD: LazyLock<World> = LazyLock::new(make);
static SHOPS: LazyLock<Shops> = LazyLock::new(|| Shops::shipped().unwrap());

/// Something flat and upright: a front, a panel or a blade.
#[derive(Debug, Clone, Copy)]
struct Face {
    ends: [P2; 2],
    y: [f64; 2],
    outward: P2,
    color: [u8; 4],
    uv: [f32; 2],
}

impl Face {
    fn middle(&self) -> P2 {
        mul(add(self.ends[0], self.ends[1]), 0.5)
    }

    fn sells(&self) -> &str {
        if self.color[1] & BRAND != 0 {
            return &SHOPS.brands[usize::from(self.color[2])].id;
        }
        &SHOPS.trade_of(self.color[2]).unwrap().id
    }
}

/// The quads among the triangles, by the pairs that fill the same box.
fn faces(blocks: &[Block], surface: Surface, wanted: impl Fn([u8; 4]) -> bool) -> Vec<Face> {
    let mut out: HashMap<([i64; 6], [u8; 4]), Face> = HashMap::new();
    for (at, uv, color) in painted(blocks, surface) {
        if !wanted(color) {
            continue;
        }
        let side = |f: fn(f64, f64) -> f64, k: usize| at.iter().map(|p| p[k]).fold(at[0][k], f);
        let low = [0, 1, 2].map(|k| side(f64::min, k));
        let high = [0, 1, 2].map(|k| side(f64::max, k));
        let key = [low, high].map(|v| v.map(|v| (v * 50.0).round() as i64));
        let key = [key[0], key[1]].concat().try_into().unwrap();
        // The longest edge on the ground goes from one end to the other.
        let flat = at.map(|p| [p[0], p[2]]);
        let pairs = [(0, 1), (1, 2), (2, 0)].map(|(i, j)| [flat[i], flat[j]]);
        let long = |e: &[P2; 2]| dist(e[0], e[1]);
        let mut ends = pairs[0];
        for p in pairs {
            if long(&p) > long(&ends) {
                ends = p;
            }
        }
        let n = crate::mesh::face_normal(at);
        let outward = unit([n[0], n[2]]);
        if crate::geo::dot(right(sub(ends[1], ends[0])), outward) < 0.0 {
            ends = [ends[1], ends[0]];
        }
        let top = uv
            .iter()
            .fold([0.0f32; 2], |a, u| [a[0].max(u[0]), a[1].max(u[1])]);
        out.insert(
            (key, color),
            Face {
                ends,
                y: [low[1], high[1]],
                outward,
                color,
                uv: top,
            },
        );
    }
    let mut out: Vec<Face> = out.into_values().collect();
    out.sort_by(|a, b| a.middle().partial_cmp(&b.middle()).unwrap());
    out
}

fn fronts(blocks: &[Block]) -> Vec<Face> {
    faces(blocks, Surface::Facade, |c| c[1] & SHOP != 0)
}

fn trims(blocks: &[Block], trim: Trim) -> Vec<Face> {
    faces(blocks, Surface::Trim, |c| c[1] == trim as u8)
}

fn front_at(fronts: &[Face], p: P2) -> &Face {
    let near = |a: &&Face, b: &&Face| dist(a.middle(), p).total_cmp(&dist(b.middle(), p));
    fronts.iter().min_by(near).unwrap()
}

#[test]
fn a_shop_sells_what_the_map_says() {
    let fronts = fronts(&WORLD.full);
    // The five first of the north side of the avenue, by their widest front.
    let sells = |k: i32| -> BTreeSet<&str> {
        let x = -240.0 + 40.0 * f64::from(k);
        let mine = |f: &&Face| {
            let p = f.middle();
            (p[1] + 14.0).abs() < 1.0 && p[0] > x && p[0] < x + 14.0
        };
        fronts.iter().filter(mine).map(Face::sells).collect()
    };
    let any = |k: i32, of: &[&str]| assert!(of.iter().any(|t| sells(k).contains(t)), "{k}");
    any(0, &["farmacia", "toma-que-passa"]);
    any(1, &["salao", "barbearia"]);
    // Another one of the brand may be too near.
    any(2, &["eu-juro", "servico"]);
    any(3, &["salao", "barbearia"]);
    any(4, &["igreja"]);
}

#[test]
fn a_front_seen_from_afar_is_the_same_one_from_near() {
    let near = fronts(&WORLD.full);
    let far = fronts(&WORLD.far);
    assert!(far.len() > 30, "{}", far.len());
    for f in far {
        let same = front_at(&near, f.middle());
        assert!(dist(same.middle(), f.middle()) < 0.05);
        assert_eq!(same.color, f.color);
        assert!((same.y[1] - f.y[1]).abs() < 0.02, "{same:?} {f:?}");
    }
}

#[test]
fn a_street_for_people_has_shops_and_a_house_may_have_one() {
    let fronts = fronts(&WORLD.full);
    let mall = |f: &&Face| (f.middle()[1] + 92.0).abs() < 1.0;
    assert!(fronts.iter().filter(mall).count() >= 12);
    // Paved from one row of shops to the other.
    let probe = Probe::new(&WORLD.full);
    for k in 0..40 {
        let at = [-195.0 + 10.0 * f64::from(k), -100.0 + f64::from(k % 9 - 4)];
        assert_eq!(probe.floors(at)[0].1, Surface::Sidewalk, "{at:?}");
    }
    let homes: Vec<&Face> = fronts
        .iter()
        .filter(|f| f.color[1] & 15 == Kind::House as u8)
        .collect();
    // Of the 96 houses.
    assert!((3..25).contains(&homes.len()), "{}", homes.len());
    for f in homes {
        assert_eq!(f.color[1] & (BRAND | NIGHT_LIFE), 0);
        // Nothing between the sidewalk and the door.
        let step = |m: f64| add(f.middle(), mul(f.outward, m));
        let (door, street) = (step(0.1), step(3.0));
        let floor = probe.floors(door)[0].0;
        assert!(!probe.wall_between(street, door, floor), "{f:?}");
        for y in [Surface::Bars, Surface::Trim] {
            let low = |c: &Face| c.y[0] < floor + 0.8 && c.y[1] > floor + 0.9;
            let across = faces(&WORLD.full, y, |_| true);
            let blocked = across.iter().filter(|c| low(c)).any(|c| {
                let [a, b] = c.ends;
                crosses([door, street], [a, b])
            });
            assert!(!blocked, "{f:?}");
        }
    }
}

fn crosses([a, b]: [P2; 2], [c, d]: [P2; 2]) -> bool {
    let side = |p: P2, q: P2, r: P2| crate::geo::dot(right(sub(q, p)), sub(r, p));
    side(a, b, c) * side(a, b, d) < 0.0 && side(c, d, a) * side(c, d, b) < 0.0
}

#[test]
fn every_barber_has_a_pole_and_no_other_shop() {
    let fronts = fronts(&WORLD.full);
    let barbers = fronts
        .iter()
        .filter(|f| f.sells() == "barbearia" && f.color[1] & NIGHT_LIFE == 0);
    let sides = trims(&WORLD.full, Trim::Pole);
    let count = barbers.count();
    assert!(count > 0);
    assert_eq!(sides.len(), 8 * count);
    for s in &sides {
        let front = front_at(&fronts, s.middle());
        // Beside the door, with the next front as near as its own.
        let [a, b] = front.ends;
        assert!(dist(s.middle(), a).min(dist(s.middle(), b)) < 0.5);
        let name = &SHOPS.trade_of(s.color[2]).unwrap().id;
        assert_eq!(name, "barbearia");
    }
}

#[test]
fn the_blade_of_a_shop_hangs_over_the_sidewalk_and_shows_its_brand() {
    let fronts = fronts(&WORLD.full);
    let blades = trims(&WORLD.full, Trim::Emblem);
    assert!(
        blades.len() >= 6 && blades.len().is_multiple_of(2),
        "{}",
        blades.len()
    );
    let probe = Probe::new(&WORLD.full);
    for b in &blades {
        assert!((b.uv[0] - 1.0).abs() < 1e-3 && (b.uv[1] - 1.0).abs() < 1e-3);
        for p in b.ends {
            let floor = probe.floors(p)[0];
            assert_ne!(floor.1, Surface::Asphalt, "{b:?}");
            assert!(b.y[0] - floor.0 > 2.2, "{b:?}");
        }
        let mine = |f: &&Face| {
            let brand = f.color[1] & BRAND != 0 && f.color[2] == b.color[2];
            let cross = b.color[2] == CROSS && f.sells() == "farmacia";
            (brand || cross) && dist(f.middle(), b.middle()) < 12.0
        };
        assert!(fronts.iter().any(|f| mine(&f)), "{b:?}");
    }
}

/// The big ones. A newsstand has its own, never over 5.2 m.
fn panels(blocks: &[Block]) -> Vec<Face> {
    let mut all = trims(blocks, Trim::Advert);
    all.retain(|f| dist(f.ends[0], f.ends[1]) > 6.0);
    all
}

#[test]
fn panels_stand_over_the_roofs_and_are_seen_from_afar_too() {
    let near = panels(&WORLD.full);
    let far = panels(&WORLD.far);
    assert!(near.len() >= 4, "{}", near.len());
    assert_eq!(near.len(), far.len());
    let shops: Vec<Face> = fronts(&WORLD.full)
        .into_iter()
        .filter(|f| f.color[1] & BRAND != 0)
        .collect();
    let probe = Probe::new(&WORLD.full);
    let mut on_walls = 0;
    for (k, a) in near.iter().enumerate() {
        let (wide, tall) = (dist(a.ends[0], a.ends[1]), a.y[1] - a.y[0]);
        assert!((wide / tall - 4.0).abs() < 0.02, "{a:?}");
        assert!((f64::from(a.uv[0]) - wide).abs() < 0.01);
        assert!((f64::from(a.color[3]) / 255.0 * 16.0 - wide).abs() < 0.04);
        // The low roofs are at 5 m or more; nobody walks into a panel.
        let floor = probe.floors(a.middle())[0].0;
        assert!(a.y[0] - floor > 4.5, "{a:?}");
        on_walls += usize::from(a.outward[0].abs() > 0.7);
        let brand = a.color[2];
        let same = |f: &Face| f.color[2] == brand && dist(f.middle(), a.middle()) < SAME_ADVERT_M;
        assert!(!shops.iter().any(same));
        assert!(!near[k + 1..].iter().any(same));
    }
    assert!(on_walls > 0 && on_walls < near.len(), "{on_walls}");
}

#[test]
fn no_brand_opens_twice_in_the_same_neighbourhood() {
    let brands: Vec<Face> = fronts(&WORLD.full)
        .into_iter()
        .filter(|f| f.color[1] & BRAND != 0)
        .collect();
    assert!(!brands.is_empty());
    for (i, a) in brands.iter().enumerate() {
        for b in &brands[i + 1..] {
            let apart = dist(a.middle(), b.middle()) > SAME_BRAND_M - 1.0;
            assert!(a.color[2] != b.color[2] || apart);
        }
    }
}

#[test]
fn a_wall_under_a_panel_has_no_windows() {
    for a in panels(&WORLD.full) {
        if a.outward[0].abs() < 0.7 {
            continue;
        }
        // Of the wall behind it, the width of a bay of windows.
        let behind = add(a.middle(), mul(a.outward, -0.3));
        let walls = facades(&WORLD.full).into_iter().filter(|(at, _, c)| {
            let flat = at.map(|p| [p[0], p[2]]);
            let same = |p: &P2| crate::geo::dot(sub(*p, behind), a.outward).abs() < 0.1;
            let around = flat.iter().any(|p| dist(*p, behind) < 14.0);
            c[1] & SHOP == 0 && around && flat.iter().all(same)
        });
        let mut found = 0;
        for (_, _, color) in walls {
            found += 1;
            assert_eq!(color[3], 0, "{color:?}");
        }
        assert!(found > 0);
    }
}

#[test]
fn what_shops_put_out_is_in_nobody_s_way() {
    let fronts = fronts(&WORLD.full);
    let goods: Vec<_> = painted(&WORLD.full, Surface::Trim)
        .into_iter()
        .filter(|(_, _, c)| c[1] == Trim::Goods as u8)
        .collect();
    assert!(goods.len() > 100, "{}", goods.len());
    let mut sorts = BTreeSet::new();
    for (at, _, color) in &goods {
        sorts.insert(color[0]);
        // It has the hours of the shop behind it.
        let p = [at[0][0], at[0][2]];
        let away = |f: &&Face| crate::geo::project(p, f.ends[0], f.ends[1]).1;
        let mine = |f: &&Face| away(f) < 0.62 && f.color[2] == color[2];
        assert!(fronts.iter().any(|f| mine(&f)), "{at:?} {color:?}");
        for walk in &WORLD.walks.walks {
            for [a, b] in walk.points.array_windows::<2>() {
                let flat = |p: &[f32; 3]| [f64::from(p[0]), f64::from(p[2])];
                let near = crate::geo::project(p, flat(a), flat(b)).1;
                assert!(near > 0.3, "{near} m from who walks at {at:?}");
            }
        }
    }
    assert!(sorts.len() > 4, "{sorts:?}");
}

/// Shop fronts with a wall as tall as a person between them and the street.
fn shut_in(world: &World) -> Vec<P2> {
    let built = [Trim::Blocks, Trim::Plaster, Trim::Brick, Trim::Hoarding];
    let walls: Vec<_> = built
        .into_iter()
        .flat_map(|t| trims(&world.full, t))
        .filter(|w| w.y[1] - w.y[0] > 1.8)
        .collect();
    let hides = |w: &Face, f: &Face| {
        let ahead = sub(w.middle(), f.middle());
        let away = dot(ahead, f.outward);
        let beside = dist(ahead, mul(f.outward, away));
        (0.1..9.0).contains(&away) && beside < dist(f.ends[0], f.ends[1]) / 2.0
    };
    fronts(&world.full)
        .into_iter()
        .filter(|f| walls.iter().any(|w| hides(w, f)))
        .map(|f| f.middle())
        .collect()
}

#[test]
fn no_shop_is_shut_in_behind_a_wall() {
    assert_eq!(shut_in(&WORLD), Vec::<P2>::new());
}
