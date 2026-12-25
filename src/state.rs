//! `VarIableWeather.state`, beside the DLL: where the weather is (the weather clock, the spell and
//! the weather in it) and the plan for what comes, so it carries on after the game is restarted.
//! Deleting it starts afresh.

use crate::brain::{Partner, Planned, Saved, Spell, SpellKind, Weather};
use crate::phone::Pace;

/// The weather clock (in weather ms), the time of day it was, the engine's saved state and the speed of
/// the game's clock.
#[derive(Clone, Debug, PartialEq)]
pub struct State {
    pub weather_ms: u64,
    pub time: Time,
    pub saved: Saved,
    pub pace: Pace,
}

/// How the weather clock of a saved state goes with the game's.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Time {
    /// Every in-game minute is as long on it ([`crate::clock`]). It was this one, counted from the game's
    /// date and time.
    Even(i64),
    /// As versions up to 1.0.0 had it: each in-game minute counted for as long as it lasted, by the
    /// hour of day (real ms), or as they took it to.
    ByPlay([u32; 24]),
}

fn spell_word(k: SpellKind) -> &'static str {
    match k {
        SpellKind::Fair => "fair",
        SpellKind::Light => "light",
        SpellKind::Mixed => "unsettled",
        SpellKind::StormSystem => "storm_system",
        SpellKind::LongRainy => "long_rainy",
        SpellKind::LongGrey => "long_grey",
        SpellKind::LongSunny => "long_sunny",
    }
}

fn spell_kind(w: &str) -> Option<SpellKind> {
    match w {
        "fair" => Some(SpellKind::Fair),
        "light" => Some(SpellKind::Light),
        "unsettled" => Some(SpellKind::Mixed),
        "storm_system" => Some(SpellKind::StormSystem),
        "long_rainy" => Some(SpellKind::LongRainy),
        "long_grey" => Some(SpellKind::LongGrey),
        "long_sunny" => Some(SpellKind::LongSunny),
        _ => None,
    }
}

fn spell_words(p: Spell) -> String {
    format!("{} {} {}", spell_word(p.kind), p.start_min, p.end_min)
}

fn spell(kind: &str, start: &str, end: &str) -> Option<Spell> {
    Some(Spell { kind: spell_kind(kind)?, start_min: start.parse().ok()?, end_min: end.parse().ok()? })
}

fn weather_words(w: Weather, end_min: i64) -> String {
    format!("{} {end_min}", w.name().replace(' ', "_"))
}

/// The other weather of a mix: "Overcast 40 12 123456".
fn partner_words(p: Partner) -> String {
    format!("{} {} {} {}", p.weather.name().replace(' ', "_"), p.percent, p.swing, p.seed)
}

fn partner(words: &[&str]) -> Option<Partner> {
    let &[weather, percent, swing, seed] = words else { return None };
    let percentage = |w: &str| w.parse().ok().filter(|&p: &u8| p <= 100);
    Some(Partner { weather: Weather::parse(weather)?, percent: percentage(percent)?, swing: percentage(swing)?, seed: seed.parse().ok()? })
}

