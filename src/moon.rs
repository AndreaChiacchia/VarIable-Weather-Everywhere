//! The moon in the game's sky, for the phone's app: how much of it is lit, when it is up, and how it will
//! be the next nights. Nothing here changes anything.
//!
//! The game has no script command for it. Its sky code counts the days since 1970 on the game's calendar
//! and sends the moon round by them, on a path that a few numbers of its settings give. The moon isn't a
//! picture: it is a ball lit from where the sun is, so its shape follows from where both are, and the game
//! works out how much of it is lit. This does the same for any time ([`Moon`]), with the numbers the game
//! has loaded. How much the game itself has lit now tells whether it comes out right ([`Watch`]): until it
//! does, the app has no moon.

use std::f32::consts::{PI, TAU};

use crate::brain::clock_minutes;
use crate::game::{Image, Site, read, rip_target, verify};

const DAY: i64 = 24 * 60;

/// Where the sky's code works out how far round the moon is (1.0.2.1): the days times its speed, the
/// whole rounds taken off, less half a round. Only to know that it is the code this follows.
const ROUND: Site = Site {
    name: "moon's round",
    rva: 0x0049_966D,
    bytes: &[
        0xe8, 0x5e, 0x09, 0x00, 0x00, 0xc5, 0xfa, 0x5a, 0xc0, 0xc5, 0x78, 0x29, 0xc9, 0xc5, 0x9b, 0x59, 0xc0, 0xe8, 0x3d, 0x09, 0x00,
        0x00, 0xc5, 0xfb, 0x5a, 0xc0, 0xc5, 0x7a, 0x59, 0x2d, 0xf5, 0xd8, 0xb2, 0x05, 0xc5, 0x12, 0x58, 0x0d, 0x49, 0x05, 0xcc, 0x05,
    ],
};

/// Four functions of one line, `vmovss xmm0, [rip+X]; ret`, 16 bytes apart: the moon's speed, how far
/// beside the sky's middle its path is, how fast that sways and how much.
const PATH_READ: Site = Site {
    name: "moon's path",
    rva: 0x0049_9FD0,
    bytes: &[
        0xc5, 0xfa, 0x10, 0x05, 0xc4, 0xc3, 0x67, 0x06, 0xc3, 0xcc, 0xcc, 0xcc, 0xcc, 0xcc, 0xcc, 0xcc, 0xc5, 0xfa, 0x10, 0x05, 0xc0,
        0xc3, 0x67, 0x06, 0xc3, 0xcc, 0xcc, 0xcc, 0xcc, 0xcc, 0xcc, 0xcc, 0xc5, 0xfa, 0x10, 0x05, 0xf0, 0xdf, 0x17, 0x08, 0xc3, 0xcc,
        0xcc, 0xcc, 0xcc, 0xcc, 0xcc, 0xcc, 0xc5, 0xfa, 0x10, 0x05, 0xa4, 0xc3, 0x67, 0x06, 0xc3,
    ],
};

/// Two more, 32 bytes apart, that turn degrees into radians: how far the sun's path leans, and how much
/// further the moon's does.
const LEAN_READ: Site = Site {
    name: "sun's and moon's lean",
    rva: 0x0049_7270,
    bytes: &[
        0xc5, 0xfa, 0x10, 0x05, 0x20, 0xf1, 0x67, 0x06, 0xc5, 0xfa, 0x59, 0x05, 0xb8, 0x28, 0xcc, 0x05, 0xc3, 0xcc, 0xcc, 0xcc, 0xcc,
        0xcc, 0xcc, 0xcc, 0xcc, 0xcc, 0xcc, 0xcc, 0xcc, 0xcc, 0xcc, 0xcc, 0xc5, 0xfa, 0x10, 0x05, 0x08, 0xf1, 0x67, 0x06, 0xc5, 0xfa,
        0x59, 0x05, 0x98, 0x28, 0xcc, 0x05, 0xc3,
    ],
};

/// Where the game keeps how much of the moon is lit: `vmovss [rip+X], xmm1`, X = that part (`f32`).
const LIT_WRITTEN: Site = Site {
    name: "moon's lit part",
    rva: 0x00FF_F2E7,
    bytes: &[
        0xc4, 0xe2, 0x79, 0xa9, 0xc9, 0xc5, 0xfa, 0x10, 0x05, 0x6c, 0xb8, 0xb4, 0x09, 0xc5, 0xfa, 0x11, 0x0d, 0x84, 0x8c, 0x61, 0x07,
    ],
};

/// East, north, up.
type Way = [f32; 3];

fn dot(a: Way, b: Way) -> f32 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

