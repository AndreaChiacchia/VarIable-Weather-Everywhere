//! What the app writes, in the game's language: English, or Italian. The place's name is the game's own
//! text, so it is in its language already.

use std::sync::atomic::{AtomicBool, Ordering};

use super::report::{Change, Time};
use crate::brain::{Kind, joaat};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Language {
    /// Also for a game in a language the app doesn't have.
    #[default]
    English,
    Italian,
}

/// The game is in Italian, as last asked.
static ITALIAN: AtomicBool = AtomicBool::new(false);

/// Which day a time is on, as said in a sentence.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Day {
    Today,
    /// After midnight, before the day begins.
    Tonight,
    Tomorrow,
}

use Language::{English, Italian};

impl Language {
    /// By the game's number for it: the hash of "en", "it", "pt", "zh-hans" and so on.
    pub fn from_hash(h: u32) -> Language {
        if h == joaat("it") { Italian } else { English }
    }

    /// Keeps it for a page that has nothing else to go by.
    pub fn keep(self) {
        ITALIAN.store(self == Italian, Ordering::Relaxed);
    }

    pub fn kept() -> Language {
        if ITALIAN.load(Ordering::Relaxed) { Italian } else { English }
    }

    /// The one of these that is in this language.
    pub const fn say(self, english: &'static str, italian: &'static str) -> &'static str {
        match self {
            English => english,
            Italian => italian,
        }
    }

    /// What the app is called: after the game's own, "Weather" or "Meteo".
    pub const fn app(self) -> &'static str {
        self.say(super::NAME, "Meteo+")
    }

    /// A weather's name.
    pub const fn name(self, k: Kind) -> &'static str {
        match self {
            English => k.name(),
            Italian => italian(k)[0],
        }
    }

    /// A weather as part of a sentence, in a word or two: "drizzle".
    pub const fn noun(self, k: Kind) -> &'static str {
        match self {
            English => noun(k),
            Italian => italian(k)[1],
        }
    }

    /// So much of a weather, as part of a sentence: "a little haze", "some clouds".
    pub fn some(self, k: Kind, share: u8) -> String {
        const MUCH: u8 = 20;
        if self == Italian {
            let [_, _, some, little] = italian(k);
            return if share >= MUCH { some } else { little }.into();
        }
        let noun = noun(k);
        let much = match share {
            MUCH.. => "some",
            _ if noun.ends_with('s') => "a few",
            _ => "a little",
        };
        format!("{much} {noun}")
    }

    /// "01:11 tonight", "domani alle 10:14".
    fn when(self, how: How, t: &Time, day: Day) -> String {
        match (self, day) {
            (English, Day::Today) => t.to_string(),
            (English, _) => format!("{t}{}", self.day(day)),
            // "Dalle 18:33", but "domani dalle 10:14", and "fino a domani alle 10:14".
            (Italian, Day::Today) => how.with(t),
            (Italian, _) if how == How::Until => format!("fino a{} {}", self.day(day), How::At.with(t)),
            (Italian, _) => format!("{} {}", self.day(day).trim(), how.with(t)),
        }
    }

    const fn day(self, day: Day) -> &'static str {
        match day {
            Day::Today => "",
            Day::Tonight => self.say(" tonight", " stanotte"),
            Day::Tomorrow => self.say(" tomorrow", " domani"),
        }
    }

    pub fn rain_stops(self, t: &Time, day: Day) -> String {
        match self {
            English => format!("Rain stops at {}", self.when(How::At, t, day)),
            Italian => format!("Pioggia {}", self.when(How::Until, t, day)),
        }
    }

    pub fn rain_comes(self, storm: bool, t: &Time, day: Day) -> String {
        let what = if storm { self.say("Storms from", "Temporali") } else { self.say("Rain from", "Pioggia") };
        format!("{what} {}", self.when(How::From, t, day))
    }

    pub fn until_about(self, t: &Time, day: Day) -> String {
        match self {
            English => format!("Until about {}", self.when(How::At, t, day)),
            Italian => format!("{} circa", capital(&self.when(How::Until, t, day))),
        }
    }

    /// "Tomorrow at 08:10".
    pub fn today_or_tomorrow(self, t: &Time, tomorrow: bool) -> String {
        let day = if tomorrow { self.say("Tomorrow at", "Domani") } else { self.say("Today at", "Oggi") };
        format!("{day} {}", if self == Italian { How::At.with(t) } else { t.to_string() })
    }

    pub fn storms_start(self, t: &Time) -> String {
        match self {
            English => format!("Storms start at {t}"),
            Italian => format!("Temporali {}", How::From.with(t)),
        }
    }

    pub fn dry_from(self, t: &Time) -> String {
        match self {
            English => format!("Dry from {t}"),
            Italian => format!("Asciutto {}", How::From.with(t)),
        }
    }

    /// Rain from then on, to then, or now and again.
    pub fn rain_from(self, from: &Time, to: Option<&Time>) -> String {
        match (self, to) {
            (English, None) => format!("Rain from {from}"),
            (English, Some(to)) => format!("Rain from {from} to {to}"),
            (Italian, None) => format!("Pioggia {}", How::From.with(from)),
            (Italian, Some(to)) => format!("Pioggia {} {}", How::From.with(from), How::At.with(to)),
        }
    }

    pub fn rain_on_and_off(self, from: &Time) -> String {
        match self {
            English => format!("Rain on and off from {from}"),
            Italian => format!("Pioggia a tratti {}", How::From.with(from)),
        }
    }

    /// "Now, until 18:33".
    pub fn now_until(self, t: &Time) -> String {
        match self {
            English => format!("Now, until {t}"),
            Italian => format!("Ora, {}", How::Until.with(t)),
        }
    }

    /// "Around 17:00".
    pub fn around(self, t: &Time) -> String {
        match self {
            English => format!("Around {t}"),
            Italian => capital(&How::Toward.with(t)),
        }
    }

    /// "Until 19:30".
    pub fn until(self, t: &Time) -> String {
        match self {
            English => format!("Until {t}"),
            Italian => capital(&How::Until.with(t)),
        }
    }

    /// "From 17:00 to 19:30".
    pub fn from_until(self, from: &Time, to: &Time) -> String {
        match self {
            English => format!("From {}", self.from_to(from, to)),
            Italian => capital(&self.from_to(from, to)),
        }
    }

    /// "Take cover by 19:00".
    pub fn take_cover(self, by: &Time) -> String {
        match self {
            English => format!("Take cover by {by}"),
            Italian => format!("Al riparo {}", How::By.with(by)),
        }
    }

    /// "38° around 15:00", or now.
    pub fn degrees(self, degrees: i32, around: Option<&Time>) -> String {
        match (self, around) {
            (_, None) => format!("{degrees}° {}", self.say("now", "adesso")),
            (English, Some(t)) => format!("{degrees}° around {t}"),
            (Italian, Some(t)) => format!("{degrees}° {}", How::Toward.with(t)),
        }
    }

    /// "Today, 24° to 31°".
    pub fn today(self, degrees: Option<(i32, i32)>) -> String {
        let today = self.say("Today", "Oggi");
        match degrees {
            None => today.into(),
            Some((low, high)) if low == high => format!("{today}, {low}°"),
            Some((low, high)) => format!("{today}, {low}° {} {high}°", self.say("to", "a")),
        }
    }

    /// "Sun from 15:00".
    pub fn sky_from(self, night: bool, t: &Time) -> String {
        let what = if night { self.say("Clear", "Sereno") } else { self.say("Sun", "Sole") };
        match self {
            English => format!("{what} from {t}"),
            Italian => format!("{what} {}", How::From.with(t)),
        }
    }

    /// "10:14 to 12:55".
    pub fn from_to(self, from: &Time, to: &Time) -> String {
        match self {
            English => format!("{from} to {to}"),
            Italian => format!("{} {}", How::From.with(from), How::At.with(to)),
        }
    }

    /// How long until the rain changes, of play: "In about 3 minutes of play, tomorrow".
    pub fn in_play(self, change: &Change, day: Day) -> String {
        let (long, day) = (self.play(change.play), self.day(day));
        let comma = if day.is_empty() { "" } else { "," };
        match self {
            English => format!("In {long} of play{comma}{day}"),
            Italian => format!("Tra {long} di gioco{comma}{day}"),
        }
    }

    /// Play time in words: "about 3 minutes", "about 1 h 10 min".
    fn play(self, minutes: i64) -> String {
        let about = self.say("about", "circa");
        match minutes {
            ..1 => self.say("less than a minute", "meno di un minuto").into(),
            1 => format!("{about} {}", self.say("a minute", "un minuto")),
            2..60 => format!("{about} {minutes} {}", self.say("minutes", "minuti")),
            _ => format!("{about} {} h {:02} min", minutes / 60, minutes % 60),
        }
    }
}

