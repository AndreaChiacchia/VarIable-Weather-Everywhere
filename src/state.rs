//! `VarIableWeather.state`, beside the DLL: where the weather is (the weather clock, the spell and
//! the weather in it) and the plan for what comes, so it carries on after the game is restarted.
//! Deleting it starts afresh.

use crate::brain::{Partner, Planned, Saved, Spell, SpellKind, Unrest, Weather};
use crate::phone::Pace;
use crate::season::{self, Cycle, First};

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
    let sure = v.sure_min.map_or(String::new(), |min| format!("sure = {min}\n"));
    let unrest = v.unrest.map_or(String::new(), |u| format!("unrest = {} {} {}\n", u.now, u.to, u.days));
    let season = v.cycle.map_or(String::new(), |c| format!("season = {} {} {} {}\n", c.number, c.start, c.days, c.first.name()));
    let hours: Vec<String> = s.pace.figures().iter().map(|ms| ms.to_string()).collect();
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
         ; How long an in-game minute lasts (ms), as timed by hour of day (0 where it wasn't yet).\n\
         timed = {}\n\
         ; The settings last played with, and the weather planned after that. Up to `sure` it stays as it is.\n\
         settings = {}\n{sure}{unrest}{season}{}",
        s.weather_ms,
        v.rng,
        hours.join(" "),
        v.settings,
        plan.collect::<String>()
    )
}

/// The speed of the game's clock by the hour in a state file (0 where not timed). One that doesn't read is
/// timed afresh.
fn speeds(words: &[&str]) -> Option<[u32; 24]> {
    let ms: Vec<u32> = words.iter().map(|w| w.parse().ok()).collect::<Option<_>>()?;
    ms.try_into().ok()
}

/// As versions before had it: with one for the hours not timed first.
fn speeds_and_rest(words: &[&str]) -> Option<(u32, [u32; 24])> {
    let (rest, hours) = words.split_first()?;
    Some((rest.parse().ok()?, speeds(hours)?))
}

