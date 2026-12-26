//! Plays the weather for some in-game days, awake all the time, and shows which alerts there would be:
//! how many a day of each kind, and the first of them as the phone would have them.
//!
//! `cargo run --release --example alerts -- [variance] [in-game days] [seed] [how many to show] [every kind: 1] [heat from]`

use std::collections::HashMap;

use VarIableWeather::app::alerts::{Alerts, Topic};
use VarIableWeather::app::report::{Report, Sky, Span, Whose};
use VarIableWeather::app::words::Language;
use VarIableWeather::brain::{Engine, Fades, Holder, Kind, LongSpells, Look, SunnyBreaks, Tuning, Variance, WEATHER_MINUTES_PER_REAL_MINUTE, Weather, hash};
use VarIableWeather::clock::Hours;
use VarIableWeather::config;
use VarIableWeather::heat::{ByHour, Heat};
use VarIableWeather::moon::Moon;

/// Real ms from one tick to the next, how long an in-game minute is, and how often the alerts look.
const TICK_MS: u64 = 1_000;
const MINUTE_MS: u64 = 5_000;
const LOOK_MS: u64 = 15_000;

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let variance = args.get(1).and_then(|v| Variance::parse(v)).unwrap_or(Variance::Medium);
    let number = |i: usize, usual: u64| args.get(i).and_then(|v| v.parse().ok()).unwrap_or(usual);
    let (days, seed, show, every) = (number(2, 60) as i64, number(3, 42), number(4, 40), number(5, 0) == 1);
    let speed = WEATHER_MINUTES_PER_REAL_MINUTE;
    let tuning = Tuning::new(variance, true, 25, (20 * speed, 180 * speed), false)
        .with_sun(20, SunnyBreaks::Normal)
        .with_long(LongSpells::Rare)
        .with_mixes(33)
        .with_fades(Fades::Varied);
    let mut e = Engine::new(tuning, seed, Kind::ALL.to_vec());
    e.seasonal = Weather::seasonal().collect();
    let step_ms = 60_000 / speed;
    e.minute_ms = Some(step_ms);
    let settings = config::Alerts { temperature: every, rain_ending: every, clearing: every, long_spells: every, heat_from: number(6, 32) as i32, ..Default::default() };
    let mut alerts = Alerts::new(settings);
    let start = 1_000 * 1_440 + 8 * 60;
    let by_hour = [MINUTE_MS as u32; 24];
    let hours = Hours::new(start, 0, speed, by_hour);
    e.hours = hours;
    // (As in the game, or near it.)
    let moon = Moon { speed: 0.966_104_4, lean: 180.0, beside: -0.5, sway: 0.0, sways: 0.0 };
    let mut counts: HashMap<Topic, u64> = HashMap::new();
    let mut moments: HashMap<String, u64> = HashMap::new();
    let mut a_day: HashMap<i64, u64> = HashMap::new();
    let mut shown = 0;
    e.snap_next();
    let mut now = 0;
    while (now / MINUTE_MS) as i64 <= days * 1_440 {
        now += TICK_MS;
        let (game_min, clock_min) = (start + (now / MINUTE_MS) as i64, (now / step_ms) as i64);
        let hour = |min: i64| (min.rem_euclid(1_440) / 60) as u32;
        let holder = if e.held.is_some() { Holder::Us } else { Holder::Nobody };
        let (from, to, blend) = e.sky(now).unwrap_or((hash::SUNNY, hash::SUNNY, 0.0));
        let l = Look { now_ms: now, clock_min, busy: false, quiet: false, from, to, blend, holder, hour: hour(game_min) };
        e.tick(&l);
        e.plan_days(&l);
        if now % LOOK_MS != 0 {
            continue;
        }
        let sky = |w: u32, mix: Option<(u32, u8)>| {
            let heat = ByHour::new(w, mix, 0, false).map(Heat::ByHour);
            let mix = mix.and_then(|(h, share)| Some((Kind::of_sky(h)?, share)));
            Some(Sky { kind: Kind::of_sky(w)?, mix, heat })
        };
        // By the hour as far as it is sure.
        let end = e.sure_to().unwrap_or(game_min);
        let coming = e.ahead(&l, hours.minutes((end - game_min) as f32 / 60.0), step_ms, |m| hours.hour(clock_min + m));
        let spans: Vec<Span> = coming
            .iter()
            .map(|c| Span { from: hours.game_min(c.from_min).max(game_min), play: 0, sky: c.weather.and_then(|w| sky(w, c.mix)), spell: c.spell })
            .collect();
        let mut r = Report {
            language: if shown % 2 == 0 { Language::English } else { Language::Italian },
            place: None,
            now: game_min,
            clock24: true,
            metric: true,
            sun: (6 * 60 + 30, 19 * 60 + 30),
            wind: None,
            whose: Whose::Mod,
            sky: spans.first().and_then(|s| s.sky.clone()),
            spans,
            end,
            later: Vec::new(),
            alerts: None,
            moon: Some(moon),
        };
        r.name_nights();
        let Some(a) = alerts.look(&r, now, true) else { continue };
        *counts.entry(a.topic).or_default() += 1;
        if a.topic == Topic::Moment {
            *moments.entry(a.title.clone()).or_default() += 1;
        }
        *a_day.entry(game_min.div_euclid(1_440)).or_default() += 1;
        if shown < show {
            let l = r.language;
            let sky = r.sky.as_ref().map_or(String::new(), |s| s.words(l));
            println!("day {} {}  {:22} {:28} ({:?}, now {sky})", game_min.div_euclid(1_440) - 1_000, r.time(game_min), a.title, a.words, a.icon);
        }
        shown += 1;
    }
    println!("\n{variance:?}, {days} in-game days: {:.1} alerts a day, one each {:.0} minutes of play", shown as f64 / days as f64, days as f64 * 120.0 / shown.max(1) as f64);
    for topic in Topic::ALL {
        println!("  {topic:?}: {:.2} a day", *counts.get(&topic).unwrap_or(&0) as f64 / days as f64);
    }
    for (title, times) in moments {
        println!("    {title}: {:.2} a day", times as f64 / days as f64);
    }
    let mut most: Vec<u64> = a_day.into_values().collect();
    most.sort_unstable();
    println!("  most in a day: {}, in the middle {}", most.last().unwrap_or(&0), most.get(most.len() / 2).unwrap_or(&0));
}