pub fn to_text(s: &State) -> String {
    let v = &s.saved;
    let spell = v.spell.map_or("none".to_string(), spell_words);
    let weather = v.current.map_or("none".to_string(), |w| weather_words(w, v.current_end_min));
    let stormy = v.stormy_since.map_or("none".to_string(), |t| t.to_string());
    let time = match s.time {
        Time::Even(min) => format!("time = {min}\n"),
        Time::ByPlay(_) => String::new(), // (told by its absence)
    };
    let (base, hours) = s.pace.figures();
    let hours: Vec<String> = hours.iter().map(|ms| ms.to_string()).collect();
    let mix = v.partner.map_or(String::new(), |p| format!("mix = {}\n", partner_words(p)));
    let plan = v.planned.iter().map(|p| {
        let mix = p.partner.map_or(String::new(), |x| format!(" {}", partner_words(x)));
        format!("next = {} {} {}{mix}\n", spell_words(p.spell), weather_words(p.weather, p.end_min), p.fade_ms)
    });
    format!(
        "; VarIable Weather Everywhere: where the weather is, so it carries on after a restart.\n\
         ; Written by the mod; delete this file to start the weather afresh.\n\
         ; The weather's own clock, and the game's then (in-game minutes).\n\
         clock = {}\n{time}spell = {spell}\nweather = {weather}\n{mix}stormy_since = {stormy}\nrng = {}\n\
         ; How long an in-game minute lasts (ms): on the whole, then as timed by hour of day (0 where not).\n\
         minute_lasts = {base} {}\n\
         ; The settings last played with, and the weather planned after that (other settings leave it as it is).\n\
         settings = {}\n{}",
        s.weather_ms,
        v.rng,
        hours.join(" "),
        v.settings,
        plan.collect::<String>()
    )
}

/// The speed of the game's clock in a state file: on the whole, and by the hour (0 where not timed).
/// One that doesn't read is timed afresh.
fn speeds(words: &[&str]) -> Option<(u32, [u32; 24])> {
    let ms: Vec<u32> = words.iter().map(|w| w.parse().ok()).collect::<Option<_>>()?;
    let (&rest, hours) = ms.split_first()?;
    Some((rest, hours.try_into().ok()?))
}

/// A weather of the plan, coming at `start_min`.
fn planned(words: &[&str], start_min: i64) -> Option<Planned> {
    let &[kind, start, end, weather, end_min, fade_ms, ref mix @ ..] = words else { return None };
    Some(Planned {
        spell: spell(kind, start, end)?,
        weather: Weather::parse(weather)?,
        partner: if mix.is_empty() { None } else { Some(partner(mix)?) },
        start_min,
        end_min: end_min.parse().ok()?,
        fade_ms: fade_ms.parse().ok()?,
    })
}

