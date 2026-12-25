//! The sound of an app closing, as the game's own apps make it. The phone takes a mod's app off its
//! screen without one, so it is asked of the game: from the phone's own sets of sounds, with the
//! commands that its scripts play theirs with. The scripts don't play this one themselves, so its name
//! isn't in them: it is the first of [`names`] that a set has.

use crate::brain::joaat;
use crate::game::{Natives, id, u32_arg};
use crate::log;

/// The sets the phone's scripts load: `Phone_SoundSet_Default`, and one whose name isn't known.
const SETS: [u32; 2] = [0x028C_8633, 0x346A_89AB];

/// What closing an app can be called, likelier first: "app_close", "close_app", "app_back"...
fn names() -> impl Iterator<Item = String> {
    const WHAT: [&str; 9] = ["app", "menu", "nav", "navigate", "navigation", "ui", "screen", "page", "frontend"];
    const DOES: [&str; 8] = ["close", "exit", "back", "quit", "cancel", "dismiss", "minimize", "hide"];
    let pairs = WHAT.iter().flat_map(|w| DOES.iter().flat_map(move |d| [format!("{w}_{d}"), format!("{d}_{w}")]));
    pairs.chain(DOES.iter().map(|d| d.to_string()))
}

/// What a sound is made and played with: all as it is by default. The game reads aligned vectors after
/// the first eight bytes, which are the scripts' own.
#[repr(C, align(16))]
struct Options([u64; 18]);

impl Options {
    fn new() -> Self {
        Options([0; 18])
    }

    fn arg(&mut self) -> u64 {
        &raw mut self.0[1] as u64
    }
}

#[derive(Default)]
pub struct Sounds {
    /// Looked up, the first time the app was opened.
    looked: bool,
    /// The set, and the sound of an app closing in it.
    close: Option<(u32, u32)>,
    /// The sound made last.
    last: Option<u32>,
}

/// A handle from a command's answer: below zero is none.
fn handle(r: Option<[u64; 4]>) -> Option<u32> {
    r.map(|r| r[0] as u32).filter(|&h| h as i32 >= 0)
}

impl Sounds {
    /// Finds the sound, once.
    ///
    /// # Safety
    /// On a game script thread.
    pub unsafe fn look(&mut self, n: &mut Natives) {
        if std::mem::replace(&mut self.looked, true) {
            return;
        }
        // SAFETY: as the caller vouches; (u32 name, i32 0) -> i32.
        let sets = SETS.map(|set| handle(unsafe { n.ask(id::SOUND_SET_CREATE, &[u32_arg(set), 0]) }));
        let mut there = Vec::new();
        for name in names() {
            let sound = joaat(&name);
            for (i, set) in sets.iter().enumerate() {
                let Some(set) = *set else { continue };
                // SAFETY: as above; (i32 set, u32 name) -> bool.
                let has = unsafe { n.ask(id::SOUND_SET_HAS_SOUND, &[u32_arg(set), u32_arg(sound)]) };
                if has.is_some_and(|r| r[0] & 0xFF != 0) {
                    self.close = self.close.or(Some((set, sound)));
                    there.push(format!("{name} ({})", i + 1));
                }
            }
        }
        let sets: Vec<String> = sets.iter().map(|s| s.map_or("not there".into(), |s| s.to_string())).collect();
        log!(
            "the phone's sound of an app closing: {} (sets of sounds: {})",
            if there.is_empty() { "none by the names tried".into() } else { format!("{}, the first of: {}", there[0], there.join(", ")) },
            sets.join(", ")
        );
    }

    /// Plays it.
    ///
    /// # Safety
    /// On a game script thread.
    pub unsafe fn close(&mut self, n: &mut Natives) {
        let Some((set, name)) = self.close else { return };
        // SAFETY: as the caller vouches: (i32 sound, i32 0) and (i32 sound), of a sound of ours; then
        // (i32 set, u32 name, options) -> i32, (i32 sound) and (i32 sound, options), the options being
        // longer than what the game reads of them.
        unsafe {
            if let Some(last) = self.last.take() {
                n.ask(id::SOUND_STOP, &[u32_arg(last), 0]);
                n.ask(id::SOUND_CLEANUP, &[u32_arg(last)]);
            }
            let mut options = Options::new();
            self.last = handle(n.ask(id::SOUND_CREATE, &[u32_arg(set), u32_arg(name), options.arg()]));
            if let Some(sound) = self.last {
                n.ask(id::SOUND_PREPARE, &[u32_arg(sound)]);
                n.ask(id::SOUND_PLAY, &[u32_arg(sound), options.arg()]);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_likeliest_name_comes_first() {
        let all: Vec<String> = names().collect();
        assert_eq!(all[..3], ["app_close", "close_app", "app_exit"]);
        let at = |name: &str| all.iter().position(|n| n == name).unwrap();
        assert!(at("app_back") < at("menu_back") && at("menu_back") < at("back"));
        // The sets' names, and a sound known to be in the first (`docs` of VISE).
        assert_eq!((SETS[0], joaat("notification")), (joaat("Phone_SoundSet_Default"), 0x175D_347A));
    }

    #[test]
    fn the_options_are_aligned_as_the_game_reads_them() {
        let mut options = Options::new();
        assert_eq!((options.arg() + 8) % 16, 0);
        assert!(size_of::<Options>() >= 8 + 8 + 0x60);
    }
}
