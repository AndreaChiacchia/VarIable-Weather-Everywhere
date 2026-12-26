//! Weather+, the mod's own app on the phone (PengVIn 0.3.2 or newer): the weather now, the hours and
//! the day to come, the rain, tomorrow, and a warning of a hurricane.
//!
//! PengVIn gives an app the phone's screen as a picture and the player's presses. Both the presses and
//! what the app tells ([`report`]) come on the game's script thread, which must not wait: drawing takes
//! some milliseconds, so it is done on a thread of the app's own ([`App::paint_until_ended`]). What
//! touches PengVIn is in [`host`].

pub mod alerts;
pub mod draw;
pub mod host;
pub mod moments;
pub mod notice;
pub mod outlook;
pub mod pages;
pub mod place;
pub mod report;
pub mod sound;
pub mod words;

use std::cmp::Ordering;
use std::sync::{Condvar, Mutex, MutexGuard};

use pages::Art;
use report::Report;
use sound::Sound;

/// What the app is called; on the phone, in an Italian game, see [`words::Language::app`].
pub const NAME: &str = "Weather+";
/// How often it looks whether there is something new to show (real ms).
const LOOK_MS: u64 = 1_000;
/// How far a press moves a page that has no cards to choose.
const STEP: f32 = 170.0;

/// The presses, as the host numbers them.
pub mod press {
    pub const UP: u32 = 1;
    pub const DOWN: u32 = 2;
    pub const LEFT: u32 = 4;
    pub const RIGHT: u32 = 8;
    pub const ACCEPT: u32 = 16;
    pub const BACK: u32 = 32;
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Page {
    #[default]
    Now,
    Rain,
    Hours,
    Tomorrow,
    Temperature,
    /// The sun and the moon.
    Sky,
    Moments,
    Alerts,
}

/// The tabs at the bottom, in order: left and right go from one to the next, and round.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tab {
    Weather,
    Temperature,
    Sky,
    Moments,
    Alerts,
}

impl Tab {
    pub const ALL: [Tab; 5] = [Tab::Weather, Tab::Temperature, Tab::Sky, Tab::Moments, Tab::Alerts];

    /// The one that a page is in: what a card opens is in the first.
    pub const fn of(page: Page) -> Tab {
        match page {
            Page::Now | Page::Rain | Page::Hours | Page::Tomorrow => Tab::Weather,
            Page::Temperature => Tab::Temperature,
            Page::Sky => Tab::Sky,
            Page::Moments => Tab::Moments,
            Page::Alerts => Tab::Alerts,
        }
    }

    const fn opens(self) -> Page {
        match self {
            Tab::Weather => Page::Now,
            Tab::Temperature => Page::Temperature,
            Tab::Sky => Page::Sky,
            Tab::Moments => Page::Moments,
            Tab::Alerts => Page::Alerts,
        }
    }
}

/// A card of the first page that can be chosen, in the order they are in.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd)]
pub enum Card {
    Warning,
    #[default]
    Rain,
    Hours,
    Days,
}

impl Card {
    const fn opens(self) -> Page {
        match self {
            Card::Warning | Card::Hours => Page::Hours,
            Card::Rain => Page::Rain,
            Card::Days => Page::Tomorrow,
        }
    }
}

/// Where the player is in the app.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Ui {
    pub page: Page,
    /// The chosen card of the first page.
    pub card: Card,
    /// How far down the page is, and how far it goes (as last drawn).
    pub scroll: f32,
    pub most: f32,
}

impl Ui {
    /// Up or down by `by`: to another card, or along the page.
    fn go(&mut self, by: i32, cards: &[Card]) {
        if self.page != Page::Now {
            let to = (self.scroll + STEP * by as f32).clamp(0.0, self.most);
            // (Down doesn't go up on a page that has just become shorter: drawing it does that.)
            if (to > self.scroll) == (by > 0) {
                self.scroll = to;
            }
            return;
        }
        let at = cards.iter().position(|&c| c == self.card);
        let to = at.map_or(0, |at| at.saturating_add_signed(by as isize).min(cards.len().saturating_sub(1)));
        if let Some(&card) = cards.get(to) {
            self.card = card;
        }
    }

