//! A sound of hail made by the mod, in case the game has none that is worth hearing: many small knocks of ice, near and
//! far, over a faint hiss. Nothing is recorded: each knock is worked out as it falls. PengVIn plays it (its mods can
//! have streams of sound), on a thread of its own, since opening a stream takes a moment.

use std::f32::consts::TAU;

pub const RATE: u32 = 48_000;

/// Small random numbers, quick rather than good.
struct Dice(u32);

impl Dice {
    /// 0 to 1.
    fn roll(&mut self) -> f32 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 17;
        self.0 ^= self.0 << 5;
        (self.0 >> 8) as f32 / (1 << 24) as f32
    }
    fn between(&mut self, low: f32, high: f32) -> f32 {
        low + (high - low) * self.roll()
    }
}

/// How the knocks of one sort are.
struct Sort {
    a_second: f32,
    loud: (f32, f32),
    /// The tone of what is hit (Hz), and how long it rings (ms).
    tone: (f32, f32),
    rings: (f32, f32),
    /// How much of it is a click, without a tone.
    click: f32,
}

/// All around, close by, and now and then on a car or a sign.
const SORTS: [Sort; 3] = [
    Sort { a_second: 260.0, loud: (0.03, 0.16), tone: (2_500.0, 7_000.0), rings: (0.8, 2.5), click: 0.8 },
    Sort { a_second: 24.0, loud: (0.20, 0.90), tone: (900.0, 3_200.0), rings: (2.5, 9.0), click: 0.5 },
    Sort { a_second: 3.0, loud: (0.08, 0.22), tone: (2_800.0, 5_600.0), rings: (15.0, 40.0), click: 0.2 },
];
const HISS: f32 = 0.028;

struct Knock {
    loud: f32,
    fades: f32,
    turn: f32,
    turns: f32,
    click: f32,
    sides: [f32; 2],
}

pub struct Maker {
    dice: Dice,
    knocks: Vec<Knock>,
    /// How loud it is now, on its way to what is asked.
    level: f32,
    low: [f32; 2],
    before: f32,
}

impl Maker {
    pub fn new(seed: u32) -> Maker {
        Maker { dice: Dice(seed | 1), knocks: Vec::with_capacity(64), level: 0.0, low: [0.0; 2], before: 0.0 }
    }

    /// The next bit of it, left and right in turn, on its way to `level` (0 to 1).
    pub fn fill(&mut self, out: &mut [f32], level: f32) {
        const EASE: f32 = 1.0 / (0.25 * RATE as f32);
        for both in out.chunks_exact_mut(2) {
            self.level += (level.clamp(0.0, 1.0) - self.level) * EASE;
            for sort in &SORTS {
                if self.dice.roll() * (RATE as f32) < sort.a_second {
                    let knock = self.knock(sort);
                    self.knocks.push(knock);
                }
            }
            // Without its low part, which would be a rumble.
            let noise = self.dice.between(-1.0, 1.0);
            let sharp = (noise - self.before) * 0.5;
            self.before = noise;
            let mut sum = [0.0f32; 2];
            for k in &mut self.knocks {
                k.turn = (k.turn + k.turns) % TAU;
                let s = k.loud * (k.turn.sin() * (1.0 - k.click) + sharp * 2.0 * k.click);
                k.loud *= k.fades;
                sum[0] += s * k.sides[0];
                sum[1] += s * k.sides[1];
            }
            self.knocks.retain(|k| k.loud > 0.0005);
            for (side, (out, sum)) in both.iter_mut().zip(sum).enumerate() {
                let hiss = self.dice.between(-1.0, 1.0);
                self.low[side] += (hiss - self.low[side]) * 0.45;
                *out = ((sum + self.low[side] * HISS) * self.level).tanh();
            }
        }
    }

    fn knock(&mut self, sort: &Sort) -> Knock {
        let d = &mut self.dice;
        // Most are small.
        let loud = sort.loud.0 + (sort.loud.1 - sort.loud.0) * d.roll().powi(3);
        let rings = d.between(sort.rings.0, sort.rings.1) * RATE as f32 / 1000.0;
        let right = d.roll();
        Knock {
            loud,
            fades: (-1.0 / rings).exp(),
            turn: 0.0,
            turns: TAU * d.between(sort.tone.0, sort.tone.1) / RATE as f32,
            click: sort.click,
            sides: [(1.0 - right).sqrt(), right.sqrt()],
        }
    }
}

#[cfg(not(target_os = "linux"))]
mod player {
    /// Only PengVIn plays sounds of a mod's.
    pub fn play(_level: f32) -> bool {
        false
    }
    pub fn end() {}
}

#[cfg(target_os = "linux")]
mod player {
    use super::{Maker, RATE};
    use crate::log;
    use crate::pengvin::{self, AudioApi};
    use std::sync::Mutex;
    use std::sync::atomic::{AtomicBool, AtomicU32, Ordering::Relaxed};
    use std::thread::{JoinHandle, sleep, spawn};
    use std::time::Duration;

