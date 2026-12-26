//! The alerts: which of the weather to come the player is told of, when, and in what words. They have
//! room for about 20 letters of title and 24 of text. No game here, so it is tested.

use super::draw::Icon;
use super::moments::{Moment, What};
use super::report::{DAY, Report, Sky, Wet, Whose};
use crate::brain::{Kind, SpellKind};
use crate::config;
use crate::heat::Heat;
use crate::moon::Phase;

const HOUR: i64 = 60;
/// How long before it comes most of it is told, a hurricane or a tropical storm at first, and heat, in
/// in-game minutes. (One is five seconds of play.)
const BEFORE: i64 = HOUR;
const LONG_BEFORE: i64 = 8 * HOUR;
const HEAT_BEFORE: i64 = 2 * HOUR;
/// The same for what isn't rough: it is of no use long before.
const JUST_BEFORE: i64 = 45;
/// The same weather again so soon after it isn't told again.
const AGAIN: i64 = 2 * HOUR;
/// Worse weather that comes so soon after some is told in its place, and what comes so soon before some
/// that was told is part of that.
const WORSE_SOON: i64 = HOUR;
/// How long after one of the best moments was told another of its kind is.
const MOMENT_AGAIN: i64 = 12 * HOUR;
/// So many of them are told on a day.
const MOST_MOMENTS: usize = 2;
/// A sudden change of temperature, in degrees Celsius.
const SUDDEN: f32 = 4.0;
/// How long it is dry after rain that is told to end, and how long open skies last that are told of.
const STAYS: i64 = 2 * HOUR;
/// How long it rained, and how long there was no open sky, before the end of that is told.
const RAINED: i64 = HOUR;
const MURKY: i64 = 5 * HOUR;
/// The day's weather is told on waking up from the first of these to the last, else at breakfast; and
/// what is a night's sleep as the clock shows it.
const DAWN: i64 = 5 * HOUR;
const BREAKFAST: std::ops::Range<i64> = 7 * HOUR..11 * HOUR;
const LATE: i64 = 14 * HOUR;
const SLEPT: i64 = 3 * HOUR;
/// When a day is over, as far as its heat and its weather in a line go.
const EVENING: i64 = 22 * HOUR;
/// The clock went back so far: another save.
const WENT_BACK: i64 = 30;
/// Times are told to so many minutes: the weather comes over some, too.
const ROUND: i64 = 10;

/// Real milliseconds: the mod's weather is up for so long before the first one, so long are they apart,
/// and so long before one that matters or that comes after the morning's.
const SETTLED_MS: u64 = 10_000;
const APART_MS: u64 = 180_000;
const APART_ROUGH_MS: u64 = 30_000;

/// What an alert is about.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Topic {
    Hurricane,
    TropicalStorm,
    Storm,
    HeavyRain,
    Rain,
    LightRain,
    Heat,
    Fog,
    Morning,
    Moment,
    FullMoon,
    Temperature,
    RainEnding,
    Clearing,
    LongSpell,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Alert {
    pub topic: Topic,
    pub title: String,
    pub words: String,
    pub icon: Icon,
}

/// One that was shown, and the in-game minute it was.
#[derive(Clone, Debug, PartialEq)]
pub struct Told {
    pub at: i64,
    pub alert: Alert,
}

/// Those that were shown since the game started, the newest first.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Past {
    pub told: Vec<Told>,
    /// One came since the player last looked at them.
    pub unseen: bool,
}

impl Past {
    /// More than there are in two days.
    const MOST: usize = 16;

    pub fn add(&mut self, at: i64, alert: Alert) {
        self.told.insert(0, Told { at, alert });
        self.told.truncate(Self::MOST);
        self.unseen = true;
    }

    /// What there is of them at `now`. (The clock went back with another save: those after it never were.)
    pub fn at(&mut self, now: i64) -> Past {
        self.told.retain(|t| t.at <= now + WENT_BACK);
        self.unseen &= !self.told.is_empty();
        self.clone()
    }
}

/// How rough weather is that is told as it comes, the least first.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
enum Grade {
    Light,
    Rain,
    Heavy,
    Storm,
    Tropical,
    Hurricane,
}

impl Grade {
    const ALL: [Grade; 6] = [Grade::Light, Grade::Rain, Grade::Heavy, Grade::Storm, Grade::Tropical, Grade::Hurricane];

    fn of(sky: &Sky) -> Option<Grade> {
        Some(match (sky.kind, sky.wet()) {
            (Kind::Hurricane, _) => Grade::Hurricane,
            (Kind::TropicalStorm, _) => Grade::Tropical,
            (k, _) if k.is_stormy() => Grade::Storm,
            (_, Wet::Rain(r)) if r < 0.48 => Grade::Light,
            (_, Wet::Rain(r)) if r < 0.8 => Grade::Rain,
            (_, Wet::Rain(_)) => Grade::Heavy,
            _ => return None,
        })
    }

    const fn topic(self) -> Topic {
        match self {
            Grade::Light => Topic::LightRain,
            Grade::Rain => Topic::Rain,
            Grade::Heavy => Topic::HeavyRain,
            Grade::Storm => Topic::Storm,
            Grade::Tropical => Topic::TropicalStorm,
            Grade::Hurricane => Topic::Hurricane,
        }
    }
}

impl Topic {
    pub const ALL: [Topic; 15] = [
        Topic::Hurricane,
        Topic::TropicalStorm,
        Topic::Storm,
        Topic::HeavyRain,
        Topic::Rain,
        Topic::LightRain,
        Topic::Heat,
        Topic::Fog,
        Topic::Morning,
        Topic::Moment,
        Topic::FullMoon,
        Topic::Temperature,
        Topic::RainEnding,
        Topic::Clearing,
        Topic::LongSpell,
    ];

