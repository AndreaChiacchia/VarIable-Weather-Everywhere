//! The best moments of the weather to come: when it is good for the beach, a drive, or a picture. They are
//! picked from the plan, so nothing here is made up; no game and no drawing, so it is tested.

use super::draw::Icon;
use super::report::{DAY, Report, Sky, Wet};
use super::words::capital;
use crate::brain::Kind;

const HOUR: i64 = 60;

/// What a moment is good for.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum What {
    Beach,
    /// Hours without rain, for a car without a roof.
    Drive,
    Sunset,
    Stars,
    /// Lightning, seen from under a roof.
    Lightning,
    /// Rain by night, with the city's lights on the streets.
    Neon,
    /// Mist or fog as the sun comes up.
    Dawn,
}

impl What {
    pub const ALL: [What; 7] = [What::Beach, What::Drive, What::Sunset, What::Stars, What::Lightning, What::Neon, What::Dawn];
}

#[derive(Clone, Debug, PartialEq)]
pub struct Moment {
    pub what: What,
    /// The in-game minutes it is from and to; one that is on already is from now.
    pub from: i64,
    pub to: i64,
    /// The weather it has, or most of it.
    pub sky: Sky,
}

/// How long before the sun is down its colours begin.
pub(super) const GLOW: i64 = 20;
/// The other weather of a mix from this share on (percent) can be seen.
const SEEN: u8 = 25;

fn both(sky: &Sky, is: fn(Kind) -> bool) -> bool {
    is(sky.kind) && sky.mix.is_none_or(|(other, share)| share < SEEN || is(other))
}

fn dry(sky: &Sky) -> bool {
    sky.wet() == Wet::Dry
}

fn fair(sky: &Sky) -> bool {
    dry(sky) && both(sky, Kind::is_fair)
}

/// Open sky, or enough of it between the clouds.
pub(super) fn open(sky: &Sky) -> bool {
    dry(sky) && sky.kind.has_open_sky() && both(sky, |k| k.has_open_sky() || k == Kind::Clouds)
}

fn rainy(sky: &Sky) -> bool {
    matches!(sky.wet(), Wet::Rain(_)) && !rough(sky)
}

/// Weather to stay away from.
fn rough(sky: &Sky) -> bool {
    matches!(sky.kind, Kind::TropicalStorm | Kind::Hurricane)
}

fn misty(sky: &Sky) -> bool {
    matches!(sky.kind, Kind::Misty | Kind::Fog)
}

fn lightning(sky: &Sky) -> bool {
    sky.kind.is_stormy() && !rough(sky)
}

/// The longest time between these minutes with such a weather all through it, and the weather there is most
/// of then.
fn longest(r: &Report, (from, to): (i64, i64), is: fn(&Sky) -> bool) -> Option<(i64, i64, Sky)> {
    let mut runs: Vec<(i64, i64, i64, &Sky)> = Vec::new();
    for (a, b, sky) in r.within(from.max(r.now), to).filter(|(.., sky)| is(sky)) {
        match runs.last_mut() {
            Some(run) if run.1 == a => {
                if b - a > run.2 {
                    (run.2, run.3) = (b - a, sky);
                }
                run.1 = b;
            }
            _ => runs.push((a, b, b - a, sky)),
        }
    }
    // (The first of two that are as long.)
    let best = runs.into_iter().rev().max_by_key(|(a, b, ..)| b - a)?;
    Some((best.0, best.1, best.3.clone()))
}

impl Report {
    /// The best moments from now to the end of tomorrow, in the order they come. One that is on already is
    /// among them as long as there is some of it left.
    pub fn moments(&self) -> Vec<Moment> {
        let today = self.now.div_euclid(DAY) * DAY;
        let (rise, set) = self.sun;
        let mut all = Vec::new();
        // (The night before today may still go on.)
        for day in [today - DAY, today, today + DAY] {
            let mut add = |what, hours: (i64, i64), is, least: i64| {
                let Some((from, to, sky)) = longest(self, (day + hours.0, day + hours.1), is) else { return };
                let least = if from <= self.now { least / 3 } else { least };
                if to - from >= least {
                    all.push(Moment { what, from, to, sky });
                }
            };
            add(What::Dawn, (rise - 2 * HOUR, rise + 2 * HOUR), misty, 40);
            add(What::Beach, (10 * HOUR, 17 * HOUR), fair, 2 * HOUR);
            add(What::Drive, (8 * HOUR, 22 * HOUR), |sky| dry(sky) && !misty(sky), 4 * HOUR);
            add(What::Stars, (set + HOUR, DAY + rise - HOUR), fair, 2 * HOUR);
            add(What::Neon, (set + HOUR / 2, DAY + rise - HOUR / 2), rainy, 45);
            add(What::Lightning, (0, DAY), lightning, 20);
            // The sky as the sun goes down, and just before.
            let (from, at) = (day + set - GLOW, day + set);
            if at > self.now
                && let Some(sky) = self.at(at)
                && let Some(before) = self.at(from.max(self.now))
                && open(sky)
                && open(before)
            {
                all.push(Moment { what: What::Sunset, from, to: at + 10, sky: sky.clone() });
            }
        }
        all.sort_by_key(|m| (m.from, m.to));
        all
    }
}

