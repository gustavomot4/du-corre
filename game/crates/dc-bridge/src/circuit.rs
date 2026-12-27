//! `DcCircuitRace`: the rules of a race of laps (`dc-career`) for the scene that has
//! the cars. Speaks in dictionaries, as `DcCareer`.

use dc_career::{CircuitEvent, CircuitRace, Spot};
use godot::prelude::*;

#[derive(GodotClass)]
#[class(init, base = RefCounted)]
pub struct DcCircuitRace {
    race: Option<CircuitRace>,
    base: Base<RefCounted>,
}

#[godot_api]
impl DcCircuitRace {
    /// Lines `people`, and `rivals` after them, up for `laps` laps of a track this long, m.
    /// The countdown starts with the first `step`.
    #[func]
    fn open(&mut self, length_m: f64, laps: i64, people: i64, rivals: i64) {
        let laps = laps.clamp(1, 99) as u32;
        let people = people.clamp(1, 32) as usize;
        let rivals = rivals.clamp(0, 32) as usize;
        self.race = Some(CircuitRace::new(length_m as f32, laps, people, rivals));
    }

    /// One physics step. For each car, how far it is along the centre line from the
    /// start and to the side of it, m. What happened comes back as `{event, who, ...}`:
    /// `count` with `left`, `go`, `lap` with `time_s` and `best`, `home` with `time_s`,
    /// and `over`.
    #[func]
    fn step(
        &mut self,
        along: PackedFloat32Array,
        aside: PackedFloat32Array,
        delta: f64,
    ) -> Array<VarDictionary> {
        let Some(race) = self.race.as_mut() else {
            return Array::new();
        };
        let spots: Vec<Spot> = along
            .as_slice()
            .iter()
            .zip(aside.as_slice())
            .map(|(&along_m, &aside_m)| Spot { along_m, aside_m })
            .collect();
        race.update(&spots, delta as f32)
            .into_iter()
            .map(tell)
            .collect()
    }

    /// `{place, lap, laps, lap_s, best_s, home_s, lost}` of one car. The times are
    /// negative while there is none.
    #[func]
    fn standing(&self, who: i64) -> VarDictionary {
        let found = self.race.as_ref().and_then(|race| {
            let who = usize::try_from(who).ok()?;
            Some((race.laps(), race.standing(who)?))
        });
        let Some((laps, at)) = found else {
            return VarDictionary::new();
        };
        vdict! {
            "place" => at.place as i64,
            "lap" => i64::from(at.lap),
            "laps" => i64::from(laps),
            "lap_s" => at.lap_s,
            "best_s" => at.best_s.unwrap_or(-1.0),
            "home_s" => at.home_s.unwrap_or(-1.0),
            "lost" => at.lost,
        }
    }

    /// Everybody, from the first to the last.
    #[func]
    fn order(&self) -> PackedInt32Array {
        let order = self.race.as_ref().map(CircuitRace::order);
        order
            .unwrap_or_default()
            .into_iter()
            .map(|who| who as i32)
            .collect()
    }

    /// Where along the track a car goes back to it, m from the start line.
    #[func]
    fn last_gate(&self, who: i64) -> f64 {
        let who = usize::try_from(who).unwrap_or_default();
        self.race
            .as_ref()
            .map_or(0.0, |race| f64::from(race.last_gate_m(who)))
    }

    /// Seconds since the start, negative while counting down.
    #[func]
    fn clock(&self) -> f64 {
        self.race
            .as_ref()
            .map_or(0.0, |race| f64::from(race.clock_s()))
    }

    #[func]
    fn is_over(&self) -> bool {
        self.race.as_ref().is_some_and(CircuitRace::is_over)
    }
}

fn tell(event: CircuitEvent) -> VarDictionary {
    match event {
        CircuitEvent::Count(left) => vdict! { "event" => "count", "left" => i64::from(left) },
        CircuitEvent::Go => vdict! { "event" => "go" },
        CircuitEvent::Lap { who, time_s, best } => vdict! {
            "event" => "lap", "who" => who as i64, "time_s" => time_s, "best" => best,
        },
        CircuitEvent::Home { who, time_s } => vdict! {
            "event" => "home", "who" => who as i64, "time_s" => time_s,
        },
        CircuitEvent::Over => vdict! { "event" => "over" },
    }
}