    const fn wanted(self, s: &config::Alerts) -> bool {
        s.on && match self {
            Topic::Hurricane | Topic::TropicalStorm => s.hurricanes,
            Topic::Storm => s.storms,
            Topic::HeavyRain => s.heavy_rain,
            Topic::Rain => s.rain,
            Topic::LightRain => s.light_rain,
            Topic::Heat => s.heat,
            Topic::Fog => s.fog,
            Topic::Morning => s.morning,
            Topic::Moment => s.moments,
            Topic::FullMoon => s.full_moon,
            Topic::Temperature => s.temperature,
            Topic::RainEnding => s.rain_ending,
            Topic::Clearing => s.clearing,
            Topic::LongSpell => s.long_spells,
        }
    }

    /// The picture is red: the player had better be somewhere safe.
    pub const fn is_danger(self) -> bool {
        matches!(self, Topic::Hurricane | Topic::TropicalStorm)
    }
}

fn round(min: i64) -> i64 {
    (min + ROUND / 2).div_euclid(ROUND) * ROUND
}

/// Open sky, and no rain from it.
fn is_open(sky: &Sky) -> bool {
    sky.kind.has_open_sky() && sky.wet() == Wet::Dry
}

/// What was told, and what the weather was, by the in-game minute.
#[derive(Debug, Default)]
pub struct Alerts {
    settings: config::Alerts,
    /// Since when (real ms) the weather is the mod's, and when the last one was shown, about what.
    settled: Option<u64>,
    last: Option<(u64, Topic)>,
    /// The clock at the last look.
    seen: Option<i64>,
    /// Until when there was weather at least as rough as each grade, from when to when the player was told
    /// of some, and until when they were told of it a second time.
    was: [Option<i64>; 6],
    told: Vec<(Grade, i64, i64)>,
    warned: [Option<i64>; 6],
    /// The same for fog.
    fog: Option<i64>,
    /// The days whose heat and whose weather in a line were told, and the one that was slept into.
    heat_of: Option<i64>,
    morning_of: Option<i64>,
    woke: Option<i64>,
    /// The best moments told of, and when each one was to begin.
    moments: Vec<(What, i64)>,
    /// The last sudden change of temperature told of.
    jump: Option<i64>,
    /// Since when it rains, and since when there is no open sky; `None` while that isn't so.
    rains: Option<i64>,
    murky: Option<i64>,
    /// The ends of that, and the long spell, last told of.
    dry: Option<i64>,
    open: Option<i64>,
    spell: Option<i64>,
}

/// Whether `min` is after what is known, by enough to be told of.
fn is_new(known: Option<i64>, min: i64) -> bool {
    known.is_none_or(|known| min > known + AGAIN)
}

impl Alerts {
    pub fn new(settings: config::Alerts) -> Self {
        Alerts { settings, ..Default::default() }
    }

    /// Whether there are any.
    pub fn on(&self) -> bool {
        self.settings.on
    }

    /// The player has changed which ones there are.
    pub fn set(&mut self, settings: config::Alerts) {
        if settings.on && !self.settings.on {
            // (It hasn't looked for a while: the clock has gone on, and nobody has slept.)
            *self = Alerts { last: self.last, ..Alerts::new(settings) };
        }
        self.settings = settings;
    }

    /// All that comes was drawn anew: what was told of it doesn't count any more.
    pub fn forget(&mut self) {
        *self = Alerts {
            settled: self.settled,
            last: self.last,
            seen: self.seen,
            was: self.was,
            woke: self.woke,
            rains: self.rains,
            murky: self.murky,
            ..Alerts::new(self.settings)
        };
    }

    /// Looks at what comes: the alert to show now, if any. `free`: one can be shown now. It is told then,
    /// so it isn't an alert again.
    pub fn look(&mut self, r: &Report, now_ms: u64, free: bool) -> Option<Alert> {
        if r.whose != Whose::Mod || r.spans.is_empty() {
            self.settled = None;
            return None;
        }
        if self.seen.is_some_and(|seen| r.now < seen - WENT_BACK) {
            *self = Alerts { last: self.last, ..Alerts::new(self.settings) };
        }
        let settled = *self.settled.get_or_insert(now_ms);
        self.see(r);
        if !free || now_ms.saturating_sub(settled) < SETTLED_MS {
            return None;
        }
        let since = self.last.map_or(u64::MAX, |(ms, _)| now_ms.saturating_sub(ms));
        let after_morning = self.last.is_some_and(|(_, topic)| topic == Topic::Morning);
        if since < APART_ROUGH_MS {
            return None;
        }
        let calm = since >= APART_MS || after_morning;
        let alert = self
            .second_warning(r)
            .or_else(|| self.coming(r, |g| g >= Grade::Storm))
            .or_else(|| if calm { self.morning(r) } else { None })
            .or_else(|| if calm { self.coming(r, |g| g < Grade::Storm) } else { None })
            .or_else(|| if calm { self.heat(r) } else { None })
            .or_else(|| if calm { self.fog(r) } else { None })
            .or_else(|| if calm { self.moment(r) } else { None })
            .or_else(|| if calm { self.long_spell(r) } else { None })
            .or_else(|| if calm { self.clearing(r) } else { None })
            .or_else(|| if calm { self.rain_ending(r) } else { None })
            .or_else(|| if calm { self.sudden(r) } else { None })?;
        self.last = Some((now_ms, alert.topic));
        Some(alert)
    }

