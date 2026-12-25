//! The players of one car, moved by the same rules as in the game.

use dc_audio::{Bank, EngineVoice, Moment, Performance, Shot, Track, mix_engine};

use crate::drive::FRAME_S;
use crate::mixer::{FRAME, Player};

pub struct Stage {
    rpms: Vec<f32>,
    engine: Vec<[Player; 2]>,
    loops: Vec<Player>,
    shots: Vec<Player>,
    voice: EngineVoice,
}

impl Stage {
    pub fn new(voice: EngineVoice) -> Self {
        let bank = Bank::new(&voice);
        Self {
            rpms: bank.engine.iter().map(|layer| layer.rpm).collect(),
            engine: bank
                .engine
                .iter()
                .map(|layer| [&layer.on, &layer.off].map(|l| Player::looped(&l.samples, 0.0)))
                .collect(),
            loops: Track::ALL
                .map(|track| Player::looped(bank.track(track), track.starts_s()))
                .into(),
            shots: Shot::ALL.map(|shot| Player::shot(bank.shot(shot))).into(),
            voice,
        }
    }

    /// Voices that turn all the time and shots that can overlap them.
    pub fn voices(&self) -> usize {
        2 * self.engine.len() + self.loops.len()
    }

    pub fn play(&mut self, moments: &[Moment]) -> Vec<f32> {
        let mut now = Performance::new(&self.voice);
        let mut out = vec![0.0; moments.len() * FRAME];
        for (moment, block) in moments.iter().zip(out.chunks_mut(FRAME)) {
            now.update(moment, FRAME_S);
            let rpm = now.engine_rpm();
            let mix = mix_engine(&self.rpms, rpm);
            let gains = now.engine_gains();
            for (index, pair) in self.engine.iter_mut().enumerate() {
                let share: f32 = mix
                    .iter()
                    .filter(|m| m.index == index)
                    .map(|m| m.gain)
                    .sum();
                for (player, gain) in pair.iter_mut().zip(gains) {
                    player.set(share * gain, rpm / self.rpms[index]);
                    player.mix(block);
                }
            }
            for (player, track) in self.loops.iter_mut().zip(Track::ALL) {
                let voice = now.voice(track);
                if track == Track::Limiter && now.limiter_starts() {
                    player.fire(voice.gain, voice.pitch);
                }
                player.set(voice.gain, voice.pitch);
                player.mix(block);
            }
            for hit in now.hits() {
                self.shots[hit.shot.index()].fire(hit.gain, hit.pitch);
            }
            for player in &mut self.shots {
                player.mix(block);
            }
        }
        out
    }
}
