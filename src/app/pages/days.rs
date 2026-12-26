//! The days to come: tomorrow by the hour, which is sure, and those behind it, which may still change
//! ([`Later`]).

use super::*;
use crate::app::report::{DAYS, Faith, Later, UP};

/// The afternoon that stands for a day, in minutes of it.
pub(super) const AFTERNOON: i64 = 14 * 60;
/// The rows of the card on the first page, and the cards of the days that may change.
const EACH: f32 = 58.0;
const TALL: f32 = 120.0;
const NOTE: f32 = 34.0;
const CHANCE: Ink = ([0x9C, 0xD4, 0xFF], 1.0);

/// The days after tomorrow that are told by the hour: one, on the day of an update from a version that had
/// told it as sure.
fn sure(r: &Report) -> impl Iterator<Item = i64> {
    (r.tomorrow() + DAY..r.end).step_by(DAY as usize).filter(|&day| r.at(day + AFTERNOON).is_some())
}

/// How high the card of the first page is.
pub(super) fn card_height(r: &Report) -> f32 {
    TITLE + EACH * (2 + sure(r).count() + r.later.len()) as f32
}

/// The card of the first page: a row for each day.
pub(super) fn card(c: &mut Canvas, y: f32, r: &Report) {
    let l = r.language;
    let title = match l {
        Language::English => format!("{DAYS} Day Forecast"),
        Language::Italian => format!("Previsioni a {DAYS} giorni"),
    };
    panel(c, y, card_height(r), Some((&title, HEAD)));
    let today = (l.say("Today", "Oggi").to_string(), r.sky.as_ref(), r.now);
    let then = |day: i64, name: String| (name, r.at(day + AFTERNOON), day + AFTERNOON);
    let tomorrow = then(r.tomorrow(), l.say("Tomorrow", "Domani").into());
    let mut y = y + TITLE;
    for (i, (name, sky, min)) in [today, tomorrow].into_iter().chain(sure(r).map(|day| then(day, r.weekday(day)))).enumerate() {
        if i > 0 {
            line_over(c, y);
        }
        row(c, y, EACH, &name, sky.map(|s| s.icon(r.night(min))), |c, right| {
            c.text(&degrees(sky, min), right, y, EACH, 26.0, Weight::Bold, Align::Right);
        });
        y += EACH;
    }
    for day in &r.later {
        line_over(c, y);
        row(c, y, EACH, &r.weekday(day.from), Some(day.icon()), |c, right| {
            c.text_ink(&day.heat.map_or("–".into(), |(_, most)| format!("{most}°")), right, y, EACH, 26.0, Weight::Bold, Align::Right, glass(0.8));
            if let Some(chances) = day.chances {
                c.text_ink(&l.percent(chances.rain), RIGHT - 142.0, y, EACH, 22.0, Weight::Bold, Align::Right, CHANCE);
            }
        });
        y += EACH;
    }
}

const fn word(faith: Faith, l: Language) -> &'static str {
    match faith {
        Faith::Sure => l.say("Sure", "Sicuro"),
        Faith::Likely => l.say("Likely", "Probabile"),
        Faith::Possible => l.say("Possible", "Possibile"),
        Faith::Uncertain => l.say("Uncertain", "Incerto"),
        Faith::VeryUncertain => l.say("Very uncertain", "Molto incerto"),
    }
}

/// How sure a day is, up to `right`. Where the mark begins.
fn mark(c: &mut Canvas, right: f32, y: f32, line: f32, faith: Faith, l: Language) -> f32 {
    const HIGH: f32 = 28.0;
    let (text, size) = (word(faith, l), 19.0);
    let left = right - c.font.width(text, size, Weight::Bold) - 22.0;
    let strong = match faith {
        Faith::Sure => 0.34,
        Faith::Likely => 0.24,
        Faith::Possible => 0.17,
        Faith::Uncertain => 0.11,
        Faith::VeryUncertain => 0.06,
    };
    c.card(left, y + (line - HIGH) / 2.0, right - left, HIGH, HIGH / 2.0, glass(strong));
    c.text(text, left + 11.0, y, line, size, Weight::Bold, Align::Left);
    left
}