    /// One alert of each kind that there can be of this weather, whatever was told: for a look at them.
    pub fn samples(r: &Report) -> Vec<Alert> {
        let l = r.language;
        let at = |hours: i64| r.time(round(r.now + hours * HOUR));
        let night = r.night(r.now);
        let sample = |topic, words: String, icon| Alert { topic, title: title(topic, r).into(), words, icon };
        let from_until = || l.from_until(&at(1), &at(4));
        let mut all = vec![
            sample(Topic::Hurricane, l.from_until(&at(8), &at(11)), Icon::Hurricane),
            sample(Topic::Hurricane, l.take_cover(&at(1)), Icon::Hurricane),
            sample(Topic::TropicalStorm, l.around(&at(1)), Icon::Storm),
            sample(Topic::Storm, from_until(), Icon::Storm),
            sample(Topic::HeavyRain, from_until(), Icon::Rain),
            sample(Topic::Rain, from_until(), Icon::Rain),
            sample(Topic::LightRain, from_until(), Icon::CloudRain),
            sample(Topic::Heat, l.degrees(if r.metric { 34 } else { 93 }, Some(&at(2))), Icon::Sun),
            sample(Topic::Fog, from_until(), Icon::Mist),
            sample(Topic::RainEnding, l.around(&at(1)), if night { Icon::MoonCloud } else { Icon::SunCloud }),
            sample(Topic::Clearing, l.sky_from(night, &at(1)), if night { Icon::Moon } else { Icon::Sun }),
        ];
        let long = [(SpellKind::LongRainy, Icon::Rain), (SpellKind::LongGrey, Icon::Overcast), (SpellKind::LongSunny, Icon::Sun)];
        all.extend(long.map(|(spell, icon)| Alert { title: days_of(spell, r).into(), ..sample(Topic::LongSpell, l.around(&at(1)), icon) }));
        if let Some(sky) = r.sky.clone().or_else(|| r.spans.first()?.sky.clone()) {
            for what in What::ALL.into_iter().filter(|w| *w != What::Drive) {
                let m = Moment { what, from: round(r.now + HOUR), to: round(r.now + 4 * HOUR), sky: sky.clone() };
                all.push(Alert { title: m.title(r).into(), ..sample(Topic::Moment, m.when(r), m.icon()) });
            }
        }
        all.push(sample(Topic::FullMoon, from_until(), Icon::FullMoon));
        all.push(sample(Topic::Temperature, l.degrees(if r.metric { 23 } else { 73 }, Some(&at(1))), Icon::Clouds));
        all.insert(9, day_in_a_line(r, r.now, r.now + 14 * HOUR).unwrap_or_else(|| sample(Topic::Morning, String::new(), Icon::SunCloud)));
        all
    }

    /// Takes in the weather there is.
    fn see(&mut self, r: &Report) {
        let slept = self.seen.is_some_and(|seen| r.now - seen >= SLEPT);
        if slept {
            self.woke = Some(r.now.div_euclid(DAY));
        }
        self.seen = Some(r.now);
        let Some(sky) = r.at(r.now) else { return };
        if let Some(grade) = Grade::of(sky) {
            self.was[..=grade as usize].fill(Some(r.now));
        }
        self.told.retain(|(.., to)| *to > r.now - DAY);
        if sky.kind == Kind::Fog {
            self.fog = self.fog.max(Some(r.now));
        }
        self.rains = if sky.rains() { self.rains.or(Some(r.now)) } else { None };
        self.murky = if is_open(sky) { None } else { self.murky.or(Some(r.now)) };
    }

    /// Weather at least as rough as this that comes then is one the player doesn't know of.
    fn is_news(&self, grade: Grade, from: i64) -> bool {
        let told = |&(of, start, end): &(Grade, i64, i64)| of == grade && (start - WORSE_SOON..=end + AGAIN).contains(&from);
        is_new(self.was[grade as usize], from) && !self.told.iter().any(told)
    }

