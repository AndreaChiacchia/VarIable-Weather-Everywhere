//! The weather clock: how far the mod's weather has come.
//!
//! It goes with the game's own clock, minute by minute, so a weather planned for 15:00 comes at
//! 15:00: a dark screen, a cutscene that stops the clock for a while or an hour that runs faster than
//! another change nothing about that. How much weather an in-game minute holds is [`Pace`]'s to say, so the
//! weathers still last the minutes of play they were drawn for.
//!
//! The game's clock also jumps (a loaded save, a mission). The weather clock doesn't: it goes on from
//! where it was. Time slept is added ([`WeatherClock::skip`]).

use crate::phone::{Pace, hour_of};
use crate::skip::LEAST_MIN;

/// With the game's clock stopped for this long (play time in ms), the weather goes on by play time:
/// something else holds the clock, and the weather mustn't wait for it.
const STOPPED_MS: u64 = 300_000;

#[derive(Clone, Copy, Debug, Default)]
pub struct WeatherClock {
    /// Weather ms so far (carried over restarts in the state file).
    pub ms: u64,
    /// The game's clock at the last look (in-game minutes), and for how much play it has stood there.
    last: Option<i64>,
    stood: u64,
}

impl WeatherClock {
    /// Weather minutes so far.
    pub fn min(&self) -> i64 {
        (self.ms / 60_000) as i64
    }

    /// A look at the game's clock (`game_min`, in in-game minutes), `play_ms` of play after the last
    /// one. `speed`: weather ms to a real one. `waits`: a mission has the weather, so it can wait for
    /// a clock that stands still.
    pub fn tick(&mut self, game_min: i64, play_ms: u64, pace: &Pace, speed: u64, waits: bool) {
        let was = self.last.replace(game_min).unwrap_or(game_min);
        if game_min == was {
            self.stood += if waits { 0 } else { play_ms };
            if self.stood > STOPPED_MS.max(pace.minute_ms(hour_of(was)) * 4) {
                self.ms += play_ms * speed;
            }
            return;
        }
        self.stood = 0;
        if (1..LEAST_MIN).contains(&(game_min - was)) {
            self.ms += (was..game_min).map(|m| pace.minute_ms(hour_of(m))).sum::<u64>() * speed;
        }
    }

    /// So many weather minutes were slept through.
    pub fn skip(&mut self, minutes: i64) {
        self.ms += minutes.max(0) as u64 * 60_000;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const NOON: i64 = 100 * 1440 + 12 * 60;

    #[test]
    fn it_goes_with_the_games_clock_whatever_the_play_time() {
        let pace = Pace::known(5_000, std::array::from_fn(|h| if h == 13 { 8_000 } else { 0 }));
        for play_ms in [0, 30, 900] {
            let mut c = WeatherClock { ms: 7_000, ..WeatherClock::default() };
            for m in 0..=180 {
                for _ in 0..5 {
                    c.tick(NOON + m, play_ms, &pace, 30, false);
                }
            }
            // Where the forecast has it three hours on.
            assert_eq!(c.ms, 7_000 + (120 * 5_000 + 60 * 8_000) * 30);
            assert_eq!(c.min(), pace.minutes_ahead(3.0, NOON, 2_000));
        }
    }

    #[test]
    fn a_jump_of_the_games_clock_is_left_out() {
        let pace = Pace::default();
        let mut c = WeatherClock::default();
        for at in [NOON, NOON + 600, NOON + 601, NOON - 3_000, NOON - 2_999, NOON - 2_994] {
            c.tick(at, 30, &pace, 30, false);
        }
        assert_eq!(c.ms, 2 * 5_000 * 30);
        // A minute missed (the game hung) is made up for.
        c.tick(NOON - 2_992, 30, &pace, 30, false);
        assert_eq!(c.ms, 4 * 5_000 * 30);
        c.skip(100);
        assert_eq!(c.min(), 110);
    }

    #[test]
    fn it_goes_on_by_play_time_when_the_games_clock_is_held() {
        let pace = Pace::default();
        let mut c = WeatherClock::default();
        for _ in 0..10_000 {
            c.tick(NOON, 30, &pace, 30, false);
        }
        assert_eq!(c.ms, 0);
        for _ in 0..1_000 {
            c.tick(NOON, 30, &pace, 30, false);
        }
        assert_eq!(c.ms, 1_000 * 30 * 30);
        // On again: with the clock.
        c.tick(NOON + 1, 30, &pace, 30, false);
        c.tick(NOON + 1, 30, &pace, 30, false);
        assert_eq!(c.ms, 1_000 * 30 * 30 + 5_000 * 30);
        // Not while a mission has the weather anyway.
        let mut c = WeatherClock::default();
        for _ in 0..20_000 {
            c.tick(NOON, 30, &pace, 30, true);
        }
        assert_eq!(c.ms, 0);
        // A clock slowed down to real time isn't stopped.
        let slow = Pace::known(60_000, [0; 24]);
        for i in 0..20_000 {
            c.tick(NOON + i / 2_000, 30, &slow, 30, false);
        }
        assert_eq!(c.ms, 9 * 60_000 * 30);
    }
}
