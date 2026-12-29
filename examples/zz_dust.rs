//! Sandstorms as they come: when, how long, out of what and into what. A throwaway of the review.
use WeatherEvolved::brain::*;
use WeatherEvolved::season::{First, Season};
const DAY: i64 = 3_600;
const EVERY: i64 = 30;
#[derive(Default)]
struct T { n: [u32; 4], hurricanes: [u32; 4], hours: [u32; 24], ends: [u32; 24], long: Vec<f64>, full: Vec<f64>, wet_before: u32, wet_after: u32, mixed: u32, again: u32, last: Vec<f64>, before: std::collections::BTreeMap<String, u32>, after: std::collections::BTreeMap<String, u32>, cut: u32, fade: Vec<f64>, share: Vec<f64>, looks: u64, open: u64 }
fn wet(w: Weather, p: &Option<Partner>) -> bool { w.kind.is_wet() || p.is_some_and(|p| p.weather.kind.is_wet()) }
fn run(tuning: Tuning, seed: u64, years: i64) -> T {
    let mut e = Engine::new(tuning, seed, Kind::ALL.to_vec());
    e.seasonal = Weather::versions().collect();
    e.in_game = Kind::ALL.into_iter().map(Weather::from).chain(Weather::versions()).collect();
    let mut t = T::default();
    let mut sky = (hash::SUNNY, hash::SUNNY, 0.0);
    let (mut was, mut since, mut end) = (None::<(Weather, Option<Partner>, i64)>, 0i64, 0i64);
    let mut last_dust = i64::MIN / 2;
    let mut next = None::<(i64, u64, i64)>;
    for i in 0..years * 56 * DAY / EVERY {
        let clock_min = 1_000 * DAY + i * EVERY;
        let holder = if e.held.is_some() { Holder::Us } else { Holder::Nobody };
        let now_ms = (i * EVERY) as u64 * 2_000;
        let (from, to, blend) = sky;
        let l = Look { now_ms, clock_min, busy: false, quiet: false, from, to, blend, holder, hour: e.hours.hour(clock_min) };
        e.tick(&l); e.plan_days(&l);
        sky = e.sky(now_ms).unwrap_or(sky);
        if e.current.is_some_and(|w| !w.is_sandstorm()) { if let Some(p) = e.planned.front().filter(|p| p.weather.is_sandstorm()) { next = Some((p.start_min, p.fade_ms, p.end_min)); } }
        let Some(w) = e.current else { continue };
        let now = (w, e.partner, e.current_end_min);
        if was.is_none_or(|x| (x.0, x.1.map(|p| p.weather), x.2) != (now.0, now.1.map(|p| p.weather), now.2)) {
            let s = e.seasons_by_the_clock().map_or(0, |c| c.at(e.hours.game_min(clock_min), 1_440).season() as usize);
            if w.kind == Kind::Hurricane && was.is_none_or(|x| x.0.kind != Kind::Hurricane) { t.hurricanes[s] += 1; }
            if let Some(x) = was {
                if x.0.is_sandstorm() {
                    t.long.push(e.hours.play_min(since, clock_min) as f64 / 30.0);
                    t.ends[e.hours.hour(clock_min) as usize] += 1;
                    t.wet_after += wet(w, &e.partner) as u32;
                    t.cut += (clock_min + 200 < end) as u32;
                    *t.after.entry(format!("{:?}{}", w.kind, if e.partner.is_some() { "+" } else { "" })).or_default() += 1;
                }
                if w.is_sandstorm() {
                    if let Some((a, f, b)) = next.take() { t.fade.push(f as f64 / 60_000.0); t.share.push(f as f64 / 60_000.0 / (e.hours.play_min(a, b) as f64 / 30.0)); }
                    t.wet_before += wet(x.0, &x.1) as u32;
                    *t.before.entry(format!("{:?}{}", x.0.kind, if x.1.is_some() { "+" } else { "" })).or_default() += 1;
                    t.n[s] += 1;
                    t.hours[e.hours.hour(clock_min) as usize] += 1;
                    t.mixed += e.partner.is_some() as u32;
                    t.again += (clock_min - last_dust < DAY) as u32;
                    if last_dust > 0 { t.last.push((clock_min - last_dust) as f64 / DAY as f64 * 2.0); }
                    last_dust = clock_min;
                }
            }
            (since, end) = (clock_min, e.current_end_min);
        }
        if w.is_sandstorm() { t.looks += 1; let sh = if sky.0 == sky.1 && sky.0 == hash::SANDSTORM { 1.0 } else if sky.1 == hash::SANDSTORM { sky.2 } else if sky.0 == hash::SANDSTORM { 1.0 - sky.2 } else { 0.0 }; t.open += (sh >= 0.75) as u64; }
        was = Some(now);
    }
    t
}
fn main() {
    let years: i64 = std::env::args().nth(1).and_then(|y| y.parse().ok()).unwrap_or(400);
    let tuning = Tuning::new(Variance::High, true, 25, (600, 5_400), false).with_sun(20, SunnyBreaks::Normal).with_long(LongSpells::Rare).with_mixes(33).with_fades(Fades::Varied).with_seasons(14, First::Of(Season::Winter));
    let all: Vec<T> = (0..3).map(|s| std::thread::spawn(move || run(tuning, 77 + s, years))).collect::<Vec<_>>().into_iter().map(|h| h.join().unwrap()).collect();
    let h = years as f64 * 3.0 * 112.0;
    let sum = |f: fn(&T) -> u32| all.iter().map(f).sum::<u32>();
    let n = sum(|t| t.n.iter().sum()); let hu = sum(|t| t.hurricanes.iter().sum());
    println!("{h} h of play: {n} sandstorms, one in {:.1} h; {hu} hurricanes, one in {:.1} h", h / n as f64, h / hu as f64);
    for s in 0..4 { println!("{}: {} ({:.0}%), one in {:.0} h of it", Season::ALL[s].name(), all.iter().map(|t| t.n[s]).sum::<u32>(), 100.0 * all.iter().map(|t| t.n[s]).sum::<u32>() as f64 / n as f64, h / 4.0 / all.iter().map(|t| t.n[s]).sum::<u32>().max(1) as f64); }
    println!("begin by the hour {:?}\nend by the hour {:?}", (0..24).map(|x| all.iter().map(|t| t.hours[x]).sum::<u32>()).collect::<Vec<_>>(), (0..24).map(|x| all.iter().map(|t| t.ends[x]).sum::<u32>()).collect::<Vec<_>>());
    let mut long: Vec<f64> = all.iter().flat_map(|t| t.long.clone()).collect(); long.sort_by(f64::total_cmp);
    let q = |v: &Vec<f64>, p: f64| v[((v.len() - 1) as f64 * p) as usize];
    println!("minutes of play: {:.1} least, {:.1} 5%, {:.1} middle, {:.1} 95%, {:.1} most", q(&long, 0.0), q(&long, 0.05), q(&long, 0.5), q(&long, 0.95), q(&long, 1.0));
    println!("wet before {}, wet after {}, mixed {}, again within a day {}, cut {}; shown fully {:.0}% of the time", sum(|t| t.wet_before), sum(|t| t.wet_after), sum(|t| t.mixed), sum(|t| t.again), sum(|t| t.cut), 100.0 * all.iter().map(|t| t.open).sum::<u64>() as f64 / all.iter().map(|t| t.looks).sum::<u64>() as f64);
    let maps = |f: fn(&T) -> &std::collections::BTreeMap<String, u32>| { let mut m = std::collections::BTreeMap::new(); for t in &all { for (k, v) in f(t) { *m.entry(k.clone()).or_insert(0) += v; } } m };
    println!("before {:?}\nafter {:?}", maps(|t| &t.before), maps(|t| &t.after));
    let mut fades: Vec<f64> = all.iter().flat_map(|t| t.fade.clone()).collect(); fades.sort_by(f64::total_cmp);
    let mut shares: Vec<f64> = all.iter().flat_map(|t| t.share.clone()).collect(); shares.sort_by(f64::total_cmp);
    println!("the change into it takes {:.1} least, {:.1} middle, {:.1} 90%, {:.1} most minutes; of its time {:.0}% middle, {:.0}% 90%, {:.0}% most", q(&fades, 0.0), q(&fades, 0.5), q(&fades, 0.9), q(&fades, 1.0), 100.0 * q(&shares, 0.5), 100.0 * q(&shares, 0.9), 100.0 * q(&shares, 1.0));
    let mut gaps: Vec<f64> = all.iter().flat_map(|t| t.last.clone()).collect(); gaps.sort_by(f64::total_cmp);
    println!("hours of play from one to the next: {:.1} least, {:.1} middle, {:.1} most", q(&gaps, 0.0), q(&gaps, 0.5), q(&gaps, 1.0));
}