/// What a time of day is to a sentence. In Italian it changes the word before it.
#[derive(Clone, Copy, PartialEq, Eq)]
enum How {
    At,
    From,
    Until,
    Toward,
    By,
}

impl How {
    /// In Italian: "alle 18:33", but "all'01:11" (one o'clock is the only hour that is not plural).
    fn with(self, t: &Time) -> String {
        let one = t.text.split(':').next().is_some_and(|h| h.parse() == Ok(1));
        let word = match (self, one) {
            (How::At, false) => "alle ",
            (How::At, true) => "all'",
            (How::From, false) => "dalle ",
            (How::From, true) => "dall'",
            (How::Until, false) => "fino alle ",
            (How::Until, true) => "fino all'",
            (How::Toward, false) => "verso le ",
            (How::Toward, true) => "verso l'",
            (How::By, false) => "entro le ",
            (How::By, true) => "entro l'",
        };
        format!("{word}{t}")
    }
}

pub fn capital(s: &str) -> String {
    let mut c = s.chars();
    c.next().map_or(String::new(), |first| first.to_uppercase().chain(c).collect())
}

/// A weather in English as part of a sentence: "some drizzle".
const fn noun(k: Kind) -> &'static str {
    match k {
        Kind::Sunny => "sun",
        Kind::Clear => "clear sky",
        Kind::HighPressure => "high pressure",
        Kind::Misty => "mist",
        Kind::Fog => "fog",
        Kind::Haze => "haze",
        Kind::ScatteredClouds | Kind::Clouds => "clouds",
        Kind::MixedSky => "mixed sky",
        Kind::LightOvercast => "light overcast",
        Kind::Overcast => "overcast",
        Kind::MixedHeavy => "heavy clouds",
        Kind::DarkOvercast => "dark overcast",
        Kind::Drizzle => "drizzle",
        Kind::ShowerClear | Kind::ShowerMixed | Kind::Shower => "showers",
        Kind::Rain => "rain",
        Kind::HeavyRain => "heavy rain",
        Kind::Thunder => "thunder",
        Kind::ThunderLightning => "lightning",
        Kind::Thunderstorm | Kind::TropicalStorm => "storms",
        Kind::Hurricane => "hurricane",
    }
}

