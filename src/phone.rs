//! The phone's Weather app.
//!
//! What the app shows as the weather now is the weather the game runs, the mod's included. Its
//! next five hours and its tomorrow come from `GET_WEATHER_FORECAST`, which knows only the game's
//! own calendar. The scripts' calls of that command are watched (PengVIn's native watch), and
//! once the game has answered, the mod's coming weather goes over the answer.
//!
//! What was asked and where the answer goes is here, without the game, so it is tested.

/// How far ahead the mod answers, in in-game hours (the app's tomorrow is 24).
pub const MOST_HOURS: f32 = 24.0;

/// One call of `GET_WEATHER_FORECAST`: (f32 hours, u32* from, u32* to, f32* how far, f32* the
/// temperature of each, bool in the player's unit).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Question {
    pub hours: f32,
    /// Where the answer goes, in the command's order.
    out: [usize; 5],
    /// Temperatures in the unit the player set, not in Celsius.
    pub players_unit: bool,
}

impl Question {
    /// The call with these argument cells. `None` for one the mod leaves to the game: about now
    /// (the characters' feeling hot or cold asks that), or further ahead than [`MOST_HOURS`].
    pub fn read(args: &[u64]) -> Option<Question> {
        let &[hours, from, to, blend, warm_from, warm_to, unit, ..] = args else { return None };
        let hours = f32::from_bits(hours as u32);
        (hours > 0.0 && hours <= MOST_HOURS).then_some(Question {
            hours,
            out: [from, to, blend, warm_from, warm_to].map(|p| p as usize),
            players_unit: unit & 0xFF != 0,
        })
    }

    /// Answers with one weather and its temperature, through `write` (an address and four bytes).
    pub fn answer(&self, weather: u32, temperature: f32, mut write: impl FnMut(usize, [u8; 4]) -> bool) -> bool {
        let t = temperature.to_bits();
        let values = [weather, weather, 0f32.to_bits(), t, t];
        self.out.iter().zip(values).filter(|&(&at, _)| at != 0).all(|(&at, v)| write(at, v.to_le_bytes()))
    }
}

/// How long an in-game minute lasts where nothing says otherwise: the game's default (real ms).
const GAME_MINUTE_MS: u32 = 5_000;

/// How fast the game's own clock runs, timed as it goes. The app thinks in in-game hours, the mod's
/// weather goes by play time. `GET_MILLISECONDS_PER_GAME_MINUTE` tells the base speed only: the
/// clock was timed slower than that in the game, and at other speeds at other hours of the day.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Pace {
    /// What the command says (real ms an in-game minute).
    base: u32,
    /// What an in-game minute lasted at each hour of the day (real ms), 0 where not timed yet.
    hours: [u32; 24],
    /// The in-game minute of the last look, and when it began (play time in ms), if seen.
    last: Option<i64>,
    began: Option<u64>,
}

impl Default for Pace {
    fn default() -> Pace {
        Pace::known(GAME_MINUTE_MS, [0; 24])
    }
}

impl Pace {
    /// One timed before (0 for an hour not timed), with the base speed it was timed on.
    pub fn known(base: u32, hours: [u32; 24]) -> Pace {
        Pace { base: base.max(1), hours, last: None, began: None }
    }

    /// The base speed and the hours timed, as [`Pace::known`] takes them.
    pub fn timed(&self) -> (u32, [u32; 24]) {
        (self.base, self.hours)
    }

    /// A base speed. Another one than before: what was timed no longer holds.
    pub fn set_base(&mut self, base: u32) {
        if base != 0 && base != self.base {
            *self = Pace::known(base, [0; 24]);
        }
    }

    /// One look at the game's clock (`game_min`, in in-game minutes) at `play_ms` of play, with play
    /// time `counting` or not. Only whole minutes seen from their start to their end count.
    pub fn watch(&mut self, game_min: i64, play_ms: u64, counting: bool) {
        let last = self.last.replace(game_min);
        if !counting {
            self.began = None;
        } else if last == Some(game_min - 1) {
            if let Some(began) = self.began {
                let ms = play_ms.saturating_sub(began).min(u32::MAX as u64) as u32;
                // Far off: the clock was stopped or set.
                if ms >= self.base / 4 && ms / 4 <= self.base {
                    let of = &mut self.hours[hour_of(game_min - 1)];
                    *of = if *of == 0 { ms } else { ((*of as u64 * 4 + ms as u64) / 5) as u32 }.max(1);
                }
            }
            self.began = Some(play_ms);
        } else if last != Some(game_min) {
            self.began = None;
        }
    }

