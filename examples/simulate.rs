//! Shows what the weather does over hours of play, without the game.
//!
//! `cargo run --release --example simulate -- [variance] [hours of play] [seed] [fair_share] [light_share] [sunny_breaks] [long_spells] [real minutes an in-game day lasts]`

use std::collections::HashMap;

use VarIableWeather::brain::{Engine, Fades, Holder, Kind, LongSpells, Look, Spell, SpellKind, SunnyBreaks, Tuning, Variance, WEATHER_MINUTES_PER_REAL_MINUTE, hash};

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let variance = args.get(1).and_then(|v| Variance::parse(v)).unwrap_or(Variance::High);
    let play_hours: i64 = args.get(2).and_then(|v| v.parse().ok()).unwrap_or(8);
    let per = WEATHER_MINUTES_PER_REAL_MINUTE as i64;
    let seed: u64 = args.get(3).and_then(|v| v.parse().ok()).unwrap_or(42);
    let fair: u64 = args.get(4).and_then(|v| v.parse().ok()).unwrap_or(25).min(100);
    let light: u64 = args.get(5).and_then(|v| v.parse().ok()).unwrap_or(20).min(100 - fair);
    let sunny = args.get(6).and_then(|v| SunnyBreaks::parse(v)).unwrap_or(SunnyBreaks::Normal);
    let long = args.get(7).and_then(|v| LongSpells::parse(v)).unwrap_or(LongSpells::Rare);
    // The game's clock at its usual speed: 5 real seconds a minute.
    let day_min = per * args.get(8).and_then(|v| v.parse().ok()).filter(|m| (10..=1_440).contains(m)).unwrap_or(120);
    let tuning = Tuning::new(variance, true, fair, (10 * per as u64, 90 * per as u64), false)
        .with_sun(light, sunny)
        .with_long(long)
        .with_fades(Fades::Varied);
    let mut e = Engine::new(tuning, seed, Kind::ALL.to_vec());
    e.day_min = day_min;

    let start = 1_000_000i64;
    let hour_at = |min: i64| (min % day_min * 24 / day_min) as u32;
    let (mut now, mut min) = (0u64, start);
    let mut shown: Option<(String, i64)> = None;
    let mut timeline: Vec<(i64, String, i64)> = Vec::new();
    let mut by: HashMap<String, i64> = HashMap::new();
    let mut fades: Vec<u64> = Vec::new(); // seconds
    let mut by_spell: HashMap<SpellKind, (i64, i64)> = HashMap::new(); // all of it, and the open sky in it
    let mut in_spell: HashMap<(SpellKind, &str), i64> = HashMap::new();
    let mut spells: Vec<Spell> = Vec::new();
    while min < start + play_hours * 60 * per {
        let holder = if e.held.is_some() { Holder::Us } else { Holder::Nobody };
        let l = Look {
            now_ms: now,
            clock_min: min,
            busy: false,
            quiet: false,
            from: hash::SUNNY,
            to: hash::SUNNY,
            blend: 0.0,
            holder,
            hour: hour_at(min),
        };
        e.tick(&l);
        e.plan(&l, day_min, |m| hour_at(min + m));
        if let Some(b) = e.blend {
            fades.push(b.len_ms / 1_000);
            now += b.len_ms;
            e.tick(&Look { now_ms: now, ..l });
        }
        let spell = e.spell.unwrap();
        match spells.last_mut() {
            Some(s) if (s.kind, s.start_min) == (spell.kind, spell.start_min) => *s = spell,
            _ => spells.push(spell),
        }
        let label = format!("{} [{}]", e.current.map_or("-", |c| c.kind.name()), spell.kind.name());
        let of_spell = by_spell.entry(spell.kind).or_insert((0, 0));
        of_spell.0 += 5;
        if e.current.is_some_and(|c| c.kind.is_fair()) {
            of_spell.1 += 5;
        }
        let shown_now = e.current.map_or("-", |c| c.kind.name());
        *by.entry(shown_now.to_string()).or_insert(0) += 5;
        *in_spell.entry((spell.kind, shown_now)).or_insert(0) += 5;
        match &mut shown {
            Some((s, m)) if *s == label => *m += 5,
            _ => {
                if let Some((s, m)) = shown.take() {
                    timeline.push((min - m - start, s, m));
                }
                shown = Some((label, 5));
            }
        }
        min += 5;
        now += 1_000;
    }
    if let Some((s, m)) = shown {
        timeline.push((min - m - start, s, m));
    }

    println!(
        "variance {}, fair_share {fair}, light_share {light}, sunny_breaks {}, long_spells {}, {play_hours} hours of play, an in-game day of {} minutes, seed {seed}\n",
        variance.name(),
        sunny.name(),
        long.name(),
        day_min / per
    );
    if play_hours <= 24 {
        for (at, what, m) in &timeline {
            let r = at / per;
            println!("{:>2}h{:02}  {:>5.1} min  {what}", r / 60, r % 60, *m as f64 / per as f64);
        }
        println!();
    }
    let total: i64 = by.values().sum();
    let wet: i64 = by.iter().filter(|(k, _)| Kind::parse(k).is_some_and(|k| k.is_wet())).map(|(_, m)| m).sum();
    let mut rows: Vec<_> = by.into_iter().collect();
    rows.sort_by(|a, b| b.1.cmp(&a.1));
    println!("share of the time:");
    for (k, m) in rows {
        println!("  {:<21} {:>5.1}%", k, m as f64 * 100.0 / total as f64);
    }
    println!("spells:");
    let long_kinds = [SpellKind::LongRainy, SpellKind::LongGrey, SpellKind::LongSunny];
    for kind in [SpellKind::Fair, SpellKind::Light, SpellKind::Mixed, SpellKind::StormSystem].into_iter().chain(long_kinds) {
        let (all, sun) = by_spell.get(&kind).copied().unwrap_or((0, 0));
        if all == 0 {
            continue;
        }
        println!("  {:<21} {:>5.1}%, {:.0}% of it under an open sky:", kind.name(), all as f64 * 100.0 / total as f64, sun as f64 * 100.0 / all as f64);
        let mut rows: Vec<_> = in_spell.iter().filter(|((k, _), _)| *k == kind).map(|((_, w), m)| (*w, *m)).collect();
        rows.sort_by(|a, b| b.1.cmp(&a.1));
        for (w, m) in rows {
            println!("    {w:<21} {:>5.1}%", m as f64 * 100.0 / all as f64);
        }
    }
    let in_days = |min: i64| min as f64 / day_min as f64;
    for kind in long_kinds {
        let mut lens: Vec<f64> = spells.iter().filter(|s| s.kind == kind).map(|s| in_days(s.end_min - s.start_min)).collect();
        lens.sort_by(f64::total_cmp);
        if let (Some(least), Some(most)) = (lens.first(), lens.last()) {
            println!(
                "{} spells: {} of {}, one in {:.0} in-game days; {least:.2} to {most:.2} days, half of them under {:.2}, {:.0}% over one",
                kind.name(),
                lens.len(),
                spells.len(),
                in_days(min - start) / lens.len() as f64,
                lens[lens.len() / 2],
                lens.iter().filter(|&&d| d > 1.0).count() as f64 * 100.0 / lens.len() as f64
            );
        }
    }
    let long_ones: Vec<&Spell> = spells.iter().filter(|s| s.kind.is_long()).collect();
    if long_ones.len() > 1 {
        let mut gaps: Vec<f64> = long_ones.windows(2).map(|w| in_days(w[1].start_min - w[0].end_min)).collect();
        gaps.sort_by(f64::total_cmp);
        println!(
            "between two long spells: {:.1} in-game days on average, {:.1} to {:.1}",
            gaps.iter().sum::<f64>() / gaps.len() as f64,
            gaps[0],
            gaps[gaps.len() - 1]
        );
    }
    let share = |lo: u64, hi: u64| fades.iter().filter(|s| (lo..hi).contains(*s)).count() as f64 * 100.0 / fades.len().max(1) as f64;
    println!(
        "fades: {:.0}% under a minute, {:.0}% 1 to 2 minutes, {:.0}% longer; {} s on average, {} to {} s",
        share(0, 60),
        share(60, 120),
        share(120, u64::MAX),
        fades.iter().sum::<u64>() / fades.len().max(1) as u64,
        fades.iter().min().unwrap_or(&0),
        fades.iter().max().unwrap_or(&0)
    );
    println!("raining (drizzle to hurricane): {:.1}%", wet as f64 * 100.0 / total as f64);
}
