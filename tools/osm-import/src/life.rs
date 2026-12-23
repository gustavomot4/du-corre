//! Who stays in the streets and what they do there: the queues and the tables
//! of the bars, the cars at the station, the music, those who sit under the
//! museum, whoever plays or sells on the avenue and its bicycles.

use std::collections::BTreeMap;

use dc_world::{
    BlockId, Company, Gathering, Halt, LifeMap, Prop, PropKind, Ride, Source, Spot, Tune, When,
};

use crate::buildings::{Kind, NightFront};
use crate::geo::{P2, add, dist, dot, draw, hash, inside, lerp, mul, right, sub, unit, yaw_of};
use crate::ground::KERB_M;
use crate::landmarks::{Landmark, at_the_counter, open_all_night};
use crate::props::{ByBlock, Scene, Site, facing, in_crossing, stations};
use crate::station::{Station, circle};
use crate::streets::Edge;

const AVENUE: &str = "Avenida Paulista";
/// People keep this much around them, m.
const ROOM_M: f64 = 0.27;
/// Between any two of them, m.
const APART_M: f64 = 0.52;
/// The strip along the kerb that stays open to whoever walks by, m.
const PASSAGE_M: [f64; 2] = [1.68, 2.42];
/// From a wall to those who queue along it.
const WALL_M: f64 = 0.42;
const QUEUE_STEP_M: f64 = 0.64;
const QUEUES: f64 = 0.3;
const QUEUE: [usize; 2] = [4, 9];
/// Bars closer together than this share the music, m.
const MUSIC_APART_M: f64 = 13.0;
/// The stools of a table, as in thing_meshes.gd.
const STOOL_M: f64 = 0.52;
const VARIANTS: u32 = 3;
/// One of these every so many metres of each side of the avenue.
const SELLERS: (f64, f64) = (64.0, 0.6);
/// Newsstands with someone buying.
const BUYERS: f64 = 0.4;
const BUSKERS: (f64, f64) = (230.0, 0.8);
const POSTS: (f64, f64) = (300.0, 1.0);
/// Between two police cars that stand on the avenue, m.
const POSTS_APART_M: f64 = 420.0;
/// Half the length and half the width of one, m.
const PATROL_M: [f64; 2] = [2.0, 0.9];
/// How long the kerb of a bicycle lane takes to go up or down, m.
const RAMP_M: f64 = 1.0;

struct Town<'a> {
    scene: &'a Scene<'a>,
    site: Site<'a>,
    /// What stands on the pavement, by cells: middle and radius.
    things: BTreeMap<(i32, i32), Vec<(P2, f64)>>,
    life: LifeMap,
}

fn cell(p: P2) -> (i32, i32) {
    ((p[0] / 4.0).floor() as i32, (p[1] / 4.0).floor() as i32)
}

pub fn seed_at(p: P2) -> u64 {
    let part = |v: f64| (v * 8.0).round() as i64 as u64;
    hash(part(p[0]) ^ hash(part(p[1])))
}

