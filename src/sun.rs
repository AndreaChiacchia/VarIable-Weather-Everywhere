//! The game's sunrise and sunset, moved to those of the season there is ([`crate::season::sun_times`]).
//!
//! The game's sky has a clock of its own: 0 at midnight, a quarter at sunrise, a half at noon, three quarters
//! at sunset. Three numbers say when on the game's clock those are, and the way between them is straight
//! ([`Times::sky`]). The light, the shadows and what counts as night go by the sky's clock, so the mod moves
//! the three numbers. Sunrise and sunset stay straight in between, and midnight stays where it is.
//!
//! What writes the three in the game isn't known, so the mod looks after them every tick ([`Sun::tick`]):
//! what isn't its own is the game's, and is kept to be given back. Nothing is written where the sun would be
//! seen to jump: the mod waits for a dark screen, or for a time of day at which the change doesn't show, as at
//! midnight. Missions get the game's own times back the same way. If the game keeps putting its own there,
//! the mod leaves them alone. The log tells all of it.

use crate::game::{read, write};

const DAY: f32 = 24.0 * 60.0;

/// When the sun rises, is highest and sets, as parts of a day.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
#[repr(C)]
pub struct Times {
    pub rise: f32,
    pub noon: f32,
    pub set: f32,
}

impl Times {
    /// Such as a day can have: a night around midnight, and each a good while after the one before.
    fn plausible(self) -> bool {
        let Times { rise, noon, set } = self;
        [rise, noon, set].iter().all(|v| v.is_finite()) && (0.05..0.5).contains(&rise) && noon - rise > 0.05 && set - noon > 0.05 && set < 0.98
    }

    /// Another sunrise and sunset (minutes of the day), with the noon as far between them as it is here.
    fn with(self, (rise, set): (i64, i64)) -> Times {
        let (rise, set) = (rise as f32 / DAY, set as f32 / DAY);
        let part = ((self.noon - self.rise) / (self.set - self.rise)).clamp(0.3, 0.7);
        Times { rise, noon: rise + part * (set - rise), set }
    }

    /// What the sky's clock shows at a part of the day.
    pub fn sky(self, at: f32) -> f32 {
        let marks = [(0.0, 0.0), (self.rise, 0.25), (self.noon, 0.5), (self.set, 0.75), (1.0, 1.0)];
        let on = marks.windows(2).find(|w| at < w[1].0).unwrap_or(&marks[3..]);
        let ((from, sky), (to, next)) = (on[0], on[1]);
        sky + (next - sky) * ((at - from) / (to - from).max(1e-4)).clamp(0.0, 1.0)
    }

    fn told(self) -> String {
        let [rise, noon, set] = [self.rise, self.noon, self.set].map(|v| clock(v * DAY));
        format!("sunrise {rise}, noon {noon}, sunset {set}")
    }
}

/// Minutes of the day as a clock has them.
fn clock(min: f32) -> String {
    let min = min.round() as i64;
    format!("{}:{:02}", min / 60, min % 60)
}

/// Where the game keeps them.
#[derive(Clone, Copy, Debug)]
struct At {
    sky: usize,
    times: usize,
}

impl At {
    /// From where the game keeps how much of the moon is lit (a checked site): in 1.0.2.1 both are in one
    /// place, the sky's clock 64 bytes further on and the three times right after it.
    fn beside(lit: usize) -> At {
        At { sky: lit + 0x40, times: lit + 0x44 }
    }

    fn read(self) -> Option<(f32, Times)> {
        let sky = read::<f32>(self.sky).filter(|v| (0.0..=1.0).contains(v))?;
        Some((sky, read::<Times>(self.times)?))
    }
}

/// What a tick knows.
#[derive(Clone, Copy, Debug)]
pub struct Now {
    /// The game's timer.
    pub ms: u64,
    /// The game's clock.
    pub game_min: i64,
    /// The screen is dark, or a loading screen is up.
    pub unseen: bool,
}

impl Now {
    /// How much of the day is over.
    fn of_day(&self) -> f32 {
        self.game_min.rem_euclid(DAY as i64) as f32 / DAY
    }
}

