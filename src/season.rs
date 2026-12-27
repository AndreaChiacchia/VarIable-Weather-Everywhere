//! The mod's own seasons: winter, spring, summer and autumn, one after the other, each some in-game days long.
//!
//! A season rules nothing out but the weathers that the game has for another one. It shifts odds
//! ([`Climate`]): how often there is sun, how often it storms, which weathers a spell has more of, how well the
//! days ahead can be told. All of that is on top of the player's settings, and the spells, how long everything
//! lasts, the mixes and the fades stay what they are.
//!
//! * No border is sharp: for some days around a change both seasons count ([`Cycle::climate`]).
//! * No two years are alike: each season has a mood of its own ([`Cycle::mood`]). One summer is mild, another
//!   one rough.
//! * Some spells have cooler air ([`Air`]): then the cooler versions come, for as long as the spell lasts, so
//!   that it doesn't get warmer and cooler with every cloud.
//! * Hurricanes keep to no season, but late summer and the first half of autumn have most of them ([`tropics`]).
//! * Sunrise and sunset move a little each day ([`sun_times`]).
//!
//! It goes by days of the weather clock, not by the game's date, which loads and missions move. Where the
//! cycle is ([`Cycle`]) is all there is to save: the moods and the borders follow from the number of the season.

use std::collections::HashMap;
use std::f64::consts::PI;
use std::sync::LazyLock;

use crate::brain::{GAME_TYPE_NAMES, Kind, Rng, Weather, joaat, taken_apart};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Season {
    Winter,
    Spring,
    Summer,
    Autumn,
}

impl Season {
    /// In the order they come, a year.
    pub const ALL: [Season; 4] = [Season::Winter, Season::Spring, Season::Summer, Season::Autumn];

    pub const fn name(self) -> &'static str {
        match self {
            Season::Winter => "winter",
            Season::Spring => "spring",
            Season::Summer => "summer",
            Season::Autumn => "autumn",
        }
    }

    /// By the game's name for it (its hash).
    pub fn of_game(hash: u32) -> Option<Season> {
        Season::ALL.into_iter().find(|season| joaat(season.name()) == hash)
    }

    pub fn parse(s: &str) -> Option<Season> {
        let s = s.trim().to_ascii_lowercase();
        Season::ALL.into_iter().find(|season| season.name() == s || s == "fall" && *season == Season::Autumn)
    }
}

/// The season that the cycle begins with.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum First {
    /// That of the chapter the story has reached then.
    Chapter,
    Random,
    Of(Season),
}

impl First {
    pub fn parse(s: &str) -> Option<First> {
        match s.trim().to_ascii_lowercase().as_str() {
            "chapter" => Some(First::Chapter),
            "random" => Some(First::Random),
            s => Season::parse(s).map(First::Of),
        }
    }

    pub const fn name(self) -> &'static str {
        match self {
            First::Chapter => "chapter",
            First::Random => "random",
            First::Of(season) => season.name(),
        }
    }
}

/// How long a season may be, in in-game days.
pub const DAYS: std::ops::RangeInclusive<u32> = 4..=120;

/// Where the seasons are: one begins at `start`, and all others follow from that. The minutes are those of
/// any clock on which each day is as long (`day` below): the weather's, or the game's own.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Cycle {
    /// The midnight it begins at.
    pub start: i64,
    /// Which one it is, counted on through the years, four to each, winter first.
    pub number: i64,
    /// How many days each lasts.
    pub days: u32,
    /// The setting it was begun with.
    pub first: First,
}

/// A time in the cycle.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Spot {
    pub number: i64,
    /// Days since it began, and how many it has.
    pub gone: f64,
    pub days: u32,
}

impl Spot {
    pub fn season(self) -> Season {
        Season::ALL[self.number.rem_euclid(4) as usize]
    }

    /// Which day of the season it is, from 1.
    pub fn day(self) -> u32 {
        self.gone as u32 + 1
    }

    /// How far into the year it is: 0 to 1 for the winter, 1 to 2 for the spring and so on.
    pub fn of_year(self) -> f64 {
        self.number.rem_euclid(4) as f64 + self.gone / self.days as f64
    }
}

