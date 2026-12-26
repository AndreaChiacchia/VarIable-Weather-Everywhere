//! How likely it is to rain, or to storm, on a day of the draft ([`Engine::plan_days`]). The draft may
//! still change at the midnights to come, so what it has for a day isn't what comes for certain. How it may
//! come out is tried here many times over, by the very rules the engine goes by, and counted: of the days
//! that are told to have rain with 60%, it rains on 6 in 10.

use super::report::{DAY, Sort, UP};
use crate::brain::{DRAFT_DAYS, Engine, Kind, Look, Rng};

const DAYS: usize = DRAFT_DAYS as usize;
/// How often it is tried: enough to tell the tens of a percentage. Once a tick, so that none is held up.
const TRIES: u32 = 240;
/// What the weather is, is looked at so often (in-game minutes).
const EVERY: i64 = 30;

/// Of a day, while most people are up ([`UP`]): in what part of the ways it may come out (0 to 1).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Chances {
    /// It rains for a while.
    pub rain: f32,
    pub storm: f32,
    pub hurricane: f32,
    /// There is most of the same sort of weather as in the draft.
    pub same: f32,
}

/// A day as it may come out.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Outcome {
    pub rain: bool,
    pub storm: bool,
    pub hurricane: bool,
    pub most: Option<Sort>,
}

/// The chances of the days of the draft, worked out bit by bit.
#[derive(Debug, Default)]
pub struct Outlook {
    /// For the draft with this number ([`Engine::drafts`]), sure up to then.
    of: Option<(u32, i64)>,
    draft: [Outcome; DAYS],
    tried: u32,
    counts: [[u32; 4]; DAYS],
}

/// The days of the draft as the plan has them.
fn days(w: &Engine) -> [Outcome; DAYS] {
    let (hours, minute_ms) = (w.hours, w.tuning.minute_ms());
    let sure = w.sure_to().unwrap_or_default();
    // From halfway through the change to it, a weather is the one there is.
    let mut plan = w.planned.iter().map(|p| (p.start_min + (p.fade_ms / minute_ms / 2) as i64, p.weather.kind, p.partner)).peekable();
    let mut now = w.current.map(|k| (k.kind, w.partner));
    std::array::from_fn(|n| {
        let mut day = Outcome::default();
        let times = (0..(UP.1 - UP.0) / EVERY).map(|i| hours.min_of(sure + n as i64 * DAY + UP.0 + i * EVERY));
        let kinds = times.filter_map(|min| {
            while let Some((_, k, partner)) = plan.next_if(|p| p.0 <= min) {
                now = Some((k, partner));
            }
            let (main, partner) = now?;
            let k = partner.filter(|p| p.share_at(min) > 0.5).map_or(main, |p| p.weather.kind);
            day.rain |= k.is_wet();
            day.storm |= k.is_stormy();
            day.hurricane |= k == Kind::Hurricane;
            Some((k, EVERY))
        });
        let most = Sort::most(kinds).map(|(sort, _)| sort);
        Outcome { most, ..day }
    })
}

impl Outlook {
    /// Works on it for a tick: anew once the draft is another. `true`: done just now.
    pub fn work(&mut self, w: &Engine, l: &Look) -> bool {
        let Some(sure) = w.sure_min.filter(|_| w.spell.is_some() && w.forced.is_none()) else {
            self.of = None;
            return false;
        };
        if self.of != Some((w.drafts, sure)) {
            *self = Outlook { of: Some((w.drafts, sure)), draft: days(w), ..Outlook::default() };
        }
        if self.tried == TRIES {
            return false;
        }
        // (The same ones for the same draft: a restart doesn't change what is told.)
        let seed = Rng::new((sure as u64) << 16 | self.tried as u64).next_u64();
        for ((day, draft), counts) in days(&w.future(l, seed)).iter().zip(&self.draft).zip(&mut self.counts) {
            let is = [day.rain, day.storm, day.hurricane, day.most == draft.most];
            counts.iter_mut().zip(is).for_each(|(count, is)| *count += is as u32);
        }
        self.tried += 1;
        self.tried == TRIES
    }

