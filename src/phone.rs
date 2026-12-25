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

    /// The game's own answer: a weather and its temperature, through `read` (four bytes at an address).
    pub fn theirs(&self, mut read: impl FnMut(usize) -> Option<[u8; 4]>) -> Option<(u32, f32)> {
        let mut value = |at: usize| if at == 0 { None } else { read(at).map(u32::from_le_bytes) };
        Some((value(self.out[0])?, f32::from_bits(value(self.out[3])?)))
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
/// The shortest and longest it is taken to last: beyond that a script plays with the clock.
const LEAST_MINUTE_MS: u32 = 250;
const MOST_MINUTE_MS: u32 = 120_000;
/// An hour of day is timed once this many of its minutes were, and a clock running at quite
/// another speed than known is believed after as many.
const ENOUGH_MINUTES: u32 = 10;

/// How long an in-game minute lasts at each hour of the day. The weather goes by the game's clock,
/// and this says how much weather an in-game hour holds, so that a weather lasts the minutes of
/// play it was drawn for. `GET_MILLISECONDS_PER_GAME_MINUTE` tells a base speed only: the clock was
/// timed slower than that in the game, and at other speeds at other hours of the day. So it is
/// timed as it goes.
///
/// What is told ahead counts on it, so an hour's figure changes only when that hour is over: it
/// comes next almost a day later. Nothing is forgotten when the game tells another base speed.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Pace {
    /// What an in-game minute lasts at each hour of the day (real ms), 0 where not timed yet.
    hours: [u32; 24],
    /// What it is taken to last there, and whether the game has told that.
    rest: u32,
    told: bool,
    /// The in-game minute of the last look, and when it began (play time in ms), if seen.
    last: Option<i64>,
    began: Option<u64>,
    /// The minutes timed in this hour, and those in a row at quite another speed: how many, and how
    /// long they lasted together.
    timed: (u32, u64),
    odd: (u32, u64),
}

impl Default for Pace {
    fn default() -> Pace {
        Pace { told: false, ..Pace::known(GAME_MINUTE_MS, [0; 24]) }
    }
}

impl Pace {
    /// One timed before (0 for an hour not timed), and what a minute is taken to last elsewhere.
    pub fn known(rest: u32, hours: [u32; 24]) -> Pace {
        let sane = |ms: u32| ms.clamp(LEAST_MINUTE_MS, MOST_MINUTE_MS);
        Pace {
            hours: hours.map(|ms| if ms == 0 { 0 } else { sane(ms) }),
            rest: sane(rest),
            told: true,
            last: None,
            began: None,
            timed: (0, 0),
            odd: (0, 0),
        }
    }

    /// What [`Pace::known`] takes.
    pub fn figures(&self) -> (u32, [u32; 24]) {
        (self.rest, self.hours)
    }

    /// Whether the game's base speed is still wanted.
    pub fn wants_base(&self) -> bool {
        !self.told
    }

    /// The game's base speed, for the hours not timed.
    pub fn set_base(&mut self, base: u32) {
        if !self.told && (LEAST_MINUTE_MS..=MOST_MINUTE_MS).contains(&base) {
            (self.rest, self.told) = (base, true);
        }
    }

    /// One look at the game's clock (`game_min`, in in-game minutes) at `play_ms` of play, with play
    /// time `counting` or not. Only whole minutes seen from their start to their end count.
    pub fn watch(&mut self, game_min: i64, play_ms: u64, counting: bool) {
        let Some(last) = self.last.replace(game_min) else { return };
        if game_min == last {
            if !counting {
                self.began = None;
            }
            return;
        }
        let hour = hour_of(last);
        let on = game_min == last + 1;
        let began = std::mem::replace(&mut self.began, (on && counting).then_some(play_ms));
        if let Some(began) = began.filter(|_| on && counting) {
            self.timed_minute(hour, play_ms.saturating_sub(began));
        }
        if hour_of(game_min) != hour || !(0..60).contains(&(game_min - last)) {
            let (n, ms) = std::mem::take(&mut self.timed);
            if n >= ENOUGH_MINUTES {
                self.hours[hour] = ((ms / n as u64) as u32).clamp(LEAST_MINUTE_MS, MOST_MINUTE_MS);
            }
        }
    }