    /// How loud it is to be (the bits of an `f32`), and how often that was said: the game may stop, as in its menu.
    static LEVEL: AtomicU32 = AtomicU32::new(0);
    static SAID: AtomicU32 = AtomicU32::new(0);
    static STOP: AtomicBool = AtomicBool::new(false);
    static REFUSED: AtomicBool = AtomicBool::new(false);
    static THREAD: Mutex<Option<JoinHandle<()>>> = Mutex::new(None);

    /// 20 ms at a time, with up to 80 ms ahead.
    const FRAMES: usize = RATE as usize / 50;
    const AHEAD: usize = FRAMES * 4;
    const NAP: Duration = Duration::from_millis(10);
    /// In naps: not told any more how loud, and silent for so long that the stream can go.
    const LOST: u32 = 40;
    const DONE: u32 = 150;

    /// To be said on each tick while it hails (0: none now). Whether the mod's sound can be had.
    pub fn play(level: f32) -> bool {
        if REFUSED.load(Relaxed) || STOP.load(Relaxed) {
            return false;
        }
        let Some(api) = pengvin::audio() else { return false };
        LEVEL.store(level.to_bits(), Relaxed);
        SAID.fetch_add(1, Relaxed);
        if level > 0.0 {
            let mut thread = THREAD.lock().unwrap_or_else(|e| e.into_inner());
            if thread.as_ref().is_none_or(|t| t.is_finished()) {
                *thread = Some(spawn(move || run(api)));
            }
        }
        true
    }

    /// The mod ends: nothing of it plays or calls PengVIn from here on.
    pub fn end() {
        STOP.store(true, Relaxed);
        let thread = THREAD.lock().unwrap_or_else(|e| e.into_inner()).take();
        if let Some(t) = thread {
            _ = t.join();
        }
    }

    fn run(api: AudioApi) {
        // SAFETY: the host's functions, from any thread, until `shutdown`, which waits for this one.
        let stream = unsafe { (api.stream_open)(api.ctx, RATE, 2, 1.0) };
        if stream == 0 {
            REFUSED.store(true, Relaxed);
            log!("hail: PengVIn has no stream for the mod's own sound of it");
            return;
        }
        let mut maker = Maker::new(crate::os::seed() as u32);
        let mut part = [0.0f32; FRAMES * 2];
        let (mut said, mut lost, mut silent) = (SAID.load(Relaxed), 0, 0);
        while !STOP.load(Relaxed) && !crate::hook::stopped() && silent < DONE {
            let now = SAID.load(Relaxed);
            lost = if now == said { lost + 1 } else { 0 };
            said = now;
            let level = if lost > LOST { 0.0 } else { f32::from_bits(LEVEL.load(Relaxed)) };
            silent = if level > 0.0 { 0 } else { silent + 1 };
            // SAFETY: as above; the samples are ours, and only read during the call.
            while unsafe { (api.stream_queued)(api.ctx, stream) } < AHEAD {
                maker.fill(&mut part, level);
                if unsafe { (api.stream_write)(api.ctx, stream, part.as_ptr(), part.len()) } == 0 {
                    break;
                }
            }
            sleep(NAP);
        }
        // SAFETY: as above.
        unsafe { (api.stream_close)(api.ctx, stream) };
    }
}

pub use player::{end, play};

#[cfg(test)]
mod tests {
    use super::*;

    fn made(level: f32) -> Vec<f32> {
        let mut m = Maker::new(7);
        let mut out = vec![0.0; RATE as usize * 2 * 6];
        m.fill(&mut out, level);
        assert!(m.knocks.len() < 64);
        out.split_off(RATE as usize * 2)
    }

    /// Single knocks stand out of it, which tells hail from the even noise of rain.
    #[test]
    fn it_is_made_of_knocks_and_not_too_loud() {
        let s = made(1.0);
        let peak = s.iter().fold(0.0f32, |p, v| p.max(v.abs()));
        let rms = (s.iter().map(|v| v * v).sum::<f32>() / s.len() as f32).sqrt();
        println!("peak {peak:.3}, rms {rms:.4}, crest {:.1}", peak / rms);
        assert!(s.iter().all(|v| v.is_finite()) && peak < 0.95 && rms > 0.01 && rms < 0.2);
        assert!(peak / rms > 8.0, "noise has about 4");
        let side = |n: usize| s.iter().skip(n).step_by(2).map(|v| v * v).sum::<f32>();
        assert!((side(0) / side(1) - 1.0).abs() < 0.4, "from all around");
    }

    #[test]
    fn it_follows_how_loud_it_is_to_be() {
        let mut m = Maker::new(7);
        let mut out = vec![0.0; RATE as usize * 4];
        m.fill(&mut out, 0.0);
        assert!(out.iter().all(|&v| v == 0.0));
        m.fill(&mut out, 1.0);
        assert!(out[..100].iter().all(|v| v.abs() < 0.01), "no click as it starts");
        m.fill(&mut out, 0.0);
        assert!(out[out.len() - 100..].iter().all(|v| v.abs() < 0.001));
    }
}
