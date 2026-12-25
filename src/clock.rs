//! The weather clock: how far the mod's weather has come.
//!
//! It goes with the game's own clock, minute by minute, and an in-game minute is always as long on it
//! ([`MINUTE_MS`]). So a weather planned for 15:00 comes at 15:00, whatever happens on the way: a dark
//! screen, a cutscene that stops the clock, or an hour that runs faster than the last time.
//!
//! In minutes of play the game's hours differ a lot, and each from one day to the next ([`Pace`]).
//! [`Hours`] has the time of day at each minute of the weather clock and about how much play there is
//! in it, so that a weather is drawn to last minutes of play. Once it is planned, its hours stay, and
//! the minutes of play are what gives way.
//!
//! The game's clock also jumps. After a night's sleep the weather is the one planned for then
//! ([`WeatherClock::skip`]), and so it is after another jump of up to a day. After one back by a little
//! (the last save loaded) the plan waits ([`WeatherClock::back`]). After any other it goes on from where
//! it was, at other hours ([`Follow`]).

use crate::phone::{Pace, hour_of};
use crate::skip::LEAST_MIN;

/// How long an in-game minute is on the weather clock: what the game's lasts by default (real ms).
pub const MINUTE_MS: u64 = 5_000;
/// The most weather is planned for in-game minutes that go by so many times as fast.
pub const FASTEST: u64 = 5;
const HOUR_MS: u64 = 60 * MINUTE_MS;
/// The longest stretch that is worked out (34 years of play).
const MOST_MS: u64 = 1 << 40;

/// With the game's clock stopped for this long (play time in ms), the weather goes on by play time:
/// something else holds the clock, and the weather mustn't wait for it.
const STOPPED_MS: u64 = 300_000;
/// The plan goes along when the game's clock jumps on by this much at most, and waits when it jumps back
/// by this much (in-game minutes). The weather there is lasts so much longer then.
const MOST_ON: i64 = 24 * 60;
const MOST_BACK: i64 = 3 * 60;
/// The clock has to stand by a jump for this long (real ms).
pub const SETTLED_MS: u64 = 2_000;

#[derive(Clone, Copy, Debug, Default)]
pub struct WeatherClock {
    /// Weather ms so far (carried over restarts in the state file).
    pub ms: u64,
    /// The game's clock at the last look (in-game minutes), and for how much play it has stood there.
    last: Option<i64>,
    stood: u64,
}

impl WeatherClock {
    /// One that starts now. (It is a day on: a save from a little earlier may be loaded soon after.)
    pub fn first() -> WeatherClock {
        WeatherClock { ms: 24 * HOUR_MS * crate::brain::WEATHER_MINUTES_PER_REAL_MINUTE, ..WeatherClock::default() }
    }

    /// Weather minutes so far.
    pub fn min(&self) -> i64 {
        (self.ms / 60_000) as i64
    }

    /// A look at the game's clock (`game_min`, in in-game minutes), `play_ms` of play after the last
    /// one. `speed`: weather ms to a real one. `waits`: a mission has the weather, so it can wait for
    /// a clock that stands still. `true`: it went on without the game's.
    pub fn tick(&mut self, game_min: i64, play_ms: u64, pace: &Pace, speed: u64, waits: bool) -> bool {
        let was = self.last.replace(game_min).unwrap_or(game_min);
        if game_min == was {
            self.stood += if waits { 0 } else { play_ms };
            let minute_ms = pace.minute_ms(hour_of(was));
            let held = self.stood > STOPPED_MS.max(minute_ms * 4);
            if held {
                self.ms += play_ms * speed * MINUTE_MS / minute_ms;
            }
            return held;
        }
        self.stood = 0;
        if (1..LEAST_MIN).contains(&(game_min - was)) {
            self.skip(game_min - was, speed);
        }
        false
    }

    /// So many in-game minutes went by, or were slept through.
    pub fn skip(&mut self, minutes: i64, speed: u64) {
        self.ms += minutes.max(0) as u64 * MINUTE_MS * speed;
    }