/// The weathers of a day from when people get up on: the one then may have come before.
fn through_the_day(r: &Report, day: i64) -> Vec<(i64, &Sky)> {
    let up = day + UP.0;
    r.until(day + DAY).filter(|(_, to, ..)| *to > up).map(|(from, .., sky)| (from.max(up), sky)).collect()
}

pub(super) fn days_page(r: &Report) -> Layout<'_> {
    let l = r.language;
    let mut page = Layout::new(Some(Sign::Calendar), l.say("Next days", "Prossimi giorni"));
    let day = r.tomorrow();
    let (words, line) = r.tomorrow_words();
    let label = l.say("Tomorrow afternoon", "Domani pomeriggio");
    let hero = Hero { label, sky: r.at(day + AFTERNOON), at: day + AFTERNOON, night: false, words: vec![words], line };
    page.add(0.0, 294.0, None, move |c, y| hero.paint(c, y, 294.0));
    page.add(28.0, TIMES, None, move |c, y| {
        let names = [("Night", "Notte", 3), ("Morning", "Mattina", 9), ("Midday", "Mezzodì", 13), ("Evening", "Sera", 19)];
        let parts = names.map(|(english, italian, hour)| {
            let min = day + hour * 60;
            (Time { text: l.say(english, italian).into(), half: None }, min, r.at(min))
        });
        times(c, y, r, &parts);
    });
    let list = through_the_day(r, day);
    if !list.is_empty() {
        let tall = TITLE + ROW * list.len() as f32;
        page.add(14.0, tall, None, move |c, y| {
            panel(c, y, tall, Some((l.say("Through the day", "Durante il giorno"), HEAD)));
            coming(c, y + TITLE, r, &list);
        });
    }
    for day in sure(r) {
        let list = through_the_day(r, day);
        let tall = TITLE + ROW * list.len() as f32;
        page.add(26.0, tall, None, move |c, y| {
            panel(c, y, tall, Some((&r.weekday(day), HEAD)));
            mark(c, RIGHT - 16.0, y, TITLE, Faith::Sure, l);
            coming(c, y + TITLE, r, &list);
        });
    }
    if !r.later.is_empty() {
        page.add(26.0, NOTE, None, move |c, y| {
            let note = l.say("These days may still change", "Questi giorni possono ancora cambiare");
            c.text_ink(note, WIDTH as f32 / 2.0, y, NOTE, 22.0, Weight::Medium, Align::Middle, glass(0.85));
        });
    }
    for (i, day) in r.later.iter().enumerate() {
        page.add(if i == 0 { 10.0 } else { 12.0 }, TALL, None, move |c, y| later(c, y, r, day));
    }
    page
}

/// A day that may still change: what it is mostly like, and how likely rain and storms are.
fn later(c: &mut Canvas, y: f32, r: &Report, day: &Later) {
    let l = r.language;
    panel(c, y, TALL, None);
    c.icon(day.icon(), LEFT + 16.0, y + (TALL - 72.0) / 2.0, 72.0);
    let (at, right) = (LEFT + 106.0, RIGHT - 18.0);
    c.text(&r.weekday(day.from), at, y + 13.0, 32.0, 27.0, Weight::Bold, Align::Left);
    if let Some((least, most)) = day.heat {
        let (least, wide) = (format!("{least}°"), c.font.width("00°", 26.0, Weight::Bold));
        c.text_ink(&least, right, y + 13.0, 32.0, 26.0, Weight::Medium, Align::Right, glass(0.65));
        c.text(&format!("{most}°"), right - wide - 12.0, y + 13.0, 32.0, 26.0, Weight::Bold, Align::Right);
    }
    let edge = day.faith().map_or(right, |faith| mark(c, right, y + 47.0, 28.0, faith, l) - 10.0);
    c.text_in(&[l.mostly(day.sort)], edge - at, at, y + 47.0, 28.0, 23.0, Weight::Medium);
    if let Some(chances) = &day.chances {
        let [long, short] = l.chances(chances);
        let text = if c.fitting(&long, right - at, 22.0, Weight::Bold).is_some() { long } else { short };
        c.text_ink(&text, at, y + 78.0, 28.0, 22.0, Weight::Bold, Align::Left, CHANCE);
    }
}