    /// The chances of the days from `sure_min` on. `None` until they are worked out.
    pub fn chances(&self) -> Option<[Chances; DAYS]> {
        self.of.filter(|_| self.tried >= TRIES)?;
        // (No day is told to be surer than the one before it: a common sort of weather may come again by chance.)
        let mut surest = 1.0f32;
        Some(self.counts.map(|c| {
            let [rain, storm, hurricane, same] = c.map(|n| n as f32 / TRIES as f32);
            surest = surest.min(same);
            Chances { rain, storm, hurricane, same: surest }
        }))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::brain::{Fades, Holder, LongSpells, SunnyBreaks, Tuning, Variance, hash};

    /// A day of the game's on the weather clock, and the first one here.
    const DAY_MIN: i64 = 3_600;
    const FIRST: i64 = 1_000;

    fn engine(seed: u64) -> Engine {
        let tuning = Tuning::new(Variance::High, true, 25, (600, 5_400), false);
        let tuning = tuning.with_sun(20, SunnyBreaks::Normal).with_long(LongSpells::Rare).with_mixes(33).with_fades(Fades::Varied);
        Engine::new(tuning, seed, Kind::ALL.to_vec())
    }

    /// Plays day after day, with a look every half an hour of the game's. `each` sees each day at its start,
    /// planned and as it is: the engine, a look, the number of the day.
    fn play(e: &mut Engine, days: i64, mut each: impl FnMut(&Engine, &Look, i64)) {
        let mut sky = (hash::SUNNY, hash::SUNNY, 0.0);
        for i in 0..days * DAY / EVERY {
            let clock_min = FIRST * DAY_MIN + i * DAY_MIN * EVERY / DAY;
            let holder = if e.held.is_some() { Holder::Us } else { Holder::Nobody };
            let (from, to, blend) = sky;
            let hour = e.hours.hour(clock_min);
            let l = Look { now_ms: i as u64 * 150_000, clock_min, busy: false, quiet: false, from, to, blend, holder, hour };
            e.tick(&l);
            e.plan_days(&l);
            sky = e.sky(l.now_ms).unwrap_or(sky);
            if i % (DAY / EVERY) == 0 {
                each(e, &l, FIRST + i * EVERY / DAY);
            }
        }
    }

    #[test]
    fn it_rains_as_often_as_told() {
        // What was told of each day, and what it came out as once it was sure (that doesn't change any more).
        let mut told: Vec<(i64, [f32; 2])> = Vec::new();
        let mut came: Vec<(i64, Outcome)> = Vec::new();
        let mut hits: Vec<(f32, bool)> = Vec::new();
        for seed in 0..3 {
            (told.clear(), came.clear());
            let mut outlook = Outlook::default();
            play(&mut engine(seed), 90, |e, l, day| {
                // The day that has become sure, with its plan as if it were still to be drawn.
                let mut sure = e.clone();
                sure.sure_min = e.sure_min.map(|min| min - DAY_MIN);
                came.push((day + 1, days(&sure)[0]));
                // (Fewer tries than in the game, for the time it takes: the mean stays what it is.)
                let tries = 40;
                (0..tries).for_each(|_| _ = outlook.work(e, l));
                assert_eq!(outlook.tried, tries);
                for (i, [rain, storm, ..]) in outlook.counts.into_iter().enumerate() {
                    told.push((day + 2 + i as i64, [rain, storm].map(|n| n as f32 / tries as f32)));
                }
            });
            for (day, [rain, storm]) in &told {
                if let Some((_, is)) = came.iter().find(|c| c.0 == *day) {
                    hits.extend([(*rain, is.rain), (*storm, is.storm)]);
                }
            }
        }
        // Of those told with about as high a chance, as many had it. (Days beside each other are alike, and are
        // told six times: so twice the room that chance has.)
        for tenth in [0..3, 3..6, 6..9, 9..11] {
            let of: Vec<_> = hits.iter().filter(|(c, _)| tenth.contains(&((c * 10.0).round() as i32))).collect();
            let (n, sum) = (of.len() as f32, of.iter().map(|h| h.0).sum::<f32>());
            let came = of.iter().filter(|h| h.1).count() as f32;
            let room = 4.0 * (of.iter().map(|h| h.0 * (1.0 - h.0)).sum::<f32>()).sqrt() + 1.0;
            assert!(n > 60.0 && (came - sum).abs() < room, "{tenth:?}: {came} of {n}, told {sum}, give or take {room}");
        }
    }

    #[test]
    fn it_is_worked_out_once_for_a_draft_and_the_same_again() {
        let mut e = engine(5);
        let mut seen = None;
        play(&mut e, 2, |e, l, _| seen = Some((e.clone(), *l)));
        let (e, l) = seen.unwrap();
        let all = |outlook: &mut Outlook| {
            let n = (1..=TRIES).find(|_| outlook.work(&e, &l)).unwrap();
            assert!(n == TRIES && !outlook.work(&e, &l));
            outlook.chances().unwrap()
        };
        let mut outlook = Outlook::default();
        assert_eq!(outlook.chances(), None);
        let first = all(&mut outlook);
        assert_eq!((all(&mut Outlook::default()), outlook.chances()), (first, Some(first)));
        // The nearer, the surer.
        assert!(first[0].same > 0.8 && first[DAYS - 1].same < 0.55 && first.is_sorted_by(|a, b| a.same >= b.same), "{first:?}");
        // It changes nothing for the engine, and another draft starts it anew.
        let mut other = e.clone();
        other.drafts += 1;
        assert!(!outlook.work(&other, &l) && outlook.chances().is_none());
        other.forced = Some(Kind::Rain.into());
        assert!(!outlook.work(&other, &l) && outlook.of.is_none());
    }
}
