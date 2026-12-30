//! How one weather flows into the next: the odds behind [`crate::brain`]'s draws.
//!
//! * After a mix, the next sky mostly keeps one of its two weathers, alone or in a new mix, and a mix
//!   mostly has the weather in it that was there before. So a sky grows out of the one before it: sunny,
//!   sunny with clouds, clouds, clouds with rain. How strongly is up to each spell ([`strength`]).
//! * Not all weathers mix alike ([`willing`]): storms are seen over a part of the sky, mostly beside the sun, more
//!   often than over all of it. A sunny sky is whole as often as without any of this. The setting `mixes` is the
//!   share of all weathers that are mixes, whatever each of them is like ([`mixed`]).
//! * A storm or heavy rain can grow straight out of the sun ([`out_of_the_sun`]): some weeks have none of them,
//!   some have three.
//! * Little is ruled out, some is rare: rain straight out of the sun, or the sun straight after ([`straight`]),
//!   fog that the sun doesn't burn off ([`fog_lasts`]), rain that doesn't end ([`longest_rain`]). Only fair and
//!   light spells have no rain or storm of their own, just in a mix now and then.
//!
//! A weather that is passed on is there longer than one that isn't, and not all are passed on alike. So the
//! odds of each spell are put right for that ([`fitted`]): each weather is as common as it was without.

use crate::brain::{Kind, MAX_STORMY_MIN, Rng, SpellKind};
use crate::season::shifted;

/// One more whenever the odds change, or what comes: the days that aren't sure yet are drawn anew then.
pub const ODDS: u32 = 14;

/// A number from 0 to 99 that goes with `min` (when a spell or a stretch of rain began), for something that is
/// one way or another for as long as that lasts: it needn't be kept in the state file.
fn trait_of(min: i64, which: u64) -> u64 {
    Rng::new((min as u64).rotate_left(20) ^ which).below(100)
}

/// How often a sky grows out of the one before it in a spell that began at `min` (percent): each has its own.
pub fn strength(min: i64) -> u64 {
    78 + trait_of(min, 0xF10) * 22 / 99
}

/// Whether the sun leaves the fog alone on the day around `min`.
pub fn fog_lasts(min: i64) -> bool {
    trait_of(min.div_euclid(3_600), 0xF06) < 15
}

/// Whether a haze that comes at `min` is a sandstorm, with these odds (percent). One in ten of those that can be is
/// none in any case.
pub fn brings_dust(min: i64, odds: u64) -> bool {
    trait_of(min, 0xD57) < odds.min(90)
}

/// How long the one that comes at `min` lasts, from 0 to 99.
pub fn dust_lasts(min: i64) -> u64 {
    trait_of(min, 0xD58)
}

/// How long the stretch of rain and storms that began at `min` may last, in weather minutes: from
/// [`MAX_STORMY_MIN`] to five times that. Few of them would last that long by themselves.
pub fn longest_rain(min: i64) -> i64 {
    MAX_STORMY_MIN * (25 + trait_of(min, 0x4A1) as i64) / 25
}
/// The longest there is.
pub const LONGEST_RAIN_MIN: i64 = MAX_STORMY_MIN * 5;

/// Percent of its odds that a weather keeps where it comes straight out of one it doesn't develop from
/// ([`crate::brain`]'s `develops` says which do).
pub fn straight(to: Kind) -> u64 {
    if to.has_open_sky() || matches!(to, Kind::Haze) { 5 } else { 12 }
}

/// Percent of its odds that `to` has where it comes out of `from`, or joins it in a mix, beside how close the two are:
/// some weathers belong together. A shower under an open sky comes out of the sun and leaves it behind, fog thickens
/// out of mist and thins into it, a hurricane has a tropical storm around it, and high pressure holds storms down. All of
/// them can still come otherwise.
pub fn leads(from: Kind, to: Kind) -> u64 {
    let grey = |k: Kind| k.is_wet() || (2..=3).contains(&k.level());
    match (from, to) {
        (Kind::ShowerClear, _) if to.is_fair() => 600,
        (_, Kind::ShowerClear) if from.is_fair() => 800,
        (Kind::ShowerClear, other) | (other, Kind::ShowerClear) if grey(other) => 35,
        (Kind::Misty, Kind::Fog) => 1_800,
        (Kind::Fog, Kind::Misty) => 2_500,
        (Kind::Fog, other) | (other, Kind::Fog) if grey(other) => 35,
        (Kind::TropicalStorm, Kind::Hurricane) => 2_300,
        (Kind::Hurricane, Kind::TropicalStorm) => 900,
        (sun, Kind::Hurricane) if sun.is_fair() => 2,
        (_, Kind::Hurricane) => 3,
        (Kind::HighPressure, other) if storms(other) => 40,
        _ => 100,
    }
}