impl Cycle {
    /// One that begins at the midnight `start` with `season`, in some year.
    pub fn new(season: Season, year: u64, start: i64, days: u32, first: First) -> Cycle {
        Cycle { start, number: 4 * (year % (1 << 20)) as i64 + season as i64, days, first }
    }

    pub fn at(&self, min: i64, day: i64) -> Spot {
        let long = self.days as i64 * day;
        let since = min - self.start;
        Spot { number: self.number + since.div_euclid(long), gone: since.rem_euclid(long) as f64 / day as f64, days: self.days }
    }

    /// The midnight at which the season there is at `min` began.
    pub fn began(&self, min: i64, day: i64) -> i64 {
        self.start + (self.at(min, day).number - self.number) * self.days as i64 * day
    }

    /// The same with its days beginning at the midnights there are, `midnight` one of them. (They move on the
    /// weather clock while something holds the game's.)
    pub fn aligned(self, midnight: i64, day: i64) -> Cycle {
        Cycle { start: midnight - (midnight - self.start + day / 2).div_euclid(day) * day, ..self }
    }

    /// The same with seasons of so many days: at `midnight` it is as far into the same season as it was.
    pub fn lasting(self, days: u32, midnight: i64, day: i64) -> Cycle {
        if days == self.days {
            return self;
        }
        let now = self.at(midnight, day);
        // (It doesn't begin a second time.)
        let first = (now.gone >= 1.0) as i64;
        let gone = ((now.gone * days as f64 / self.days as f64).round() as i64).clamp(first, days as i64 - 1);
        Cycle { start: midnight - gone * day, number: now.number, days, ..self }
    }

    /// When the sun rises and sets on the day that `min` is on, in minutes of the day. The cycle's days have to
    /// begin at midnight, as by the game's clock.
    pub fn sun_on(&self, min: i64, day: i64) -> (i64, i64) {
        sun_times(self.at(min, day))
    }

    /// The neighbour of the season there is at `min` that counts then too, and how much (0 to 1, half at the
    /// border itself).
    fn beside(&self, min: i64, day: i64) -> (Spot, i64, f64) {
        let now = self.at(min, day);
        let (gone, left) = (now.gone, now.days as f64 - now.gone);
        // Each border has its own width: from a tenth of a season to a quarter, to either side.
        let wide = |number: i64| now.days as f64 * (0.1 + 0.15 * trait_of(number, 0xB0));
        let (other, from, wide) = if gone < left { (now.number - 1, gone, wide(now.number)) } else { (now.number + 1, left, wide(now.number + 1)) };
        let x = (0.5 - from / wide / 2.0).max(0.0);
        (now, other, x * x * (3.0 - 2.0 * x))
    }

    /// What the odds are like at `min`.
    pub fn climate(&self, min: i64, day: i64) -> Climate {
        let (now, other, share) = self.beside(min, day);
        let of = |number: i64| Climate::of(Season::ALL[number.rem_euclid(4) as usize]).plus(&Cycle::mood(number));
        let mut c = of(now.number);
        if share > 0.0 {
            c = c.between(&of(other), share);
        }
        for (k, by) in tropics(now.of_year()) {
            c.kinds[k as usize] += by;
        }
        c
    }

    /// How rough one season is, whichever it is, and how bright: -1 to 1, mostly near 0.
    fn rough_and_bright(number: i64) -> (f64, f64) {
        (either_way(number, 0x50), either_way(number, 0x60))
    }

    /// What is special about one season: mostly not much, now and then a lot.
    fn mood(number: i64) -> Climate {
        let of = |which: u64| either_way(number, which);
        let ((rough, bright), steady) = (Cycle::rough_and_bright(number), of(0x70));
        let mut kinds = [0.0; KINDS];
        for k in Kind::ALL.into_iter().filter(|k| k.is_stormy()) {
            kinds[k as usize] = 0.35 * rough;
        }
        Climate {
            sun: 0.55 * bright - 0.35 * rough,
            fair: 0.4 * of(0x80),
            storms: 0.9 * rough,
            long: 0.5 * of(0x90),
            long_kinds: [-0.4 * bright, -0.3 * bright, 0.4 * bright],
            sudden: 0.8 * rough,
            clears: 0.0,
            unrest: -0.45 * steady,
            cool: 0.12 * of(0xA0),
            kinds,
        }
    }