/// How far the sky's clock may jump in sight: three minutes of the sun's way.
const JUMP: f32 = 0.002;
/// How far that clock may be from what is worked out (the game's clock is known by the minute).
const OFF: f32 = 0.02;
/// How far the game's commands may be from the numbers, in hours, and how often they are asked, a second apart.
const OFF_HOURS: f32 = 0.26;
const MOST_TRIES: u32 = 30;
/// The game has put its own times back so often within so many ms, in sight: then the mod leaves them.
const TAKEN: [(usize, u64); 2] = [(6, 60_000), (12, 1_800_000)];
/// So often a write may fail.
const MOST_FAILED: u32 = 3;
/// After a change, the log says how it stands this much later, and then once an in-game hour. After so many lines it
/// does so once a day, in the afternoon.
const LOOKS_MS: [u64; 2] = [1_000, 60_000];
const HOURLY: u32 = 40;
/// No more lines in the log than this a session: on how it stands, and on all else.
const MOST_LINES: [u32; 2] = [100, 80];

/// See the top of the file.
#[derive(Debug, Default)]
pub struct Sun {
    /// `None`: nothing is known of the game's sun, and nothing is done.
    at: Option<At>,
    /// How often the three numbers were looked at in vain, and when last. How often they were times, but others
    /// than the commands said.
    tries: (u32, u64),
    others: u32,
    /// The game's own times, once they are known.
    own: Option<Times>,
    /// The mod's times that are there, and since when.
    ours: Option<(Times, u64)>,
    /// When the game put its own in the place of the mod's, in sight.
    taken: Vec<u64>,
    failed: u32,
    /// The game doesn't let them be moved.
    given_up: bool,
    /// The change that the log says it waits for.
    waits: Option<Times>,
    /// How many of [`LOOKS_MS`] the log has since the last change, and the in-game hour it last had.
    looks: usize,
    hour: Option<i64>,
    lines: [u32; 2],
    said: Vec<String>,
}

impl Sun {
    /// `lit`: where the game keeps how much of the moon is lit ([`crate::moon::Watch::lit_at`]).
    pub fn find(lit: Option<usize>) -> Sun {
        Sun { at: lit.map(At::beside), ..Sun::default() }
    }

    /// The days to come have the mod's times.
    pub fn holds(&self) -> bool {
        self.at.is_some() && self.own.is_some() && !self.given_up
    }

    /// One tick: the sun's times are made those of `want` (sunrise and sunset, in minutes of the day), or the
    /// game's own for `None`. `told`: what the game's commands say, in hours. Gives lines for the log.
    pub fn tick(&mut self, now: Now, want: Option<(i64, i64)>, mut told: impl FnMut() -> Option<(f32, f32)>) -> Vec<String> {
        let Some(at) = self.at else { return Vec::new() };
        let Some((sky, there)) = at.read() else { return Vec::new() };
        if self.own.is_some() || self.get_to_know(now, (sky, there), told()) {
            // (While a save loads there may be nothing sensible.)
            if there.plausible() {
                let there = self.follow(at, now, (sky, there), want);
                self.look(now, (sky, there), told);
            }
        }
        std::mem::take(&mut self.said)
    }

    fn say(&mut self, which: usize, text: String) {
        if self.lines[which] < MOST_LINES[which] {
            self.lines[which] += 1;
            self.said.push(format!("the sun: {text}"));
        }
    }

    /// Whether the three numbers are what they are taken for: the game's commands say the same.
    fn get_to_know(&mut self, now: Now, (sky, there): (f32, Times), told: Option<(f32, f32)>) -> bool {
        if now.unseen || self.tries.0 > 0 && now.ms.wrapping_sub(self.tries.1) < 1_000 {
            return false;
        }
        let agree = |(rises, sets): (f32, f32)| (there.rise * 24.0 - rises).abs() < OFF_HOURS && (there.set * 24.0 - sets).abs() < OFF_HOURS;
        let state = format!(
            "{} ({:.4} {:.4} {:.4}); its commands say {}; its sky's clock is at {sky:.4}, {:.4} worked out for {}",
            there.told(),
            there.rise,
            there.noon,
            there.set,
            hours(told),
            there.sky(now.of_day()),
            clock(now.of_day() * DAY)
        );
        if there.plausible() && told.is_some_and(agree) {
            self.own = Some(there);
            self.say(1, format!("the game's own times are {state}"));
            return true;
        }
        self.tries = (self.tries.0 + 1, now.ms);
        // (Nothing sensible, or no answer: the game may not have loaded them yet.)
        self.others += (there.plausible() && told.is_some()) as u32;
        if self.others >= MOST_TRIES {
            self.at = None;
            self.say(1, format!("its times aren't where this build has them, so they stay the game's: {state}"));
        } else if self.tries.0 == MOST_TRIES {
            self.say(1, format!("its times aren't there yet: the mod goes on looking for them. So far {state}"));
        }
        false
    }