fn unit(v: Way) -> Way {
    let long = dot(v, v).sqrt().max(f32::MIN_POSITIVE);
    v.map(|part| part / long)
}

/// How the map lies to the sky's pole: Leonida is about where Florida is.
const LATITUDE: f32 = 26.0 * PI / 180.0;

/// Where the sun is at an in-game minute, on days with this sunrise and sunset (minutes of the day).
fn sun((rise, set): (i64, i64), min: i64) -> Way {
    let half_a_day = PI * (set - rise) as f32 / DAY as f32;
    // How far north it is follows from how long the day is.
    let north = (-half_a_day.cos() / LATITUDE.tan()).atan();
    let noon = (rise + set) as f32 / 2.0;
    let round = TAU * (min.rem_euclid(DAY) as f32 - noon) / DAY as f32;
    let (sin, cos) = LATITUDE.sin_cos();
    [-north.cos() * round.sin(), cos * north.sin() - sin * north.cos() * round.cos(), sin * north.sin() + cos * north.cos() * round.cos()]
}

/// The path of the moon, by the game's settings.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Moon {
    /// How often it goes round the sky in a day.
    pub speed: f32,
    /// In degrees.
    pub lean: f32,
    pub beside: f32,
    pub sway: f32,
    /// How often it sways in a round.
    pub sways: f32,
}

/// How the moon looks.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Face {
    /// How much of it is lit (0 to 1).
    pub lit: f32,
    /// The lit side is the right one, as one looks at it in the south.
    pub right: bool,
}

/// What a moon is called.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Phase {
    New,
    Crescent,
    Quarter,
    Gibbous,
    Full,
}

impl Moon {
    /// Where it is at an in-game minute.
    fn way(&self, min: i64) -> Way {
        // (As the game: exact for the days, or the moon would jump.)
        let days = (min - clock_minutes(1970, 0, 1, 0, 0)) as f64 / DAY as f64;
        let round = ((days * self.speed as f64) % 1.0) as f32 * TAU;
        let ((sin, cos), (lean_sin, lean_cos)) = ((round - PI).sin_cos(), self.lean.to_radians().sin_cos());
        let beside = self.beside + self.sway * (round * self.sways).cos();
        unit([cos, -beside * lean_cos - lean_sin * sin, beside * lean_sin - lean_cos * sin])
    }

    pub fn is_up(&self, min: i64) -> bool {
        self.way(min)[2] > 0.0
    }

    /// When it next rises or sets, if it does within two days.
    pub fn next_turn(&self, min: i64) -> Option<i64> {
        self.turn(min, 1)
    }

    /// The first minute at which it is no longer as now, up or down, going on (`by` 1) or back (-1).
    fn turn(&self, min: i64, by: i64) -> Option<i64> {
        const STEP: i64 = 10;
        let up = self.is_up(min);
        let past = (1..2 * DAY / STEP).map(|i| i * STEP).find(|&i| self.is_up(min + by * i) != up)?;
        (past - STEP + 1..=past).map(|i| min + by * i).find(|&m| self.is_up(m) != up)
    }

    /// From when to when it is over the ground: now, or else the next time.
    pub fn pass(&self, min: i64) -> Option<(i64, i64)> {
        let next = self.next_turn(min)?;
        if self.is_up(min) { Some((self.turn(min, -1)? + 1, next)) } else { Some((next, self.next_turn(next)?)) }
    }

    /// Where it is in the sky, as one looks south: how far to the right (the west) and how high, each from
    /// the middle of the ground (0) to where the sky's edge is (1).
    pub fn seen(&self, min: i64) -> (f32, f32) {
        let [east, _, up] = self.way(min);
        (-east, up)
    }

    /// `day`: sunrise and sunset, in minutes of the day.
    pub fn face(&self, day: (i64, i64), min: i64) -> Face {
        /// How far the sun and the moon are, in thousands of kilometres, as the game has them.
        const FAR: (f32, f32) = (149_600.0, 384.0);
        let (sun, moon) = (sun(day, min), self.way(min));
        let light = unit([0, 1, 2].map(|i| FAR.0 * sun[i] - FAR.1 * moon[i]));
        // Seen from the pole, the sun is to the right of a moon that it lights from there.
        let turn = [moon[1] * sun[2] - moon[2] * sun[1], moon[2] * sun[0] - moon[0] * sun[2], moon[0] * sun[1] - moon[1] * sun[0]];
        Face { lit: 0.5 - 0.5 * dot(light, moon), right: dot([0.0, LATITUDE.cos(), LATITUDE.sin()], turn) < 0.0 }
    }