    /// The first span ahead of which `is` is so, that comes within so many minutes and was not there
    /// just before it: from when to when it is so without a break, and its sky.
    fn next<'a>(&self, r: &'a Report, within: i64, is: impl Fn(&Sky) -> bool) -> Option<(i64, i64, &'a Sky)> {
        let mut found: Option<(i64, i64, &Sky)> = None;
        let mut before = r.at(r.now).is_some_and(&is);
        for (from, to, _, sky) in r.until(r.end) {
            match (&mut found, is(sky)) {
                (Some(f), true) if f.1 == from => f.1 = to,
                (Some(_), _) => break,
                (None, true) if !before && from > r.now => {
                    if from > r.now + within {
                        return None;
                    }
                    found = Some((from, to, sky));
                }
                (None, so) => before = so,
            }
        }
        found
    }

    /// Rough weather that was told hours before is all but there.
    fn second_warning(&mut self, r: &Report) -> Option<Alert> {
        for grade in [Grade::Hurricane, Grade::Tropical] {
            let Some((from, to, sky)) = self.next(r, BEFORE, |s| Grade::of(s) == Some(grade)) else { continue };
            // (Only a second one: without the first, that comes now.)
            let told = self.told.iter().any(|&(of, start, end)| of == grade && (start - BEFORE..=end).contains(&from));
            if !grade.topic().wanted(&self.settings) || !told || !is_new(self.warned[grade as usize], from) {
                continue;
            }
            self.warned[grade as usize] = Some(to);
            let at = r.time(round(from));
            let words = if grade == Grade::Hurricane { r.language.take_cover(&at) } else { r.language.around(&at) };
            return Some(alert(grade.topic(), r, words, from, sky));
        }
        None
    }

    /// The roughest weather that comes soon and isn't known, of those grades.
    fn coming(&mut self, r: &Report, of: impl Fn(Grade) -> bool) -> Option<Alert> {
        let next = |a: &Alerts, grade: Grade, within: i64| {
            let there = a.next(r, within, |s| Grade::of(s) >= Some(grade))?;
            // (Its start is no rougher: that would be another's.)
            (Grade::of(there.2) == Some(grade) && a.is_news(grade, there.0)).then_some(there)
        };
        let (grade, (from, to, sky)) = Grade::ALL.into_iter().rev().filter(|&g| of(g) && g.topic().wanted(&self.settings)).find_map(|grade| {
            let before = if grade.topic().is_danger() { LONG_BEFORE } else { BEFORE };
            // Some that is worse than what comes first, and right behind it.
            let first = Grade::ALL.into_iter().filter(|&g| g < grade && g.topic().wanted(&self.settings)).find_map(|g| next(self, g, before));
            let behind = first.map_or(0, |f| f.0 - r.now + WORSE_SOON);
            Some((grade, next(self, grade, before.max(behind))?))
        })?;
        // What is rougher and comes with it is known only by its own alert.
        let end = |least: Grade| {
            let on = r.until(r.end).filter(|(a, ..)| *a >= from).take_while(|(.., s)| Grade::of(s) >= Some(least));
            on.last().map_or(from, |(_, to, ..)| to)
        };
        for least in Grade::ALL.into_iter().filter(|&g| g <= grade) {
            self.told.push((least, from, end(least)));
        }
        if grade.topic().is_danger() && from <= r.now + BEFORE {
            self.warned[grade as usize] = Some(to);
        }
        Some(alert(grade.topic(), r, from_until(r, from, to), from, sky))
    }

    /// The day's weather in a line: on waking up, or at breakfast.
    fn morning(&mut self, r: &Report) -> Option<Alert> {
        let (day, of_day) = (r.now.div_euclid(DAY), r.now.rem_euclid(DAY));
        let up = BREAKFAST.contains(&of_day) || self.woke == Some(day) && (DAWN..LATE).contains(&of_day);
        if !Topic::Morning.wanted(&self.settings) || !up || self.morning_of == Some(day) {
            return None;
        }
        self.morning_of = Some(day);
        day_in_a_line(r, r.now, day * DAY + EVENING)
    }

    fn heat(&mut self, r: &Report) -> Option<Alert> {
        let day = r.now.div_euclid(DAY);
        if !Topic::Heat.wanted(&self.settings) || self.heat_of == Some(day) {
            return None;
        }
        let from = self.settings.heat_from as f32;
        let from = if r.metric { from } else { from * 1.8 + 32.0 };
        let mut hot = degrees(r, r.now, day * DAY + EVENING).filter(|(_, t)| *t >= from);
        let first = hot.next().filter(|(min, _)| *min <= r.now + HEAT_BEFORE)?;
        // (The first of the hottest.)
        let (at, top) = hot.fold(first, |top, t| if t.1 > top.1 { t } else { top });
        self.heat_of = Some(day);
        let when = r.time(round(at));
        let words = r.language.degrees(top.round() as i32, Some(&when).filter(|_| at > r.now + 2 * ROUND));
        Some(Alert { icon: Icon::Sun, ..alert(Topic::Heat, r, words, at, r.at(at)?) })
    }

    fn fog(&mut self, r: &Report) -> Option<Alert> {
        let (from, to, sky) = self.next(r, BEFORE, |s| s.kind == Kind::Fog).filter(|_| Topic::Fog.wanted(&self.settings))?;
        if !is_new(self.fog, from) {
            return None;
        }
        self.fog = Some(to);
        Some(alert(Topic::Fog, r, from_until(r, from, to), from, sky))
    }

    /// Whether the player was told of the weather that begins about then: rain, a storm or fog.
    fn is_told(&self, from: i64) -> bool {
        self.told.iter().any(|(_, start, _)| (start - from).abs() <= WORSE_SOON)
    }

    /// One of the best moments, as the app's page has them, or the full moon in a clear sky.
    fn moment(&mut self, r: &Report) -> Option<Alert> {
        let (any, moon) = (Topic::Moment.wanted(&self.settings), Topic::FullMoon.wanted(&self.settings));
        if !any && !moon {
            return None;
        }
        self.moments.retain(|(_, from)| (from - r.now).abs() < DAY);
        let today = self.moments.iter().filter(|(_, from)| from.div_euclid(DAY) == r.now.div_euclid(DAY)).count();
        let is_full = |min: i64| r.moon.is_some_and(|m| m.phase(r.sun, min).0 == Phase::Full);
        for m in r.moments() {
            let told = self.moments.iter().any(|(what, from)| *what == m.what && (from - m.from).abs() < MOMENT_AGAIN);
            // (Hours for a drive come on most days, and the morning's line tells of them.)
            if m.what == What::Drive {
                continue;
            }
            // (A lightning show is the storm that was told, and fog at dawn the fog.)
            // (The page has a storm that goes on over midnight on both days.)
            let goes_on = m.what == What::Lightning && r.at(m.from - 1).is_some_and(|s| s.kind.is_stormy());
            let known = goes_on || self.is_told(m.from) || m.what == What::Dawn && self.fog.is_some_and(|until| until >= m.from);
            if m.from <= r.now || m.from > r.now + JUST_BEFORE || told || known {
                continue;
            }
            let full = moon && m.what == What::Stars && is_full(r.midnight());
            if !full && (!any || today >= MOST_MOMENTS) {
                continue;
            }
            self.moments.push((m.what, m.from));
            if m.what == What::Lightning {
                self.told.push((Grade::Storm, m.from, m.to));
            }
            let (topic, title, icon) = match full {
                true => (Topic::FullMoon, title(Topic::FullMoon, r), Icon::FullMoon),
                false => (Topic::Moment, m.title(r), m.icon()),
            };
            return Some(Alert { topic, title: title.into(), words: m.when(r), icon });
        }
        None
    }

    /// A weather that makes it a lot warmer or cooler, if nothing else was told of it.
    fn sudden(&mut self, r: &Report) -> Option<Alert> {
        if !Topic::Temperature.wanted(&self.settings) {
            return None;
        }
        let much = if r.metric { SUDDEN } else { SUDDEN * 1.8 };
        let (from, by) = r.jumps().take_while(|(from, _)| *from <= r.now + JUST_BEFORE).find(|(_, by)| by.abs() >= much)?;
        if self.is_told(from) || !is_new(self.jump, from) {
            return None;
        }
        self.jump = Some(from);
        let words = r.language.degrees(r.warmth(from + 15)?.round() as i32, Some(&r.time(round(from))));
        Some(Alert { title: much_warmer(by > 0.0, r).into(), ..alert(Topic::Temperature, r, words, from, r.at(from)?) })
    }

    fn long_spell(&mut self, r: &Report) -> Option<Alert> {
        if !Topic::LongSpell.wanted(&self.settings) {
            return None;
        }
        let spans = r.spans.windows(2).find(|s| s[1].from > r.now && s[1].spell != s[0].spell && s[1].spell.is_some_and(SpellKind::is_long))?;
        let (from, sky) = (spans[1].from, spans[1].sky.as_ref()?);
        if from > r.now + BEFORE || !is_new(self.spell, from) {
            return None;
        }
        self.spell = Some(from);
        let icon = match spans[1].spell? {
            SpellKind::LongRainy => Icon::Rain,
            SpellKind::LongGrey => Icon::Overcast,
            _ => sky.icon(r.night(from)),
        };
        let words = r.language.around(&r.time(round(from)));
        Some(Alert { title: days_of(spans[1].spell?, r).into(), icon, ..alert(Topic::LongSpell, r, words, from, sky) })
    }

    fn clearing(&mut self, r: &Report) -> Option<Alert> {
        let murky = self.murky.filter(|_| Topic::Clearing.wanted(&self.settings))?;
        let (from, to, sky) = self.next(r, JUST_BEFORE, is_open)?;
        if from - murky < MURKY || to - from < STAYS || !is_new(self.open, from) {
            return None;
        }
        // (The rain ends too: once is enough.)
        (self.open, self.dry) = (Some(from), self.dry.max(Some(from)));
        // (Not the sun when it is about to set.)
        let night = r.night(from + HOUR);
        let words = r.language.sky_from(night, &r.time(round(from)));
        Some(Alert { icon: sky.icon(night), ..alert(Topic::Clearing, r, words, from, sky) })
    }

    fn rain_ending(&mut self, r: &Report) -> Option<Alert> {
        let rains = self.rains.filter(|_| Topic::RainEnding.wanted(&self.settings))?;
        let (from, to, sky) = self.next(r, JUST_BEFORE, |s| !s.rains())?;
        if from - rains < RAINED || to - from < STAYS || !is_new(self.dry, from) {
            return None;
        }
        self.dry = Some(from);
        Some(alert(Topic::RainEnding, r, r.language.around(&r.time(round(from))), from, sky))
    }
}