    /// Sees who wrote what is there, and writes what should be. Gives what is there then.
    fn follow(&mut self, at: At, now: Now, (sky, there): (f32, Times), want: Option<(i64, i64)>) -> Times {
        let ours = self.ours.filter(|_| self.ours.map(|o| o.0) != Some(there));
        if self.ours.is_none() || ours.is_some() {
            self.see_the_games(now, there, ours);
        }
        let (Some(own), false) = (self.own, self.given_up) else { return there };
        let to = want.map_or(own, |w| own.with(w));
        if to == there {
            self.waits = None;
            return there;
        }
        let of_day = now.of_day();
        let (is, will) = (there.sky(of_day), to.sky(of_day));
        // (Put back at once, nobody sees that they were gone.)
        let hidden = (is - sky).abs() <= OFF && (will - is).abs() <= JUMP;
        if !(now.unseen || ours.is_some() || hidden) {
            if self.waits.replace(to) != Some(to) {
                self.say(1, format!("{} to come, once the screen is dark or the day has its midnight (now the sky's clock would go from {is:.3} to {will:.3})", to.told()));
            }
            return there;
        }
        self.waits = None;
        if !write(at.times, &to) || at.read().is_none_or(|(_, now)| now != to) {
            self.failed += 1;
            self.given_up = self.failed >= MOST_FAILED;
            self.say(1, format!("its times could not be written{}", if self.given_up { ": they stay the game's" } else { "" }));
            return there;
        }
        (self.ours, self.looks, self.hour) = (want.map(|_| (to, now.ms)), 0, None);
        self.say(
            1,
            format!(
                "{} set at {}{}{} (it was {}; the sky's clock goes from {is:.3} to {will:.3})",
                to.told(),
                clock(of_day * DAY),
                if now.unseen { ", unseen" } else { "" },
                if want.is_none() { ", the game's own" } else { "" },
                there.told()
            ),
        );
        to
    }

    /// The times there are the game's, `instead` of the mod's if those were there until now.
    fn see_the_games(&mut self, now: Now, there: Times, instead: Option<(Times, u64)>) {
        if instead.is_none() && self.own == Some(there) {
            return;
        }
        (self.own, self.ours) = (Some(there), None);
        let Some((_, since)) = instead else {
            self.say(1, format!("the game's own times are now {}", there.told()));
            return;
        };
        let lasted = now.ms.wrapping_sub(since) as f32 / 1_000.0;
        let when = clock(now.of_day() * DAY);
        self.say(1, format!("the game wrote its own times over the mod's at {when}{}, {lasted:.1} s after they were set: {}", if now.unseen { ", unseen" } else { "" }, there.told()));
        if now.unseen {
            return;
        }
        self.taken.push(now.ms);
        let within = |ms: u64| self.taken.iter().filter(|&&at| now.ms.wrapping_sub(at) <= ms).count();
        if TAKEN.iter().any(|&(times, ms)| within(ms) >= times) {
            self.given_up = true;
            self.say(1, "the game keeps writing its own times: they stay the game's until it is restarted".into());
        }
    }

    /// How the mod's times stand, for the log.
    fn look(&mut self, now: Now, (sky, there): (f32, Times), told: impl FnOnce() -> Option<(f32, f32)>) {
        let Some((_, since)) = self.ours.filter(|_| !now.unseen) else { return };
        let hour = now.game_min.div_euclid(60);
        let due = match LOOKS_MS.get(self.looks) {
            _ if self.lines[0] >= HOURLY => self.hour != Some(hour) && hour.rem_euclid(24) == 15,
            Some(&ms) => now.ms.wrapping_sub(since) >= ms,
            None => self.hour != Some(hour),
        };
        if !due {
            return;
        }
        (self.looks, self.hour) = (self.looks + 1, Some(hour));
        let of_day = now.of_day();
        self.say(
            0,
            format!(
                "at {} the mod's times are still there; the game's commands say {}; the sky's clock is at {sky:.4}, {:.4} worked out",
                clock(of_day * DAY),
                hours(told()),
                there.sky(of_day)
            ),
        );
    }
}

