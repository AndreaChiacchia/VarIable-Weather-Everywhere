//! Hail, for `force = Hail` with `hail = 1`, to try it: in no spell. The game's own type `HAIL` has it at 0, but its
//! file of sky presets has a layer that no type uses, `W_MOD_misc_Hail`: hail, with dense and heavy rain. Laid over a
//! heavy shower with the script command for such layers it hails, as Kerosene found, and PengVIn's Cheat Menu does it
//! so too. The game has room for one such layer: another one (the phone's, a room's, a cutscene's) is left alone, and
//! the hail comes back when that one has gone.
//!
//! The hail takes the place of the rain: the game makes two showers of what falls, the hail's share of it and the rest,
//! and tells only the rain's to its sounds (and to all else that asks for rain). With hail alone it is silent, as
//! Andrea heard. So a part of the rain stays ([`MOST`]). The game has sounds for hail, [`SOUND_SET`], which take the
//! place of the rain's while one of the two weathers of its state is its old type `hail`. No weather that hails is, so
//! that type is put there with no share of the sky at all ([`Trace`]).

use crate::log;

/// `W_MOD_misc_Hail`.
pub const LAYER: u32 = 0xEA72_B4DB;
/// From none to all of it.
const GROW_MS: u64 = 15_000;
const EVERY_MS: u64 = 100;
const LINE_MS: u64 = 5_000;
/// How much of what falls is hail, at the most: the rest is the rain that the sounds go by.
pub const MOST: f32 = 0.85;
/// From here on it sounds as hail does.
const SOUNDS_FROM: f32 = 0.5;
/// The game's old type for hail, which its sounds go by. (Its name leads to another type, which the game hasn't got.)
pub const TYPE: u32 = 0x75A9_E268;
/// `hail_soundset`, and what the game plays of it, by where the hail is to be heard from: `north`, and so on.
pub const SOUND_SET: u32 = 0x1F87_D4EF;
pub const SOUND: u32 = 0x7244_0E09;
/// The game may still be loading it.
const LOADS_MS: u64 = 10_000;
/// The game didn't take it: tried again after this long.
const AGAIN_MS: u64 = 10_000;

/// The place for one layer over the sky, by the game's commands.
pub trait Place {
    /// The layer there is by its number, negative for none. `None`: it can't be told.
    fn layer(&mut self) -> Option<i32>;
    fn put(&mut self, layer: u32);
    fn strength(&mut self, strength: f32);
    fn clear(&mut self);
}

#[derive(Default)]
pub struct Hail {
    /// The number of the layer, while it is there.
    ours: Option<i32>,
    strength: f32,
    /// Since when it should hail, and then since when the layer is there (ms).
    since: Option<u64>,
    last: u64,
    again: u64,
    /// The last thing that kept it away, once in the log.
    logged: Option<String>,
    /// The last one of [`Self::to_log`].
    line: Option<(u64, u64)>,
}

impl Hail {
    /// Brings it, or takes it away. What is new, for the log.
    pub fn tick(&mut self, want: bool, now: u64, place: &mut impl Place) -> Option<String> {
        if !want && self.ours.is_none() {
            *self = Hail::default();
            return None;
        }
        if want && self.since.is_some() && now.wrapping_sub(self.last) < EVERY_MS {
            return None;
        }
        self.last = now;
        self.since.get_or_insert(now);
        let Some(there) = place.layer() else { return want.then(|| self.once("the game doesn't tell what lies over its sky, so there is none".into())).flatten() };
        let lost = self.ours.is_some_and(|ours| ours != there);
        if lost {
            self.ours = None;
        }
        if !want {
            if !lost {
                place.clear();
            }
            *self = Hail::default();
            return Some("it stops".into());
        }
        if self.ours.is_some() {
            let grown = now.wrapping_sub(self.since.unwrap_or(now)) as f32 / GROW_MS as f32;
            let strength = (grown * MOST).clamp(0.01, MOST);
            if strength != self.strength {
                self.strength = strength;
                place.strength(strength);
                return (strength == MOST).then(|| "all of it is there".into());
            }
            return None;
        }
        if there >= 0 {
            return self.once(format!("something else lies over the sky (number {there}: the phone, a room or a scene?), it waits for that to go"));
        }
        if now < self.again {
            return None;
        }
        // It grows from here, after another layer too.
        self.since = Some(now);
        let strength = 0.01;
        place.put(LAYER);
        place.strength(strength);
        match place.layer().filter(|&n| n >= 0) {
            Some(n) => {
                (self.ours, self.strength, self.logged) = (Some(n), strength, None);
                Some(format!("the game's layer for it lies over the sky (number {n}), at {:.0}%", strength * 100.0))
            }
            None => {
                self.again = now + AGAIN_MS;
                self.once("the game doesn't take its layer for it".into())
            }
        }
    }