/// How willing a weather is to be part of a mix, against the others.
pub fn willing(k: Kind) -> f64 {
    match k {
        // (The whole ones last longer, so this leaves a sunny sky whole as often as without any of it.)
        _ if k.is_fair() => 1.8,
        _ if storms(k) => 10.0,
        _ => 1.0,
    }
}

/// Thousandths of the weathers this `willing` that are a mix, for `mixes` percent of them all to be one.
pub fn mixed(mixes: u64, willing: f64) -> u64 {
    if mixes == 0 || mixes >= 100 {
        return if mixes == 0 { 0 } else { 1_000 };
    }
    // (By simulating: those that mix less are made up for by the rest.)
    let i = LIFT.iter().rposition(|&(at, _)| at <= mixes).unwrap_or(0).min(LIFT.len() - 2);
    let ((a, x), (b, y)) = (LIFT[i], LIFT[i + 1]);
    let lift = x + (y - x) * (mixes - a) as f64 / (b - a) as f64;
    let odds = mixes as f64 / (100 - mixes) as f64 * lift * willing;
    (odds / (1.0 + odds) * 1_000.0) as u64
}
const LIFT: [(u64, f64); 8] =
    [(0, 0.29), (5, 0.32), (15, 0.42), (33, 0.51), (50, 0.61), (70, 0.67), (90, 0.72), (100, 0.80)];

/// Thousandths of the times that `k` comes after a weather alone, to be alone too, that it is a mix after all: as it
/// is more willing than others.
pub fn more_mixed(mixes: u64, k: Kind) -> u64 {
    let (usual, own) = (mixed(mixes, 1.0), mixed(mixes, willing(k)));
    if usual < 1_000 { own.saturating_sub(usual) * 1_000 / (1_000 - usual) } else { 0 }
}

/// How likely two weathers of a sky are, by how many levels they are apart ([`Kind::level`]).
pub const CLOSE: [u64; 10] = [300, 1_000, 350, 200, 80, 35, 15, 8, 4, 2];

/// The same for `new` next to `kept`, one that was there before. Sun and a storm go together well: a storm
/// mostly covers a part of the sky, with the sun beside it.
pub fn close(kept: Kind, new: Kind) -> u64 {
    let close = CLOSE[kept.level().abs_diff(new.level()) as usize];
    let (sun, other) = if kept.is_fair() { (kept, new) } else { (new, kept) };
    match () {
        // Two storms or two open skies are hardly a mix.
        _ if storms(kept) && storms(new) || sun.is_fair() && other.is_fair() => close / 3,
        _ if [kept, new].contains(&Kind::ScatteredClouds) && (storms(kept) || storms(new)) => CLOUDS_AND_STORM,
        _ if !sun.is_fair() => close,
        _ if storms(other) => SUN_AND_STORM,
        _ if other.is_wet() => close * 3,
        _ => close,
    }
}
const SUN_AND_STORM: u64 = 3_000;
const CLOUDS_AND_STORM: u64 = 400;

/// The weathers that can build up out of a sunny sky, and share it with the sun.
pub const fn storms(k: Kind) -> bool {
    matches!(k, Kind::HeavyRain | Kind::Thunder | Kind::ThunderLightning | Kind::Thunderstorm)
}