impl Moment {
    /// It is on now.
    pub fn is_on(&self, r: &Report) -> bool {
        self.from <= r.now
    }

    pub const fn icon(&self) -> Icon {
        match self.what {
            What::Beach => Icon::Beach,
            What::Drive => Icon::Car,
            What::Sunset => Icon::Sunset,
            What::Stars => Icon::Stars,
            What::Lightning => Icon::Storm,
            What::Neon => Icon::Neon,
            What::Dawn => Icon::Dawn,
        }
    }

    /// At most 20 letters.
    pub fn title(&self, r: &Report) -> &'static str {
        let l = r.language;
        match self.what {
            What::Beach => l.say("Beach weather", "Tempo da spiaggia"),
            What::Drive => l.say("Top-down drive", "Giro in cabrio"),
            What::Sunset if fair(&self.sky) => l.say("Clear sunset", "Tramonto limpido"),
            What::Sunset => l.say("Colourful sunset", "Tramonto acceso"),
            What::Stars => l.say("Stargazing", "Notte di stelle"),
            What::Lightning => l.say("Lightning show", "Spettacolo di fulmini"),
            What::Neon => l.say("Neon on wet streets", "Neon sull'asfalto"),
            What::Dawn if self.sky.kind == Kind::Fog => l.say("Fog at dawn", "Nebbia all'alba"),
            What::Dawn => l.say("Mist at dawn", "Foschia all'alba"),
        }
    }

    /// When: "From 11:08 to 13:30".
    pub fn when(&self, r: &Report) -> String {
        let l = r.language;
        match self.what {
            What::Sunset => l.around(&r.time(self.to - 10)),
            _ if self.is_on(r) => l.until(&r.time(self.to)),
            _ => l.from_until(&r.time(self.from), &r.time(self.to)),
        }
    }

    /// Why, in a few words, and in fewer.
    pub fn why(&self, r: &Report) -> [String; 2] {
        let (l, name) = (r.language, r.language.name(self.sky.kind));
        let same = |s: &str| [s.to_string(), s.to_string()];
        match self.what {
            What::Beach => {
                let warmths = (self.from..self.to).step_by(10).filter_map(|min| r.warmth(min));
                match warmths.max_by(f32::total_cmp) {
                    Some(t) => {
                        let up_to = format!("{} {}°", l.say("up to", "fino a"), t as i32);
                        [format!("{name}, {up_to}"), capital(&up_to)]
                    }
                    None => same(name),
                }
            }
            What::Drive => match (r.play_until(self.from), r.play_until(self.to)) {
                (Some(a), Some(b)) => [format!("{}, {}", l.say("Dry", "Asciutto"), l.long_play(b - a).to_lowercase()), l.long_play(b - a)],
                _ => same(l.say("No rain at all", "Niente pioggia")),
            },
            What::Sunset if fair(&self.sky) => same(l.say("Hardly a cloud", "Quasi senza nuvole")),
            What::Sunset => match self.sky.kind {
                Kind::ScatteredClouds => same(l.say("Only scattered clouds", "Solo nubi sparse")),
                _ => same(l.say("Clouds with open sky", "Nubi e cielo aperto")),
            },
            What::Stars => {
                let middle = (self.from + self.to) / 2;
                same(match r.moon.map(|m| (m.is_up(middle), m.face(r.sun, middle).lit)) {
                    Some((false, _)) => l.say("Clear, and no moon", "Sereno, senza luna"),
                    Some((true, lit)) if lit < 0.2 => l.say("Clear, almost no moon", "Sereno, quasi senza luna"),
                    Some((true, lit)) if lit > 0.8 => l.say("Clear, with a big moon", "Sereno, con una gran luna"),
                    _ => l.say("Not a cloud in the sky", "Nemmeno una nuvola"),
                })
            }
            What::Lightning => same(l.say("Best from under a roof", "Meglio da sotto un tetto")),
            What::Neon => [format!("{name}, {}", l.say("good for photos", "belle foto")), l.say("Good for photos", "Belle foto").into()],
            What::Dawn => same(&l.sun_rises(&r.time(r.sun.0))),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::super::draw::{Font, Weight};
    use super::super::report::tests::{NOW, stormy, with};
    use super::super::words::Language;
    use super::*;
    use Kind::*;

    /// (It is 18:03 there.)
    const MIDNIGHT: i64 = NOW - 18 * 60 - 3;

    /// These weathers from so many minutes of today on, at an hour of today.
    fn at(hour: i64, list: &[(i64, Kind)]) -> Report {
        let mut r = with(list);
        r.now = MIDNIGHT + hour * 60;
        r.spans.iter_mut().for_each(|s| (s.from, s.play) = ((s.from - NOW + MIDNIGHT).max(r.now), (s.from - NOW - hour * 60).max(0) / 10));
        r.end = r.now + 2 * DAY;
        r
    }

    fn told(r: &Report) -> Vec<(What, String)> {
        r.moments().iter().map(|m| (m.what, m.when(r))).collect()
    }

    #[test]
    fn a_sunny_day_has_the_beach_a_drive_a_sunset_and_stars() {
        let r = at(9, &[(0, Overcast), (11 * 60, HighPressure), (14 * 60, ScatteredClouds), (20 * 60, Clear), (30 * 60, Rain)]);
        let want = [
            (What::Drive, "Until 22:00"),
            (What::Beach, "From 11:00 to 14:00"),
            (What::Sunset, "Around 19:30"),
            (What::Stars, "From 20:30 to 05:50"),
            // (Tomorrow's.)
            (What::Neon, "From 20:00 to 06:20"),
        ];
        assert_eq!(told(&r), want.map(|(w, t)| (w, t.to_string())));
        let (all, why) = (r.moments(), |m: &Moment| m.why(&r)[0].clone());
        assert_eq!([why(&all[0]), why(&all[1]), why(&all[2])], ["Dry, about 1 h 18 min of play", "High pressure, up to 25°", "Only scattered clouds"]);
        assert_eq!((all[2].title(&r), all[1].icon()), ("Colourful sunset", Icon::Beach));
    }

    #[test]
    fn a_wet_night_has_neon_and_a_storm_its_lightning() {
        let r = at(12, &[(0, Overcast), (21 * 60, Thunderstorm), (22 * 60, Shower), (28 * 60, Fog), (32 * 60, DarkOvercast), (34 * 60, Rain)]);
        let want = [
            (What::Drive, "Until 21:00"),
            (What::Lightning, "From 21:00 to 22:00"),
            (What::Neon, "From 21:00 to 04:00"),
            (What::Dawn, "From 04:50 to 08:00"),
            (What::Neon, "From 20:00 to 06:20"),
        ];
        assert_eq!(told(&r), want.map(|(w, t)| (w, t.to_string())));
        let all = r.moments();
        assert_eq!((all[3].title(&r), all[3].why(&r)[0].as_str()), ("Fog at dawn", "The sun rises at 06:50"));
        // Nobody is sent out into a hurricane.
        assert_eq!(at(12, &[(0, Hurricane)]).moments(), []);
    }

    #[test]
    fn what_is_nearly_over_or_too_short_is_left_out() {
        assert_eq!(told(&at(16, &[(0, Sunny), (16 * 60 + 30, Rain)])), [(What::Neon, "From 20:00 to 06:20".into()), (What::Neon, "From 20:00 to 06:20".into())]);
        let r = at(16, &[(0, Sunny), (17 * 60, Overcast), (18 * 60, Rain)]);
        assert_eq!(told(&r)[0], (What::Beach, "Until 17:00".into()));
        // A sunset under a sky that is half overcast can't be seen.
        let mut r = at(16, &[(0, ScatteredClouds)]);
        assert!(r.moments().iter().any(|m| m.what == What::Sunset));
        r.spans[0].sky.as_mut().unwrap().mix = Some((Overcast, 40));
        assert!(r.moments().iter().all(|m| m.what != What::Sunset));
        assert_eq!(with(&[]).moments(), []);
    }

    #[test]
    fn the_night_that_goes_on_is_told_after_midnight() {
        let r = at(1, &[(0, Clear), (4 * 60, Rain), (36 * 60, Clouds)]);
        assert_eq!(told(&r)[0], (What::Stars, "Until 04:00".into()));
    }

    #[test]
    fn stars_are_told_with_the_moon() {
        let r = |nights: i64| {
            let mut r = at(12, &[(0, Clear)]);
            // The moon was new on 30 August 2019.
            let on = crate::brain::clock_minutes(2019, 7, 29, 12, 0) + nights * DAY - r.now;
            r.spans.iter_mut().for_each(|s| s.from += on);
            (r.now, r.end) = (r.now + on, r.end + on);
            r.moments().iter().find(|m| m.what == What::Stars).unwrap().why(&r)[0].clone()
        };
        assert_eq!([r(0), r(15)], ["Clear, and no moon", "Clear, with a big moon"]);
        let mut unknown = at(12, &[(0, Clear)]);
        unknown.moon = None;
        assert_eq!(unknown.moments().last().unwrap().why(&unknown)[0], "Not a cloud in the sky");
    }

    #[test]
    fn the_texts_fit_on_the_page_and_in_an_alert() {
        let font = Font::new().unwrap();
        for language in [Language::English, Language::Italian] {
            for clock24 in [true, false] {
                for k in Kind::ALL {
                    for hour in [1, 7, 11, 18] {
                        let r = Report { language, clock24, ..at(hour, &[(0, k), (19 * 60, Clear), (20 * 60, k), (40 * 60, Sunny)]) };
                        for m in r.moments() {
                            let why = m.why(&r);
                            assert!(m.title(&r).chars().count() <= 21, "{}", m.title(&r));
                            for text in [m.title(&r), &m.when(&r), &why[1]] {
                                assert!(font.has(text), "{text}");
                                assert!(font.width(text, 22.0, Weight::Bold) < 326.0, "{text}");
                            }
                        }
                    }
                }
            }
        }
        assert!(!stormy().moments().is_empty());
    }
}