    /// Real ms an in-game minute lasts at `hour`: as timed then, else at the nearest hour timed.
    fn minute_ms(&self, hour: usize) -> u64 {
        let timed = (0..=12).flat_map(|d| [hour + d, hour + 24 - d]).map(|h| self.hours[h % 24]).find(|&ms| ms != 0);
        timed.unwrap_or(self.base) as u64
    }

    /// Weather minutes of `weather_minute_ms` (real ms) from `now_min` (in-game minutes) to `hours`
    /// in-game hours later.
    pub fn minutes_ahead(&self, hours: f32, now_min: i64, weather_minute_ms: u64) -> i64 {
        let (mut left, mut at, mut ms) = (hours as f64 * 60.0, now_min, 0.0);
        while left > 0.0 {
            let to_the_hour = 60 - at.rem_euclid(60);
            let part = left.min(to_the_hour as f64);
            ms += part * self.minute_ms(hour_of(at)) as f64;
            left -= part;
            at += to_the_hour;
        }
        (ms / weather_minute_ms.max(1) as f64).round() as i64
    }

    /// The in-game minute it is `minutes` weather minutes after `now_min`.
    pub fn min_after(&self, now_min: i64, minutes: i64, weather_minute_ms: u64) -> i64 {
        let (mut left, mut at) = (minutes.max(0) as u64 * weather_minute_ms, now_min);
        loop {
            let to_the_hour = 60 - at.rem_euclid(60);
            let minute_ms = self.minute_ms(hour_of(at));
            let ms = to_the_hour as u64 * minute_ms;
            if left < ms {
                return at + (left / minute_ms) as i64;
            }
            left -= ms;
            at += to_the_hour;
        }
    }

    /// The in-game hour of day `minutes` weather minutes after `now_min` (in-game minutes).
    pub fn hour_after(&self, now_min: i64, minutes: i64, weather_minute_ms: u64) -> u32 {
        hour_of(self.min_after(now_min, minutes, weather_minute_ms)) as u32
    }
}

