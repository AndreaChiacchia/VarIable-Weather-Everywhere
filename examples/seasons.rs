//! What each season is like: so many years of the mod's own seasons, without the game.
//! `cargo run --release --example seasons -- [years] [days in a season, 0: no seasons] [variance] [fair share] [light share]`

use VarIableWeather::brain::{Engine, Fades, Holder, Kind, Look, LongSpells, SpellKind, SunnyBreaks, Tuning, Variance, Weather, hash};
use VarIableWeather::season::{First, Season};

/// A day of the game's on the weather clock, and how often it is looked at the sky.
const DAY: i64 = 3_600;
const EVERY: i64 = 75;

/// One season as it was.
#[derive(Clone, Default)]
struct Was {
    season: usize,
    /// How much of the time there was each weather, and all of it.
    kinds: [f64; 24],
    looks: f64,
    /// Days with a storm or heavy rain, with rain, and with a hurricane.
    stormy: usize,
    rainy: usize,
    hurricanes: usize,
    /// Storms that came out of the sun, and settled sunny weather behind a storm system.
    sudden: usize,
    systems: usize,
    cleared: usize,
    /// How much of the time in a version of the season's own.
    own: f64,
    unrest: f64,
}

fn years(tuning: Tuning, seed: u64, many: i64, days: i64) -> Vec<Was> {
    let mut e = Engine::new(tuning, seed, Kind::ALL.to_vec());
    e.seasonal = Weather::versions().collect();
    e.in_game = Kind::ALL.into_iter().map(Weather::from).chain(Weather::versions()).collect();
    let storm = |k: Kind| k.is_stormy() || k == Kind::HeavyRain;
    let mut sky = (hash::SUNNY, hash::SUNNY, 0.0);
    let mut all = Vec::new();
    let (mut sunny, mut spell) = (false, None);
    for season in 0..many * 4 {
        let mut was = Was::default();
        for day in 0..days {
            let (mut stormy, mut rainy, mut hurricane) = (false, false, false);
            for i in 0..DAY / EVERY {
                let clock_min = (1_000 + season * days + day) * DAY + i * EVERY;
                let holder = if e.held.is_some() { Holder::Us } else { Holder::Nobody };
                let (from, to, blend) = sky;
                let now_ms = (clock_min - 1_000 * DAY) as u64 * 2_000;
                let l = Look { now_ms, clock_min, busy: false, quiet: false, from, to, blend, holder, hour: e.hours.hour(clock_min) };
                e.tick(&l);
                e.plan_days(&l);
                sky = e.sky(now_ms).unwrap_or(sky);
                let Some(w) = e.current else { continue };
                was.season = e.seasons_by_the_clock().map_or(0, |c| c.at(e.hours.game_min(clock_min), 1_440).season() as usize);
                let share = e.partner.map_or(0.0, |p| p.share_at(clock_min) as f64);
                let parts = [Some((w, 1.0 - share)), e.partner.map(|p| (p.weather, share))];
                let mut sun = 0.0;
                for (w, share) in parts.into_iter().flatten() {
                    was.kinds[w.kind as usize] += share;
                    was.own += if w.season().is_some() { share } else { 0.0 };
                    sun += if w.kind.is_fair() { share } else { 0.0 };
                    if share >= 0.35 {
                        stormy |= storm(w.kind);
                        rainy |= w.kind.is_wet();
                        hurricane |= w.kind == Kind::Hurricane;
                    }
                }
                was.looks += 1.0;
                was.unrest += e.unrest.now as f64;
                let storms = parts.into_iter().flatten().any(|(w, share)| storm(w.kind) && share > 0.1);
                was.sudden += (sunny && storms) as usize;
                sunny = sun > 0.6 && !storms;
                let now = e.spell.map(|s| (s.kind, s.start_min));
                if spell != now {
                    let kind = |s: Option<(SpellKind, i64)>| s.map(|s| s.0);
                    was.systems += (kind(spell) == Some(SpellKind::StormSystem)) as usize;
                    was.cleared += (kind(spell) == Some(SpellKind::StormSystem) && kind(now) == Some(SpellKind::LongSunny)) as usize;
                    spell = now;
                }
            }
            was.stormy += stormy as usize;
            was.rainy += rainy as usize;
            was.hurricanes += hurricane as usize;
        }
        all.push(was);
    }
    all
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let number = |i: usize, or: u64| args.get(i).and_then(|a| a.parse().ok()).unwrap_or(or);
    let (many, days) = (number(0, 40) as i64, number(1, 14));
    let variance = args.get(2).and_then(|v| Variance::parse(v)).unwrap_or(Variance::High);
    let (fair, light) = (number(3, 25), number(4, 20));
    let tuning = Tuning::new(variance, true, fair, (600, 5_400), false)
        .with_sun(light, SunnyBreaks::Normal)
        .with_long(LongSpells::Rare)
        .with_mixes(33)
        .with_fades(Fades::Varied);
    // (Without any, for a look at what they change: all of it is told as the winter then.)
    let tuning = if days == 0 { tuning } else { tuning.with_seasons(days as u32, First::Of(Season::Winter)) };
    let days = if days == 0 { 14 } else { days };
    let runs: Vec<_> = (0..4).map(|seed| std::thread::spawn(move || years(tuning, seed, many, days as i64))).collect();
    let all: Vec<Was> = runs.into_iter().flat_map(|run| run.join().unwrap()).collect();
    println!("{} years, seasons of {days} days, variance {}, {fair}% fair, {light}% light", many * 4, variance.name());
    for season in Season::ALL {
        let of: Vec<&Was> = all.iter().filter(|w| w.season == season as usize).collect();
        let sum = |f: &dyn Fn(&Was) -> f64| of.iter().map(|w| f(w)).sum::<f64>();
        if of.is_empty() {
            continue;
        }
        let looks = sum(&|w| w.looks);
        let part = |is: &dyn Fn(Kind) -> bool| sum(&|w| Kind::ALL.iter().filter(|k| is(**k)).map(|&k| w.kinds[k as usize]).sum()) * 100.0 / looks;
        let spread = |f: &dyn Fn(&Was) -> usize| {
            let mut n: Vec<usize> = of.iter().map(|w| f(w)).collect();
            n.sort();
            [5, 10, 50, 90, 95].map(|p| n[n.len() * p / 100])
        };
        let each = |f: &dyn Fn(&Was) -> usize| sum(&|w| f(w) as f64) / of.len() as f64;
        println!("{:7} sun {:2.0}%  clouds and haze {:2.0}%  mist and fog {:2.0}%  overcast {:2.0}%  light rain {:2.0}%  rain {:2.0}%  storms {:4.1}%",
            season.name(),
            part(&|k| k.is_fair()),
            part(&|k| matches!(k, Kind::ScatteredClouds | Kind::Clouds | Kind::MixedSky | Kind::Haze)),
            part(&|k| matches!(k, Kind::Misty | Kind::Fog)),
            part(&|k| matches!(k, Kind::LightOvercast | Kind::Overcast | Kind::MixedHeavy | Kind::DarkOvercast)),
            part(&|k| matches!(k, Kind::Drizzle | Kind::ShowerClear | Kind::ShowerMixed | Kind::Shower)),
            part(&|k| matches!(k, Kind::Rain | Kind::HeavyRain)),
            part(&|k| k.is_stormy()));
        println!("        stormy days {:?}  rainy days {:?} (5, 10, 50, 90, 95 of 100 years); out of the sun {:.1}; storm systems {:.1}, {:.1} with sunny days behind; a hurricane in {:.0}% of them; unrest {:.0}; own versions {:.0}%",
            spread(&|w| w.stormy), spread(&|w| w.rainy), each(&|w| w.sudden), each(&|w| w.systems), each(&|w| w.cleared),
            each(&|w| (w.hurricanes > 0) as usize) * 100.0, sum(&|w| w.unrest) / looks, sum(&|w| w.own) * 100.0 / looks);
    }
}