/// Two builds between 1.0.0 and 1.1.0 took a mission's slow clock for another mod's: they made
/// `rest`, which was `usual` else, many times as long, and squeezed the plan together as much.
fn squeezed(rest: u32, usual: u32) -> bool {
    rest > usual * 4 || rest * 4 < usual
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

/// The seasons, as "1234 86400 14 chapter": the number of one, when it began, how many days each has, and the
/// setting they began with. Ones that don't read begin afresh.
fn seasons(words: &[&str]) -> Option<Cycle> {
    let &[number, start, days, first] = words else { return None };
    // (Within what the clock can be, so that no reckoning with them goes over.)
    let whole = |w: &str| w.parse::<i64>().ok().filter(|n| n.unsigned_abs() < 1 << 40);
    let days = days.parse().ok().filter(|days| season::DAYS.contains(days))?;
    Some(Cycle { number: whole(number)?, start: whole(start)?, days, first: First::parse(first)? })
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
    let (mut sure_min, mut unrest, mut cycle) = (None, None, None);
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
            "timed" => timed = speeds(&words),
            // (As it was up to 1.0.0, and in the two builds after it that had `time` already.)
            "game_minute" => timed_before = speeds_and_rest(&words).map(|s| (s, 2_500)),
            "minute_lasts" => timed_before = speeds_and_rest(&words).map(|s| (s, 5_000)),
            "settings" => settings = v.trim().into(),
            "sure" => sure_min = v.trim().parse::<i64>().ok(),
            // (One that doesn't read is drawn afresh.)
            "unrest" => {
                let of: Option<Vec<u64>> = words.iter().map(|w| w.parse().ok()).collect();
                unrest = of.and_then(|of| if let [now, to, days] = of[..] { Unrest::read(now, to, days) } else { None });
            }
            "season" => cycle = seasons(&words),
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
        (Some(min), Some(hours)) => (Time::Even(min), Pace::known(hours)),
        (Some(min), None) => {
            let mut hours = [0; 24];
            if let Some(((rest, timed), usual)) = timed_before {
                // (Their second build could read the first one's file, with hours at a mission's speed in it, and
                // write the plan again beside a figure that is right.)
                let odd = timed.iter().zip(Pace::default().by_hour()).any(|(&ms, usual)| ms != 0 && squeezed(ms, usual));
                if rest == usual && !odd {
                    hours = timed;
                } else if squeezed(rest, usual) || odd {
                    plan.clear();
                }
            }
            (Time::Even(min), Pace::known(hours))
        }
        (None, _) => {
            let ((rest, hours), _) = timed_before.unwrap_or(((crate::clock::MINUTE_MS as u32, [0; 24]), 0));
            let took = hours.map(|ms| if ms == 0 { rest } else { ms });
            (Time::ByPlay(Pace::known(took).figures()), Pace::known(hours))
        }
    };
    Some(State {
        weather_ms: clock?,
        time,
        saved: Saved { spell: now?, current, partner: mix.filter(|_| current.is_some()), current_end_min, stormy_since: stormy?, rng: rng?, planned: plan, sure_min, unrest, cycle, settings },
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
        Saved { spell: None, current, partner: None, current_end_min: 777, stormy_since: None, rng: 1, planned: Vec::new(), sure_min: None, unrest: None, cycle: None, settings: String::new() }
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
                    sure_min: stormy.map(|min| min + 9_000),
                    unrest: stormy.and_then(|_| Unrest::read(1_000, 0, 11)),
                    cycle: stormy.map(|_| Cycle { start: -3_600, number: 4_002, days: 14, first: First::Of(season::Season::Autumn) }),
                    settings: "high 1 normal 25 20 300 2700 varied 0".into(),
                    ..saved(current)
                },
                pace: Pace::known(std::array::from_fn(|h| h as u32 * 300)),
            };
            let mut back = parse(&to_text(&s)).unwrap();
            if current.is_none() {
                back.saved.current_end_min = 777;
            }
            assert_eq!(back, s);
        }
    }

    #[test]
    fn an_unrest_that_cant_be_is_drawn_afresh() {
        let saved = Saved { unrest: Unrest::read(250, 900, 3), ..saved(Some(Kind::Rain.into())) };
        let text = to_text(&State { weather_ms: 5, time: Time::Even(0), saved: saved.clone(), pace: Pace::default() });
        let of = |line: &str| parse(&text.replace("unrest = 250 900 3", line)).unwrap().saved;
        assert_eq!(of("unrest = 250 900 3"), saved);
        for bad in ["", "unrest =", "unrest = 250 900", "unrest = 250 900 3 1", "unrest = 1001 900 3", "unrest = 1 -9 3", "unrest = 1 9 12", "unrest = a b c"] {
            assert_eq!(of(bad), Saved { unrest: None, ..saved.clone() }, "{bad}");
        }
    }

    #[test]
    fn every_weather_is_read_back() {
        for w in Kind::ALL.into_iter().map(Weather::from).chain(Weather::versions()) {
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
            pace: Pace::default(),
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
        e.seasonal = Weather::versions().collect();
        e.in_game.extend(&e.seasonal);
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

    /// As a build between 1.0.0 and 1.1.0 wrote it in the game, before a mission and after it.
    /// (The first weathers of about ten and fifty.)
    const BEFORE_A_MISSION: &str = "\
clock = 122751540
time = 1062146704
spell = unsettled -2101 2243
weather = Light_overcast 608
stormy_since = none
rng = 943909218577972619
game_minute = 2500 0 0 0 0 0 0 0 0 6309 3594 5853 0 0 0 0 0 0 0 0 0 8999 0 0 0
settings = medium 300 840 1 normal 30 25 600 5400 rare varied 150000 600000 33 0 1
next = unsettled -2101 2243 Sunny_(summer) 1135 349806 Heat_haze_(autumn) 38 14 1671054907
next = unsettled -2101 2243 Clouds_(spring) 2243 403145 Overcast_(summer) 21 24 1318209794
next = fair 2243 7636 Clear_(spring) 4801 340325 Scattered_clouds_(spring) 12 6 2473706021
next = fair 2243 7636 Clouds 5335 397228 Sunny 36 42 1993702708
";
    const AFTER_IT: &str = "\
clock = 123201540
time = 1062146707
spell = fair 2048 2470
weather = Clear_(spring) 2165
mix = Scattered_clouds_(spring) 12 6 2473706021
stormy_since = none
rng = 8788785976488448014
game_minute = 50527 0 0 0 0 0 0 0 0 120000 72638 118295 0 0 0 0 0 0 0 0 0 120000 0 0 0
settings = medium 300 840 1 normal 30 25 600 5400 rare varied 150000 600000 33 0 1
next = fair 2048 2470 Clouds 2206 19864 Sunny 36 42 1993702708
next = fair 2048 2470 Clear_(summer) 2470 91538
next = unsettled 2470 2862 Overcast_(autumn) 2583 85766
next = unsettled 2470 2862 Shower_(spring) 2669 52062 Dark_overcast 46 7 1284039613
";

    #[test]
    fn a_plan_squeezed_by_a_mission_is_drawn_anew_and_any_other_kept() {
        // (The base is what the game told for its clock, which was never right. The hours are timed.)
        let s = parse(BEFORE_A_MISSION).unwrap();
        let usual = Pace::default().by_hour();
        let timed = |h| [(8, 6_309), (9, 3_594), (10, 5_853), (20, 8_999)].into_iter().find(|t| t.0 == h).map_or(usual[h], |t| t.1);
        assert_eq!((s.pace.by_hour(), s.saved.planned.len(), s.time), (std::array::from_fn(timed), 4, Time::Even(1_062_146_704)));
        assert_eq!(parse(&to_text(&s)), Some(s));

        let s = parse(AFTER_IT).unwrap();
        assert_eq!((s.pace, s.saved.planned.len(), s.time), (Pace::default(), 0, Time::Even(1_062_146_707)));
        // The weather there is stays until its time is up.
        assert_eq!(s.saved.current.map(Weather::name).as_deref(), Some("Clear (spring)"));
        assert_eq!((s.saved.current_end_min, s.weather_ms / 60_000), (2_165, 2_053));
        let mut e = crate::brain::Engine::new(crate::brain::Tuning::new(crate::brain::Variance::Medium, true, 30, (1_200, 10_800), false), 1, Kind::ALL.to_vec());
        e.seasonal = Weather::versions().collect();
        assert!(e.restore(s.saved.clone(), 2_053));
        // Written by this one, it is the same again, and its plan stays from then on.
        assert_eq!(parse(&to_text(&s)), Some(s));

        // The build after that had another line for it, with the same mistake.
        // (Afterwards it can take the clock for back to normal, give or take: the plan is as long again as it
        // was then, so it stays, but the hours timed are wrong.)
        let s = parse(&AFTER_IT.replace("50527 0 0 0 0 0 0 0 0 120000 72638 118295", "3332 0 0 0 0 0 0 0 0 7913 4790 7800").replace("0 120000 0 0 0", "0 11994 0 0 0")).unwrap();
        assert_eq!((s.saved.planned.len(), s.pace), (4, Pace::default()));
        // Or the plan is still the short one, and its hours tell.
        for rest in [5_000, 4_400, 50_527, 900] {
            let old = AFTER_IT.replace("game_minute = 50527", &format!("minute_lasts = {rest}"));
            let s = parse(&old).unwrap();
            assert_eq!((s.saved.planned.len(), s.pace), (0, Pace::default()), "{rest}");
        }
        for (rest, planned) in [(5_000, 4), (4_400, 4), (50_527, 0), (900, 0)] {
            let s = parse(&BEFORE_A_MISSION.replace("game_minute = 2500", &format!("minute_lasts = {rest}"))).unwrap();
            assert_eq!((s.saved.planned.len(), s.pace == Pace::default()), (planned, rest != 5_000), "{rest}");
        }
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