    /// What the season at `min` is known for, if it isn't one like most.
    pub fn known_for(&self, min: i64, day: i64) -> Option<Mood> {
        const MUCH: f64 = 0.4;
        let (rough, bright) = Cycle::rough_and_bright(self.at(min, day).number);
        let (more, less) = if rough.abs() >= bright.abs() { (Mood::Stormy, Mood::Calm) } else { (Mood::Sunny, Mood::Grey) };
        let much = if rough.abs() >= bright.abs() { rough } else { bright };
        (much.abs() >= MUCH).then_some(if much > 0.0 { more } else { less })
    }

    /// How much of the time it rains in the season at `min`, storms aside, and how much it storms, against the
    /// whole of a year: 1 is as much as then.
    pub fn against_the_year(&self, min: i64, day: i64) -> (f64, f64) {
        /// Winter first. These, and what a mood does to them, are from 1,000 years of `examples/seasons.rs`.
        const RAIN: [f64; 4] = [0.54, 0.96, 0.95, 1.52];
        const STORMS: [f64; 4] = [0.34, 0.72, 1.52, 1.26];
        let now = self.at(min, day);
        let (rough, bright) = Cycle::rough_and_bright(now.number);
        let season = now.season() as usize;
        (RAIN[season] * (0.15 * rough - 0.21 * bright).exp(), STORMS[season] * (0.6 * rough - 0.19 * bright).exp())
    }

    /// Hurricanes are likelier at `min` than in most of the year.
    pub fn has_hurricanes(&self, min: i64, day: i64) -> bool {
        tropics(self.at(min, day).of_year())[1].1 > 0.0
    }

    /// The air of a spell that begins at `min`.
    pub fn air(&self, min: i64, day: i64, bright: bool) -> Air {
        let (now, other, share) = self.beside(min, day);
        let season = |number: i64| Season::ALL[number.rem_euclid(4) as usize];
        let climate = self.climate(min, day);
        // (After a cold front, and wherever winter has open skies, the air is cool.)
        let cool = climate.cool + if bright { climate.clears * 0.2 } else { 0.0 };
        let (mine, near) = (season(now.number), season(other));
        let season = if trait_of(min, 0xA1) < share { near } else { mine };
        Air { season: Some(season), near: (share > 0.0).then_some(if season == mine { near } else { mine }), cool: trait_of(min, 0xC0) < cool }
    }
}

/// A number from 0 to 1 that goes with another one, as long as that stays: it needn't be saved.
fn trait_of(number: i64, which: u64) -> f64 {
    Rng::new((number as u64).rotate_left(24) ^ which.wrapping_mul(0x9E37_79B9)).below(10_000) as f64 / 10_000.0
}

/// One from -1 to 1, mostly near 0. (It takes the next `which` too.)
fn either_way(number: i64, which: u64) -> f64 {
    trait_of(number, which) + trait_of(number, which + 1) - 1.0
}

/// What a season can be known for, against others of the same name.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mood {
    Stormy,
    Calm,
    Sunny,
    Grey,
}

const KINDS: usize = Kind::ALL.len();

/// What the time of the year does to the odds. Each number is a logarithm that is added to that of the odds, so
/// 0 leaves them as they are and seasons, moods and borders add up.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Climate {
    /// Bright spells against unsettled ones, and fair ones against light ones.
    pub sun: f64,
    pub fair: f64,
    /// Storm systems against changeable spells.
    pub storms: f64,
    /// Long spells, and which: rainy, grey, sunny.
    pub long: f64,
    pub long_kinds: [f64; 3],
    /// Storms straight out of the sun.
    pub sudden: f64,
    /// Settled sunny days after a storm system: a cold front that went through.
    pub clears: f64,
    /// How unsettled the forecast gets.
    pub unrest: f64,
    /// The part of the spells that have cooler air. (No logarithm.)
    pub cool: f64,
    /// Each weather, in the order of [`Kind::ALL`].
    pub kinds: [f64; KINDS],
}