/// How warm it is, every few minutes, as far as that is known.
fn degrees(r: &Report, from: i64, to: i64) -> impl Iterator<Item = (i64, f32)> {
    let known = move |min: i64| match r.at(min)?.heat? {
        Heat::ByHour(by) => Some((min, by.at(min))),
        Heat::Now(_) => None,
    };
    // (At the same times whenever it is asked, or its peak would come and go by a few minutes.)
    let next = (from + ROUND - 1).div_euclid(ROUND);
    std::iter::once(from).chain((next..=to.div_euclid(ROUND)).map(|i| i * ROUND)).filter_map(known)
}

/// When it comes and goes: "From 17:00 to 19:30". Where the end is far, or not known, "Around 17:00".
fn from_until(r: &Report, from: i64, to: i64) -> String {
    let (l, start, end) = (r.language, r.time(round(from)), r.time(round(to)));
    if to >= r.end || to - from >= DAY / 2 || round(from) == round(to) {
        l.around(&start)
    } else if from < r.now + ROUND {
        l.until(&end)
    } else {
        l.from_until(&start, &end)
    }
}

fn day_in_a_line(r: &Report, from: i64, to: i64) -> Option<Alert> {
    let words = r.short_words(from, to);
    let warm = degrees(r, from, to).map(|(_, t)| t.round() as i32);
    let warm = warm.fold(None, |all: Option<(i32, i32)>, t| Some(all.map_or((t, t), |(low, high)| (low.min(t), high.max(t)))));
    // The picture is of the weather there is most of.
    let mut long: Vec<(Icon, i64)> = Vec::new();
    for (a, b, _, sky) in r.until(to) {
        let (icon, long_it_is) = (sky.icon(false), b.min(to) - a.max(from));
        match long.iter_mut().find(|(i, _)| *i == icon) {
            Some(known) => known.1 += long_it_is,
            None => long.push((icon, long_it_is)),
        }
    }
    let icon = long.iter().max_by_key(|(_, l)| *l)?.0;
    Some(Alert { topic: Topic::Morning, title: r.language.today(warm), words, icon })
}

fn alert(topic: Topic, r: &Report, words: String, from: i64, sky: &Sky) -> Alert {
    Alert { topic, title: title(topic, r).into(), words, icon: sky.icon(r.night(from)) }
}

fn title(topic: Topic, r: &Report) -> &'static str {
    let l = r.language;
    match topic {
        Topic::Hurricane => l.say("Hurricane", "Uragano"),
        Topic::TropicalStorm => l.say("Tropical storm", "Tempesta tropicale"),
        Topic::Storm => l.say("Thunderstorm", "Temporale"),
        Topic::HeavyRain => l.say("Heavy rain", "Pioggia intensa"),
        Topic::Rain => l.say("Rain", "Pioggia"),
        Topic::LightRain => l.say("Light rain", "Pioggia leggera"),
        Topic::Heat => l.say("Extreme heat", "Caldo estremo"),
        Topic::Fog => l.say("Fog", "Nebbia"),
        Topic::Morning => l.say("Today", "Oggi"),
        Topic::Moment => l.say("Best moment", "Momento migliore"),
        Topic::FullMoon => l.moon(Phase::Full, true),
        Topic::Temperature => much_warmer(false, r),
        Topic::RainEnding => l.say("Rain stops", "Smette di piovere"),
        Topic::Clearing => l.say("Clearing up", "Schiarite"),
        Topic::LongSpell => l.say("Settled weather", "Tempo stabile"),
    }
}

fn much_warmer(warmer: bool, r: &Report) -> &'static str {
    match warmer {
        true => r.language.say("Much warmer", "Molto più caldo"),
        false => r.language.say("Much cooler", "Molto più fresco"),
    }
}

fn days_of(spell: SpellKind, r: &Report) -> &'static str {
    match spell {
        SpellKind::LongRainy => r.language.say("Rainy days ahead", "Giorni di pioggia"),
        SpellKind::LongGrey => r.language.say("Grey days ahead", "Giorni grigi"),
        SpellKind::LongSunny => r.language.say("Sunny days ahead", "Giorni di sole"),
        _ => title(Topic::LongSpell, r),
    }
}