    /// The face it has on the day around this midnight: as it is when it is highest. (Its path isn't the
    /// sun's: under the ground it is lit in ways that nobody sees.)
    pub fn face_of(&self, day: (i64, i64), midnight: i64) -> Face {
        const STEP: i64 = 30;
        let times = (-DAY / 2 / STEP..DAY / 2 / STEP).map(|i| midnight + i * STEP);
        let highest = times.max_by(|&a, &b| self.way(a)[2].total_cmp(&self.way(b)[2]));
        self.face(day, highest.unwrap_or(midnight))
    }

    /// What the moon of the night around this midnight is called, and whether there is more of it each night.
    pub fn phase(&self, day: (i64, i64), midnight: i64) -> (Phase, bool) {
        let [before, now, after] = [-DAY, 0, DAY].map(|by| self.face_of(day, midnight + by).lit);
        let half = |lit: f32| (lit - 0.5).abs();
        // (One that stays as it is has no lowest night.)
        let still = (after - now).abs() < 1e-3 && (before - now).abs() < 1e-3;
        let phase = match now {
            _ if if still { now < 0.02 } else { now < 0.2 && now <= before && now < after } => Phase::New,
            _ if if still { now > 0.98 } else { now > 0.8 && now >= before && now > after } => Phase::Full,
            _ if half(now) < 0.1 && half(now) <= half(before) && half(now) < half(after) => Phase::Quarter,
            ..0.5 => Phase::Crescent,
            _ => Phase::Gibbous,
        };
        (phase, after > before)
    }

    /// The next new or full moon after the night around this midnight: which, and its midnight. `None` if
    /// the moon stays as it is.
    pub fn next_big(&self, day: (i64, i64), midnight: i64) -> Option<(Phase, i64)> {
        const MOST_NIGHTS: i64 = 40;
        let nights = (1..MOST_NIGHTS).map(|i| midnight + i * DAY).map(|m| (self.phase(day, m).0, m));
        let now = self.phase(day, midnight).0;
        // (One that is there tonight may last another night.)
        nights.skip_while(|(phase, _)| *phase == now).find(|(phase, _)| matches!(phase, Phase::New | Phase::Full))
    }

    fn told(&self) -> String {
        format!("{} rounds a day, leaning {}°, {} beside, swaying {} at {}", self.speed, self.lean, self.beside, self.sway, self.sways)
    }
}

/// Where the game keeps all that.
#[derive(Clone, Copy, Debug)]
struct At {
    speed: usize,
    beside: usize,
    sways: usize,
    sway: usize,
    leans: [usize; 2],
    lit: usize,
}

impl At {
    fn find(img: &Image) -> Option<At> {
        let to = |s: &Site, disp, end| img.base + rip_target(s.rva, s.bytes, disp, end) as usize;
        let all = [&ROUND, &PATH_READ, &LEAN_READ, &LIT_WRITTEN];
        // (Each is checked, for the log to name all that don't match.)
        (all.map(|s| verify(img, s)) == [true; 4]).then(|| At {
            speed: to(&PATH_READ, 4, 8),
            beside: to(&PATH_READ, 20, 24),
            sways: to(&PATH_READ, 36, 40),
            sway: to(&PATH_READ, 52, 56),
            leans: [to(&LEAN_READ, 4, 8), to(&LEAN_READ, 36, 40)],
            lit: to(&LIT_WRITTEN, 17, 21),
        })
    }

    /// The path, and how much of the moon is lit now.
    fn read(&self) -> Option<(Moon, f32)> {
        let number = |at: usize, most: f32| read::<f32>(at).filter(|v| v.is_finite() && v.abs() <= most);
        let moon = Moon {
            speed: number(self.speed, 100.0)?,
            lean: number(self.leans[0], 3_600.0)? + number(self.leans[1], 3_600.0)?,
            beside: number(self.beside, 100.0)?,
            sway: number(self.sway, 100.0)?,
            sways: number(self.sways, 100.0)?,
        };
        Some((moon, number(self.lit, 1.001)?))
    }
}

/// The moon as the game has it, and whether what is worked out here has been right.
#[derive(Debug, Default)]
pub struct Watch {
    at: Option<At>,
    /// How often it was right and wrong, and the in-game minute of the last time.
    right: u32,
    wrong: u32,
    looked: Option<i64>,
    lines: u32,
}

/// How far off a right one may be: the game tells sunrise and sunset by the quarter of an hour.
const OFF: f32 = 0.08;
/// In-game minutes between two looks.
const APART: i64 = 60;
/// No more lines in the log than this a session.
const MOST_LINES: u32 = 24;