    /// The game's clock was set back by so many in-game minutes, and the plan's with it. `false`: this
    /// one hasn't run for that long.
    pub fn back(&mut self, minutes: i64, speed: u64) -> bool {
        let earlier = self.ms.checked_sub(minutes.max(0) as u64 * MINUTE_MS * speed);
        self.ms = earlier.unwrap_or(self.ms);
        earlier.is_some()
    }
}

/// What the plan does about a jump of the game's clock that was no sleep.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Follow {
    /// So many in-game minutes on: to the weather planned for then.
    On(i64),
    /// So many back: the plan waits.
    Wait(i64),
    /// Too far, or too little to wait for: it goes on from where it was.
    Stay,
}

impl Follow {
    /// With the game's clock so many in-game minutes ahead of the plan's.
    pub fn of(ahead: i64) -> Follow {
        match ahead {
            1..=MOST_ON => Follow::On(ahead),
            // (A script that keeps the clock where it is sets it back time and again.)
            _ if (-MOST_BACK..=-LEAST_MIN).contains(&ahead) => Follow::Wait(-ahead),
            _ => Follow::Stay,
        }
    }
}

/// The game's hours on the weather clock: what time of day it is at each of its minutes, and about how
/// much play there is between two. Lengths in ms are of the weather clock at its usual speed, at which
/// an in-game minute has [`MINUTE_MS`], or of play.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Hours {
    /// The game's clock at minute 0 of the weather clock ([`MINUTE_MS`] to an in-game minute).
    zero_ms: i64,
    /// A minute of the weather clock.
    step_ms: u64,
    /// Real ms an in-game minute lasts, by the hour of day.
    minute_ms: [u32; 24],
}

impl Default for Hours {
    fn default() -> Hours {
        Hours { zero_ms: 0, step_ms: 60_000 / crate::brain::WEATHER_MINUTES_PER_REAL_MINUTE, minute_ms: [MINUTE_MS as u32; 24] }
    }
}

impl Hours {
    /// With the game's clock at `game_min` and the weather clock at `weather_ms`, which has `speed`
    /// weather ms to a real one, and in-game minutes that last `minute_ms`, by the hour.
    pub fn new(game_min: i64, weather_ms: u64, speed: u64, minute_ms: [u32; 24]) -> Hours {
        let zero_ms = game_min * MINUTE_MS as i64 - (weather_ms / speed) as i64;
        Hours { zero_ms, step_ms: 60_000 / speed, minute_ms: minute_ms.map(|ms| ms.max((MINUTE_MS / FASTEST) as u32)) }
    }

    /// The same with in-game minutes that last this long. Every hour stays where it is.
    pub fn with_pace(self, minute_ms: [u32; 24]) -> Hours {
        Hours { zero_ms: self.zero_ms, ..Hours::new(0, 0, 60_000 / self.step_ms, minute_ms) }
    }

    /// The game's clock when the weather clock is at `weather_ms` (`speed` as in [`Hours::new`]).
    pub fn game_clock(&self, weather_ms: u64, speed: u64) -> i64 {
        (self.zero_ms + (weather_ms / speed) as i64 + MINUTE_MS as i64 / 2).div_euclid(MINUTE_MS as i64)
    }

    fn at(&self, min: i64) -> i64 {
        self.zero_ms + min * self.step_ms as i64
    }

    /// The in-game minute at a minute of the weather clock.
    pub fn game_min(&self, min: i64) -> i64 {
        self.at(min).div_euclid(MINUTE_MS as i64)
    }

    /// The hour of day then.
    pub fn hour(&self, min: i64) -> u32 {
        hour_of(self.game_min(min)) as u32
    }

    /// Weather minutes in so many in-game hours.
    pub fn minutes(&self, hours: f32) -> i64 {
        (hours as f64 * HOUR_MS as f64 / self.step_ms as f64).round() as i64
    }