    /// To the tab `by` further on.
    fn turn(&mut self, by: isize) {
        let at = Tab::ALL.iter().position(|&t| t == Tab::of(self.page)).unwrap_or_default();
        let to = (at as isize + by).rem_euclid(Tab::ALL.len() as isize) as usize;
        (self.page, self.scroll) = (Tab::ALL[to].opens(), 0.0);
    }

    /// One press. Whether the app used it: a Back it didn't use closes the app.
    fn press(&mut self, press: u32, cards: &[Card]) -> bool {
        match press {
            press::UP => self.go(-1, cards),
            press::DOWN => self.go(1, cards),
            press::LEFT => self.turn(-1),
            press::RIGHT => self.turn(1),
            press::ACCEPT if self.page == Page::Now && cards.contains(&self.card) => {
                (self.page, self.scroll) = (self.card.opens(), 0.0);
            }
            press::BACK if self.page == Page::Now => return false,
            press::BACK => self.page = Page::Now,
            _ => {}
        }
        true
    }

    /// What the player should hear of a press that brought them here from `was`.
    fn sound(&self, was: &Ui, press: u32) -> Option<Sound> {
        if self.page != was.page {
            match press {
                press::LEFT => return Some(Sound::Previous),
                press::RIGHT => return Some(Sound::Next),
                _ => {}
            }
            return Some(if self.page == Page::Now { Sound::Back } else { Sound::Open });
        }
        match self.card.partial_cmp(&was.card)?.then(self.scroll.partial_cmp(&was.scroll)?) {
            Ordering::Less => Some(Sound::Previous),
            Ordering::Greater => Some(Sound::Next),
            Ordering::Equal => None,
        }
    }
}

#[derive(Default)]
struct State {
    open: bool,
    ended: bool,
    ui: Ui,
    report: Option<Report>,
    cards: Vec<Card>,
    /// It was told about the weather since it was opened, when that was, and what is to be drawn since.
    told: bool,
    looked: Option<u64>,
    news: bool,
}

/// The app, for the threads that share it.
#[derive(Default)]
pub struct App {
    state: Mutex<State>,
    wake: Condvar,
}