    /// The share of the hail in what falls, for the log: now and then, in the first two minutes of it.
    pub fn to_log(&mut self, now: u64) -> Option<f32> {
        let since = self.since.filter(|_| self.ours.is_some())?;
        let line = now.wrapping_sub(since) / LINE_MS;
        (line > 0 && line <= 24 && self.line.replace((since, line)) != Some((since, line))).then_some(self.strength)
    }

    /// Whether so much hail falls that it is to be heard.
    pub fn is_heard(&self) -> bool {
        self.ours.is_some() && self.strength >= SOUNDS_FROM
    }

    fn once(&mut self, what: String) -> Option<String> {
        (self.logged.as_ref() != Some(&what)).then(|| {
            self.logged = Some(what.clone());
            what
        })
    }
}

/// Whether the game has its sounds for hail: asked until it has, for as long as it may be loading them.
#[derive(Default)]
pub struct Sounds {
    since: Option<u64>,
    known: Option<bool>,
}

impl Sounds {
    pub fn there(&mut self, now: u64, ask: impl FnOnce() -> bool) -> bool {
        if self.known.is_none() {
            let since = *self.since.get_or_insert(now);
            self.known = if ask() { Some(true) } else { (now.wrapping_sub(since) >= LOADS_MS).then_some(false) };
            match self.known {
                Some(true) => log!("hail: the game has its own sounds for it"),
                Some(false) => log!("hail: the game doesn't have its own sounds for it, so only the rain is heard"),
                None => {}
            }
        }
        self.known == Some(true)
    }
}

/// The game's state of the weather, by the numbers of the types.
pub trait State {
    /// The type that is held.
    fn held(&mut self) -> Option<i32>;
    /// From, to, how far.
    fn state(&mut self) -> Option<(i32, i32, f32)>;
    /// Only the second of the two, with nothing of it in the sky.
    fn set_to(&mut self, to: i32) -> bool;
}

/// The old type `hail` as the second weather of the state, with no share, under a weather that is held: nothing moves
/// the state then.
#[derive(Default)]
pub struct Trace {
    /// Its number, while it is there.
    on: Option<i32>,
    refused: bool,
}