/// A weather in Italian: its name, and as part of a sentence: in a word, some of it, and a little of it.
/// The names are the game's own where it has one for that weather alone; it calls a dark overcast
/// "Soleggiato con nubi" too, and drizzle and every shower "Pioggia leggera".
const fn italian(k: Kind) -> [&'static str; 4] {
    match k {
        Kind::Sunny => ["Soleggiato", "sole", "sprazzi di sole", "poco sole"],
        Kind::Clear => ["Sereno", "schiarite", "schiarite", "rare schiarite"],
        Kind::HighPressure => ["Alta pressione", "alta pressione", "alta pressione", "alta pressione"],
        Kind::Misty => ["Foschia", "foschia", "un po' di foschia", "lieve foschia"],
        Kind::Fog => ["Nebbia", "nebbia", "un po' di nebbia", "lieve nebbia"],
        Kind::Haze => ["Afa", "afa", "un po' di afa", "lieve afa"],
        Kind::ScatteredClouds => ["Nubi sparse", "nubi sparse", "nubi sparse", "poche nubi"],
        Kind::Clouds => ["Nuvoloso", "nubi", "un po' di nubi", "poche nubi"],
        Kind::MixedSky => ["Soleggiato con nubi", "sole e nubi", "sole e nubi", "sole e nubi"],
        Kind::LightOvercast => ["Cielo velato", "velato", "cielo velato", "cielo velato"],
        Kind::Overcast => ["Coperto", "coperto", "a tratti coperto", "a tratti coperto"],
        Kind::MixedHeavy => ["Molto nuvoloso", "nubi dense", "nubi dense", "poche nubi dense"],
        Kind::DarkOvercast => ["Cielo plumbeo", "nubi scure", "nubi scure", "poche nubi scure"],
        Kind::Drizzle => ["Pioviggine", "pioviggine", "un po' di pioviggine", "poca pioviggine"],
        Kind::ShowerClear => ["Rovesci e schiarite", "rovesci", "qualche rovescio", "rari rovesci"],
        Kind::ShowerMixed => ["Rovesci e nubi", "rovesci", "qualche rovescio", "rari rovesci"],
        Kind::Shower => ["Rovesci", "rovesci", "qualche rovescio", "rari rovesci"],
        Kind::Rain => ["Pioggia", "pioggia", "un po' di pioggia", "poca pioggia"],
        Kind::HeavyRain => ["Pioggia intensa", "scrosci", "forti scrosci", "rari scrosci"],
        Kind::Thunder => ["Tuoni", "tuoni", "alcuni tuoni", "rari tuoni"],
        Kind::ThunderLightning => ["Tuoni e fulmini", "fulmini", "alcuni fulmini", "rari fulmini"],
        Kind::Thunderstorm => ["Temporale", "temporali", "temporali sparsi", "rari temporali"],
        Kind::TropicalStorm => ["Tempesta tropicale", "temporali", "temporali sparsi", "rari temporali"],
        Kind::Hurricane => ["Uragano", "uragano", "uragano", "uragano"],
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_games_language_is_known_by_its_hash() {
        // As the game's scripts compare it.
        assert_eq!(Language::from_hash(383_825_714), Italian);
        assert_eq!(Language::from_hash(140_877_528), English);
        assert_eq!(Language::from_hash(0), English);
    }

    #[test]
    fn one_oclock_has_no_plural_in_italian() {
        let t = |text: &str, half| Time { text: text.into(), half };
        assert_eq!(How::At.with(&t("01:11", None)), "all'01:11");
        assert_eq!(How::From.with(&t("1:11", Some("PM"))), "dall'1:11 PM");
        assert_eq!(How::Until.with(&t("11:01", None)), "fino alle 11:01");
        assert_eq!(How::From.with(&t("21:01", None)), "dalle 21:01");
        assert_eq!(Italian.around(&t("01:10", None)), "Verso l'01:10");
        assert_eq!(Italian.take_cover(&t("1:00", Some("AM"))), "Al riparo entro l'1:00 AM");
    }

    #[test]
    fn play_time_reads_well() {
        for (minutes, english, italian) in [
            (0, "less than a minute", "meno di un minuto"),
            (1, "about a minute", "circa un minuto"),
            (3, "about 3 minutes", "circa 3 minuti"),
            (70, "about 1 h 10 min", "circa 1 h 10 min"),
        ] {
            assert_eq!((English.play(minutes).as_str(), Italian.play(minutes).as_str()), (english, italian));
        }
    }
}
