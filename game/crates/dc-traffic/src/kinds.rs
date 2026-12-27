//! What drives around, as far as driving goes. The scene that draws them takes
//! its measures from here.

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Kind {
    pub name: &'static str,
    /// The car of the game it is, by the files of `art/cars/coachwork`. Empty for the ones
    /// that only the traffic has.
    pub model: &'static str,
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

/// What most of them have in common.
const CAR: Kind = Kind {
    name: "",
    model: "",
    axles_m: 2.4,
    nose_m: 0.75,
    tail_m: 3.0,
    half_width_m: 0.81,
    height_m: 1.4,
    mass_kg: 950.0,
    lamps_m: 0.62,
    share: 0.0,
    pace: 1.0,
    bus: false,
};

/// Index of the police patrol in `KINDS`.
pub const PATROL: usize = 6;

/// The cars people drive, in the shares one sees in the streets of São Paulo: many of the
/// small ones, few of the old ones. The sizes are the ones `street.cjs` writes in each file.
pub const KINDS: [Kind; 16] = [
    Kind {
        name: "unico",
        model: "unico",
        axles_m: 2.361,
        nose_m: 0.698,
        tail_m: 2.865,
        half_width_m: 0.785,
        height_m: 1.411,
        mass_kg: 798.0,
        share: 13.0,
        ..CAR
    },
    Kind {
        name: "pareo",
        model: "pareo",
        axles_m: 2.361,
        nose_m: 0.763,
        tail_m: 2.997,
        half_width_m: 0.807,
        height_m: 1.445,
        mass_kg: 930.0,
        share: 14.0,
        ..CAR
    },
    Kind {
        name: "van",
        axles_m: 2.40,
        nose_m: 0.95,
        tail_m: 3.40,
        half_width_m: 0.86,
        height_m: 1.93,
        mass_kg: 1250.0,
        lamps_m: 0.74,
        share: 6.0,
        pace: 0.88,
        ..CAR
    },
    Kind {
        name: "saideira",
        model: "saideira",
        axles_m: 2.358,
        nose_m: 0.737,
        tail_m: 3.313,
        half_width_m: 0.81,
        height_m: 1.368,
        mass_kg: 990.0,
        share: 8.0,
        ..CAR
    },
    Kind {
        name: "taxi",
        model: "giro",
        axles_m: 2.62,
        nose_m: 0.874,
        tail_m: 3.478,
        half_width_m: 0.862,
        height_m: 1.662,
        mass_kg: 1255.0,
        lamps_m: 0.87,
        share: 13.0,
        pace: 1.06,
        ..CAR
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
        ..CAR
    },
    // A few of them around the player at any time: the car that comes after somebody
    // (game/data/cars/giro.toml).
    Kind {
        name: "patrol",
        model: "giro",
        axles_m: 2.62,
        nose_m: 0.874,
        tail_m: 3.478,
        half_width_m: 0.862,
        height_m: 1.662,
        mass_kg: 1255.0,
        lamps_m: 0.87,
        share: 3.6,
        pace: 0.92,
        ..CAR
    },
    Kind {
        name: "bolota",
        model: "bolota",
        axles_m: 2.47,
        nose_m: 0.796,
        tail_m: 3.017,
        half_width_m: 0.823,
        height_m: 1.403,
        mass_kg: 935.0,
        share: 13.0,
        ..CAR
    },
    Kind {
        name: "seta",
        model: "seta",
        axles_m: 2.443,
        nose_m: 0.728,
        tail_m: 3.017,
        half_width_m: 0.815,
        height_m: 1.425,
        mass_kg: 872.0,
        share: 12.0,
        ..CAR
    },
    Kind {
        name: "corca",
        model: "corca",
        axles_m: 2.49,
        nose_m: 0.749,
        tail_m: 3.042,
        half_width_m: 0.825,
        height_m: 1.431,
        mass_kg: 950.0,
        share: 10.0,
        ..CAR
    },
    Kind {
        name: "firula",
        model: "firula",
        axles_m: 2.442,
        nose_m: 0.733,
        tail_m: 3.015,
        half_width_m: 0.826,
        height_m: 1.429,
        mass_kg: 1025.0,
        share: 7.0,
        ..CAR
    },
    Kind {
        name: "fuzue",
        model: "fuzue",
        axles_m: 2.4,
        nose_m: 0.617,
        tail_m: 3.11,
        half_width_m: 0.785,
        height_m: 1.47,
        mass_kg: 800.0,
        share: 3.5,
        pace: 0.9,
        ..CAR
    },
    Kind {
        name: "gole",
        model: "gole",
        axles_m: 2.358,
        nose_m: 0.745,
        tail_m: 3.054,
        half_width_m: 0.81,
        height_m: 1.374,
        mass_kg: 1000.0,
        share: 5.0,
        ..CAR
    },
    Kind {
        name: "charrete",
        model: "charrete",
        axles_m: 2.396,
        nose_m: 0.736,
        tail_m: 3.378,
        half_width_m: 0.79,
        height_m: 1.324,
        mass_kg: 945.0,
        share: 4.0,
        pace: 0.94,
        ..CAR
    },
    Kind {
        name: "topazio",
        model: "topazio",
        axles_m: 2.667,
        nose_m: 0.631,
        tail_m: 3.851,
        half_width_m: 0.868,
        height_m: 1.352,
        mass_kg: 1205.0,
        share: 1.5,
        ..CAR
    },
    Kind {
        name: "minivan",
        model: "giro",
        axles_m: 2.62,
        nose_m: 0.874,
        tail_m: 3.478,
        half_width_m: 0.862,
        height_m: 1.662,
        mass_kg: 1255.0,
        lamps_m: 0.87,
        share: 7.0,
        pace: 0.95,
        ..CAR
    },
];

/// Index in `KINDS` of the ordinary car of this model, if there is one in the streets.
pub fn kind_of(model: &str) -> Option<usize> {
    KINDS
        .iter()
        .position(|k| k.model == model && !["taxi", "patrol"].contains(&k.name))
}