/// Reads a state file; `None` if it isn't one (then the weather starts afresh).
pub fn parse(text: &str) -> Option<State> {
    let mut clock = None;
    let mut now = None;
    let mut weather = None;
    let mut mix = None;
    let mut stormy = None;
    let mut rng = None;
    let mut time = None;
    let (mut timed, mut timed_before) = (None, None);
    let mut settings = String::new();
    let mut plan: Vec<Planned> = Vec::new();
    let mut plan_reads = true;
    for line in text.lines() {
        let line = line.trim();
        if line.is_empty() || line.starts_with(';') {
            continue;
        }
        let (k, v) = line.split_once('=')?;
        let words: Vec<&str> = v.split_whitespace().collect();
        match k.trim() {
            "clock" => clock = Some(v.trim().parse::<u64>().ok()?),
            "spell" => {
                now = Some(match words.as_slice() {
                    ["none"] => None,
                    [kind, start, end] => Some(spell(kind, start, end)?),
                    _ => return None,
                })
            }
            "weather" => {
                weather = Some(match words.as_slice() {
                    ["none"] => (None, 0),
                    [name, end] => (Some(Weather::parse(name)?), end.parse::<i64>().ok()?),
                    _ => return None,
                })
            }
            // (One that doesn't read: the weather alone.)
            "mix" => mix = partner(&words),
            "stormy_since" => stormy = Some(if v.trim() == "none" { None } else { Some(v.trim().parse::<i64>().ok()?) }),
            "rng" => rng = Some(v.trim().parse::<u64>().ok()?),
            "time" => time = Some(v.trim().parse::<i64>().ok()?),
            "minute_lasts" => timed = speeds(&words),
            // (Before that line there was this one. Its first figure is what those versions took for hours
            // not timed: any speed the clock once had, and last what the game told, half of the real one.)
            "game_minute" => timed_before = speeds(&words),
            "settings" => settings = v.trim().into(),
            // One that doesn't read ends the plan: the rest is planned afresh.
            "next" if plan_reads => {
                let start_min = plan.last().map(|p| p.end_min).or(weather.map(|(_, end)| end));
                match start_min.and_then(|start| planned(&words, start)) {
                    Some(p) => plan.push(p),
                    None => plan_reads = false,
                }
            }
            _ => {}
        }
    }
    let (current, current_end_min) = weather?;
    let (time, pace) = match (time, timed) {
        (Some(min), Some((base, hours))) => (Time::Even(min), Pace::known(base, hours)),
        (Some(min), None) => (Time::Even(min), timed_before.map_or(Pace::default(), |(_, hours)| Pace::timed(hours))),
        (None, _) => {
            let (rest, hours) = timed_before.unwrap_or((crate::clock::MINUTE_MS as u32, [0; 24]));
            let pace = Pace::known(rest, hours);
            let (rest, hours) = pace.figures();
            (Time::ByPlay(hours.map(|ms| if ms == 0 { rest } else { ms })), Pace::timed(hours))
        }
    };
    Some(State {
        weather_ms: clock?,
        time,
        saved: Saved { spell: now?, current, partner: mix.filter(|_| current.is_some()), current_end_min, stormy_since: stormy?, rng: rng?, planned: plan, settings },
        pace,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::brain::Kind;

    fn mix() -> Option<Partner> {
        Some(Partner { weather: Weather::parse("Clouds (summer)").unwrap(), percent: 35, swing: 12, seed: u32::MAX })
    }

    /// Two weathers planned after minute 777, the second a mix.
    fn plan() -> Vec<Planned> {
        let spell = Spell { kind: SpellKind::Light, start_min: 900, end_min: 2_000 };
        let old = Spell { kind: SpellKind::StormSystem, start_min: 5, end_min: 900 };
        vec![
            Planned { spell: old, weather: Kind::DarkOvercast.into(), partner: None, start_min: 777, end_min: 900, fade_ms: 45_678 },
            Planned { spell, weather: Kind::Sunny.into(), partner: mix(), start_min: 900, end_min: 1_300, fade_ms: 240_000 },
        ]
    }

    #[test]
    fn a_plan_that_doesnt_read_ends_there() {
        let saved = Saved { planned: plan(), settings: "high 1 few 25 20 300 2700 varied 0".into(), ..saved(Some(Kind::Rain.into())) };
        let text = to_text(&State { weather_ms: 5, time: Time::Even(0), saved, pace: Pace::default() });
        assert_eq!(parse(&text).unwrap().saved.planned, plan());
        for (line, left) in [("Sunny 1300", 1), ("Dark_overcast 900", 0)] {
            for bad in ["Banana 1300", "Sunny", "Sunny x", "Sunny 1300 5"] {
                let s = parse(&text.replace(line, bad)).unwrap().saved;
                assert_eq!((s.planned, s.current), (plan()[..left].to_vec(), Some(Kind::Rain.into())), "{bad}");
            }
        }
    }

    fn saved(current: Option<Weather>) -> Saved {
        Saved { spell: None, current, partner: None, current_end_min: 777, stormy_since: None, rng: 1, planned: Vec::new(), settings: String::new() }
    }

    #[test]
    fn round_trips() {
        for (spell, current, stormy) in [
            (Some(Spell { kind: SpellKind::StormSystem, start_min: 100, end_min: 2_900 }), Some(Kind::TropicalStorm.into()), Some(150)),
            (Some(Spell { kind: SpellKind::Mixed, start_min: 0, end_min: 600 }), Some(Kind::DarkOvercast.into()), None),
            (Some(Spell { kind: SpellKind::Mixed, start_min: 0, end_min: 600 }), Some(Kind::Sunny.into()), None),
            (Some(Spell { kind: SpellKind::Light, start_min: 7, end_min: 640 }), Some(Kind::LightOvercast.into()), None),
            (Some(Spell { kind: SpellKind::Fair, start_min: 5, end_min: 900 }), Some(Kind::HighPressure.into()), None),
            (Some(Spell { kind: SpellKind::LongRainy, start_min: 5, end_min: 9_000 }), Some(Kind::Drizzle.into()), None),
            (Some(Spell { kind: SpellKind::LongGrey, start_min: 5, end_min: 9_000 }), Some(Kind::Misty.into()), None),
            (Some(Spell { kind: SpellKind::LongSunny, start_min: 5, end_min: 9_000 }), Some(Kind::HighPressure.into()), None),
            // As versions that left fair spells to the game wrote it.
            (Some(Spell { kind: SpellKind::Fair, start_min: 5, end_min: 900 }), None, None),
            (None, None, None),
        ] {
            let s = State {
                weather_ms: 123_456_789,
                time: Time::Even(1_003_679_999),
                saved: Saved {
                    spell,
                    stormy_since: stormy,
                    partner: if current.is_some() { mix() } else { None },
                    rng: u64::MAX - 3,
                    planned: if current.is_some() { plan() } else { Vec::new() },
                    settings: "high 1 normal 25 20 300 2700 varied 0".into(),
                    ..saved(current)
                },
                pace: Pace::known(5_000, std::array::from_fn(|h| h as u32 * 300)),
            };
            let mut back = parse(&to_text(&s)).unwrap();
            if current.is_none() {
                back.saved.current_end_min = 777;
            }
            assert_eq!(back, s);
        }
    }

    #[test]
    fn every_weather_is_read_back() {
        for w in Kind::ALL.into_iter().map(Weather::from).chain(Weather::seasonal()) {
            let state = State { weather_ms: 5, time: Time::Even(77), saved: saved(Some(w)), pace: Pace::default() };
            assert_eq!(parse(&to_text(&state)).map(|s| s.saved.current), Some(Some(w)));
        }
    }

    #[test]
    fn a_mix_that_doesnt_read_is_none() {
        let state = State {
            weather_ms: 5,
            time: Time::Even(600),
            saved: Saved { partner: mix(), planned: plan(), ..saved(Some(Kind::Rain.into())) },
            pace: Pace::known(5_000, [0; 24]),
        };
        let text = to_text(&state);
        assert_eq!(parse(&text), Some(state));
        let line = "Clouds_(summer) 35 12 4294967295";
        assert_eq!(text.matches(line).count(), 2);
        for bad in ["Banana 35 12 1", "Clouds 35 12", "Clouds 101 12 1", "Clouds 35 -1 1", "Clouds 35 12 1 1", "Clouds 35 12 x"] {
            let s = parse(&text.replace(line, bad)).unwrap().saved;
            assert_eq!((s.current, s.partner, s.planned), (Some(Kind::Rain.into()), None, plan()[..1].to_vec()), "{bad}");
        }
    }

    /// As version 1.0.0 wrote it: an update carries on with its plan, also with other settings.
    const FROM_1_0_0: &str = "\
; VarIable Weather Everywhere: where the weather is, so it carries on after a restart.
; Written by the mod; delete this file to start the weather afresh.
clock = 71850000
spell = unsettled 504 1606
weather = Rain_(spring) 1306
stormy_since = 0
rng = 5148811058739160819
; How long an in-game minute lasts (ms): where not timed, then as timed by hour of day.
game_minute = 5000 0 0 0 0 0 0 0 0 0 7500 7500 7500 7500 7500 7500 7500 0 0 0 0 0 0 0 0
; The weather planned after that, and the settings it was planned with.
settings = high 1 normal 25 20 300 2700 rare varied 75000 300000 33 0 1
next = unsettled 504 1606 Thunder 1606 334800
next = long_rainy 1606 6555 Shower_(summer) 1780 120914
next = long_rainy 1606 6555 Shower_(spring) 1935 91941 Rain_(summer) 43 35 3909895749
next = long_rainy 1606 6555 Drizzle 2277 126309
";

    #[test]
    fn an_update_keeps_the_plan() {
        use crate::brain::{Engine, Fades, LongSpells, SunnyBreaks, Tuning, Variance};
        let s = parse(FROM_1_0_0).unwrap();
        let clock_min = (s.weather_ms / 60_000) as i64;
        let tuning = Tuning::new(Variance::Low, false, 40, (600, 3_000), false).with_sun(10, SunnyBreaks::Few);
        let mut e = Engine::new(tuning.with_long(LongSpells::Rare).with_fades(Fades::Varied).with_mixes(20), 1, Kind::ALL.to_vec());
        e.seasonal = Weather::seasonal().collect();
        assert!(e.restore(s.saved.clone(), clock_min));
        assert_ne!(e.settings(), s.saved.settings);
        let words = |w: Weather, end_min, p: Option<Partner>| (w.name(), end_min, p.map(|p| p.weather.name()));
        let plan: Vec<_> = e.planned.iter().map(|p| words(p.weather, p.end_min, p.partner)).collect();
        let weather = |w: &str, end_min, with: Option<&str>| (w.to_string(), end_min, with.map(String::from));
        assert_eq!(words(e.current.unwrap(), e.current_end_min, e.partner), weather("Rain (spring)", 1_306, None));
        assert_eq!(
            plan,
            [
                weather("Thunder", 1_606, None),
                weather("Shower (summer)", 1_780, None),
                weather("Shower (spring)", 1_935, Some("Rain (summer)")),
                weather("Drizzle", 2_277, None)
            ]
        );
    }

    #[test]
    fn without_the_speed_of_the_clock_it_is_still_a_state() {
        let old = "clock = 5\nspell = none\nweather = none\nstormy_since = none\nrng = 1\n";
        for more in ["", "game_minute = 5000\n", "game_minute = 5000 1 2\n", "game_minute = fast\n"] {
            let s = parse(&format!("{old}{more}")).unwrap();
            assert_eq!((s.pace, s.time), (Pace::default(), Time::ByPlay([5_000; 24])), "{more}");
            let s = parse(&format!("{old}{more}time = 600\n")).unwrap();
            assert_eq!((s.pace, s.time), (Pace::default(), Time::Even(600)), "{more}");
        }
    }

    #[test]
    fn what_the_game_told_for_its_clock_doesnt_count() {
        // As the build before this wrote it in the game: a base of 2500, and two hours timed at twice that.
        let old = "clock = 5\nspell = none\nweather = none\nstormy_since = none\nrng = 1\ntime = 600\n\
                   game_minute = 2500 0 0 0 0 0 0 0 0 0 4150 5853 0 0 0 0 0 0 0 0 0 0 0 0 0\n";
        let s = parse(old).unwrap();
        let usual = Pace::default().by_hour();
        assert_eq!(s.pace.by_hour(), std::array::from_fn(|h| [4_150, 5_853].get(h.wrapping_sub(9)).copied().unwrap_or(usual[h])));
        // And as written now, what another mod made of the clock does.
        let slow = State { pace: Pace::known(60_000, s.pace.figures().1), ..s };
        assert_eq!(parse(&to_text(&slow)), Some(slow));
    }

    #[test]
    fn anything_else_is_not_a_state() {
        assert_eq!(parse(""), None);
        assert_eq!(parse("clock = 5\nspell = none\nweather = none\nstormy_since = none\n"), None);
        assert_eq!(parse("clock = x\nspell = none\nweather = none\nstormy_since = none\nrng = 1\n"), None);
        assert_eq!(parse("clock = 5\nspell = sunny 1 2\nweather = none\nstormy_since = none\nrng = 1\n"), None);
        assert_eq!(parse("clock = 5\nspell = none\nweather = Banana 3\nstormy_since = none\nrng = 1\n"), None);
        assert!(parse("clock = 5\nspell = none\nweather = none\nstormy_since = none\nrng = 1\n").is_some());
    }
}