/// The seasons, winter first.
static CLIMATES: LazyLock<[Climate; 4]> = LazyLock::new(|| Season::ALL.map(Climate::made_of));

impl Climate {
    /// No season at all.
    pub const EVEN: Climate = Climate {
        sun: 0.0,
        fair: 0.0,
        storms: 0.0,
        long: 0.0,
        long_kinds: [0.0; 3],
        sudden: 0.0,
        clears: 0.0,
        unrest: 0.0,
        cool: 0.0,
        kinds: [0.0; KINDS],
    };

    fn of(season: Season) -> Climate {
        CLIMATES[season as usize]
    }

    fn made_of(season: Season) -> Climate {
        let kinds = Kind::ALL.map(|k| (percent(k)[season as usize] / 100.0).ln());
        match season {
            // Mostly fair and easy to tell. What rain there is comes in bands, with clear cool days behind.
            Season::Winter => Climate {
                sun: 0.9,
                fair: 0.35,
                storms: -0.25,
                long: 0.6,
                long_kinds: [-1.2, 0.7, 0.1],
                sudden: -1.0,
                clears: 2.2,
                unrest: -0.55,
                cool: 0.55,
                kinds,
            },
            // Mild and changeable: showers, and sun in between.
            Season::Spring => Climate {
                sun: 0.2,
                fair: -0.25,
                storms: -0.4,
                long: -0.1,
                long_kinds: [-0.2, 0.0, 0.0],
                sudden: 0.0,
                clears: 0.3,
                unrest: 0.15,
                cool: 0.45,
                kinds,
            },
            // Hot and sunny, with a storm every couple of days, many of them out of the sun.
            Season::Summer => Climate {
                sun: 0.2,
                fair: 0.2,
                storms: 0.6,
                long: 0.0,
                long_kinds: [-0.9, -1.3, 0.4],
                sudden: 0.8,
                clears: 0.0,
                unrest: 0.0,
                cool: 0.15,
                kinds,
            },
            // Grey, wet and hard to tell.
            Season::Autumn => Climate {
                sun: -1.0,
                fair: -0.35,
                storms: 0.1,
                long: 0.5,
                long_kinds: [0.6, 0.3, -0.9],
                sudden: -0.1,
                clears: 0.2,
                unrest: 0.75,
                cool: 0.3,
                kinds,
            },
        }
    }

    fn with(&self, other: &Climate, by: impl Fn(f64, f64) -> f64) -> Climate {
        Climate {
            sun: by(self.sun, other.sun),
            fair: by(self.fair, other.fair),
            storms: by(self.storms, other.storms),
            long: by(self.long, other.long),
            long_kinds: std::array::from_fn(|i| by(self.long_kinds[i], other.long_kinds[i])),
            sudden: by(self.sudden, other.sudden),
            clears: by(self.clears, other.clears),
            unrest: by(self.unrest, other.unrest),
            cool: by(self.cool, other.cool),
            kinds: std::array::from_fn(|i| by(self.kinds[i], other.kinds[i])),
        }
    }

    fn plus(&self, other: &Climate) -> Climate {
        self.with(other, |a, b| a + b)
    }

    fn between(&self, other: &Climate, share: f64) -> Climate {
        self.with(other, |a, b| a + (b - a) * share)
    }

    /// How common each weather is in the spells.
    pub fn lean(&self) -> Lean {
        Lean(self.kinds.map(|by| (by.exp() * 100.0).round().clamp(1.0, 2_000.0) as u16))
    }
}

/// The odds `p` (0 to 1) with a logarithm added. What is ruled out, or certain, stays so.
pub fn shifted(p: f64, by: f64) -> f64 {
    if by == 0.0 || p <= 0.0 || p >= 1.0 { p } else { 1.0 / (1.0 + (1.0 - p) / p * (-by).exp()) }
}