#[cfg(test)]
mod tests {
    use super::super::report::tests::{NOW, with};
    use super::super::words::Language;
    use super::*;
    use crate::brain::joaat;
    use crate::heat::ByHour;
    use Kind::*;

    /// All of them.
    /// The usual ones that are of the weather, and every one of those.
    fn usual() -> config::Alerts {
        config::Alerts { moments: false, full_moon: false, ..Default::default() }
    }

    fn every() -> config::Alerts {
        config::Alerts { temperature: true, rain_ending: true, clearing: true, long_spells: true, ..usual() }
    }

    type Shown = (i64, String, String);

    struct Player {
        alerts: Alerts,
        ms: u64,
    }

    impl Player {
        fn new(settings: config::Alerts) -> Player {
            Player { alerts: Alerts::new(settings), ms: 0 }
        }

        /// Plays on for these in-game minutes after 18:03, under these weathers, each from so many
        /// minutes after it on. What the phone shows, and when.
        fn play(&mut self, plan: &[(i64, Kind)], minutes: std::ops::Range<i64>) -> Vec<Shown> {
            let mut shown = Vec::new();
            for min in minutes {
                self.ms += 5_000;
                if let Some(a) = self.alerts.look(&at(plan, min), self.ms, true) {
                    shown.push((min, a.title, a.words));
                }
            }
            shown
        }
    }

    /// What is told at such a minute.
    fn at(plan: &[(i64, Kind)], min: i64) -> Report {
        let mut r = with(plan);
        r.now = NOW + min;
        let gone = r.spans.iter().rposition(|s| s.from <= r.now).unwrap_or(0);
        r.spans.drain(..gone);
        r.spans[0].from = r.now;
        (r.sky, r.end) = (r.spans[0].sky.clone(), r.now + 2 * DAY);
        r
    }

    fn told(plan: &[(i64, Kind)], minutes: std::ops::Range<i64>) -> Vec<Shown> {
        Player::new(usual()).play(plan, minutes)
    }

    fn said(min: i64, title: &str, words: &str) -> Shown {
        (min, title.into(), words.into())
    }

    #[test]
    fn rain_is_told_an_hour_before_and_once() {
        let plan = [(0, Clouds), (200, Rain), (300, Clouds), (330, Rain), (400, Clouds), (700, Drizzle), (730, Overcast)];
        let want = [said(140, "Rain", "From 21:20 to 23:00"), said(640, "Light rain", "From 05:40 to 06:10")];
        assert_eq!(told(&plan, 0..720), want);
        // Not while it rains already, and not what is over by the time it could be told.
        assert_eq!(told(&[(0, Rain), (90, Drizzle), (150, Rain), (400, Rain)], 0..300), []);
        assert_eq!(told(&[(0, Clouds), (1, Rain)], 0..100), []);
    }

    #[test]
    fn worse_weather_is_told_though_it_rains() {
        let plan = [(0, Clouds), (100, Drizzle), (200, HeavyRain), (400, Thunderstorm), (520, Rain), (600, Clouds)];
        let want = [
            said(40, "Light rain", "From 19:40 to 04:00"),
            said(140, "Heavy rain", "From 21:20 to 02:40"),
            said(340, "Thunderstorm", "From 00:40 to 02:40"),
        ];
        assert_eq!(told(&plan, 0..510), want);
        // Right behind it, it is told in its place.
        let plan = [(0, Clouds), (100, Drizzle), (150, Thunderstorm), (300, Clouds)];
        assert_eq!(told(&plan, 0..300), [said(40, "Thunderstorm", "From 20:30 to 23:00")]);
        // With that one off, the rain is told.
        let mut p = Player::new(config::Alerts { storms: false, ..Default::default() });
        assert_eq!(p.play(&plan, 0..90), [said(40, "Light rain", "From 19:40 to 23:00")]);
    }

    #[test]
    fn a_hurricane_is_told_long_before_and_again() {
        let plan = [(0, Clouds), (500, Thunderstorm), (640, Hurricane), (800, Rain), (860, Clouds)];
        let want = [
            said(160, "Hurricane", "From 04:40 to 07:20"),
            said(440, "Thunderstorm", "From 02:20 to 07:20"),
            said(580, "Hurricane", "Take cover by 04:40"),
        ];
        assert_eq!(told(&plan, 0..750), want);
        // One that wasn't known of before is told once, and so is one that is there.
        let plan = [(0, Thunderstorm), (30, Hurricane), (200, Clouds)];
        assert_eq!(told(&plan, 0..200), [said(2, "Hurricane", "From 18:30 to 21:20")]);
        assert_eq!(told(&[(0, Hurricane), (200, Clouds)], 0..90), []);
    }

    #[test]
    fn the_day_is_told_at_breakfast_or_on_waking_up() {
        // 18:03 is minute 0, so 7:00 is 777.
        let plan = [(0, Clear), (780, Clouds), (1_100, Drizzle), (1_600, Clouds)];
        assert_eq!(told(&plan, 0..930), [said(777, "Today", "Cloudy, then drizzle")]);
        // Asleep from 22:03 to 6:00, and to 13:00.
        let mut p = Player::new(usual());
        assert_eq!(p.play(&plan, 0..240), []);
        assert_eq!(p.play(&plan, 717..930), [said(717, "Today", "Cloudy, then drizzle")]);
        let mut p = Player::new(usual());
        p.play(&plan, 0..240);
        assert_eq!(p.play(&plan, 1_137..1_140), [said(1_137, "Today", "Drizzle, then cloudy")]);
        // Not to 15:00.
        let mut p = Player::new(usual());
        p.play(&plan, 0..240);
        assert_eq!(p.play(&plan, 1_257..1_300), []);
    }

