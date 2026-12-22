//! Repeatable luck: the same day always brings the same jobs, so closing the
//! list and opening it again changes nothing.

/// A number in `0..1` out of anything that identifies the draw.
pub fn draw(keys: &[u64]) -> f32 {
    let mut state = 0x9E37_79B9_7F4A_7C15_u64;
    for &key in keys {
        state = mix(state ^ key.wrapping_mul(0xBF58_476D_1CE4_E5B9));
    }
    (state >> 40) as f32 / (1_u64 << 24) as f32
}

/// SplitMix64's finaliser.
fn mix(value: u64) -> u64 {
    let mut z = value.wrapping_add(0x9E37_79B9_7F4A_7C15);
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    z ^ (z >> 31)
}

/// One of `count` things.
pub fn pick(keys: &[u64], count: usize) -> usize {
    ((draw(keys) * count as f32) as usize).min(count.saturating_sub(1))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn draws_repeat_and_spread() {
        assert_eq!(draw(&[1, 2]), draw(&[1, 2]));
        let mut seen = [0; 5];
        for day in 0..1_000 {
            seen[pick(&[7, day], 5)] += 1;
        }
        assert!(seen.iter().all(|&n| n > 150), "{seen:?}");
    }
}
