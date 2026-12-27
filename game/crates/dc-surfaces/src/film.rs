//! The table of colours the finished picture goes through, as film does: cold and
//! deeper shadows and warmer lights at night, hardly anything by day.

/// Colours a side: red runs first, then green, then blue.
pub const SIDE: usize = 32;

/// How a kind of light is treated.
struct Mood {
    /// Share of the curve that deepens the darks and opens the lights.
    curve: f32,
    /// Factors for red, green and blue in the darks and in the lights.
    dark: [f32; 3],
    light: [f32; 3],
    /// What the blackest black turns into, so that it is not a hole.
    black: [f32; 3],
    amount: f32,
}

const NIGHT: Mood = Mood {
    curve: 0.55,
    dark: [0.86, 1.0, 1.16],
    light: [1.035, 1.0, 0.94],
    black: [0.002, 0.007, 0.016],
    amount: 0.70,
};
const DAY: Mood = Mood {
    curve: 0.18,
    dark: [0.94, 1.0, 1.10],
    light: [1.018, 1.004, 0.972],
    black: [0.001, 0.0035, 0.008],
    amount: 1.0,
};
/// Red and orange gain this share, and washed greens lose it.
const LEANING: f32 = 0.10;

/// The table for a light between the day (0) and the night (1): one square of RGB
/// bytes for each step of blue.
pub fn table(night: f32) -> Vec<Vec<u8>> {
    let night = night.clamp(0.0, 1.0);
    let step = |i: usize| i as f32 / (SIDE - 1) as f32;
    (0..SIDE)
        .map(|blue| {
            let mut square = Vec::with_capacity(SIDE * SIDE * 3);
            for green in 0..SIDE {
                for red in 0..SIDE {
                    let from = [step(red), step(green), step(blue)];
                    let day = develop(from, &DAY);
                    let dark = develop(from, &NIGHT);
                    square.extend(
                        (0..3).map(|i| (mix(day[i], dark[i], night) * 255.0).round() as u8),
                    );
                }
            }
            square
        })
        .collect()
}

fn develop(from: [f32; 3], mood: &Mood) -> [f32; 3] {
    let light = luminance(from);
    let shade = 1.0 - ease(0.02, 0.45, light);
    // Whites stay white, or every lamp would turn yellow.
    let bright = ease(0.35, 0.65, light) * (1.0 - 0.8 * ease(0.8, 1.0, light));
    let mut out = [0.0; 3];
    for i in 0..3 {
        let x = from[i];
        let curved = mix(x, x * x * (3.0 - 2.0 * x), mood.curve);
        let tint = mix(mix(1.0, mood.dark[i], shade), mood.light[i], bright);
        out[i] = curved * tint + mood.black[i] * shade;
    }
    let [red, green, blue] = from;
    let warm = ((red - green.max(blue)) * 2.0).clamp(0.0, 1.0);
    let washed = ((green - red.max(blue)) * 2.0).clamp(0.0, 1.0);
    let grey = luminance(out);
    let force = 1.0 + LEANING * (warm - washed);
    std::array::from_fn(|i| mix(from[i], mix(grey, out[i], force), mood.amount).clamp(0.0, 1.0))
}

fn luminance([red, green, blue]: [f32; 3]) -> f32 {
    0.2126 * red + 0.7152 * green + 0.0722 * blue
}

fn mix(from: f32, to: f32, share: f32) -> f32 {
    from + (to - from) * share
}

fn ease(from: f32, to: f32, x: f32) -> f32 {
    let t = ((x - from) / (to - from)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn at(table: &[Vec<u8>], red: usize, green: usize, blue: usize) -> [i32; 3] {
        let from = (green * SIDE + red) * 3;
        std::array::from_fn(|i| i32::from(table[blue][from + i]))
    }

    #[test]
    fn greys_only_get_brighter_and_whites_stay_white() {
        for night in [0.0, 0.5, 1.0] {
            let table = table(night);
            let mut last = -1;
            for i in 0..SIDE {
                let sum: i32 = at(&table, i, i, i).iter().sum();
                assert!(
                    sum > last,
                    "grey {i} at {night} is darker than the one before"
                );
                last = sum;
            }
            let white = at(&table, SIDE - 1, SIDE - 1, SIDE - 1);
            assert!(
                white.iter().all(|c| *c >= 250),
                "white turned into {white:?}"
            );
        }
    }

    #[test]
    fn the_night_cools_the_shadows_more_than_the_day() {
        let blueness = |night| {
            let [red, _, blue] = at(&table(night), 6, 6, 6);
            blue as f32 / red as f32
        };
        assert!(blueness(1.0) > blueness(0.0));
        assert!(blueness(0.0) >= 1.0);
    }
}