impl App {
    fn state(&self) -> MutexGuard<'_, State> {
        self.state.lock().unwrap_or_else(|e| e.into_inner())
    }

    /// What `change` answers, and what is to be heard of it.
    fn change(&self, press: u32, change: impl FnOnce(&mut State) -> bool) -> (bool, Option<Sound>) {
        let mut state = self.state();
        let was = state.ui;
        let used = change(&mut state);
        if state.ui != was {
            state.news = true;
            self.wake.notify_all();
        }
        (used, state.ui.sound(&was, press))
    }

    /// The player opened it: at its first page.
    pub fn opened(&self) {
        let mut state = self.state();
        *state = State { open: true, ended: state.ended, ..State::default() };
    }

    pub fn closed(&self) {
        self.state().open = false;
    }

    /// Whether the app used it (see [`Ui::press`]), and the sound it makes.
    pub fn press(&self, press: u32) -> (bool, Option<Sound>) {
        self.change(press, |s| {
            // (Without the mod's weather there are no tabs.)
            let nowhere = s.report.is_none() && matches!(press, press::LEFT | press::RIGHT);
            nowhere || s.ui.press(press, &s.cards)
        })
    }

    /// The mouse wheel turned, up is positive. The sound it makes.
    pub fn wheel(&self, notches: i32) -> Option<Sound> {
        let press = if notches > 0 { press::UP } else { press::DOWN };
        let went = self.change(press, |s| {
            s.ui.go(-notches.signum(), &s.cards);
            true
        });
        went.1
    }

    /// Whether the player looks at this page now.
    pub fn is_on(&self, page: Page) -> bool {
        let state = self.state();
        state.open && state.ui.page == page
    }

    /// Whether it is time to tell it about the weather again: at once when it was opened, then each
    /// second while it is open.
    pub fn wants_report(&self, now_ms: u64) -> bool {
        let state = self.state();
        state.open && state.looked.is_none_or(|t| now_ms.wrapping_sub(t) >= LOOK_MS)
    }

    /// The weather now and to come; `None` while the mod has none to tell.
    pub fn tell(&self, mut report: Option<Report>, now_ms: u64) {
        let mut state = self.state();
        state.looked = Some(now_ms);
        if let (Some(new), Some(old)) = (&mut report, &state.report) {
            new.steady(old);
        }
        if state.told && state.report == report {
            return;
        }
        state.cards = report.as_ref().map_or(Vec::new(), pages::cards);
        // The warning comes first, and is what the player should see; a card that is gone can't stay.
        let new = !state.told;
        if new || !state.cards.contains(&state.ui.card) {
            state.ui.card = state.cards.first().copied().unwrap_or_default();
        }
        (state.report, state.told, state.news) = (report, true, true);
        self.wake.notify_all();
    }

    /// Draws the app each time there is something new, and gives the picture to `show` with how many ms
    /// it took, until [`App::end`]. For a thread of its own.
    pub fn paint_until_ended(&self, art: &mut Art, mut show: impl FnMut(&[u8], u128)) {
        loop {
            let (report, mut ui) = {
                let ready = |s: &mut State| !(s.ended || s.open && s.told && s.news);
                let mut state = self.wake.wait_while(self.state(), ready).unwrap_or_else(|e| e.into_inner());
                if state.ended {
                    return;
                }
                state.news = false;
                (state.report.clone(), state.ui)
            };
            let (asked, began) = (ui, std::time::Instant::now());
            let Some(picture) = pages::draw(art, report.as_ref(), &mut ui) else { continue };
            {
                let mut state = self.state();
                // Where the page really is. (A press may have moved on meanwhile: it is drawn next.)
                if state.ui == asked {
                    state.ui = ui;
                } else {
                    state.ui.most = if state.ui.page == ui.page { ui.most } else { state.ui.most };
                }
            }
            show(picture.bytes(), began.elapsed().as_millis());
        }
    }

    /// The game is closing: the drawing ends.
    pub fn end(&self) {
        self.state().ended = true;
        self.wake.notify_all();
    }
}

#[cfg(test)]
mod tests {
    use super::press::*;
    use super::report::tests::stormy;
    use super::*;

    const ALL: [Card; 3] = [Card::Rain, Card::Hours, Card::Days];

    #[test]
    fn the_player_moves_between_cards_opens_one_and_goes_back() {
        let mut ui = Ui::default();
        assert!(ui.press(UP, &ALL) && ui.card == Card::Rain);
        assert!(ui.press(DOWN, &ALL) && ui.press(DOWN, &ALL) && ui.press(DOWN, &ALL) && ui.card == Card::Days);
        assert!(ui.press(ACCEPT, &ALL) && ui.page == Page::Tomorrow);
        ui.most = 200.0;
        assert!(ui.press(DOWN, &ALL) && ui.press(DOWN, &ALL) && ui.scroll == 200.0);
        assert!(ui.press(BACK, &ALL) && (ui.page, ui.card) == (Page::Now, Card::Days));
        // Back on the first page closes the app.
        assert!(!ui.press(BACK, &ALL));
    }