    #[test]
    fn heat_is_told_with_its_peak() {
        let warm = |r: &mut Report, name: &str| {
            let by = |fahrenheit| ByHour::new(joaat(name), None, 0, fahrenheit).map(Heat::ByHour);
            let heat = by(!r.metric);
            r.spans.iter_mut().for_each(|s| s.sky.as_mut().unwrap().heat = heat);
        };
        let mut told = Vec::new();
        for metric in [true, false] {
            let mut a = Alerts::new(config::Alerts { morning: false, ..every() });
            for min in 700..2_600 {
                let mut r = at(&[(0, Sunny)], min);
                r.metric = metric;
                warm(&mut r, if min < 1_700 { "am_sunny_su" } else { "am_clear" });
                told.extend(a.look(&r, min as u64 * 5_000, true).map(|a| (min, a.words, a.icon)));
            }
        }
        let [c, f] = &told[..] else { panic!("{told:?}") };
        assert_eq!((c.1.as_str(), f.1.as_str(), c.2), ("34° around 15:20", "93° around 15:20", Icon::Sun));
        assert_eq!(c.0, f.0);
        let from = (NOW + c.0 + HEAT_BEFORE).rem_euclid(DAY);
        assert!((11 * 60..12 * 60 + 30).contains(&from), "{from}");
    }

    #[test]
    fn the_end_of_bad_weather_is_told_where_it_is_wanted() {
        // Rain without open sky, then sun by day.
        let plan = [(0, Overcast), (600, Rain), (900, Clear), (1_200, Clouds)];
        let only = |s: config::Alerts| Player::new(config::Alerts { morning: false, rain: false, ..s }).play(&plan, 0..1_000);
        assert_eq!(only(every()), [said(855, "Clearing up", "Sun from 09:00")]);
        assert_eq!(only(config::Alerts { clearing: false, ..every() }), [said(855, "Rain stops", "Around 09:00")]);
        assert_eq!(only(usual()), []);
        // A short break, or a short shower, is not worth it.
        assert_eq!(Player::new(every()).play(&[(0, Rain), (200, Overcast), (250, Rain)], 0..240), []);
        assert_eq!(Player::new(every()).play(&[(0, Clear), (100, Rain), (140, Clear)], 101..130), []);
    }

    #[test]
    fn fog_and_long_spells_are_told() {
        let plan = [(0, Clouds), (600, Fog), (750, Clouds)];
        assert_eq!(told(&plan, 0..760), [said(540, "Fog", "From 04:00 to 06:30")]);
        let mut a = Alerts::new(every());
        let mut r = at(&[(0, Clouds), (100, Overcast), (300, Clouds)], 50);
        r.spans[0].spell = Some(SpellKind::Mixed);
        r.spans[1..].iter_mut().for_each(|s| s.spell = Some(SpellKind::LongGrey));
        assert_eq!(a.look(&r, 0, true), None);
        let alert = a.look(&r, SETTLED_MS, true).unwrap();
        assert_eq!((alert.title.as_str(), alert.words.as_str(), alert.icon), ("Grey days ahead", "Around 19:40", Icon::Overcast));
        assert_eq!(a.look(&r, 1_000_000, true), None);
    }

    #[test]
    fn the_best_moments_are_told_just_before() {
        // (It is 18:03, and the sun sets at 19:30.)
        let evening = [(0, ScatteredClouds), (100, Clear), (500, Clouds)];
        let only = |moments, full_moon| config::Alerts { moments, full_moon, morning: false, heat: false, ..Default::default() };
        let (sunset, stars) = (said(22, "Colourful sunset", "Around 19:30"), said(102, "Stargazing", "From 20:30 to 02:23"));
        assert_eq!(Player::new(only(true, true)).play(&evening, 0..700), [sunset, stars]);
        assert_eq!(Player::new(only(false, true)).play(&evening, 0..700), []);
        // A storm was told already, and lightning is no news then.
        let storm = [(0, Overcast), (100, Thunderstorm), (200, Overcast)];
        assert_eq!(Player::new(only(true, true)).play(&storm, 0..300), [said(40, "Thunderstorm", "From 19:40 to 21:20")]);
        let no_storms = config::Alerts { storms: false, ..only(true, true) };
        let long = [(0, Overcast), (100, Thunderstorm), (800, Overcast)];
        assert_eq!(Player::new(no_storms).play(&long, 0..500), [said(55, "Lightning show", "From 19:43 to 00:00")]);
        assert_eq!(Player::new(no_storms).play(&storm, 0..300), [said(55, "Lightning show", "From 19:43 to 21:23")]);
    }

    #[test]
    fn a_full_moon_is_told_in_a_clear_night() {
        let night = |min: i64| {
            let mut r = at(&[(0, Clear)], min);
            // The moon was new on 30 August 2019, so it is full two weeks on.
            let on = crate::brain::clock_minutes(2019, 7, 29, 18, 3) + 15 * DAY - NOW;
            r.spans.iter_mut().for_each(|s| s.from += on);
            (r.now, r.end) = (r.now + on, r.end + on);
            r
        };
        let told = |settings: config::Alerts| {
            let mut a = Alerts::new(settings);
            (0..200).filter_map(|min| a.look(&night(min), 5_000 * (min as u64 + 3), true)).map(|a| a.title).collect::<Vec<_>>()
        };
        let usual = config::Alerts { heat: false, ..Default::default() };
        assert_eq!(told(usual), ["Clear sunset", "Full moon"]);
        assert_eq!(told(config::Alerts { full_moon: false, ..usual }), ["Clear sunset", "Stargazing"]);
        assert_eq!(told(config::Alerts { moments: false, ..usual }), ["Full moon"]);
    }

    #[test]
    fn a_sudden_change_of_temperature_is_told_where_it_is_wanted() {
        let look = |settings, to: i32| {
            let mut r = at(&[(0, Clouds), (40, Overcast)], 0);
            for (span, t) in r.spans.iter_mut().zip([30, to]) {
                span.sky.as_mut().unwrap().heat = Some(Heat::Now(t));
            }
            let mut a = Alerts::new(settings);
            [0, 100_000, 400_000].map(|ms| a.look(&r, ms, true).map(|a| (a.title, a.words)))
        };
        let told = |title: &str, words: &str| [None, Some((title.to_string(), words.to_string())), None];
        assert_eq!(look(every(), 24), told("Much cooler", "24° around 18:40"));
        assert_eq!(look(every(), 35), told("Much warmer", "35° around 18:40"));
        assert_eq!([look(every(), 27), look(Default::default(), 24)], [const { [const { None }; 3] }; 2]);
    }