/// How likely a storm builds up straight out of the sun, in ten thousandths, before the hour of the day: `unrest`
/// (0 to 1) is how unsettled the days are. So they come in groups: a week with three of them, then weeks with none.
pub fn out_of_the_sun(spell: SpellKind, unrest: f64) -> u64 {
    let odds = match spell {
        SpellKind::StormSystem => 1_500.0,
        SpellKind::Mixed => 600.0,
        // (No rain on its own there.)
        SpellKind::Fair | SpellKind::Light => return 0,
        SpellKind::LongSunny => 70.0,
        SpellKind::LongRainy | SpellKind::LongGrey => 40.0,
    };
    (odds * (0.2 + 1.6 * unrest)) as u64
}

/// How readily a storm builds up straight out of such a sky, against a sunny one (percent; 0 if it isn't one to build out
/// of): the warm, damp air of a heat haze feeds it as well, high pressure mostly holds it down.
pub fn brings_storms(sky: Kind) -> u64 {
    match sky {
        Kind::HighPressure => 20,
        Kind::Haze => 260,
        k if k.is_fair() => 100,
        _ => 0,
    }
}

/// How often clouds build up before a storm or heavy rain comes, in thousandths: almost always before thunder, a bit less
/// before heavy rain and a tropical storm. A hurricane mostly has those of the storm it grows from. `sky` is what is there before, `building`
/// how common such clouds are at that time of the year, in percent: a winter's storm often does without them, a summer's
/// hardly ever.
pub fn builds_up(storm: Kind, sky: Kind, building: u64, hour: u32) -> u64 {
    let odds = match storm {
        Kind::TropicalStorm => 0.85,
        Kind::Hurricane => 0.4,
        Kind::HeavyRain => 0.72,
        _ => 0.9,
    };
    let season = (3.0 * (building.max(1) as f64 / 100.0).ln()).clamp(-1.8, 1.5);
    // Rain or a dark overcast hides them now and then.
    let seen = match sky {
        Kind::DarkOvercast | Kind::Drizzle | Kind::Shower => 0.88,
        k if k.level() >= 5 => 0.72,
        _ => 1.0,
    };
    (shifted(odds, season).min(0.95) * seen * warmth(hour) * 1_000.0) as u64
}

/// Clouds grow in the warmth of the day, but a storm in the night has its own too.
fn warmth(hour: u32) -> f64 {
    match hour {
        7..=18 => 1.0,
        5..=6 | 19..=21 => 0.9,
        _ => 0.75,
    }
}

/// How often clouds build up and it gets darker, and then it all goes by without a storm, in thousandths of the times
/// that another weather comes. `building` as for [`builds_up`].
pub fn passes_by(spell: SpellKind, building: u64, hour: u32) -> u64 {
    let odds = match spell {
        SpellKind::Mixed => 24.0,
        SpellKind::StormSystem | SpellKind::LongRainy | SpellKind::LongGrey => 20.0,
        SpellKind::Fair | SpellKind::Light | SpellKind::LongSunny => 11.0,
    };
    (odds * (building as f64 / 100.0).clamp(0.5, 1.6) * warmth(hour)) as u64
}

/// The sky right before a storm that clouds build up to.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Before {
    /// The clouds that build.
    Building,
    /// Those and a dark overcast in one sky, which mostly gets darker.
    Darkening,
    /// A dark overcast, once the clouds have closed in.
    Dark,
}

/// How often each of them is the last sky before a `storm` that clouds build up to, with their weights: the closer it
/// is, the darker mostly. Where a front comes through (a storm system) it takes its time, up to a dark overcast. A quick
/// one, in a bright spell or out of a sunny `sky`, mostly breaks before that. Heavy rain and a tropical storm come out of
/// an overcast more often than thunder. `mixes` as set.
pub fn before_a_storm(storm: Kind, sky: Kind, spell: SpellKind, mixes: u64) -> [(Before, u64); 3] {
    let [building, darkening, dark] = match spell {
        SpellKind::StormSystem | SpellKind::LongRainy | SpellKind::LongGrey => [11, 50, 39],
        SpellKind::Mixed => [16, 52, 32],
        SpellKind::Fair | SpellKind::Light | SpellKind::LongSunny => [30, 55, 15],
    };
    let sunny = sky.is_fair();
    let (building, dark) = (if sunny { building * 3 / 2 } else { building }, if sunny { dark / 2 } else { dark });
    let dark = match storm {
        Kind::HeavyRain | Kind::TropicalStorm | Kind::Hurricane => dark * 5 / 4,
        _ => dark,
    };
    // (With few mixes, one or the other of the two alone.)
    let together = darkening * mixes.min(33) / 33;
    let alone = (darkening - together) / 2;
    [(Before::Building, building + alone), (Before::Darkening, together), (Before::Dark, dark + alone)]
}