    fn timed_minute(&mut self, hour: usize, ms: u64) {
        let known = self.minute_ms(hour);
        let add = |sum: &mut (u32, u64)| *sum = (sum.0 + 1, sum.1 + ms);
        if ms <= known * 2 && ms * 2 >= known {
            self.odd = (0, 0);
            return add(&mut self.timed);
        }
        // Once: the clock was stopped or set, or the game hung. Time and again: it is the speed now.
        add(&mut self.odd);
        let (n, sum) = self.odd;
        if n >= ENOUGH_MINUTES {
            let ms = (sum / n as u64).clamp(LEAST_MINUTE_MS as u64, MOST_MINUTE_MS as u64) as u32;
            (self.hours[hour], self.rest) = (ms, ms);
            (self.timed, self.odd) = ((0, 0), (0, 0));
        }
    }

    /// Real ms an in-game minute lasts at `hour`.
    pub fn minute_ms(&self, hour: usize) -> u64 {
        let ms = self.hours[hour];
        if ms == 0 { self.rest as u64 } else { ms as u64 }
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
        // The game's own answer is read from the same places.
        assert_eq!(q.theirs(|at| mem.get(&at).map(|v| v.to_le_bytes())), Some((0x54A6_9840, 71.5)));
        assert_eq!(q.theirs(|_| None), None);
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
        for h in 0..24 {
            assert!((p.minute_ms(h) as f64 - ms(h)).abs() < 40.0, "hour {h}: {}", p.minute_ms(h));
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
        let (rest, hours) = p.figures();
        assert_eq!(Pace::known(rest, hours).minute_ms(5), p.minute_ms(5));
    }

    #[test]
    fn an_hours_figure_changes_only_once_the_hour_is_over() {
        let mut p = Pace::default();
        run(&mut p, EVENING, 29, |_| 6_000.0);
        assert!((0..24).all(|h| p.minute_ms(h) == GAME_MINUTE_MS as u64));
        run(&mut p, EVENING + 29, 3, |_| 6_000.0);
        assert!((5_960..=6_040).contains(&p.minute_ms(22)), "{}", p.minute_ms(22));
        assert!((0..24).all(|h| h == 22 || p.minute_ms(h) == GAME_MINUTE_MS as u64));
        // A few minutes of an hour are not enough.
        let mut p = Pace::default();
        run(&mut p, EVENING + 25, 7, |_| 6_000.0);
        assert_eq!(p, Pace { last: p.last, began: p.began, timed: p.timed, ..Pace::default() });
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
        assert_eq!((p.timed, p.began), ((0, 0), Some(70_000)));
        p.watch(503, 76_000, true);
        assert_eq!(p.timed, (1, 6_000));
    }

    #[test]
    fn the_base_speed_is_asked_for_once_and_another_changes_nothing() {
        let mut p = Pace::default();
        assert!(p.wants_base());
        p.set_base(0);
        p.set_base(5_000_000);
        assert!(p.wants_base());
        p.set_base(6_000);
        assert!(!p.wants_base() && p.minute_ms(8) == 6_000);
        run(&mut p, EVENING, 1_500, |_| 7_500.0);
        let before = p;
        p.set_base(60_000);
        assert_eq!(p, before);
        assert!(!Pace::known(5_000, [0; 24]).wants_base());
    }

    #[test]
    fn a_clock_at_quite_another_speed_is_soon_believed() {
        // Another mod makes it run in real time.
        let mut p = Pace::default();
        run(&mut p, EVENING, 10, |_| 60_000.0);
        assert_eq!(p.minute_ms(22), 5_000);
        let mut p = Pace::default();
        run(&mut p, EVENING, 15, |_| 60_000.0);
        assert!((0..24).all(|h| (59_000..=61_000).contains(&p.minute_ms(h))));
        // The hours timed keep their figure until they come: days and nights may differ that much.
        let mut p = Pace::known(5_000, [6_000; 24]);
        run(&mut p, EVENING, 15, |_| 2_000.0);
        assert!((1_900..=2_100).contains(&p.minute_ms(22)) && p.minute_ms(23) == 6_000);
    }
}
