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

/// How many of the `kinds` are of each sort, by what they count for a day: the sort there is most of.
pub fn most(kinds: impl Iterator<Item = (Kind, i64)>) -> Option<Sort> {
    let mut sums = [(0, None); Sort::ALL];
    for (k, long) in kinds {
        let sort = Sort::of(k);
        let sum = &mut sums[sort as usize];
        *sum = (sum.0 + long * sort.counts(), Some(sort));
    }
    // (Of two as long, the rougher one.)
    sums.into_iter().max_by_key(|s| s.0)?.1
}

/// The days of the draft as the plan has them.
fn days(w: &Engine) -> [Outcome; DAYS] {
    let (hours, minute_ms) = (w.hours, w.tuning.minute_ms());
    let sure = w.sure_min.unwrap_or(i64::MAX / 2);
    let midnight = (hours.game_min(sure) + DAY / 2).div_euclid(DAY) * DAY;
    // From halfway through the change to it, a weather is the one there is.
    let mut plan = w.planned.iter().map(|p| (p.start_min + (p.fade_ms / minute_ms / 2) as i64, p.weather.kind, p.partner)).peekable();
    let mut now = w.current.map(|k| (k.kind, w.partner));
    std::array::from_fn(|n| {
        let mut day = Outcome::default();
        let times = (0..(UP.1 - UP.0) / EVERY).map(|i| hours.min_of(midnight + n as i64 * DAY + UP.0 + i * EVERY));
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
        let most = most(kinds);
        Outcome { most, ..day }
    })
}

impl Outlook {
    /// Works on it for a tick: anew once the draft is another.
    pub fn work(&mut self, w: &Engine, l: &Look) {
        let Some(sure) = w.sure_min.filter(|_| w.spell.is_some() && w.forced.is_none()) else {
            self.of = None;
            return;
        };
        if self.of != Some((w.drafts, sure)) {
            *self = Outlook { of: Some((w.drafts, sure)), draft: days(w), ..Outlook::default() };
        }
        if self.tried == TRIES {
            return;
        }
        // (The same ones for the same draft: a restart doesn't change what is told.)
        let seed = Rng::new((sure as u64) << 16 | self.tried as u64).next_u64();
        for ((day, draft), counts) in days(&w.future(l, seed)).iter().zip(&self.draft).zip(&mut self.counts) {
            let is = [day.rain, day.storm, day.hurricane, day.most == draft.most];
            counts.iter_mut().zip(is).for_each(|(count, is)| *count += is as u32);
        }
        self.tried += 1;
    }

    /// The sort of weather there is most of on a day of the draft.
    pub fn most(&self, n: usize) -> Option<Sort> {
        self.draft[n].most
    }

    /// The chances of the days from `sure_min` on. `None` until they are worked out.
    pub fn chances(&self) -> Option<[Chances; DAYS]> {
        self.of.filter(|_| self.tried >= TRIES)?;
        Some(self.counts.map(|c| {
            let [rain, storm, hurricane, same] = c.map(|n| n as f32 / TRIES as f32);
            Chances { rain, storm, hurricane, same }
        }))
    }
}
