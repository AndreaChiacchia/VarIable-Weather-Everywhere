//! One change of the weather, a step each tick.
//!
//! The game keeps its weather as "from this type, to that one, so far on the way", and everything the
//! weather drives reads that. The game's own cycle moves it, and so does `SET_CURR_WEATHER_STATE`,
//! which the mod steps with. A timed change by `SET_WEATHER_TYPE` (blend and seconds) is another
//! thing: a type laid over that state with a weight of its own. About half of what reads the weather
//! knows of it, the rest stays on the old weather until the new one is held, and then jumps.
//!
//! Holding a weather that the state isn't wholly on yet (from and to) also takes an extra step in
//! the game that holding one it is on doesn't. So a change ends with the state on the new weather,
//! and that is held.
//!
//! This is the arithmetic of it and a record of how the game took it, for the log; the commands are
//! in [`crate::runtime`].

/// The game's weather: from, to, how far (0 to 1).
pub type Sky = (u32, u32, f32);

/// This close to an end of a change (0 or 1), the sky is at it.
const AT_AN_END: f32 = 0.005;
/// The game shows a step as given when it is this close: its own clock moves it on by a hair.
const FOLLOWED: f32 = 0.02;

/// What the sky did when the fade began.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Start {
    /// It was on one weather.
    Still,
    /// It was this far on the same way already: it waits there for the fade to come by.
    Ahead(f32),
    /// It was `at` on the way from `a` to `b`: it goes to `end` (0 or 1) of that first.
    Between { a: u32, b: u32, at: f32, end: f32 },
}

/// A change from one weather to another over `len_ms`, and how the game took it.
#[derive(Clone, Debug)]
pub struct Fade {
    pub from: u32,
    pub to: u32,
    len_ms: u64,
    start: Start,
    /// How far the last step was, and the sky it gave.
    t: f32,
    given: Option<Sky>,
    /// What the game showed at the step before.
    seen: Option<Sky>,
    steps: u32,
    followed: u32,
    /// The largest move of the sky from one step to the next.
    largest: f32,
    /// What the game showed a quarter, half and three quarters of the way.
    on_the_way: [Option<f32>; 3],
    /// It waits behind a dark screen, and has done so before.
    waiting: bool,
    waited: bool,
}

impl Fade {
    /// A fade over a game that shows `sky`.
    pub fn new(from: u32, to: u32, len_ms: u64, sky: Sky) -> Fade {
        let (a, b, at) = sky;
        let moving = a != 0 && b != 0 && a != b && (AT_AN_END..=1.0 - AT_AN_END).contains(&at);
        let start = match () {
            _ if !moving => Start::Still,
            _ if (a, b) == (from, to) => Start::Ahead(at),
            _ if (a, b) == (to, from) => Start::Ahead(1.0 - at),
            _ if from == b => Start::Between { a, b, at, end: 1.0 },
            _ if from == a => Start::Between { a, b, at, end: 0.0 },
            _ => Start::Still,
        };
        Fade {
            from,
            to,
            len_ms,
            start,
            t: 0.0,
            given: None,
            seen: None,
            steps: 0,
            followed: 0,
            largest: 0.0,
            on_the_way: [None; 3],
            waiting: false,
            waited: false,
        }
    }

    /// Whether `t` of a change from `from` to `to` over `len_ms` is this one going on.
    pub fn goes_on(&self, from: u32, to: u32, len_ms: u64, t: f32) -> bool {
        (self.from, self.to, self.len_ms) == (from, to, len_ms) && t >= self.t
    }

    /// Whether another change was under way when it began, which it finishes first.
    pub fn finishes_another(&self) -> bool {
        matches!(self.start, Start::Between { .. })
    }

    /// The sky to give the game, `t` (0 to 1) of the way; `sky` is what it shows now, from the last
    /// step.
    pub fn step(&mut self, t: f32, sky: Sky) -> Sky {
        self.note(sky);
        if std::mem::take(&mut self.waiting) {
            self.seen = None; // it catches up now, while the screen is still dark
        }
        self.t = t.clamp(0.0, 1.0);
        self.steps += 1;
        let next = self.at(self.t);
        self.given = Some(next);
        next
    }