impl Town<'_> {
    fn spot(&self, p: P2, look: P2) -> Spot {
        let look = unit(look);
        Spot {
            at: [
                p[0] as f32,
                (self.scene.terrain.height(p) + KERB_M) as f32,
                p[1] as f32,
            ],
            heading: look.map(|v| v as f32),
        }
    }

    fn occupy(&mut self, p: P2, radius: f64) {
        self.things.entry(cell(p)).or_default().push((p, radius));
    }

    fn clear(&self, p: P2, room: f64) -> bool {
        let (i, j) = cell(p);
        (i - 1..=i + 1).all(|i| {
            (j - 1..=j + 1).all(|j| {
                self.things
                    .get(&(i, j))
                    .is_none_or(|list| list.iter().all(|(q, r)| dist(p, *q) > r + room))
            })
        })
    }

    /// Whether everyone fits on the pavement, away from what is there.
    fn fits(&self, people: &[(P2, P2)]) -> bool {
        people.iter().all(|(p, _)| {
            self.site.walkable(*p, ROOM_M)
                && !self.scene.yards.blocked(*p, ROOM_M)
                && self.clear(*p, APART_M - ROOM_M)
        })
    }

    fn settle(&mut self, company: Company, when: When, people: &[(P2, P2)]) {
        let spots = people.iter().map(|(p, d)| self.spot(*p, *d)).collect();
        for (p, _) in people {
            self.occupy(*p, ROOM_M);
        }
        self.life.gatherings.push(Gathering {
            company,
            when,
            spots,
        });
    }

    fn hear(&mut self, p: P2, look: P2, tune: Tune, when: When, indoors: bool) {
        let mut spot = self.spot(p, look);
        spot.at[1] += 1.6;
        self.life.sources.push(Source {
            spot,
            tune,
            when,
            indoors,
        });
    }

    /// From a wall to the kerb in front of it, m.
    fn pavement(&self, wall: P2, outward: P2) -> Option<f64> {
        (1..90)
            .map(|k| f64::from(k) * 0.1)
            .find(|d| self.site.on_road(add(wall, mul(outward, *d))))
    }

    // --- the bars ---

    fn bars(&mut self, fronts: &[NightFront]) {
        let mut heard: Vec<P2> = Vec::new();
        for front in fronts {
            let seed = seed_at(front.middle);
            if heard.iter().all(|p| dist(*p, front.middle) > MUSIC_APART_M) {
                heard.push(front.middle);
                let tune = match draw(seed, 1) {
                    v if v < 0.32 => Tune::Samba,
                    v if v < 0.62 => Tune::Rock,
                    v if v < 0.86 => Tune::Electronic,
                    _ => Tune::Chatter,
                };
                let inside = sub(front.middle, mul(front.outward, 0.4));
                self.hear(inside, front.outward, tune, When::Night, true);
            }
            if draw(seed, 2) < QUEUES {
                self.queue(front, seed);
            }
            self.friends(front, seed);
        }
    }

    fn queue(&mut self, front: &NightFront, seed: u64) {
        let first = if draw(seed, 3) < 0.5 { 1.0 } else { -1.0 };
        let wanted = QUEUE[0] + (draw(seed, 4) * (QUEUE[1] - QUEUE[0]) as f64) as usize;
        for side in [first, -first] {
            let way = mul(front.along, side);
            let line: Vec<(P2, P2)> = (0..wanted)
                .map(|k| {
                    let out = 0.95 + k as f64 * QUEUE_STEP_M;
                    // Nobody stands on a ruler.
                    let sway = WALL_M + 0.09 * draw(seed, 20 + k as u64);
                    let p = add(front.middle, add(mul(way, out), mul(front.outward, sway)));
                    (p, mul(way, -1.0))
                })
                .collect();
            let fit = (QUEUE[0]..=wanted).rev().find(|n| self.fits(&line[..*n]));
            let narrow = self
                .pavement(front.middle, front.outward)
                .is_none_or(|w| w < WALL_M + ROOM_M + PASSAGE_M[1]);
            if let Some(n) = fit.filter(|_| !narrow) {
                let door = sub(front.middle, mul(front.outward, 0.35));
                let mut people = vec![(door, front.outward)];
                people.extend(&line[..n]);
                self.settle(Company::Queue, When::Night, &people);
                self.doorman(front, mul(way, -1.0));
                return;
            }
        }
    }

    /// Whoever decides who goes in, on the side without the queue.
    fn doorman(&mut self, front: &NightFront, way: P2) {
        let foot = add(front.middle, mul(front.outward, WALL_M));
        let spot = [0.75, 0.95, 1.2].iter().find_map(|out| {
            let guard = [(add(foot, mul(way, *out)), front.outward)];
            self.fits(&guard).then_some(guard)
        });
        if let Some(guard) = spot {
            self.settle(Company::Guard, When::Night, &guard);
        }
    }

    /// Those who came out to talk, between the wall and the passage or by the
    /// kerb.
    fn friends(&mut self, front: &NightFront, seed: u64) {
        let Some(wide) = self.pavement(front.middle, front.outward) else {
            return;
        };
        for turn in 0..2_u64 {
            let luck = |n: u64| draw(seed, 40 + turn * 10 + n);
            if luck(0) > 0.62 {
                continue;
            }
            let n = 2 + (luck(1) * 3.6) as u32;
            let reach = 0.42 + f64::from(n) * 0.055 + ROOM_M;
            let by_the_kerb = wide - (PASSAGE_M[0] - reach);
            let by_the_wall = wide - (PASSAGE_M[1] + reach);
            let along = mul(front.along, (luck(2) - 0.5) * front.width.max(3.0) * 1.3);
            let spot = [by_the_wall, by_the_kerb].into_iter().find_map(|out| {
                let at = add(front.middle, add(along, mul(front.outward, out)));
                let people = circle(at, n, luck(3) * 6.0);
                (out > reach + 0.1 && self.fits(&people)).then_some(people)
            });
            if let Some(people) = spot {
                self.settle(Company::Talk, When::Night, &people);
            }
        }
    }

    fn tables(&mut self, props: &ByBlock) {
        for ((x, z), list) in props {
            let (x, z) = BlockId { x: *x, z: *z }.origin();
            for table in list.iter().filter(|p| p.kind == PropKind::Table) {
                let at = [
                    f64::from(table.position[0] + x),
                    f64::from(table.position[2] + z),
                ];
                let seed = seed_at(at);
                if draw(seed, 1) > 0.8 {
                    continue;
                }
                let variant = table.dice() % VARIANTS;
                let (s, c) = f64::from(table.yaw).sin_cos();
                let people: Vec<(P2, P2)> = (0..3_u32)
                    .filter(|k| *k < 2 || draw(seed, 2) < 0.6)
                    .map(|k| {
                        let turn =
                            f64::from(k) * std::f64::consts::TAU / 3.0 + f64::from(variant) * 0.7;
                        let (z, x) = turn.sin_cos();
                        let out = [x * c + z * s, z * c - x * s];
                        (add(at, mul(out, STOOL_M)), mul(out, -1.0))
                    })
                    .collect();
                let when = if draw(seed, 3) < 0.3 {
                    When::Always
                } else {
                    When::Night
                };
                self.settle(Company::Table, when, &people);
            }
        }
    }

    // --- the station ---

    fn station(&mut self, station: &Station) {
        for party in station.parties() {
            self.settle(party.company, party.when, &party.spots);
        }
        for (p, look, tune) in station.sounds() {
            self.hear(p, look, tune, When::Night, false);
        }
        let cars = station.cars();
        self.life.shown = cars.iter().map(|(p, d)| self.spot(*p, *d)).collect();
    }

    // --- the avenue ---

    /// On the ground under the museum, in the shade or out of the rain.
    fn under_the_museum(&mut self) {
        for body in self.scene.houses.bodies.iter() {
            if body.kind != Kind::Gallery {
                continue;
            }
            let along = body.longest_side();
            let middle = lerp(body.bounds.min, body.bounds.max, 0.5);
            for k in 0..70_u64 {
                let seed = hash(body.seed ^ k << 40);
                let p = add(
                    middle,
                    add(
                        mul(along, (draw(seed, 1) - 0.5) * 66.0),
                        mul(right(along), (draw(seed, 2) - 0.5) * 26.0),
                    ),
                );
                let n = 2 + (draw(seed, 3) * 3.0) as u32;
                let people = circle(p, n, draw(seed, 4) * 6.0);
                let shaded = people.iter().all(|(p, _)| inside(*p, &body.rings));
                let apart = self.clear(p, 2.4);
                let free = |p: P2| {
                    !self.site.on_road(p)
                        && !self.scene.houses.blocked(p, 0.6)
                        && !self.scene.yards.blocked(p, 0.6)
                };
                if !shaded || !apart || !people.iter().all(|(p, _)| free(*p)) {
                    continue;
                }
                let when = if draw(seed, 5) < 0.4 {
                    When::Always
                } else {
                    When::Day
                };
                let company = if draw(seed, 6) < 0.7 {
                    Company::Floor
                } else {
                    Company::Talk
                };
                self.settle(company, when, &people);
            }
        }
    }

    /// The avenue's pavement, every so many metres of each side.
    fn along_the_avenue(
        &self,
        (every, share): (f64, f64),
        salt: u64,
    ) -> Vec<(usize, f64, f64, u64)> {
        let mut out = Vec::new();
        let edges = self.scene.net.edges.iter().enumerate();
        for (i, e) in edges.filter(|(_, e)| e.name == AVENUE && !e.bridge) {
            for (n, side) in [1.0, -1.0].into_iter().enumerate() {
                for (k, s) in stations(e, every, 6.0).into_iter().enumerate() {
                    let seed = hash(e.way as u64 ^ (i as u64) << 34 ^ ((k * 2 + n) as u64) << 50)
                        ^ salt << 8;
                    if draw(seed, 1) < share {
                        out.push((i, s, side, seed));
                    }
                }
            }
        }
        out
    }

    /// The place on the pavement `away` from the kerb, and the way to the wall.
    fn beside(&self, e: &Edge, i: usize, s: f64, side: f64, away: f64) -> Option<(P2, P2)> {
        if s < e.trim[0] + 5.0
            || s > e.length() - e.trim[1] - 5.0
            || in_crossing(self.scene.plan, i, s, 3.0)
        {
            return None;
        }
        let (p, d, half) = e.at(s);
        let outward = mul(right(d), side);
        let kerb = self.site.kerb(p, outward, half)?;
        Some((add(p, mul(outward, kerb + away)), outward))
    }

    /// A police car on the pavement with two officers by it.
    fn posts(&mut self) {
        for (i, s, side, _) in self.along_the_avenue(POSTS, 5) {
            let e = &self.scene.net.edges[i];
            let tried = (0..24).find_map(|k| {
                let shift = f64::from((k + 1) / 2) * if k % 2 == 0 { 5.0 } else { -5.0 };
                let (car, outward) = self.beside(e, i, s + shift, side, 1.75)?;
                // Traffic keeps right, and so do they.
                let ahead = mul(right(outward), -1.0);
                let at = |along: f64, out: f64| add(car, add(mul(ahead, along), mul(outward, out)));
                let flat = [-1.0, -0.5, 0.0, 0.5, 1.0].iter().all(|k| {
                    [-1.0, 0.0, 1.0].iter().all(|w| {
                        let p = at(k * PATROL_M[0], w * PATROL_M[1]);
                        self.site.walkable(p, 0.12) && self.clear(p, 0.15)
                    })
                });
                let people = [
                    (at(0.9, PATROL_M[1] + 0.55), mul(outward, 1.0)),
                    (at(0.1, PATROL_M[1] + 0.62), add(ahead, mul(outward, 0.6))),
                ];
                let taken = &self.life.posts;
                let apart = taken
                    .iter()
                    .all(|p| dist([f64::from(p.at[0]), f64::from(p.at[2])], car) > POSTS_APART_M);
                (flat && apart && self.fits(&people)).then_some((car, ahead, people))
            });
            if let Some((car, ahead, people)) = tried {
                self.life.posts.push(self.spot(car, ahead));
                for along in [-1.4, 0.0, 1.4] {
                    self.occupy(add(car, mul(ahead, along)), 1.1);
                }
                self.settle(Company::Officer, When::Always, &people);
            }
        }
    }

    fn sellers(&mut self, props: &mut ByBlock) {
        const CLOTH_M: [f64; 2] = [1.9, 1.1];
        for (i, s, side, seed) in self.along_the_avenue(SELLERS, 3) {
            let e = &self.scene.net.edges[i];
            let tried = [0.0, 4.0, -4.0, 9.0, -9.0].iter().find_map(|shift| {
                let (cloth, outward) = self.beside(e, i, s + shift, side, 1.55)?;
                let along = right(outward);
                let mut people = vec![(sub(cloth, mul(outward, 0.95)), outward)];
                for k in 0..(draw(seed, 5) * 4.0) as u32 {
                    let p = add(
                        cloth,
                        add(
                            mul(outward, 0.95),
                            mul(along, (f64::from(k) - 1.0) * 0.72 + 0.2),
                        ),
                    );
                    people.push((p, sub(cloth, p)));
                }
                let corners = [[-1.0, -1.0], [1.0, -1.0], [1.0, 1.0], [-1.0, 1.0]].map(|c| {
                    add(
                        cloth,
                        add(
                            mul(along, c[0] * CLOTH_M[0] / 2.0),
                            mul(outward, c[1] * CLOTH_M[1] / 2.0),
                        ),
                    )
                });
                let flat = corners
                    .iter()
                    .chain([&cloth])
                    .all(|p| self.site.walkable(*p, 0.1) && self.clear(*p, 0.35));
                (flat && self.fits(&people)).then_some((cloth, outward, people))
            });
            if let Some((cloth, outward, people)) = tried {
                put(props, PropKind::Cloth, cloth, self.spot(cloth, outward));
                self.occupy(cloth, 1.0);
                self.settle(Company::Seller, When::Always, &people);
            }
        }
    }

    /// Someone behind each counter, and one or two before some of them.
    fn newsstands(&mut self) {
        for body in &self.scene.houses.bodies {
            if body.landmark != Some(Landmark::Newsstand) {
                continue;
            }
            let (seller, buyers) = at_the_counter(body, self.scene.net);
            let mut people = vec![seller];
            if draw(body.seed, 91) < BUYERS {
                let n = 1 + usize::from(draw(body.seed, 92) < 0.4);
                if self.fits(&buyers[..n]) {
                    people.extend(&buyers[..n]);
                }
            }
            let when = if open_all_night(body) {
                When::Always
            } else {
                When::Day
            };
            self.settle(Company::Seller, when, &people);
        }
    }

    fn buskers(&mut self) {
        for (i, s, side, seed) in self.along_the_avenue(BUSKERS, 4) {
            let e = &self.scene.net.edges[i];
            let tried = [0.0, 6.0, -6.0, 13.0, -13.0, 20.0, -20.0]
                .iter()
                .find_map(|shift| {
                    let (at, outward) = self.beside(e, i, s + shift, side, 1.15)?;
                    let along = right(outward);
                    let mut people = vec![(at, outward)];
                    let n = 3 + (draw(seed, 5) * 5.0) as u32;
                    for k in 0..n {
                        let turn = (f64::from(k) / f64::from(n - 1) - 0.5) * 2.3;
                        let far = 2.3 + 0.5 * draw(seed, 10 + u64::from(k));
                        let out = add(mul(outward, turn.cos()), mul(along, turn.sin()));
                        people.push((add(at, mul(out, far)), mul(out, -1.0)));
                    }
                    self.fits(&people).then_some(people)
                });
            if let Some(people) = tried {
                self.hear(people[0].0, people[0].1, Tune::Guitar, When::Always, false);
                self.settle(Company::Busker, When::Always, &people);
            }
        }
    }

    // --- the bicycle lane ---

    fn rides(&mut self) {
        let region = self.scene.region;
        for line in &self.scene.lanes.lines {
            let mut run: Vec<P2> = Vec::new();
            let mut runs = Vec::new();
            for w in line.windows(2) {
                let n = dist(w[0], w[1]).ceil().max(1.0) as usize;
                for k in 0..n {
                    let p = lerp(w[0], w[1], k as f64 / n as f64);
                    if region.holds(p, 6.0) && !self.scene.decks.covers(p, 0.0) {
                        run.push(p);
                    } else if !run.is_empty() {
                        runs.push(std::mem::take(&mut run));
                    }
                }
            }
            runs.push(run);
            for run in runs {
                let length: f64 = run.windows(2).map(|w| dist(w[0], w[1])).sum();
                let middle = run.get(run.len() / 2).copied().unwrap_or_default();
                let near = self.scene.net.near(middle, 16.0);
                let avenue = near.iter().any(|i| self.scene.net.edges[*i].name == AVENUE);
                if length > 250.0 && avenue {
                    let ride = self.ride(&run);
                    self.life.rides.push(ride);
                }
            }
        }
    }

    fn ride(&self, line: &[P2]) -> Ride {
        let raise = |p: P2| if self.site.on_road(p) { 0.0 } else { KERB_M };
        // About a metre between points.
        let reach = RAMP_M.round() as usize;
        let points: Vec<[f32; 3]> = (0..line.len())
            .step_by(2)
            .map(|i| {
                let around = &line[i.saturating_sub(reach)..(i + reach + 1).min(line.len())];
                let lift = around.iter().map(|p| raise(*p)).sum::<f64>() / around.len() as f64;
                let p = line[i];
                let y = self.scene.terrain.height(p) + lift;
                [p[0] as f32, y as f32, p[1] as f32]
            })
            .collect();
        let mut along = vec![0.0];
        for w in points.windows(2) {
            let step = f64::from((w[1][0] - w[0][0]).hypot(w[1][2] - w[0][2]));
            along.push(along[along.len() - 1] + step);
        }
        let place = |p: P2| {
            let near = |q: &[f32; 3]| dist(p, [f64::from(q[0]), f64::from(q[2])]);
            let k = (0..points.len())
                .min_by(|a, b| near(&points[*a]).total_cmp(&near(&points[*b])))
                .unwrap_or(0);
            let next = points[(k + 1).min(points.len() - 1)];
            let before = points[k.saturating_sub(1)];
            let way = unit([
                f64::from(next[0] - before[0]),
                f64::from(next[2] - before[2]),
            ]);
            (along[k], near(&points[k]), way)
        };
        // Stop lines of the avenue beside the lane, by the way they hold.
        let mut lines: [Vec<(f64, dc_world::Phase)>; 2] = [Vec::new(), Vec::new()];
        for a in &self.scene.plan.approaches {
            let e = &self.scene.net.edges[a.edge];
            let Some(phase) = a.phase.filter(|_| e.name == AVENUE) else {
                continue;
            };
            let (p, d, _) = e.at(a.at);
            let travel = if a.forward { d } else { mul(d, -1.0) };
            let (s, away, way) = place(p);
            if away < 16.0 {
                lines[usize::from(dot(travel, way) < 0.0)].push((s, phase));
            }
        }
        for list in &mut lines {
            list.sort_by(|a, b| a.0.total_cmp(&b.0));
            list.dedup_by(|b, a| b.0 - a.0 < 12.0);
        }
        let halts = lines[0]
            .iter()
            .map(|(s, phase)| {
                let across = lines[1]
                    .iter()
                    .find(|(t, _)| *t > *s && *t < *s + 60.0)
                    .map_or(s + 24.0, |(t, _)| *t);
                Halt {
                    before: [*s as f32, across as f32],
                    phase: *phase,
                }
            })
            .collect();
        Ride { points, halts }
    }
}