impl Watch {
    pub fn find(img: &Image) -> Watch {
        Watch { at: At::find(img), ..Watch::default() }
    }

    /// Where the game keeps how much of it is lit.
    pub fn lit_at(&self) -> Option<usize> {
        self.at.map(|at| at.lit)
    }

    /// The moon, once it is known to come out as the game has it, and a line for the log now and then.
    /// `day`: sunrise and sunset, in minutes of the day.
    pub fn look(&mut self, day: (i64, i64), now: i64) -> (Option<Moon>, Option<String>) {
        let Some((moon, lit)) = self.at.and_then(|at| at.read()) else { return (None, None) };
        let mut line = None;
        if self.looked.is_none_or(|last| (now - last).abs() >= APART) {
            self.looked = Some(now);
            let ours = moon.face(day, now).lit;
            let right = (ours - lit).abs() <= OFF;
            (self.right, self.wrong) = (self.right + right as u32, self.wrong + !right as u32);
            if self.lines < MOST_LINES {
                self.lines += 1;
                line = Some(format!(
                    "the moon: {:.0}% of it is lit in the game's sky, {:.0}% worked out ({} times right, {} wrong; {})",
                    lit * 100.0,
                    ours * 100.0,
                    self.right,
                    self.wrong,
                    moon.told()
                ));
            }
        }
        // A wrong one can be right by chance now and then, and a mission may light the sky its own way.
        ((self.right > 4 * self.wrong).then_some(moon), line)
    }
}

#[cfg(test)]
pub mod tests {
    use super::*;

    /// Like the real one: new on 30 August 2019, and round in 29.5 days.
    pub const REAL: Moon = Moon { speed: 0.966_104_4, lean: 180.0, beside: -0.5, sway: 0.0, sways: 0.0 };
    pub const SUN: (i64, i64) = (6 * 60 + 50, 19 * 60 + 30);

    #[test]
    fn the_sites_point_at_the_values() {
        let to = |s: &Site, disp, end| rip_target(s.rva, s.bytes, disp, end);
        assert_eq!([(4, 8), (20, 24), (36, 40), (52, 56)].map(|(d, e)| to(&PATH_READ, d, e)), [0x06B1_639C, 0x06B1_63A8, 0x0861_7FE8, 0x06B1_63AC]);
        assert_eq!([(4, 8), (36, 40)].map(|(d, e)| to(&LEAN_READ, d, e)), [0x06B1_6398, 0x06B1_63A0]);
        assert_eq!(to(&LIT_WRITTEN, 17, 21), 0x0861_7F80);
        // The round begins with a call of the first of the four.
        assert_eq!(to(&ROUND, 1, 5), PATH_READ.rva);
    }

    #[test]
    fn the_sun_is_up_from_sunrise_to_sunset() {
        for day in [SUN, (5 * 60, 20 * 60), (7 * 60 + 30, 17 * 60)] {
            let high = |min: i64| sun(day, min)[2];
            assert!(high(day.0).abs() < 0.01 && high(day.1).abs() < 0.01, "{day:?}");
            assert!(high((day.0 + day.1) / 2) > 0.5 && high(0) < -0.3);
            // It rises in the east and is in the south, or right above, at noon.
            assert!(sun(day, day.0)[0] > 0.6 && sun(day, day.1)[0] < -0.6);
            assert!((dot(sun(day, 700), sun(day, 700)) - 1.0).abs() < 1e-3);
        }
    }

    #[test]
    fn the_moon_goes_through_its_phases() {
        let night = |day| clock_minutes(2019, 7, day, 0, 0);
        assert_eq!(REAL.phase(SUN, night(28)), (Phase::Crescent, false));
        assert_eq!(REAL.next_big(SUN, night(28)), Some((Phase::New, night(30))));
        let (big, at) = REAL.next_big(SUN, night(30)).unwrap();
        assert!(big == Phase::Full && (13..=16).contains(&((at - night(30)) / DAY)), "{big:?} {at}");
        let month: Vec<(Phase, bool)> = (0..30).map(|i| REAL.phase(SUN, night(30) + i * DAY)).collect();
        let mut names: Vec<(Phase, bool)> = month.iter().map(|&(p, more)| (p, more && !matches!(p, Phase::New | Phase::Full))).collect();
        names.dedup();
        use Phase::*;
        let more = [(New, false), (Crescent, true), (Quarter, true), (Gibbous, true), (Full, false)];
        assert_eq!(names[..5], more);
        assert_eq!(names[5..8], [(Gibbous, false), (Quarter, false), (Crescent, false)]);
        // While it grows, the right side is lit.
        assert!(REAL.face_of(SUN, night(30) + 7 * DAY).right && !REAL.face_of(SUN, night(30) + 22 * DAY).right);
    }