    /// The sky `t` of the way.
    fn at(&self, t: f32) -> Sky {
        match self.start {
            // There: not "all of the way", which the game would go on from by itself.
            _ if t >= 1.0 => (self.to, self.to, 0.0),
            Start::Still => (self.from, self.to, t),
            Start::Ahead(at) => (self.from, self.to, t.max(at)),
            Start::Between { a, b, at, end } => {
                // Both at the same speed: what is left of the other change, then a whole one.
                let left = (end - at).abs();
                let first = left / (1.0 + left);
                if t < first {
                    (a, b, at + (end - at) * t / first)
                } else {
                    (self.from, self.to, (t - first) / (1.0 - first))
                }
            }
        }
    }

    /// The step given last, if the game still shows that change (nothing else has set the weather).
    pub fn still_there(&self, sky: Sky) -> Option<Sky> {
        self.given.filter(|g| (g.0, g.1) == (sky.0, sky.1))
    }

    /// The sky to give the game for the change to wait where it is, if it is still there.
    pub fn wait(&mut self, sky: Sky) -> Option<Sky> {
        (self.waiting, self.waited) = (true, true);
        self.still_there(sky)
    }

    /// Notes what the game made of the last step.
    fn note(&mut self, sky: Sky) {
        let Some(given) = self.given else { return };
        if self.still_there(sky).is_some() && (sky.2 - given.2).abs() <= FOLLOWED {
            self.followed += 1;
        }
        if let Some(before) = self.seen.replace(sky).filter(|b| (b.0, b.1) == (sky.0, sky.1)) {
            self.largest = self.largest.max((sky.2 - before.2).abs());
        }
        let own_way = (given.0, given.1) == (self.from, self.to) && self.still_there(sky).is_some();
        for (i, shown) in self.on_the_way.iter_mut().enumerate() {
            // (Of its own way: a change it finishes first doesn't count.)
            if shown.is_none() && own_way && given.2 >= 0.25 * (i + 1) as f32 {
                *shown = Some(sky.2);
            }
        }
    }