/// What the game's commands said.
fn hours(told: Option<(f32, f32)>) -> String {
    told.map_or("nothing".into(), |(rises, sets)| format!("{} and {}", clock(rises * 60.0), clock(sets * 60.0)))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// As the game has them: 6:50, 13:10 and 19:30.
    const OWN: Times = Times { rise: 410.0 / DAY, noon: 790.0 / DAY, set: 1170.0 / DAY };
    const WINTER: (i64, i64) = (7 * 60 + 10, 17 * 60 + 45);

    /// A game with a sky of its own: its clock, and then the three times.
    struct Game {
        memory: Box<[f32; 4]>,
        sun: Sun,
        ms: u64,
        min: i64,
        log: Vec<String>,
    }

    impl Game {
        fn at(hour: i64) -> Game {
            let memory = Box::new([0.0, OWN.rise, OWN.noon, OWN.set]);
            let at = At { sky: memory.as_ptr() as usize, times: memory.as_ptr() as usize + 4 };
            Game { memory, sun: Sun { at: Some(at), ..Sun::default() }, ms: 1_000, min: 750_000 * 1_440 + hour * 60, log: Vec::new() }
        }

        fn times(&self) -> Times {
            let [_, rise, noon, set] = *self.memory;
            Times { rise, noon, set }
        }

        fn write(&mut self, t: Times) {
            self.memory[1..].copy_from_slice(&[t.rise, t.noon, t.set]);
        }

        /// One tick; the lines it brings.
        fn tick(&mut self, unseen: bool, want: Option<(i64, i64)>) -> Vec<String> {
            let now = Now { ms: self.ms, game_min: self.min, unseen };
            self.memory[0] = self.times().sky(now.of_day());
            let told = self.times();
            let lines = self.sun.tick(now, want, || Some((told.rise * 24.0, told.set * 24.0)));
            self.log.extend(lines.iter().cloned());
            self.ms += 100;
            lines
        }

        /// So many minutes on the game's clock, three seconds each.
        fn go(&mut self, minutes: i64, want: Option<(i64, i64)>) {
            for _ in 0..minutes {
                self.tick(false, want);
                (self.ms, self.min) = (self.ms + 2_900, self.min + 1);
            }
        }

        fn has(&self, (rise, set): (i64, i64)) -> bool {
            let t = self.times();
            ((t.rise * DAY).round() as i64, (t.set * DAY).round() as i64) == (rise, set)
        }
    }

    #[test]
    fn the_skys_clock_goes_straight_from_one_to_the_next() {
        for (at, sky) in [(0.0, 0.0), (OWN.rise, 0.25), (OWN.noon, 0.5), (OWN.set, 0.75), (1.0, 1.0), (OWN.rise / 2.0, 0.125)] {
            assert!((OWN.sky(at) - sky).abs() < 1e-5, "{at}");
        }
        let all: Vec<f32> = (0..=1_440).map(|m| OWN.sky(m as f32 / DAY)).collect();
        assert!(all.windows(2).all(|w| w[1] > w[0]));
        let new = OWN.with(WINTER);
        assert!((new.rise * DAY - 430.0).abs() < 1e-3 && (new.set * DAY - 1_065.0).abs() < 1e-3);
        assert!((new.noon - (new.rise + new.set) / 2.0).abs() < 1e-4 && new.plausible());
    }

    #[test]
    fn a_change_waits_until_nobody_sees_it() {
        let mut g = Game::at(16);
        g.go(5, Some(WINTER));
        assert_eq!(g.times(), OWN);
        assert_eq!(g.log.len(), 2, "{:?}", g.log);
        assert!(g.log[0].contains("the game's own times are sunrise 6:50, noon 13:10, sunset 19:30") && g.log[1].contains("to come"), "{:?}", g.log);
        // About midnight the sun is where it was.
        while !g.has(WINTER) {
            g.go(1, Some(WINTER));
        }
        let at = g.min.rem_euclid(1_440);
        assert!((23 * 60 + 40..1_440).contains(&at), "{at}");
        assert_eq!(g.sun.taken, []);

        // Behind a dark screen it comes at once, and a mission gets the game's own times back the same way.
        let mut g = Game::at(16);
        g.tick(false, Some(WINTER));
        g.tick(true, Some(WINTER));
        assert!(g.has(WINTER) && g.sun.holds());
        g.tick(false, None);
        assert!(g.has(WINTER));
        g.tick(true, None);
        assert_eq!(g.times(), OWN);
        g.go(3, None);
        assert_eq!(g.times(), OWN);
    }

    #[test]
    fn it_never_jumps_in_sight() {
        // A year of 20 days, half an hour of sunset more or less each day at most.
        let mut g = Game::at(9);
        let want = |min: i64| {
            let way = ((min / 1_440) as f64 / 20.0 * std::f64::consts::TAU).cos();
            (408 + (22.0 * way) as i64, 1_147 - (82.0 * way) as i64)
        };
        let mut days = 0;
        for _ in 0..12 * 1_440 {
            let before = g.times();
            let now = want(g.min);
            g.go(1, Some(now));
            let of_day = (g.min - 1).rem_euclid(1_440) as f32 / DAY;
            assert!((g.times().sky(of_day) - before.sky(of_day)).abs() <= JUMP);
            days += (g.times() != before) as u32;
        }
        // Once a day.
        assert!((12..=13).contains(&days), "{days}");
        assert!(g.has(want(g.min - 1)));
        assert!(g.log.len() as u32 <= MOST_LINES[0] + MOST_LINES[1]);
        // How it stands is told by the hour at first, and then once a day.
        let stands: Vec<&String> = g.log.iter().filter(|l| l.contains("still there")).collect();
        assert_eq!(stands.len() as u32, HOURLY + 10, "{stands:?}");
        assert!(stands[HOURLY as usize..].iter().all(|l| l.contains("at 15:")));
    }

    #[test]
    fn times_of_the_games_own_are_kept_and_written_over_again() {
        let mut g = Game::at(1);
        g.tick(true, Some(WINTER));
        g.go(10, Some(WINTER));
        // A load brings the game's own times back, or others.
        let other = Times { rise: 0.27, noon: 0.53, set: 0.79 };
        g.write(other);
        let lines = g.tick(true, Some(WINTER));
        assert!(lines[0].contains("wrote its own times over the mod's") && g.has(WINTER), "{lines:?}");
        assert_eq!((g.sun.own, g.sun.taken.len()), (Some(other), 0));
        // In sight, they are there again before anyone sees it.
        g.write(OWN);
        g.min += 600;
        g.tick(false, Some(WINTER));
        assert!(g.has(WINTER) && g.sun.taken.len() == 1);
        g.tick(true, None);
        assert_eq!(g.times(), OWN);
        // The game moves its own while the mod has nothing there: from then on those are its own.
        g.write(other);
        assert!(g.tick(false, None)[0].contains("the game's own times are now"));
        assert_eq!((g.sun.own, g.times()), (Some(other), other));
    }

    #[test]
    fn a_game_that_keeps_writing_them_is_left_alone() {
        let mut g = Game::at(0);
        for _ in 0..200 {
            g.tick(false, Some(WINTER));
            g.write(OWN);
        }
        assert!(!g.sun.holds() && g.times() == OWN);
        assert!(g.log.len() < 20 && g.log.last().unwrap().contains("keeps writing its own"), "{:?}", g.log);
        // Now and then is not that: a load of a save every ten minutes.
        let mut g = Game::at(0);
        for _ in 0..40 {
            g.go(200, Some(WINTER));
            g.write(OWN);
        }
        g.tick(false, Some(WINTER));
        assert!(g.sun.holds() && g.has(WINTER));
    }

    #[test]
    fn nothing_is_written_where_the_numbers_are_something_else() {
        // The commands say something else than what is there.
        let mut g = Game::at(0);
        for _ in 0..100 {
            let now = Now { ms: g.ms, game_min: g.min, unseen: true };
            assert_eq!(g.sun.tick(now, Some(WINTER), || Some((5.0, 21.0))), [""; 0]);
            assert_eq!(g.sun.tick(Now { unseen: false, ..now }, Some(WINTER), || Some((5.0, 21.0))).len(), (g.sun.at.is_none() && g.sun.tries.1 == g.ms) as usize);
            g.ms += 1_000;
        }
        assert!(g.sun.at.is_none() && !g.sun.holds() && g.times() == OWN);
        assert!(g.sun.said.is_empty() && g.sun.others == MOST_TRIES);
        // No sensible times, as before the game has loaded them: however long that takes, they are waited for.
        let mut g = Game::at(0);
        g.write(Times::default());
        g.go(5 * MOST_TRIES as i64, Some(WINTER));
        assert_eq!((g.times(), g.log.len()), (Times::default(), 1));
        assert!(g.log[0].contains("aren't there yet"));
        g.write(OWN);
        g.go(5, Some(WINTER));
        g.tick(true, Some(WINTER));
        assert!(g.has(WINTER));
        g.write(Times { rise: f32::NAN, ..OWN });
        g.go(1, Some(WINTER));
        assert!(g.times().rise.is_nan());
        assert_eq!(Sun::find(None).tick(Now { ms: 0, game_min: 0, unseen: true }, Some(WINTER), || None), [""; 0]);
    }

    #[test]
    fn the_places_follow_from_the_moons() {
        let at = At::beside(0x0861_7F80);
        assert_eq!((at.sky, at.times), (0x0861_7FC0, 0x0861_7FC4));
        assert_eq!(size_of::<Times>(), 12);
    }
}