/// Adds a prop to its block, looking where the spot looks.
pub fn put(props: &mut ByBlock, kind: PropKind, p: P2, spot: Spot) {
    let id = BlockId::containing(p[0] as f32, p[1] as f32);
    let (x, z) = id.origin();
    props.entry((id.x, id.z)).or_default().push(Prop {
        kind,
        position: [
            (p[0] - f64::from(x)) as f32,
            spot.at[1],
            (p[1] - f64::from(z)) as f32,
        ],
        yaw: yaw_of(spot.heading.map(f64::from)),
        scale: 1.0,
        labels: dc_world::BLANK,
        phase: None,
    });
}

/// What props leave around them for people who stay.
fn girth(kind: PropKind) -> Option<f64> {
    match kind {
        PropKind::Downlight | PropKind::Neon | PropKind::Bush => None,
        PropKind::BusStop => Some(2.0),
        PropKind::Bench => Some(0.95),
        PropKind::Tree | PropKind::Grove => Some(0.45),
        kind => Some(kind.loose().map_or(0.2, |l| f64::from(l.radius_m))),
    }
}

pub fn build(scene: &Scene, station: Option<&Station>, props: &mut ByBlock) -> LifeMap {
    let site = Site::new(scene);
    let mut town = Town {
        scene,
        site,
        things: BTreeMap::new(),
        life: LifeMap::default(),
    };
    for ((x, z), list) in &*props {
        let (x, z) = BlockId { x: *x, z: *z }.origin();
        for prop in list {
            if let Some(radius) = girth(prop.kind) {
                let p = [
                    f64::from(prop.position[0] + x),
                    f64::from(prop.position[2] + z),
                ];
                town.occupy(p, radius);
            }
        }
    }
    town.tables(props);
    if let Some(station) = station {
        town.station(station);
    }
    town.bars(&scene.houses.night_fronts(scene.net, scene.terrain));
    // First of all: a car needs more room than anybody.
    town.posts();
    town.newsstands();
    town.under_the_museum();
    town.buskers();
    town.sellers(props);
    town.benches(props);
    town.rides();
    town.life
}

impl Town<'_> {
    /// Some of the benches have someone on them by day.
    fn benches(&mut self, props: &ByBlock) {
        for ((x, z), list) in props {
            let (x, z) = BlockId { x: *x, z: *z }.origin();
            for bench in list.iter().filter(|p| p.kind == PropKind::Bench) {
                let at = [
                    f64::from(bench.position[0] + x),
                    f64::from(bench.position[2] + z),
                ];
                let seed = seed_at(at);
                if draw(seed, 1) > 0.55 {
                    continue;
                }
                let look = facing(bench.yaw);
                let n = 1 + (draw(seed, 2) * 2.0) as u32;
                let people: Vec<(P2, P2)> = (0..n)
                    .map(|k| {
                        let aside = f64::from(k) * 0.62 - 0.35;
                        (add(at, mul(right(look), aside)), look)
                    })
                    .collect();
                let when = if draw(seed, 3) < 0.25 {
                    When::Always
                } else {
                    When::Day
                };
                self.settle(Company::Table, when, &people);
            }
        }
    }
}