    #[test]
    fn each_press_that_does_something_is_heard() {
        let mut ui = Ui { most: 200.0, ..Ui::default() };
        let mut heard = |press| {
            let was = ui;
            ui.press(press, &ALL);
            ui.most = 200.0;
            ui.sound(&was, press)
        };
        // The first card is chosen already, and nothing is above it.
        assert_eq!([UP, DOWN, DOWN, DOWN, UP].map(&mut heard), [None, Some(Sound::Next), Some(Sound::Next), None, Some(Sound::Previous)]);
        assert_eq!([ACCEPT, ACCEPT, UP, DOWN, DOWN, DOWN, UP].map(&mut heard), [
            Some(Sound::Open),
            None,
            None,
            Some(Sound::Next),
            Some(Sound::Next),
            None,
            Some(Sound::Previous)
        ]);
        // The page has just become shorter, and isn't drawn again yet: down doesn't sound like up.
        ui.scroll = 300.0;
        let was = ui;
        ui.press(DOWN, &ALL);
        assert_eq!(ui.sound(&was, DOWN), None);
        let mut heard = |press| {
            let was = ui;
            ui.press(press, &ALL);
            ui.sound(&was, press)
        };
        // Back to the cards; the Back that closes the app is heard when it has closed (`host`).
        assert_eq!([BACK, BACK].map(&mut heard), [Some(Sound::Back), None]);
    }

    #[test]
    fn left_and_right_go_round_the_tabs() {
        let mut ui = Ui { most: 500.0, ..Ui::default() };
        let mut heard = |press| {
            let was = ui;
            assert!(ui.press(press, &ALL));
            (ui.page, ui.sound(&was, press))
        };
        let pages = [Page::Temperature, Page::Sky, Page::Moments, Page::Alerts, Page::Now];
        assert_eq!([RIGHT; 5].map(&mut heard), pages.map(|p| (p, Some(Sound::Next))));
        assert_eq!([LEFT; 2].map(&mut heard), [Page::Alerts, Page::Moments].map(|p| (p, Some(Sound::Previous))));
        assert_eq!(heard(BACK), (Page::Now, Some(Sound::Back)));
        // From a page that a card has opened too, and at its top.
        assert_eq!(heard(ACCEPT), (Page::Rain, Some(Sound::Open)));
        heard(DOWN);
        assert_eq!(heard(RIGHT), (Page::Temperature, Some(Sound::Next)));
        assert_eq!(ui.scroll, 0.0);
        for tab in Tab::ALL {
            assert_eq!(Tab::of(tab.opens()), tab);
        }
    }

    #[test]
    fn without_the_mods_weather_there_are_no_tabs() {
        let app = App::default();
        app.opened();
        app.tell(None, 5);
        assert_eq!(app.press(RIGHT), (true, None));
        app.tell(Some(stormy()), 10);
        assert_eq!(app.press(RIGHT), (true, Some(Sound::Next)));
        assert!(app.is_on(Page::Temperature));
    }

    #[test]
    fn without_a_plan_there_is_nothing_to_open() {
        let mut ui = Ui::default();
        assert!(ui.press(DOWN, &[]) && ui.press(ACCEPT, &[]) && ui.page == Page::Now);
        assert!(!ui.press(BACK, &[]));
    }

    #[test]
    fn it_draws_what_is_new_and_only_while_it_is_open() {
        let app = App::default();
        assert!(!app.wants_report(5));
        std::thread::scope(|s| {
            let (shown, seen) = std::sync::mpsc::channel();
            let app = &app;
            s.spawn(move || {
                let mut art = Art::new().unwrap();
                app.paint_until_ended(&mut art, |rgba, _| shown.send(rgba.len()).unwrap());
            });
            let wait = std::time::Duration::from_secs(20);
            let none = std::time::Duration::from_millis(150);
            app.opened();
            assert!(app.wants_report(5));
            // Not before it knows the weather.
            assert!(seen.recv_timeout(none).is_err());
            app.tell(Some(stormy()), 5);
            assert_eq!(seen.recv_timeout(wait), Ok(512 * 1024 * 4));
            assert!(!app.wants_report(6) && app.wants_report(1_005));
            app.tell(Some(stormy()), 1_005);
            assert!(seen.recv_timeout(none).is_err(), "nothing new");
            assert_eq!(app.press(DOWN), (true, Some(Sound::Next)));
            assert_eq!(seen.recv_timeout(wait), Ok(512 * 1024 * 4));
            app.closed();
            app.press(DOWN);
            assert!(seen.recv_timeout(none).is_err() && !app.wants_report(9_999));
            app.end();
        });
    }
}