    #[test]
    fn a_full_moon_is_up_all_night_and_a_new_one_all_day() {
        let full = clock_minutes(2019, 8, 14, 0, 0);
        assert!(REAL.is_up(full) && !REAL.is_up(full + DAY / 2));
        let sets = REAL.next_turn(full).unwrap();
        assert!((4 * 60..9 * 60).contains(&(sets - full)), "{}", sets - full);
        assert!(!REAL.is_up(sets) && REAL.is_up(sets - 1));
        let rises = REAL.next_turn(sets).unwrap();
        assert!((11 * 60..14 * 60).contains(&(rises - sets)), "{}", rises - sets);
        let new = clock_minutes(2019, 7, 30, 0, 0);
        assert!(!REAL.is_up(new) && REAL.is_up(new + DAY / 2));
        // One that stands still never rises.
        assert_eq!(Moon { speed: 0.0, ..REAL }.next_turn(full), None);
    }

    #[test]
    fn it_goes_from_the_east_to_the_west() {
        let now = clock_minutes(2019, 7, 23, 9, 0);
        let (rises, sets) = REAL.pass(now).unwrap();
        assert!((11 * 60..14 * 60).contains(&(sets - rises)), "{}", sets - rises);
        let (from, top, to) = (REAL.seen(rises), REAL.seen((rises + sets) / 2), REAL.seen(sets));
        assert!(from.0 < -0.8 && to.0 > 0.8 && top.0.abs() < 0.05, "{from:?} {top:?} {to:?}");
        assert!(from.1 >= 0.0 && from.1 < 0.01 && to.1 <= 0.0 && top.1 > 0.8);
        // The same from any time while it is up, and the next one when it has set.
        for min in [rises, rises + 1, (rises + sets) / 2, sets - 1] {
            assert_eq!(REAL.pass(min), Some((rises, sets)));
        }
        let next = REAL.pass(sets).unwrap();
        assert!(next.0 > sets && (DAY..DAY + 90).contains(&(next.0 - rises)), "{}", next.0 - rises);
        // One that is never up.
        assert_eq!(Moon { lean: 90.0, beside: -9.0, ..REAL }.pass(now), None);
    }

    #[test]
    fn a_moon_that_stays_as_it_is_has_no_next_one() {
        let still = Moon { speed: 1.0, ..REAL };
        let night = clock_minutes(2019, 7, 28, 0, 0);
        assert_eq!(still.next_big(SUN, night), None);
        assert!((still.face_of(SUN, night).lit - still.face_of(SUN, night + 9 * DAY).lit).abs() < 1e-3);
    }

    #[test]
    fn it_is_told_only_while_it_is_as_the_game_has_it() {
        // As the game has them one after another, and then how much is lit.
        let mut game = [REAL.speed, 0.0, REAL.beside, REAL.sway, REAL.sways, 60.0, 120.0, 0.0f32];
        let base = game.as_mut_ptr() as usize;
        let at = At { speed: base, beside: base + 8, sway: base + 12, sways: base + 16, leans: [base + 20, base + 24], lit: base + 28 };
        // SAFETY: inside the list.
        let light = |lit: f32| unsafe { ((base + 28) as *mut f32).write(lit) };
        let mut watch = Watch { at: Some(at), ..Watch::default() };
        let start = clock_minutes(2019, 7, 28, 9, 0);
        light(REAL.face(SUN, start).lit + 0.03);
        let (moon, line) = watch.look(SUN, start);
        assert_eq!(moon, Some(REAL));
        assert!(line.unwrap().starts_with("the moon: "));
        // Once for each time.
        assert_eq!(watch.look(SUN, start + 1), (Some(REAL), None));
        light(0.9);
        assert_eq!(watch.look(SUN, start + APART).0, None);
        // Not again at once: it has to be right often enough.
        let mut again = |i: i64| {
            let now = start + (1 + i) * APART;
            light(REAL.face(SUN, now).lit);
            watch.look(SUN, now)
        };
        assert_eq!([1, 2, 3, 4].map(|i| again(i).0.is_some()), [false, false, false, true]);
        assert_eq!((5..60).filter_map(|i| again(i).1).count(), MOST_LINES as usize - 6);
        // Nothing to go by.
        assert_eq!(Watch::default().look(SUN, start), (None, None));
        light(f32::NAN);
        assert_eq!(watch.look(SUN, start), (None, None));
        assert_eq!(game.len(), 8);
    }
}