    /// How it went, for the log; `sky` is what the game shows now, from the last step.
    pub fn summary(&mut self, sky: Sky) -> String {
        self.note(sky);
        let shown = self.on_the_way.map(|s| s.map_or("-".to_string(), |s| format!("{:.0}%", s * 100.0)));
        format!(
            "{} of {} steps over {:.0} s taken by the game; a quarter, half and three quarters of the way it showed {}; its largest step was {:.1}%{}",
            self.followed,
            self.steps,
            self.len_ms as f32 / 1000.0,
            shown.join(", "),
            self.largest * 100.0,
            if self.waited { " (not counting where the screen was dark)" } else { "" }
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const A: u32 = 0xA;
    const B: u32 = 0xB;
    const C: u32 = 0xC;

    /// Runs a fade over a game that shows each step as given: the skies it showed.
    fn run(from: u32, to: u32, sky: Sky) -> (Fade, Vec<Sky>) {
        let mut f = Fade::new(from, to, 60_000, sky);
        let mut out = vec![sky];
        for i in 0..1000 {
            let next = f.step(i as f32 / 1000.0, out[out.len() - 1]);
            out.push(next);
        }
        (f, out)
    }

    /// How much of each weather a sky is made of.
    fn part(sky: Sky, w: u32) -> f32 {
        (if sky.0 == w { 1.0 - sky.2 } else { 0.0 }) + if sky.1 == w { sky.2 } else { 0.0 }
    }

    #[test]
    fn the_sky_never_jumps_whatever_it_was_doing() {
        for sky in [(A, A, 0.0), (A, A, 0.7), (A, B, 0.0), (A, B, 0.3), (A, B, 0.6), (B, A, 0.4), (B, A, 0.9), (A, C, 0.4), (C, A, 0.8)] {
            let shown = if sky.2 < 0.5 { sky.0 } else { sky.1 };
            let (_, all) = run(shown, B, sky);
            for (i, two) in all.windows(2).enumerate() {
                for w in [A, B, C] {
                    let step = (part(two[1], w) - part(two[0], w)).abs();
                    assert!(step < 0.003, "{sky:?}: {w:x} moved by {step} at {i}: {two:?}");
                }
            }
            assert!(part(all[all.len() - 1], B) > 0.99, "{sky:?}: not there at the end");
        }
    }

    #[test]
    fn another_change_under_way_is_finished_first() {
        let (f, all) = run(C, B, (A, C, 0.6));
        assert!(f.finishes_another());
        assert_eq!((all[1].0, all[1].1), (A, C));
        assert!(part(all[1 + 1000 * 2 / 7 + 1], C) > 0.99);
        // The marks are those of its own way.
        let mut f = f;
        let said = f.summary(all[all.len() - 1]);
        assert!(said.contains("showed 25%, 50%, 75%"), "{said}");
        assert!(!run(A, B, (A, A, 0.6)).0.finishes_another());
        // A state that can't be read is taken as still.
        assert!(!run(A, B, (0, 0, 0.0)).0.finishes_another());
        assert!(!run(A, B, (A, C, f32::NAN)).0.finishes_another());
    }

    #[test]
    fn the_record_tells_a_fade_from_none() {
        let (mut f, all) = run(A, B, (A, A, 0.0));
        let said = f.summary(all[all.len() - 1]);
        assert!(said.starts_with("1000 of 1000 steps over 60 s"), "{said}");
        assert!(said.contains("25%, 50%, 75%") && said.contains("largest step was 0.1%"), "{said}");
        // A game that stays on the old weather.
        let mut f = Fade::new(A, B, 60_000, (A, A, 0.0));
        for i in 0..1000 {
            f.step(i as f32 / 1000.0, (A, A, 0.0));
        }
        let said = f.summary((A, A, 0.0));
        assert!(said.starts_with("0 of 1000 steps") && said.contains("-, -, -"), "{said}");
    }

    #[test]
    fn at_the_end_the_sky_is_on_the_new_weather_alone() {
        for sky in [(A, A, 0.0), (A, B, 0.3), (C, A, 0.8)] {
            let mut f = Fade::new(A, B, 60_000, sky);
            assert_eq!(f.step(1.0, sky), (B, B, 0.0));
            assert_eq!(f.step(1.2, (B, B, 0.0)), (B, B, 0.0));
        }
    }

    #[test]
    fn a_dark_screen_is_no_jump() {
        let mut f = Fade::new(A, B, 60_000, (A, A, 0.0));
        let mut sky = (A, A, 0.0);
        for i in 0..1000 {
            // From 0.3 to 0.6 the screen is dark, and the game goes on by itself meanwhile.
            sky = if (300..600).contains(&i) { f.wait((A, B, sky.2 + 0.001)).unwrap() } else { f.step(i as f32 / 1000.0, sky) };
            assert!(!(300..600).contains(&i) || (sky.2 - 0.299).abs() < 1e-6);
        }
        let said = f.summary(sky);
        assert!(said.contains("largest step was 0.1% (not counting"), "{said}");
        assert_eq!(f.wait((C, C, 0.0)), None);
    }

    #[test]
    fn a_fade_goes_on_only_forward() {
        let mut f = Fade::new(A, B, 60_000, (A, A, 0.0));
        f.step(0.4, (A, A, 0.0));
        assert!(f.goes_on(A, B, 60_000, 0.4) && f.goes_on(A, B, 60_000, 0.5));
        assert!(!f.goes_on(A, B, 60_000, 0.0) && !f.goes_on(A, C, 60_000, 0.5) && !f.goes_on(A, B, 50_000, 0.5));
        assert_eq!(f.still_there((A, B, 0.41)), Some((A, B, 0.4)));
        assert_eq!(f.still_there((C, C, 0.0)), None);
    }
}