    /// The hour at `at`, how much of it is left, and how long its minutes last.
    fn rest_of_hour(&self, at: i64) -> (u64, u64) {
        let hour = at.div_euclid(HOUR_MS as i64);
        (((hour + 1) * HOUR_MS as i64 - at) as u64, self.minute_ms[hour.rem_euclid(24) as usize] as u64)
    }

    /// How much play a day has ([`MINUTE_MS`] to a real ms).
    fn day(&self) -> u64 {
        self.minute_ms.iter().map(|&ms| ms as u64 * HOUR_MS).sum()
    }

    /// Real ms of play in the `clock_ms` of the weather clock from minute `from` on.
    pub fn play_ms(&self, from: i64, clock_ms: u64) -> u64 {
        // (Whole days first. More than a file or a setting can mean isn't worked out.)
        let clock_ms = clock_ms.min(MOST_MS);
        let (mut at, mut left, mut play) = (self.at(from), clock_ms % (24 * HOUR_MS), clock_ms / (24 * HOUR_MS) * self.day());
        while left > 0 {
            let (rest, minute_ms) = self.rest_of_hour(at);
            let part = left.min(rest);
            play += part * minute_ms;
            left -= part;
            at += part as i64;
        }
        (play + MINUTE_MS / 2) / MINUTE_MS
    }

    /// Ms of the weather clock from minute `from` on that `play_ms` of play take.
    pub fn clock_ms(&self, from: i64, play_ms: u64) -> u64 {
        let play = play_ms.min(MOST_MS) * MINUTE_MS;
        let (mut at, mut left, mut clock) = (self.at(from), play % self.day(), play / self.day() * 24 * HOUR_MS);
        loop {
            let (rest, minute_ms) = self.rest_of_hour(at);
            if left <= rest * minute_ms {
                return clock + (left + minute_ms / 2) / minute_ms;
            }
            left -= rest * minute_ms;
            clock += rest;
            at += rest as i64;
        }
    }

    /// Weather minutes from `from` on that so many weather minutes of play take (30 to a real one).
    pub fn lasting(&self, from: i64, play_min: u64) -> i64 {
        ((self.clock_ms(from, play_min.saturating_mul(self.step_ms)) + self.step_ms / 2) / self.step_ms) as i64
    }

