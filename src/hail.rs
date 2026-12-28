//! Hail, for `force = Hail` with `hail = 1`, to try it: in no spell. The game's own type `HAIL` has it at 0, but its
//! file of sky presets has a layer that no type uses, `W_MOD_misc_Hail`: hail, with dense and heavy rain. Laid over a
//! heavy shower with the script command for such layers it hails, as Kerosene found, and PengVIn's Cheat Menu does it
//! so too. The game has room for one such layer: another one (the phone's, a room's, a cutscene's) is left alone, and
//! the hail comes back when that one has gone.

/// `W_MOD_misc_Hail`.
pub const LAYER: u32 = 0xEA72_B4DB;
/// From none to all of it.
const GROW_MS: u64 = 15_000;
const EVERY_MS: u64 = 100;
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
    /// Since when it should hail (ms).
    since: Option<u64>,
    last: u64,
    again: u64,
    /// The last thing that kept it away, once in the log.
    logged: Option<String>,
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
        let since = *self.since.get_or_insert(now);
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
        let strength = (now.wrapping_sub(since) as f32 / GROW_MS as f32).clamp(0.01, 1.0);
        if self.ours.is_some() {
            if strength != self.strength {
                self.strength = strength;
                place.strength(strength);
                return (strength == 1.0).then(|| "all of it is there".into());
            }
            return None;
        }
        if there >= 0 {
            return self.once(format!("something else lies over the sky (number {there}: the phone, a room or a scene?), it waits for that to go"));
        }
        if now < self.again {
            return None;
        }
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

    fn once(&mut self, what: String) -> Option<String> {
        (self.logged.as_ref() != Some(&what)).then(|| {
            self.logged = Some(what.clone());
            what
        })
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
        assert_eq!((g.layer, g.strength, lines), (Some(77), 1.0, 2));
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
        run(&mut h, &mut g, 300);
        assert_eq!(g.layer, Some(77));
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
        assert_eq!((g.layer, g.strength), (Some(77), 1.0));
    }
}