/// How common a weather is in its spells in winter, spring, summer and autumn, in percent of what the spells have.
const fn percent(k: Kind) -> [f64; 4] {
    match k {
        Kind::Sunny => [100.0, 100.0, 115.0, 90.0],
        Kind::Clear => [115.0, 100.0, 95.0, 95.0],
        Kind::HighPressure => [170.0, 90.0, 70.0, 90.0],
        Kind::ScatteredClouds => [80.0, 120.0, 120.0, 90.0],
        Kind::Clouds => [100.0, 110.0, 90.0, 110.0],
        Kind::MixedSky => [90.0, 120.0, 100.0, 110.0],
        Kind::LightOvercast => [110.0, 100.0, 70.0, 120.0],
        Kind::Overcast => [130.0, 90.0, 60.0, 130.0],
        Kind::MixedHeavy => [90.0, 100.0, 100.0, 120.0],
        Kind::DarkOvercast => [110.0, 80.0, 80.0, 130.0],
        Kind::Misty => [150.0, 100.0, 40.0, 140.0],
        Kind::Fog => [160.0, 80.0, 25.0, 150.0],
        Kind::Haze => [20.0, 60.0, 230.0, 50.0],
        Kind::Drizzle => [120.0, 120.0, 50.0, 130.0],
        // (The game has none of these two for the winter.)
        Kind::ShowerClear => [100.0, 150.0, 140.0, 80.0],
        Kind::ShowerMixed => [100.0, 140.0, 120.0, 90.0],
        Kind::Shower => [70.0, 140.0, 120.0, 90.0],
        Kind::Rain => [130.0, 90.0, 70.0, 130.0],
        Kind::HeavyRain => [80.0, 80.0, 130.0, 120.0],
        Kind::Thunder => [50.0, 90.0, 130.0, 80.0],
        Kind::ThunderLightning => [35.0, 80.0, 150.0, 70.0],
        Kind::Thunderstorm => [40.0, 80.0, 150.0, 80.0],
        // By the time of the year: see `tropics`.
        Kind::TropicalStorm | Kind::Hurricane => [100.0; 4],
    }
}

/// How likely tropical storms and hurricanes are, by how far into the year it is ([`Spot::of_year`]): most from
/// late summer to the middle of autumn. In the rest of the year they are rare.
fn tropics(of_year: f64) -> [(Kind, f64); 2] {
    const MIDDLE: f64 = 3.05;
    const WIDE: f64 = 0.8;
    let off = (of_year - MIDDLE).abs();
    let much = if off < WIDE { 0.5 + 0.5 * (PI * off / WIDE).cos() } else { 0.0 };
    [(Kind::TropicalStorm, 0.5 + 0.9 * much), (Kind::Hurricane, 0.3 + 2.7 * much)].map(|(k, times)| (k, times.ln()))
}

/// How common each weather is, in percent of what the spells have, in the order of [`Kind::ALL`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Lean([u16; KINDS]);

impl Lean {
    pub const EVEN: Lean = Lean([100; KINDS]);

    pub const fn of(&self, k: Kind) -> u64 {
        self.0[k as usize] as u64
    }
}

/// What the air of a spell is like: which versions of the weathers come in it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Air {
    /// The season whose own versions come. `None`: the seasons are off, and any may come.
    pub season: Option<Season>,
    /// Another one that counts as well, around the border between the two: what is there of it may stay on.
    pub near: Option<Season>,
    pub cool: bool,
}

/// The season that a type of the game's is for, if it is for one, and whether it is a cool one.
static TYPES: LazyLock<HashMap<u32, (Option<Season>, bool)>> = LazyLock::new(|| {
    let of = |name: &&str| {
        let (_, sort, season) = taken_apart(name);
        (joaat(name), (season.and_then(Season::parse), sort == Some("cool")))
    };
    GAME_TYPE_NAMES.iter().map(of).collect()
});

impl Air {
    pub const ANY: Air = Air { season: None, near: None, cool: false };

    /// Whether a weather can be there: one of the season, or one that is for none.
    pub fn has(self, w: Weather) -> bool {
        let of = TYPES.get(&w.hash).and_then(|t| t.0);
        self.season.is_none() || of.is_none() || of == self.season || of == self.near
    }