    /// Weather minutes of play between two minutes of the weather clock.
    pub fn play_min(&self, from: i64, to: i64) -> u64 {
        let minutes = to.saturating_sub(from).max(0) as u64;
        (self.play_ms(from, minutes.saturating_mul(self.step_ms)) + self.step_ms / 2) / self.step_ms
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const NOON: i64 = 100 * 1440 + 12 * 60;

    #[test]
    fn it_goes_with_the_games_clock_whatever_the_play_time() {
        for (pace, play_ms) in [(5_000, 0), (5_000, 30), (1_200, 900), (9_000, 30)] {
            let pace = Pace::known(5_000, [pace; 24]);
            let mut c = WeatherClock { ms: 7_000, ..WeatherClock::default() };
            for m in 0..=180 {
                for _ in 0..5 {
                    c.tick(NOON + m, play_ms, &pace, 30, false);
                }
            }
            // Where the forecast has it three hours on.
            assert_eq!(c.ms, 7_000 + 180 * 5_000 * 30);
            assert_eq!(c.min(), Hours::default().minutes(3.0));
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
        // Slept for 40 minutes.
        c.skip(40, 30);
        assert_eq!(c.min(), 110);
    }

    #[test]
    fn it_goes_on_by_play_time_when_the_games_clock_is_held() {
        let pace = Pace::known(5_000, [5_000; 24]);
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
        let slow = Pace::known(5_000, [60_000; 24]);
        for i in 0..20_000 {
            c.tick(NOON + i / 2_000, 30, &slow, 30, false);
        }
        assert_eq!(c.ms, 9 * 5_000 * 30);
        // One held where its minutes usually last twice as long has half as much weather to the minute.
        let (slow, mut c) = (Pace::known(5_000, [10_000; 24]), WeatherClock::default());
        (0..11_000).for_each(|_| _ = c.tick(NOON, 30, &slow, 30, false));
        assert_eq!(c.ms, 1_000 * 30 * 15);
    }

    #[test]
    fn a_minute_of_the_weather_clock_is_always_at_the_same_time_of_day() {
        for (speed, weather_ms) in [(30, 12_345_678), (60, 987_654_321)] {
            let minute_ms = std::array::from_fn(|h| 1_500 + h as u32 * 300);
            let mut c = WeatherClock { ms: weather_ms, ..WeatherClock::default() };
            let pace = Pace::known(5_000, [0; 24]);
            c.tick(NOON, 30, &pace, speed, false);
            let first = Hours::new(NOON, c.ms, speed, minute_ms);
            let coming = c.min() + first.minutes(7.25);
            assert!((first.game_min(coming) - (NOON + 435)).abs() <= 1);
            for m in 1..=435 {
                c.tick(NOON + m, 30, &pace, speed, false);
                // However fast it is taken to run by then.
                let now = Hours::new(NOON + m, c.ms, speed, [1_000 + m as u32 * 20; 24]);
                assert_eq!((now, now.game_clock(c.ms, speed)), (first.with_pace([1_000 + m as u32 * 20; 24]), NOON + m));
                assert_eq!((now.game_min(coming), now.hour(coming)), (first.game_min(coming), first.hour(coming)));
                assert!((now.game_min(c.min()) - (NOON + m)).abs() <= 1);
            }
        }
    }

    #[test]
    fn the_plan_goes_along_with_a_jump_or_waits_unless_it_is_far() {
        for (ahead, follow) in [
            (1, Follow::On(1)),
            (1_440, Follow::On(1_440)),
            (1_441, Follow::Stay),
            (-4, Follow::Stay),
            (-5, Follow::Wait(5)),
            (-180, Follow::Wait(180)),
            (-181, Follow::Stay),
            (0, Follow::Stay),
        ] {
            assert_eq!(Follow::of(ahead), follow);
        }
        let mut c = WeatherClock { ms: 100 * 150_000, ..WeatherClock::default() };
        assert!(c.back(40, 30));
        assert_eq!(c.min(), 150);
        // It hasn't run for that long.
        assert!(!c.back(61, 30));
        assert_eq!(c.min(), 150);
        assert!(WeatherClock::first().back(MOST_BACK, 60));
    }

    #[test]
    fn minutes_of_play_go_by_the_speed_of_each_hour() {
        // Seven seconds a minute until 22:00, then two.
        let h = Hours::new(21 * 60, 0, 30, std::array::from_fn(|h| if (6..22).contains(&h) { 7_000 } else { 2_000 }));
        // An hour of the evening and half one of the night: 7 real minutes and 1.
        assert_eq!(h.play_ms(0, 90 * MINUTE_MS), 8 * 60_000);
        assert_eq!(h.clock_ms(0, 8 * 60_000), 90 * MINUTE_MS);
        assert_eq!((h.play_min(0, 225), h.lasting(0, 240)), (240, 225));
        assert_eq!((h.hour(0), h.hour(149), h.hour(150), h.game_min(225)), (21, 21, 22, 22 * 60 + 30));
        // There and back, from anywhere.
        for from in (-5_000..5_000).step_by(37) {
            for play in [1, 299, 840, 5_000] {
                let there = h.lasting(from, play);
                assert!((h.play_min(from, from + there) as i64 - play as i64).abs() <= 1, "{from}, {play}");
            }
        }
        // At the usual speed the two are the same.
        let h = Hours::default();
        assert!((0..9_000).all(|n| h.play_ms(77, n) == n && h.clock_ms(77, n) == n && h.lasting(-3, n) == n as i64));
        // (With one weather forced it never ends.)
        assert!(h.play_min(5, i64::MAX) > 1 << 28 && h.play_min(5, 4) == 0 && h.clock_ms(0, u64::MAX) > 1 << 39);
        // A clock that races isn't planned for as it is.
        assert_eq!(Hours::new(0, 0, 30, [100; 24]).lasting(0, 100), 500);
    }
}
