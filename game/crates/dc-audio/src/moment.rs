//! What a car is doing at one instant, as far as the ear is concerned.

/// The tread of one tyre against the ground.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Tread {
    pub touching: bool,
    /// How fast it rubs over the ground, m/s. Zero while it grips.
    pub slide_mps: f32,
    /// Normal load over the static load.
    pub load: f32,
    /// Water and grass or dirt under it, 0..=1.
    pub wet: f32,
    pub loose: f32,
    /// Roughness of the surface, 0..=1.
    pub rough: f32,
    /// Speed of the tread around the hub, m/s.
    pub roll_mps: f32,
    /// Speed of the hub along and across the wheel, m/s.
    pub along_mps: f32,
    pub across_mps: f32,
}

impl Tread {
    /// Fills in how it moves from what the wheel turned in one step. The angle
    /// may have gone past a full turn and started over.
    pub fn follow(&mut self, turned: f32, radius_m: f32, along: f32, across: f32, dt_s: f32) {
        use std::f32::consts::{PI, TAU};
        let turned = (turned + PI).rem_euclid(TAU) - PI;
        self.roll_mps = turned * radius_m / dt_s.max(1e-4);
        self.along_mps = along;
        self.across_mps = across;
    }
}

/// Everything the sound of a car depends on.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Moment {
    pub rpm: f32,
    pub idle_rpm: f32,
    pub redline_rpm: f32,
    /// Pedals, 0..=1.
    pub throttle: f32,
    pub brake: f32,
    /// How well the brakes keep the wheels from locking, 0..=1.
    pub abs: f32,
    /// 0 is neutral: the engine turns alone.
    pub gear: i32,
    pub shifting: bool,
    pub speed_mps: f32,
    /// Vertical and horizontal parts of the last jolt, m/s².
    pub bump: f32,
    pub crash: f32,
    /// Front left, front right, rear left, rear right.
    pub treads: [Tread; 4],
    pub horn: bool,
    /// Turbo pressure and flow of the nitrous, 0..=1.
    pub boost: f32,
    pub nitro: f32,
    /// Pops of the exhaust and hisses of the relief valve so far, and how hard
    /// the last of each was.
    pub pops: (u32, f32),
    pub hisses: (u32, f32),
}
