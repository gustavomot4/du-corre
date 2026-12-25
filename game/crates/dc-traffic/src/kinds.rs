//! What drives around, as far as driving goes. The scene that draws them takes
//! its measures from here.

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Kind {
    pub name: &'static str,
    /// Between axles, m.
    pub axles_m: f32,
    /// From the front axle to the front bumper, m.
    pub nose_m: f32,
    /// From the front axle back to the rear bumper, m.
    pub tail_m: f32,
    pub half_width_m: f32,
    pub height_m: f32,
    pub mass_kg: f32,
    /// The headlights off the ground, m.
    pub lamps_m: f32,
    /// How many of them there are, relative to the others.
    pub share: f32,
    /// Part of the speed limit it takes.
    pub pace: f32,
    /// Keeps to the avenues and to the lane by the kerb.
    pub bus: bool,
}

const SEDAN: Kind = Kind {
    name: "sedan",
    axles_m: 2.56,
    nose_m: 0.80,
    tail_m: 3.46,
    half_width_m: 0.84,
    height_m: 1.41,
    mass_kg: 1080.0,
    lamps_m: 0.60,
    share: 26.0,
    pace: 1.0,
    bus: false,
};

const HATCH: Kind = Kind {
    name: "hatch",
    axles_m: 2.42,
    nose_m: 0.72,
    tail_m: 3.06,
    half_width_m: 0.81,
    height_m: 1.43,
    mass_kg: 940.0,
    share: 34.0,
    ..SEDAN
};

/// Index of the police patrol in `KINDS`.
pub const PATROL: usize = 6;

pub const KINDS: [Kind; 7] = [
    HATCH,
    SEDAN,
    Kind {
        name: "van",
        axles_m: 2.40,
        nose_m: 0.95,
        tail_m: 3.40,
        half_width_m: 0.86,
        height_m: 1.93,
        mass_kg: 1250.0,
        lamps_m: 0.74,
        share: 7.0,
        pace: 0.88,
        bus: false,
    },
    Kind {
        name: "pickup",
        axles_m: 2.72,
        nose_m: 0.78,
        tail_m: 3.62,
        half_width_m: 0.84,
        height_m: 1.50,
        mass_kg: 1120.0,
        share: 8.0,
        ..SEDAN
    },
    Kind {
        name: "taxi",
        share: 15.0,
        pace: 1.06,
        ..SEDAN
    },
    Kind {
        name: "bus",
        axles_m: 5.95,
        nose_m: 2.55,
        tail_m: 9.15,
        half_width_m: 1.25,
        height_m: 3.15,
        mass_kg: 11500.0,
        lamps_m: 0.75,
        share: 9.0,
        pace: 0.8,
        bus: true,
    },
    // A few of them around the player at any time. The sizes are those of the minivan
    // that comes after somebody (game/data/cars/giro.toml).
    Kind {
        name: "patrol",
        axles_m: 2.62,
        nose_m: 0.88,
        tail_m: 3.48,
        half_width_m: 0.85,
        height_m: 1.66,
        mass_kg: 1255.0,
        lamps_m: 0.87,
        share: 3.6,
        pace: 0.92,
        ..SEDAN
    },
];