/// How often the clouds are there by themselves before a dark overcast joins them (percent): the quickest storms have
/// but one short phase.
pub fn builds_first(sky: Kind, spell: SpellKind) -> u64 {
    match () {
        _ if sky.is_fair() || spell.is_bright() => 25,
        _ if spell == SpellKind::Mixed => 35,
        _ => 45,
    }
}

/// How often a storm that was to share the sky with `other` does so with the clouds it built up from (percent).
pub fn beside_building(other: Kind) -> u64 {
    if other.is_fair() { 18 } else { 35 }
}
/// How often one that was to be alone still has them beside it (percent).
pub const STORM_KEEPS_BUILDING: u64 = 15;

/// The odds of `k` in a spell against what the spell's table says, in thousandths, with `mixes` as set: found by
/// simulating, so that each weather is as common in it as the table alone would have it without mixes that flow.
pub fn fitted(spell: SpellKind, k: Kind, mixes: u64) -> u64 {
    let of = FITTED[spell as usize][Kind::ALL.iter().position(|&x| x == k).unwrap_or(0)] as f64;
    // (With fewer mixes there is less to put right.)
    (1_000.0 + (of - 1_000.0) * (mixes.min(33) as f64 / 33.0).sqrt()) as u64
}

/// By spell (in the order of [`SpellKind`]) and weather (in that of [`Kind::ALL`]).
const FITTED: [[u16; 24]; 7] = [
    // Fair
    [
        840, 840, 910, 1_000, 1_000, 1_820, 900, 1_440, 1_000, 1_000, 1_000, 1_000,
        1_000, 1_000, 1_000, 1_000, 1_000, 1_000, 1_000, 1_000, 1_000, 1_000, 1_000, 1_000,
    ],
    // Light
    [
        790, 770, 1_000, 1_320, 1_000, 1_640, 1_000, 1_070, 1_000, 1_130, 1_000, 1_000,
        1_000, 1_000, 1_000, 1_000, 1_000, 1_000, 1_000, 1_000, 1_000, 1_000, 1_000, 1_000,
    ],
    // Mixed
    [
        400, 470, 1_000, 1_080, 1_770, 2_010, 1_270, 1_580, 2_050, 1_660, 1_820, 1_000,
        1_110, 1_640, 1_120, 1_660, 1_630, 1_670, 2_520, 1_840, 2_310, 1_780, 1_670, 1_000,
    ],
    // StormSystem
    [
        2_020, 2_520, 1_000, 1_000, 1_000, 1_000, 1_000, 1_000, 1_000, 1_000, 2_520, 3_540,
        1_020, 1_970, 1_000, 1_000, 2_130, 2_070, 1_460, 1_590, 1_560, 1_380, 1_880, 14_900,
    ],
    // LongRainy
    [
        1_000, 1_000, 1_000, 1_000, 1_000, 1_000, 1_000, 1_000, 1_000, 1_000, 1_870, 1_000,
        1_220, 1_520, 1_000, 1_000, 1_750, 1_380, 1_260, 1_680, 1_700, 1_970, 1_000, 1_000,
    ],
    // LongGrey
    [
        1_000, 1_000, 1_000, 960, 1_000, 1_000, 1_000, 920, 1_000, 810, 900, 1_000,
        920, 1_000, 1_000, 1_000, 1_000, 1_000, 1_920, 4_160, 1_760, 1_960, 1_000, 1_000,
    ],
    // LongSunny
    [
        820, 840, 680, 1_000, 1_000, 1_000, 640, 1_580, 1_000, 1_000, 1_000, 1_000,
        1_000, 1_000, 1_000, 1_000, 1_000, 1_000, 1_000, 1_000, 1_000, 1_000, 1_000, 1_000,
    ],
];
