//! Playback clock: a float cursor over a discrete list of steps.
//!
//! The cursor is a float so the views can interpolate, while `tick()` gives the
//! integer state the algorithms are replayed at.

use bevy::prelude::Resource;

/// Steps per second offered by the speed keys.
///
/// Every scene opens on one of these notches, never between two of them:
/// [`Playback::cycle_speed`] looks the current rate up in this table, and a
/// speed that is not here would jump to a default notch on the first press.
pub const SPEEDS: [f32; 5] = [0.5, 1.0, 2.0, 4.0, 8.0];

/// Opening rate for a scene that does not ask for its own.
///
/// One state per second: most screens spend a state on one thing — a cell, a
/// merge, a read — and a state that lands before its line is read teaches
/// nothing. The table scenes open faster, because their states are a grid
/// being filled rather than a sentence being spoken; see `Driver::speed`.
pub const DEFAULT_SPEED: f32 = 1.0;

/// Where the viewer is in the current trace.
#[derive(Resource, Clone, Copy, Debug)]
pub struct Playback {
    /// Cursor position in steps; `2.4` means step 2, 40% toward step 3.
    pub pos: f32,
    /// Steps per second.
    pub speed: f32,
    /// Whether the cursor advances on its own.
    pub playing: bool,
}

impl Default for Playback {
    fn default() -> Self {
        Self {
            pos: 0.0,
            speed: DEFAULT_SPEED,
            // Opening on the first state, paused: a reader who has never seen
            // the screen needs the question before the answer starts moving.
            playing: false,
        }
    }
}

/// The backend's reel reads the tick through this trait.
impl helixplay_bevy::reel::Clock for Playback {
    fn tick(&self) -> usize {
        Playback::tick(self)
    }
}

impl Playback {
    /// A clock on the first state, paused, at `speed` steps per second.
    pub fn opening(speed: f32) -> Self {
        Self {
            speed,
            ..Self::default()
        }
    }

    /// Integer state to replay.
    pub fn tick(&self) -> usize {
        self.pos.max(0.0).floor() as usize
    }

    /// Last reachable tick for a trace with `len` states.
    pub fn last_tick(len: usize) -> usize {
        len.saturating_sub(1)
    }

    /// Advances the cursor, stopping at the final state.
    pub fn advance(&mut self, dt: f32, len: usize) {
        if !self.playing || len == 0 {
            return;
        }
        let last = Self::last_tick(len) as f32;
        self.pos += self.speed * dt;
        if self.pos >= last {
            self.pos = last;
            self.playing = false;
        }
    }

    /// Moves by `delta` whole steps and pauses.
    pub fn step_by(&mut self, delta: i32, len: usize) {
        self.playing = false;
        self.jump_to(self.tick().saturating_add_signed(delta as isize), len);
    }

    /// Jumps to a tick, clamped to the trace.
    pub fn jump_to(&mut self, tick: usize, len: usize) {
        self.pos = tick.min(Self::last_tick(len)) as f32;
    }

    /// Restarts from the first state and plays.
    pub fn restart(&mut self) {
        self.pos = 0.0;
        self.playing = true;
    }

    /// Enters a scene: rewinds to its first state, plays, at that scene's tempo.
    ///
    /// The rate is a property of the screen, so entering one adopts it. `R`
    /// keeps whatever the reader has since chosen — a deliberate "again" and a
    /// jump to another screen are not the same request.
    pub fn enter_scene(&mut self, speed: f32) {
        self.restart();
        self.speed = speed;
    }

    /// Steps the speed one notch up or down, keeping the cursor in place.
    pub fn cycle_speed(&mut self, delta: i32) {
        let current = SPEEDS
            .iter()
            .position(|speed| (*speed - self.speed).abs() < f32::EPSILON)
            .unwrap_or(2);
        let next = current
            .saturating_add_signed(delta as isize)
            .min(SPEEDS.len() - 1);
        self.speed = SPEEDS[next];
    }

    /// Progress in `0..=1`, used by the HUD bar.
    pub fn progress(&self, len: usize) -> f32 {
        if len <= 1 {
            return 0.0;
        }
        (self.pos / Self::last_tick(len) as f32).clamp(0.0, 1.0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn advance_stops_at_the_last_tick() {
        let mut playback = Playback {
            pos: 0.0,
            speed: 4.0,
            playing: true,
        };
        playback.advance(1.0, 10);
        assert_eq!(playback.tick(), 4);
        playback.advance(10.0, 10);
        assert_eq!(playback.tick(), 9);
        assert!(!playback.playing);
    }

    #[test]
    fn stepping_clamps_and_pauses() {
        let mut playback = Playback::default();
        playback.step_by(-3, 5);
        assert_eq!(playback.tick(), 0);
        playback.step_by(99, 5);
        assert_eq!(playback.tick(), 4);
        assert!(!playback.playing);
    }

    #[test]
    fn jump_to_clamps() {
        let mut playback = Playback::default();
        playback.jump_to(120, 8);
        assert_eq!(playback.tick(), 7);
    }

    #[test]
    fn speed_cycles_within_the_table() {
        let mut playback = Playback {
            speed: 2.0,
            ..Default::default()
        };
        playback.cycle_speed(1);
        assert_eq!(playback.speed, 4.0);
        playback.cycle_speed(1);
        playback.cycle_speed(1);
        assert_eq!(playback.speed, 8.0);
        for _ in 0..9 {
            playback.cycle_speed(-1);
        }
        assert_eq!(playback.speed, 0.5);
    }

    #[test]
    fn progress_covers_the_trace() {
        let mut playback = Playback::default();
        assert_eq!(playback.progress(1), 0.0);
        playback.jump_to(5, 11);
        assert!((playback.progress(11) - 0.5).abs() < 1e-6);
        playback.jump_to(10, 11);
        assert!((playback.progress(11) - 1.0).abs() < 1e-6);
    }
}