    /// How likely a version of a weather comes, against the others of its kind. The general ones are as warm as
    /// winter's and spring's own, and a good deal cooler than those of summer and autumn.
    pub fn weight(self, w: Weather) -> u64 {
        let (Some(season), Some(&(of, cool))) = (self.season, TYPES.get(&w.hash)) else { return 1 };
        if of.is_some_and(|of| of != season) {
            return 0;
        }
        let hot = matches!(season, Season::Summer | Season::Autumn);
        match (hot, self.cool, of.is_some(), cool) {
            // (The general haze is the hottest there is.)
            (_, false, false, false) if w.kind == Kind::Haze && season == Season::Summer => 60,
            (_, _, false, false) if w.kind == Kind::Haze => 8,
            (true, false, true, false) => 100,
            (true, false, true, true) => 6,
            (true, false, false, false) => 8,
            (true, false, false, true) => 2,
            (true, true, true, false) => 8,
            (true, true, true, true) => 100,
            (true, true, false, _) => 70,
            (false, false, true, _) => 100,
            (false, false, false, false) => 60,
            (false, false, false, true) => 15,
            (false, true, true, _) => 60,
            (false, true, false, false) => 40,
            (false, true, false, true) => 100,
        }
    }
}

/// Sunrise and sunset on that day, in minutes after midnight. (One pair for the whole of it.)
pub fn sun_times(on: Spot) -> (i64, i64) {
    let (rise, set) = sun_at(Spot { gone: on.gone.floor() + 0.5, ..on }.of_year());
    (rise.round() as i64, set.round() as i64)
}

/// The same by how far into the year it is ([`Spot::of_year`]): the shortest day is in the middle of the winter,
/// the longest in the middle of the summer. About as they are in Florida.
pub fn sun_at(of_year: f64) -> (f64, f64) {
    /// In the middle between the two, and how far they go from there.
    const RISES: (f64, f64) = (6.0 * 60.0 + 48.0, 22.0);
    const SETS: (f64, f64) = (19.0 * 60.0 + 7.0, 82.0);
    let winter = (2.0 * PI * (of_year - 0.5) / 4.0).cos();
    (RISES.0 + RISES.1 * winter, SETS.0 - SETS.1 * winter)
}

#[cfg(test)]
mod tests {
    use super::*;

    const DAY: i64 = 1_440;
    const YEARS: u64 = 400;

    fn cycle(season: Season, year: u64) -> Cycle {
        Cycle::new(season, year, 0, 14, First::Of(season))
    }

    /// One number out of many: a tenth of them are lower, half, and a tenth higher.
    fn spread(mut of: Vec<f64>) -> [f64; 3] {
        of.sort_by(f64::total_cmp);
        [10, 50, 90].map(|p| of[of.len() * p / 100])
    }

    #[test]
    fn they_are_known_by_name() {
        for season in Season::ALL {
            assert_eq!((Season::parse(season.name()), First::parse(season.name())), (Some(season), Some(First::Of(season))));
            assert_eq!(Season::of_game(joaat(season.name())), Some(season));
        }
        assert_eq!((Season::parse(" Fall "), First::parse("Chapter"), First::parse("RANDOM")), (Some(Season::Autumn), Some(First::Chapter), Some(First::Random)));
        assert_eq!((Season::parse("dry"), First::parse(""), Season::of_game(7)), (None, None, None));
    }

    #[test]
    fn one_follows_the_other() {
        let c = cycle(Season::Autumn, 3);
        let at = |day: i64| (c.at(day * DAY + 700, DAY).season(), c.at(day * DAY + 700, DAY).day());
        use Season::*;
        assert_eq!([0, 13, 14, 28, 42, 56].map(at), [(Autumn, 1), (Autumn, 14), (Winter, 1), (Spring, 1), (Summer, 1), (Autumn, 1)]);
        // Also before it began, as after a clock set back.
        assert_eq!(at(-1), (Summer, 14));
        assert_eq!([0, 13, 14, -1].map(|day| c.began(day * DAY + 700, DAY) / DAY), [0, 0, 14, -14]);
    }

