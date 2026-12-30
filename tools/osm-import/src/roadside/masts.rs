//! The towers on top of the Pico do Jaraguá, one by one: where they stand, how
//! tall and how wide they are, read from the laser survey of the city (2017).
//! How the steel goes between those points is ours.

use super::{Around, Roadside};
use crate::dressing::Trim;
use crate::geo::{P2, add, mul, unit};
use crate::kit::{Part, trim};

struct Mast {
    at: P2,
    /// Altitude of its foot, m, by the survey.
    foot: f64,
    /// Where one of its sides looks.
    turn: P2,
    /// Heights above the foot and half of the side there.
    levels: &'static [P2],
    /// Pole on top, up to here.
    tip: f64,
    /// Heights and half sizes of the platforms.
    decks: &'static [P2],
    /// Drums that look at the city: height, which way in degrees, radius.
    dishes: &'static [[f64; 3]],
    /// Cables: how far they reach on the ground, and where they hold it.
    guys: &'static [[f64; 2]],
}

const MASTS: [Mast; 6] = [
    // The tallest, held by cables on four sides.
    Mast {
        at: [-11_258.9, -11_697.5],
        foot: 1069.5,
        turn: [0.89, 0.45],
        levels: &[
            [0.0, 0.8],
            [83.0, 0.8],
            [84.0, 1.45],
            [97.0, 1.45],
            [98.0, 0.7],
            [101.0, 0.7],
        ],
        tip: 101.5,
        decks: &[[84.0, 1.7], [97.0, 1.7]],
        dishes: &[[62.0, 20.0, 0.9], [45.0, 60.0, 0.8]],
        guys: &[
            [27.0, 14.0],
            [27.0, 26.0],
            [27.0, 38.0],
            [27.0, 50.0],
            [27.0, 63.0],
            [27.0, 75.0],
            [27.0, 91.0],
        ],
    },
    // On the Pico do Papagaio, four legs that lean together.
    Mast {
        at: [-11_185.8, -11_821.8],
        foot: 1124.0,
        turn: [0.68, 0.73],
        levels: &[
            [0.0, 6.4],
            [9.0, 5.0],
            [22.0, 3.4],
            [35.0, 1.95],
            [65.0, 1.9],
        ],
        tip: 80.0,
        decks: &[[10.5, 4.9], [22.0, 4.8], [26.5, 3.0], [65.0, 2.2]],
        dishes: &[[23.5, 0.0, 1.5], [23.5, 40.0, 1.2], [40.0, 80.0, 0.9]],
        guys: &[],
    },
    Mast {
        at: [-11_290.3, -11_719.3],
        foot: 1073.0,
        turn: [1.0, 0.0],
        levels: &[[0.0, 2.6], [30.0, 2.0], [50.0, 1.5], [61.0, 1.1]],
        tip: 63.0,
        decks: &[[32.0, 2.3], [48.5, 2.0], [54.5, 2.0], [59.5, 1.6]],
        dishes: &[[37.5, 10.0, 1.4], [37.5, 60.0, 1.4], [55.5, 30.0, 1.2]],
        guys: &[],
    },
    Mast {
        at: [-11_242.1, -11_652.2],
        foot: 1072.0,
        turn: [0.7, 0.71],
        levels: &[[0.0, 2.3], [25.0, 1.7], [44.0, 1.1], [58.0, 0.45]],
        tip: 61.5,
        decks: &[[26.0, 1.9]],
        dishes: &[[44.5, 0.0, 1.5], [45.5, 50.0, 1.2], [33.0, 80.0, 0.9]],
        guys: &[],
    },
    Mast {
        at: [-11_272.4, -11_703.0],
        foot: 1070.0,
        turn: [1.0, 0.0],
        levels: &[[0.0, 1.9], [26.0, 1.3], [62.0, 0.6]],
        tip: 64.0,
        decks: &[],
        dishes: &[[61.0, 0.0, 1.5], [59.0, 70.0, 1.2]],
        guys: &[],
    },
    Mast {
        at: [-11_178.6, -11_743.4],
        foot: 1081.0,
        turn: [0.4, 0.92],
        levels: &[[0.0, 2.0], [16.0, 1.4], [37.0, 0.6]],
        tip: 41.0,
        decks: &[],
        dishes: &[[30.0, 20.0, 0.8]],
        guys: &[],
    },
];

/// Of y = 0.
const ALTITUDE_M: f64 = 817.0;

impl Roadside {
    pub(super) fn masts(&mut self, around: &Around) {
        for mast in MASTS.iter().filter(|m| around.region.holds(m.at, 2.0)) {
            self.count.masts += 1;
            let turn = unit(mast.turn);
            // As high as the survey has it, whatever a road did to the ground.
            let foot = mast.foot - ALTITUDE_M;
            let ground = around.terrain.height(mast.at).min(foot) - 0.6;
            let half = mast.levels[0][1];
            self.kit.lattice((mast.at, turn), foot, mast.levels);
            let base = trim(Trim::Concrete, 0);
            let block = [half + 0.5, half + 0.5];
            self.kit.cuboid(
                (mast.at, turn),
                block,
                [ground, foot + 0.35],
                base,
                Part::Solid,
            );
            self.taken.push(([mast.at, mast.at], half + 1.5));
            let steel = trim(Trim::Sheet, 1);
            for [y, half] in mast.decks {
                let y = foot + y;
                self.kit.cuboid(
                    (mast.at, turn),
                    [*half, *half],
                    [y - 0.12, y],
                    steel,
                    Part::Shape,
                );
            }
            let up = |y: f64| [mast.at[0], foot + y, mast.at[1]];
            let top = mast.levels[mast.levels.len() - 1];
            self.kit
                .bar(up(top[0] - 0.5), up(mast.tip), 0.09, steel, Part::Shape);
            for y in [mast.tip, top[0] * 0.55] {
                self.kit.beacon(up(y));
            }
            for [y, way, radius] in mast.dishes {
                // Turned from the south-east, where the city is.
                let angle = (way - 10.0).to_radians();
                let d = [angle.cos(), angle.sin()];
                let out = wide_at(mast.levels, *y) + 0.55;
                let p = add(mast.at, mul(d, out));
                let y = foot + y;
                let drum = [0.42, *radius];
                self.kit
                    .cuboid((p, d), drum, [y - radius, y + radius], steel, Part::Shape);
            }
            for hand in 0..4 {
                let angle = std::f64::consts::FRAC_PI_2 * f64::from(hand) + 0.47;
                let d = [angle.cos(), angle.sin()];
                for [reach, y] in mast.guys {
                    let q = add(mast.at, mul(d, *reach));
                    let low = around.terrain.height(q) + 0.4;
                    self.kit.cable([q[0], low, q[1]], up(*y));
                }
            }
        }
    }
}

fn wide_at(levels: &[P2], y: f64) -> f64 {
    let pair = levels.windows(2).find(|w| y <= w[1][0]);
    pair.map_or(0.5, |w| {
        let t = ((y - w[0][0]) / (w[1][0] - w[0][0]).max(1e-6)).clamp(0.0, 1.0);
        w[0][1] + (w[1][1] - w[0][1]) * t
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_mast_goes_up_and_nothing_hangs_over_its_top() {
        for mast in &MASTS {
            assert!(mast.levels.windows(2).all(|w| w[0][0] < w[1][0]));
            let top = mast.levels[mast.levels.len() - 1][0];
            assert!(mast.tip > top);
            assert!(mast.decks.iter().all(|d| d[0] <= top));
            assert!(mast.guys.iter().all(|g| g[1] < top));
        }
    }
}