impl Trace {
    /// Puts type `hail` there, or takes it away. What is new, for the log.
    pub fn tick(&mut self, hail: Option<i32>, sky: &mut impl State) -> Option<&'static str> {
        let Some(hail) = hail else {
            let was = self.on.take()?;
            // (Whatever has set the weather since has set both.)
            if let Some((from, _, _)) = sky.state().filter(|&(from, to, _)| to == was && from != was) {
                sky.set_to(from);
            }
            return Some("the game's sounds for it stop");
        };
        let held = sky.held().filter(|&h| h >= 0 && h != hail)?;
        let (from, to, far) = sky.state()?;
        if from != held || to != held && to != hail || self.refused {
            return None;
        }
        if to == held || far != 0.0 {
            self.refused = !sky.set_to(hail);
            if self.refused {
                return Some("the game's state of the weather can't be written, so only the rain is heard");
            }
        }
        self.on.replace(hail).is_none().then_some("it sounds as the game's own hail now")
    }

    pub fn is_on(&self) -> bool {
        self.on.is_some()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[derive(Default)]
    struct Game {
        layer: Option<i32>,
        strength: f32,
        refuses: bool,
        calls: u32,
    }

    impl Place for Game {
        fn layer(&mut self) -> Option<i32> {
            self.calls += 1;
            Some(self.layer.unwrap_or(-1))
        }
        fn put(&mut self, layer: u32) {
            assert_eq!(layer, LAYER);
            assert_eq!(self.layer, None, "never over another one");
            self.layer = (!self.refuses).then_some(77);
        }
        fn strength(&mut self, strength: f32) {
            self.strength = strength;
        }
        fn clear(&mut self) {
            assert_eq!(self.layer, Some(77), "only its own");
            self.layer = None;
        }
    }

    #[test]
    fn the_layer_is_the_one_for_hail() {
        assert_eq!(crate::brain::joaat("W_MOD_misc_Hail"), LAYER);
        assert_eq!(["hail", "hail_soundset", "north"].map(crate::brain::joaat), [TYPE, SOUND_SET, SOUND]);
    }

    /// Some rain stays under it, or the game would play no sound, and it is heard only once there is a good part of it.
    #[test]
    fn some_rain_stays_and_the_hail_is_heard_once_there_is_enough() {
        let (mut h, mut g) = (Hail::default(), Game::default());
        for now in 0..400 {
            h.tick(true, now * 100, &mut g);
            assert!(g.strength <= MOST);
            assert_eq!(h.is_heard(), g.strength >= SOUNDS_FROM);
        }
        const { assert!(MOST < 1.0 && SOUNDS_FROM < MOST) };
        // Something else lies over the sky: no hail to hear.
        g.layer = Some(9);
        h.tick(true, 50_000, &mut g);
        assert!(!h.is_heard());
    }

    #[test]
    fn the_log_tells_of_the_rain_under_it_for_two_minutes() {
        let (mut h, mut g) = (Hail::default(), Game::default());
        let lines = (0..3_000).filter(|t| {
            h.tick(true, t * 100, &mut g);
            h.to_log(t * 100).is_some()
        });
        assert_eq!(lines.count(), 24);
    }

    #[test]
    fn the_games_sounds_are_asked_for_until_they_are_there() {
        let mut s = Sounds::default();
        assert!(!s.there(0, || false) && !s.there(5_000, || false) && s.there(5_100, || true));
        assert!(s.there(90_000, || unreachable!("it is known")));
        let mut none = Sounds::default();
        assert!(!none.there(0, || false) && !none.there(LOADS_MS, || false));
        assert!(!none.there(90_000, || unreachable!("it is known")));
    }

    struct Weather {
        held: i32,
        state: (i32, i32, f32),
        refuses: bool,
        sets: u32,
    }

    impl State for Weather {
        fn held(&mut self) -> Option<i32> {
            Some(self.held)
        }
        fn state(&mut self) -> Option<(i32, i32, f32)> {
            Some(self.state)
        }
        fn set_to(&mut self, to: i32) -> bool {
            self.sets += 1;
            if !self.refuses {
                (self.state.1, self.state.2) = (to, 0.0);
            }
            !self.refuses
        }
    }

    #[test]
    fn the_trace_is_no_part_of_the_sky_and_goes_as_it_came() {
        let (mut t, mut w) = (Trace::default(), Weather { held: 5, state: (5, 5, 0.6), refuses: false, sets: 0 });
        assert_eq!((t.tick(None, &mut w), w.sets), (None, 0));
        assert!(t.tick(Some(13), &mut w).is_some() && t.is_on());
        for _ in 0..50 {
            assert_eq!(t.tick(Some(13), &mut w), None);
        }
        assert_eq!((w.state, w.sets), ((5, 13, 0.0), 1));
        // Something moves on in it: back at once.
        w.state.2 = 0.1;
        t.tick(Some(13), &mut w);
        assert_eq!(w.state, (5, 13, 0.0));
        assert!(t.tick(None, &mut w).is_some() && !t.is_on());
        assert_eq!(w.state, (5, 5, 0.0));
    }

    #[test]
    fn the_trace_leaves_other_weathers_alone() {
        // A change, a mix, a mission's weather, nothing held, and its own type held (the tour).
        for (held, state) in [(5, (5, 6, 0.4)), (5, (6, 5, 0.4)), (7, (5, 5, 0.0)), (-1, (5, 5, 0.0)), (13, (13, 13, 0.0))] {
            let (mut t, mut w) = (Trace::default(), Weather { held, state, refuses: false, sets: 0 });
            assert_eq!((t.tick(Some(13), &mut w), t.is_on(), w.state, w.sets), (None, false, state, 0));
        }
        // Another weather came while it was there: nothing to take away.
        let (mut t, mut w) = (Trace::default(), Weather { held: 5, state: (5, 5, 0.0), refuses: false, sets: 0 });
        t.tick(Some(13), &mut w);
        w.state = (8, 9, 0.3);
        t.tick(None, &mut w);
        assert_eq!((w.state, w.sets), ((8, 9, 0.3), 1));
        // One that can't be written is asked once.
        let (mut t, mut w) = (Trace::default(), Weather { held: 5, state: (5, 5, 0.0), refuses: true, sets: 0 });
        (0..9).for_each(|_| _ = t.tick(Some(13), &mut w));
        assert_eq!((t.is_on(), w.sets), (false, 1));
    }

    #[test]
    fn it_grows_stays_and_goes() {
        let (mut h, mut g) = (Hail::default(), Game::default());
        for now in 0..50 {
            assert_eq!(h.tick(false, now * 100, &mut g), None);
        }
        assert_eq!(g.calls, 0, "nothing is asked while there is none");
        let mut lines = 0;
        let mut before = 0.0;
        for now in 50..400 {
            lines += h.tick(true, now * 100, &mut g).is_some() as u32;
            assert!(g.strength >= before);
            before = g.strength;
        }
        assert_eq!((g.layer, g.strength, lines), (Some(77), MOST, 2));
        assert!(h.tick(false, 40_001, &mut g).is_some());
        assert_eq!((g.layer, h.tick(false, 40_100, &mut g)), (None, None));
    }

    #[test]
    fn another_layer_is_left_alone_and_the_hail_comes_back_after_it() {
        let (mut h, mut g) = (Hail::default(), Game { layer: Some(5), ..Game::default() });
        let run = |h: &mut Hail, g: &mut Game, from: u64| (from..from + 300).filter(|t| h.tick(true, t * 100, g).is_some()).count();
        assert_eq!(run(&mut h, &mut g, 0), 1);
        assert_eq!(g.layer, Some(5));
        g.layer = None;
        // It grows then, however long it waited.
        h.tick(true, 30_000, &mut g);
        assert_eq!((g.layer, g.strength), (Some(77), 0.01));
        run(&mut h, &mut g, 301);
        assert_eq!((g.layer, g.strength), (Some(77), MOST));
        // The phone comes up and has its own.
        g.layer = Some(9);
        run(&mut h, &mut g, 600);
        assert_eq!(g.layer, Some(9));
        // Nothing of it is cleared when the hail ends just then.
        h.tick(false, 90_050, &mut g);
        assert_eq!(g.layer, Some(9));
    }

    #[test]
    fn a_game_that_doesnt_take_it_is_asked_now_and_then() {
        let (mut h, mut g) = (Hail::default(), Game { refuses: true, ..Game::default() });
        let lines = (0..600).filter(|t| h.tick(true, t * 100, &mut g).is_some()).count();
        assert_eq!((lines, g.layer), (1, None));
        g.refuses = false;
        (600..800).for_each(|t| drop(h.tick(true, t * 100, &mut g)));
        assert_eq!((g.layer, g.strength), (Some(77), MOST));
    }
}