/// The hour of day of an in-game minute.
pub fn hour_of(game_min: i64) -> usize {
    game_min.div_euclid(60).rem_euclid(24) as usize
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashMap;

    fn cells(hours: f32) -> [u64; 7] {
        [hours.to_bits() as u64, 0x100, 0x108, 0x110, 0x118, 0x120, 1]
    }

    #[test]
    fn the_apps_calls_are_answered_and_others_left_to_the_game() {
        for h in [1.0, 5.0, 24.0] {
            let q = Question::read(&cells(h)).unwrap();
            assert_eq!((q.hours, q.players_unit), (h, true));
        }
        for h in [0.0, -1.0, 24.5, f32::NAN, f32::INFINITY] {
            assert_eq!(Question::read(&cells(h)), None, "{h}");
        }
        assert_eq!(Question::read(&cells(1.0)[..6]), None);
    }

    #[test]
    fn an_answer_goes_where_the_command_puts_its_own() {
        let mut mem = HashMap::new();
        let q = Question::read(&cells(3.0)).unwrap();
        assert!(q.answer(0x54A6_9840, 71.5, |at, v| {
            mem.insert(at, u32::from_le_bytes(v));
            true
        }));
        let t = 71.5f32.to_bits();
        assert_eq!(mem, HashMap::from([(0x100, 0x54A6_9840), (0x108, 0x54A6_9840), (0x110, 0), (0x118, t), (0x120, t)]));
        // A place not given is passed over; one that can't be written ends it.
        let mut some = cells(3.0);
        some[2] = 0;
        let mut n = 0;
        assert!(Question::read(&some).unwrap().answer(1, 1.0, |at, _| {
            n += 1;
            at != 0
        }));
        assert_eq!(n, 4);
        assert!(!q.answer(1, 1.0, |_, _| false));
    }

    /// The game's clock at 22:30 one evening.
    const EVENING: i64 = 100 * 1440 + 22 * 60 + 30;

    #[test]
    fn in_game_hours_are_weather_minutes_of_play() {
        // Nothing timed yet: an in-game hour is five real minutes, a weather minute two real seconds.
        let p = Pace::default();
        assert_eq!(p.minutes_ahead(1.0, EVENING, 2_000), 150);
        assert_eq!(p.minutes_ahead(24.0, EVENING, 2_000), 3_600);
        // The development fast clock.
        assert_eq!(p.minutes_ahead(1.0, EVENING, 1_000), 300);
        for (minutes, hour) in [(0, 22), (74, 22), (75, 23), (225, 0), (3_600, 22)] {
            assert_eq!(p.hour_after(EVENING, minutes, 2_000), hour, "{minutes}");
        }
    }

    /// The game's clock running on from `from` for `minutes`, `ms(hour)` real ms a minute, looked
    /// at every 30 ms.
    fn run(p: &mut Pace, from: i64, minutes: i64, ms: impl Fn(usize) -> f64) {
        let (mut min, mut into, mut play) = (from, 0.0, 77_777);
        while min < from + minutes {
            p.watch(min, play, true);
            play += 30;
            into += 30.0 / ms(hour_of(min));
            if into >= 1.0 {
                into -= 1.0;
                min += 1;
            }
        }
    }

    #[test]
    fn the_clock_is_timed_by_the_hour() {
        let ms = |h: usize| if (6..20).contains(&h) { 7_500.0 } else { 4_000.0 };
        let mut p = Pace::default();
        run(&mut p, EVENING, 1_500, ms);
        for (h, &timed) in p.hours.iter().enumerate() {
            assert!((timed as f64 - ms(h)).abs() < 40.0, "hour {h}: {timed}");
        }
        // From 22:30 to 7:30: seven and a half hours of the night and one and a half of the day.
        let real = 7.5 * 60.0 * 4_000.0 + 1.5 * 60.0 * 7_500.0;
        let told = p.minutes_ahead(9.0, EVENING, 2_000);
        assert!((told as f64 - real / 2_000.0).abs() < 12.0, "{told}");
        assert_eq!(p.hour_after(EVENING, told - 20, 2_000), 7);
        // There and back agree.
        for h in 1..=24 {
            let m = p.minutes_ahead(h as f32, EVENING, 2_000);
            assert_eq!(p.hour_after(EVENING, m, 2_000), hour_of(EVENING + h * 60) as u32);
            assert!((p.min_after(EVENING, m, 2_000) - (EVENING + h * 60)).abs() <= 1);
        }
    }

    #[test]
    fn an_hour_not_timed_goes_by_the_nearest_one() {
        let mut p = Pace::default();
        run(&mut p, EVENING, 5, |_| 6_000.0);
        let night = p.minute_ms(22);
        assert!((5_960..=6_040).contains(&night), "{night}");
        assert!((0..24).all(|h| p.minute_ms(h) == night));
        run(&mut p, EVENING + 11 * 60, 5, |_| 7_500.0);
        assert_eq!(p.minute_ms(3), night);
        assert!(p.minute_ms(5) > 7_400);
        let (base, hours) = p.timed();
        assert_eq!(Pace::known(base, hours).minute_ms(5), p.minute_ms(5));
    }

    #[test]
    fn a_clock_stopped_or_set_is_not_timed() {
        let mut p = Pace::default();
        // Not seen from its start, stopped for a minute, set to another time, not counting.
        p.watch(10, 0, true);
        p.watch(11, 3_000, true);
        p.watch(12, 63_000, true);
        p.watch(500, 64_000, true);
        p.watch(501, 65_000, true);
        p.watch(501, 66_000, false);
        p.watch(502, 70_000, true);
        assert_eq!(p, Pace { last: Some(502), began: Some(70_000), ..Pace::default() });
        p.watch(503, 76_000, true);
        assert_eq!(p.minute_ms(8), 6_000);
        // Another base speed: timed afresh.
        p.set_base(GAME_MINUTE_MS);
        assert_eq!(p.minute_ms(8), 6_000);
        p.set_base(60_000);
        assert_eq!(p.minute_ms(8), 60_000);
    }
}