    #[test]
    fn alerts_wait_for_a_good_moment() {
        let plan = [(0, Clouds), (50, Rain), (100, Clouds)];
        let mut a = Alerts::new(every());
        let r = at(&plan, 5);
        // The weather is a mission's, then the mod's, for not long enough yet, and the phone is in use.
        assert_eq!(a.look(&Report { whose: Whose::Mission, ..r.clone() }, 100_000, true), None);
        assert_eq!(a.look(&r, 105_000, true), None);
        assert_eq!(a.look(&r, 114_000, true), None);
        assert_eq!(a.look(&r, 116_000, false), None);
        assert_eq!(a.look(&r, 117_000, true).unwrap().topic, Topic::Rain);
        // Others keep apart, those of storms less so.
        let fog = at(&[(0, Clouds), (50, Fog), (100, Clouds)], 10);
        assert_eq!(a.look(&fog, 290_000, true), None);
        assert_eq!(a.look(&fog, 298_000, true).unwrap().topic, Topic::Fog);
        let storm = at(&[(0, Clouds), (50, Thunder), (100, Clouds)], 15);
        assert_eq!(a.look(&storm, 320_000, true), None);
        assert_eq!(a.look(&storm, 330_000, true).unwrap().topic, Topic::Storm);
    }

    #[test]
    fn another_save_has_its_own_alerts() {
        let plan = [(0, Clouds), (100, Rain), (300, Clouds)];
        let mut p = Player::new(usual());
        assert_eq!(p.play(&plan, 30..60).len(), 1);
        assert_eq!(p.play(&plan, 45..60), [], "the clock goes back a little now and then");
        assert_eq!(p.play(&plan, 0..80).len(), 1);
    }

    #[test]
    fn each_has_its_switch() {
        let plan = [(0, Clouds), (500, Thunderstorm), (640, Hurricane), (800, Fog), (1_000, Clouds)];
        let off = |s: config::Alerts| Player::new(s).play(&plan, 0..790).into_iter().map(|a| a.1).collect::<Vec<_>>();
        let usual = config::Alerts::default();
        assert_eq!(off(usual), ["Hurricane", "Thunderstorm", "Hurricane", "Fog", "Today"]);
        assert_eq!(off(config::Alerts { hurricanes: false, morning: false, ..usual }), ["Thunderstorm", "Fog"]);
        assert_eq!(off(config::Alerts { on: false, ..usual }), Vec::<String>::new());
    }

    #[test]
    fn they_fit_in_both_languages() {
        for language in [Language::English, Language::Italian] {
            let r = Report { language, ..at(&[(0, Sunny), (30, Thunder), (400, DarkOvercast)], 0) };
            let samples = Alerts::samples(&r);
            for topic in Topic::ALL {
                assert!(samples.iter().any(|a| a.topic == topic), "{topic:?}");
            }
            for a in samples {
                assert!(!a.words.is_empty() && a.title.chars().count() <= 21 && a.words.chars().count() <= 24, "{a:?}");
            }
        }
        let r = Report { language: Language::Italian, ..at(&[(0, Clouds), (50, Hurricane), (400, Clouds)], 0) };
        let mut a = Alerts::new(every());
        a.look(&r, 0, true);
        let alert = a.look(&r, SETTLED_MS, true).unwrap();
        assert_eq!((alert.title.as_str(), alert.words.as_str()), ("Uragano", "Dalle 18:50 alle 00:40"));
        assert!(alert.topic.is_danger() && alert.icon == Icon::Hurricane);
    }

    #[test]
    fn the_morning_is_told_though_another_alert_came_just_before() {
        // 18:03 is minute 0, so breakfast is from 777 on. The rain is told at 6:40, less than two minutes before.
        let all = told(&[(0, Clear), (817, Rain), (1_000, Clouds), (1_600, Clouds)], 0..1_100);
        let when = |title: &str| all.iter().find(|a| a.1.starts_with(title)).map(|a| a.0);
        let (rain, morning) = (when("Rain").unwrap(), when("Today").unwrap());
        assert!((750..777).contains(&rain) && morning as u64 * 5_000 >= rain as u64 * 5_000 + APART_MS && morning < 830, "{all:?}");
        assert_eq!(all.iter().filter(|a| a.1.starts_with("Today")).count(), 1, "{all:?}");
    }

    #[test]
    fn after_a_new_forecast_its_weather_is_told_afresh() {
        let mut p = Player::new(usual());
        let old = [(0, Clouds), (100, Thunderstorm), (200, Clouds)];
        assert_eq!(p.play(&old, 0..60).len(), 1);
        // Another storm at about that time is no news as long as it may be the one that was told.
        let new = [(0, Clouds), (130, Thunderstorm), (260, Clouds)];
        let mut same = Player { alerts: Alerts::new(usual()), ms: 0 };
        assert_eq!((same.play(&old, 0..60).len(), same.play(&new, 60..125).len()), (1, 0));
        p.alerts.forget();
        assert_eq!(p.play(&new, 60..125), [said(70, "Thunderstorm", "From 20:10 to 22:20")]);
        // Weather that is there already isn't.
        let mut there = Player::new(usual());
        there.play(&[(0, Thunderstorm), (300, Clouds)], 0..60);
        there.alerts.forget();
        assert_eq!(there.play(&[(0, Thunderstorm), (300, Clouds)], 60..200), []);
    }

    #[test]
    fn those_that_were_shown_are_kept_until_the_clock_goes_back() {
        let alert = Alerts::samples(&at(&[(0, Clouds)], 0)).swap_remove(0);
        let mut past = Past::default();
        for i in 0..20 {
            past.add(NOW + i, alert.clone());
        }
        let there = past.at(NOW + 20);
        assert!(there.unseen && there.told.len() == Past::MOST && there.told[0].at == NOW + 19);
        // Another save, from before them.
        assert_eq!(past.at(NOW - DAY), Past::default());
    }
}