    #[test]
    fn a_new_length_keeps_the_place_in_the_season() {
        let c = cycle(Season::Spring, 1);
        for day in 0..200 {
            for days in [4, 7, 30, 120] {
                let midnight = day * DAY;
                let (was, now) = (c.at(midnight, DAY), c.lasting(days, midnight, DAY).at(midnight, DAY));
                assert_eq!((was.number, now.days), (now.number, days));
                assert!((was.gone / 14.0 - now.gone / days as f64).abs() <= 1.0 / days as f64, "{day} {days}");
                // The day it begins on comes once.
                assert!(now.day() > 1 || was.day() == 1);
                assert_eq!(now.gone.fract(), 0.0);
            }
        }
        assert_eq!(c.lasting(14, 5 * DAY, DAY), c);
        // Midnights that are some minutes later now.
        let on = c.aligned(20 * DAY + 90, DAY);
        assert_eq!((on.start, on.at(20 * DAY + 90, DAY).day(), on.aligned(20 * DAY, DAY)), (90, 7, c));
    }

    #[test]
    fn no_border_is_sharp() {
        for year in 0..40 {
            let c = cycle(Season::Winter, year);
            let mut most: f64 = 0.0;
            for hour in 0..56 * 24 {
                let [now, next] = [hour, hour + 1].map(|h| c.climate(h * 60, DAY));
                for by in [next.sun - now.sun, next.storms - now.storms, next.sudden - now.sudden, next.unrest - now.unrest, next.cool - now.cool] {
                    most = most.max(by.abs());
                }
                assert!(next.kinds.iter().zip(now.kinds).all(|(a, b)| (a - b).abs() < 0.12), "{hour}");
            }
            // (From one season to the next it can be 2.)
            assert!(most < 0.12, "{most}");
        }
    }

    #[test]
    fn no_two_years_are_alike() {
        for season in Season::ALL {
            // In the middle of the season.
            let of = |f: fn(&Climate) -> f64| spread((0..YEARS).map(|year| f(&cycle(season, year).climate(7 * DAY, DAY))).collect());
            let usual = Climate::of(season);
            for ([low, middle, high], usual) in [(of(|c| c.storms), usual.storms), (of(|c| c.sun), usual.sun), (of(|c| c.sudden), usual.sudden)] {
                assert!((middle - usual).abs() < 0.1 && high - middle > 0.25 && middle - low > 0.25, "{season:?}: {low} {middle} {high}, {usual}");
            }
        }
        // Some summers are milder than a rough winter, for all that summers have more storms.
        let storms = |season, year| cycle(season, year).climate(7 * DAY, DAY).storms;
        assert!((0..YEARS).any(|a| (0..YEARS).any(|b| storms(Season::Summer, a) < storms(Season::Winter, b))));
        assert_eq!(cycle(Season::Summer, 9).climate(500, DAY), cycle(Season::Summer, 9).climate(500, DAY));
    }

    #[test]
    fn a_season_out_of_three_is_known_for_nothing() {
        for season in Season::ALL {
            let known = (0..YEARS).map(|year| cycle(season, year)).map(|c| (c.known_for(0, DAY), c.climate(7 * DAY, DAY)));
            let (none, some): (Vec<_>, Vec<_>) = known.partition(|k| k.0.is_none());
            assert!((YEARS / 4..YEARS / 2).contains(&(none.len() as u64)), "{season:?}: {}", none.len());
            // What it is called goes with what it does.
            let mean = |mood: Mood, of: fn(&Climate) -> f64| {
                let of: Vec<f64> = some.iter().filter(|k| k.0 == Some(mood)).map(|k| of(&k.1)).collect();
                assert!(of.len() > 30, "{mood:?}");
                of.iter().sum::<f64>() / of.len() as f64
            };
            assert!(mean(Mood::Stormy, |c| c.storms) > mean(Mood::Calm, |c| c.storms) + 0.8);
            assert!(mean(Mood::Sunny, |c| c.sun) > mean(Mood::Grey, |c| c.sun) + 0.4);
        }
        // All the season long.
        let c = cycle(Season::Winter, 7);
        assert!((0..14).all(|day| c.known_for(day * DAY + 700, DAY) == c.known_for(0, DAY)));
    }

    #[test]
    fn hurricanes_have_a_time_of_the_year_but_can_always_come() {
        let mut most = (f64::MIN, 0);
        let c = cycle(Season::Winter, 0);
        for day in 0..56 {
            let [(_, storm), (_, hurricane)] = tropics(c.at(day * DAY, DAY).of_year());
            assert!(storm > -1.0 && hurricane > -1.3 && hurricane < 1.2);
            if hurricane > most.0 {
                most = (hurricane, day);
            }
            // (Late summer to the middle of autumn.)
            assert_eq!(hurricane > 0.0, (36..=50).contains(&day), "{day}: {hurricane}");
            assert_eq!(c.has_hurricanes(day * DAY, DAY), hurricane > 0.0);
        }
        assert!((40..=46).contains(&most.1), "{most:?}");
    }

    #[test]
    fn no_season_rules_a_weather_out() {
        for k in Kind::ALL {
            assert!(percent(k).iter().all(|p| (20.0..=250.0).contains(p)), "{k:?}");
        }
        for season in Season::ALL {
            for year in 0..YEARS {
                let c = cycle(season, year).climate(7 * DAY, DAY);
                assert!(Kind::ALL.iter().all(|&k| c.lean().of(k) >= 8), "{season:?}");
                assert!([c.sun, c.storms, c.sudden, c.long].iter().all(|v| v.abs() < 2.6), "{c:?}");
            }
        }
    }

    #[test]
    fn a_versions_season_is_the_one_there_is() {
        let of = |w: Weather| w.season().and_then(Season::parse);
        for season in Season::ALL {
            for cool in [false, true] {
                let air = Air { season: Some(season), near: None, cool };
                for w in Weather::versions().chain(Kind::ALL.map(Weather::from)) {
                    let fits = of(w).is_none_or(|s| s == season);
                    assert_eq!((air.weight(w) > 0, air.has(w)), (fits, fits), "{} in {season:?}", w.name());
                    assert!(Air::ANY.weight(w) == 1 && Air::ANY.has(w));
                }
            }
        }
        // Far from a border there is only the one, near it both, and as much of the other the nearer it is.
        let c = cycle(Season::Winter, 5);
        let airs = |day: i64| (0..200).map(|i| c.air(day * DAY + i * 7, DAY, false)).collect::<Vec<_>>();
        assert!(airs(7).iter().all(|a| (a.season, a.near) == (Some(Season::Winter), None)));
        let springs = |day: i64| airs(day).iter().filter(|a| a.season == Some(Season::Spring)).count();
        assert!((60..=140).contains(&(springs(13) / 2 + springs(14) / 2)) && springs(12) <= springs(14) && springs(20) == 200);
        assert!(airs(13).iter().any(|a| a.near.is_some()));
        // Some spells are cooler, most of them in winter.
        let cool = |season| (0..YEARS).map(|year| cycle(season, year).air(7 * DAY + year as i64, DAY, false).cool as usize).sum::<usize>();
        let [winter, spring, summer, autumn] = Season::ALL.map(cool);
        assert!(winter > spring && spring > autumn && autumn > summer && summer > 20, "{winter} {spring} {summer} {autumn}");
    }

    #[test]
    fn the_days_get_longer_and_shorter() {
        for days in [4, 14, 60] {
            let c = Cycle { days, ..cycle(Season::Winter, 0) };
            let year = days as i64 * 4;
            let sun: Vec<(i64, i64)> = (0..year).map(|day| c.sun_on(day * DAY + 100, DAY)).collect();
            assert_eq!(sun[0], c.sun_on(1_439, DAY));
            let long: Vec<i64> = sun.iter().map(|(rise, set)| set - rise).collect();
            let when = |of: Option<&i64>| long.iter().position(|v| Some(v) == of).unwrap() as f64 / days as f64;
            // The shortest day in the middle of the winter, the longest in that of the summer.
            assert!((when(long.iter().min()) - 0.5).abs() < 0.3 && (when(long.iter().max()) - 2.5).abs() < 0.3);
            assert!((9 * 60..11 * 60).contains(long.iter().min().unwrap()) && (13 * 60..15 * 60).contains(long.iter().max().unwrap()) || days == 4);
            if days == 14 {
                assert_eq!((sun[7], sun[35]), ((430, 1_065), (386, 1_229)));
                // A few minutes a day.
                assert!(sun.windows(2).all(|w| (w[1].0 - w[0].0).abs() <= 3 && (w[1].1 - w[0].1).abs() <= 10));
            }
        }
    }
}
