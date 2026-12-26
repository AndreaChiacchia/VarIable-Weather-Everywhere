//! The sun and the moon: where the sun is on its way and when it next rises or sets, how long the day is,
//! and the moon of tonight and of the nights after.

use std::f32::consts::PI;

use super::*;
use crate::brain::calendar;
use crate::moon::Moon;

const WARM: Ink = ([0xFF, 0xB5, 0x4A], 1.0);
/// The way of the sun: half a circle over the ground by day, and flatter under it by night.
const R: f32 = 172.0;
const UNDER: f32 = 62.0;
/// The ground, from the top of the page.
const GROUND: f32 = 266.0;
const NIGHTS: i64 = 7;
const MOON: f32 = TITLE + 146.0 + 2.0 + 108.0;

fn long(minutes: i64) -> String {
    format!("{} h {:02} min", minutes / 60, minutes % 60)
}

pub(super) fn sky_page(r: &Report) -> Layout<'_> {
    let l = r.language;
    let mut page = Layout::new(Some(Sign::Sunrise), l.say("Sun and moon", "Sole e luna"));
    let night = r.night(r.now);
    let tall = GROUND + if night { 160.0 } else { 112.0 };
    page.add(0.0, tall, None, move |c, y| {
        c.rect(0.0, y, WIDTH as f32, tall, BODY);
        c.text(&l.date(calendar(r.now)), 28.0, y + 16.0, 32.0, 26.0, Weight::Medium, Align::Left);
        sun(c, y + GROUND, r, night);
    });
    if let Some(moon) = r.moon {
        page.add(14.0, MOON, None, move |c, y| tonight(c, y, r, &moon));
    }
    page.add(14.0, 66.0, None, move |c, y| {
        panel(c, y, 66.0, None);
        row(c, y, 66.0, l.say("Daylight", "Ore di luce"), None, |c, right| {
            c.text(&long(r.sun.1 - r.sun.0), right, y, 66.0, 26.0, Weight::Bold, Align::Right);
        });
    });
    page
}

/// The sun on its way, over the ground at `base`, or under it.
fn sun(c: &mut Canvas, base: f32, r: &Report, night: bool) {
    let (l, middle, (rise, set)) = (r.language, WIDTH as f32 / 2.0, r.sun);
    let of_day = r.now.rem_euclid(DAY);
    let part = if night { (of_day - set).rem_euclid(DAY) as f32 / (DAY - set + rise) as f32 } else { (of_day - rise) as f32 / (set - rise) as f32 };
    // From the left over the ground, and back under it.
    let day = |part: f32| (middle - R * (PI * part).cos(), base - R * (PI * part).sin());
    let back = |part: f32| (middle + R * (PI * part).cos(), base + UNDER * (PI * part).sin());
    let line = |to: f32, at: &dyn Fn(f32) -> (f32, f32)| (0..=60).map(|i| at(to * i as f32 / 60.0)).collect::<Vec<_>>();
    c.dotted(&line(1.0, &day), glass(0.34), 5.0, 13.0);
    if night {
        c.dotted(&line(1.0, &back), glass(0.34), 5.0, 13.0);
    } else {
        c.line(&line(part, &day), WARM, 6.0);
    }
    c.rect(30.0, base - 1.0, WIDTH as f32 - 60.0, 2.0, glass(0.5));

    let next = if night { rise } else { set };
    let label = if night { l.say("Sunrise at", "Alba alle") } else { l.say("Sunset at", "Tramonto alle") };
    let at = r.time(next);
    // (Within the arc: "7:30 PM" is longer.)
    let size = if at.half.is_some() { 62.0 } else { 76.0 };
    c.text(label, middle, base - 122.0, 32.0, 25.0, Weight::Medium, Align::Middle);
    time(c, &at, middle, base - 94.0, 82.0, size, Weight::Medium, Align::Middle);

    if night {
        let (x, y) = back(part);
        c.dot(x, y, 15.0, ([0xF7, 0xA6, 0x2C], 0.55), Some((([0xFF, 0xC6, 0x4F], 1.0), 3.0)));
    } else {
        let (x, y) = day(part);
        c.sun_at(x, y, 21.0);
    }

    let y = base + if night { 74.0 } else { 16.0 };
    for (x, align, name, min) in [(30.0, Align::Left, l.say("Sunrise", "Alba"), rise), (482.0, Align::Right, l.say("Sunset", "Tramonto"), set)] {
        c.text(name, x, y, 29.0, 23.0, Weight::Medium, align);
        time(c, &r.time(min), x, y + 30.0, 32.0, 26.0, Weight::Bold, align);
    }
    let until = (next - of_day).rem_euclid(DAY);
    if let Some(play) = r.play_until(r.now + until) {
        for (i, words) in l.in_play_of(play).iter().enumerate() {
            c.text(words, middle, y + 1.0 + 30.0 * i as f32, 29.0, 22.0, Weight::Medium, Align::Middle);
        }
    }
}

fn percent(lit: f32) -> i64 {
    (lit * 100.0).round() as i64
}

/// The next new or full moon: on a day of this week, or a date.
fn next_big(r: &Report, moon: &Moon, midnight: i64) -> Option<String> {
    let (phase, on) = moon.next_big(r.sun, midnight)?;
    // (A night is of the day it begins on.)
    Some(r.language.moon_on(phase, on - midnight < 7 * DAY, calendar(on - DAY)))
}

fn tonight(c: &mut Canvas, y: f32, r: &Report, moon: &Moon) {
    let (l, midnight) = (r.language, r.midnight());
    panel(c, y, MOON, Some((l.say("Moon tonight", "Luna di stanotte"), HEAD)));
    let (face, (phase, more)) = (moon.face_of(r.sun, midnight), moon.phase(r.sun, midnight));
    let top = y + TITLE;
    c.moon_face(LEFT + 20.0, top + 17.0, 112.0, face.lit, face.right);
    let (x, room) = (LEFT + 152.0, WIDE - 172.0);
    c.text_in(&[l.moon(phase, more)], room, x, top + 10.0, 34.0, 28.0, Weight::Bold);
    let turn = moon.next_turn(r.now).filter(|&at| at < r.now + DAY).map(|at| l.moon_turns(moon.is_up(r.now), &r.time(at)));
    let lines = [Some(l.lit(percent(face.lit))), turn, next_big(r, moon, midnight)];
    for (i, words) in lines.iter().flatten().enumerate() {
        c.text_in(&[words], room, x, top + 45.0 + 30.0 * i as f32, 30.0, 23.0, Weight::Medium);
    }

    let row = top + 146.0;
    line_over(c, row);
    let each = (WIDE - 24.0) / NIGHTS as f32;
    for i in 0..NIGHTS {
        let at = midnight + i * DAY;
        let (face, middle) = (moon.face_of(r.sun, at), LEFT + 12.0 + each * (i as f32 + 0.5));
        c.moon_face(middle - 23.0, row + 16.0, 46.0, face.lit, face.right);
        let day: String = l.weekday(calendar(at - DAY).2).chars().take(3).collect();
        c.text(&day, middle, row + 68.0, 28.0, 22.0, if i == 0 { Weight::Bold } else { Weight::Medium }, Align::Middle);
    }
}

#[cfg(test)]
mod tests {
    use super::super::tests::shown;
    use super::*;
    use crate::app::report::tests::{NOW, stormy};
    use crate::brain::clock_minutes;

    /// 27 August 2019 at this hour, with the moon of that night.
    fn on(hour: u32) -> Report {
        let now = clock_minutes(2019, 7, 27, hour, 0);
        let mut r = stormy();
        r.spans.iter_mut().for_each(|s| s.from += now - NOW);
        Report { now, end: now + 2 * DAY, ..r }
    }

    #[test]
    fn the_next_big_moon_is_told_by_its_day() {
        let r = on(9);
        let moon = r.moon.unwrap();
        let said = |r: &Report, midnight| next_big(r, &moon, midnight).unwrap();
        assert_eq!(said(&r, r.midnight()), "New moon on Thursday");
        let later = r.midnight() + 5 * DAY;
        assert!(said(&r, later).starts_with("Full moon on 1"), "{}", said(&r, later));
        let italian = Report { language: Language::Italian, ..r };
        assert_eq!(said(&italian, italian.midnight()), "Luna nuova giovedì");
        assert!(said(&italian, later).starts_with("Luna piena il 1") && said(&italian, later).ends_with(" settembre"));
    }

    #[test]
    fn it_is_drawn_at_every_hour_with_and_without_a_moon() {
        let page = Ui { page: Page::Sky, ..Ui::default() };
        for hour in 0..24 {
            for clock24 in [true, false] {
                let r = Report { clock24, language: [Language::English, Language::Italian][hour as usize % 2], ..on(hour) };
                let with = shown(&r, page).0;
                let without = Report { moon: None, ..r };
                assert_ne!(with, shown(&without, page).0);
                assert_eq!(sky_page(&without).blocks.len(), 2);
            }
        }
    }

    #[test]
    fn the_words_beside_the_moon_fit() {
        use crate::moon::Phase::*;
        let art = Art::new().unwrap();
        let c = Canvas::new(&art.font, WIDTH, HEIGHT).unwrap();
        for l in [Language::English, Language::Italian] {
            let fits = |text: &str, size, w| assert!(art.font.has(text) && c.fitting(text, WIDE - 172.0, size, w).is_some(), "{text}");
            for (phase, more) in [New, Crescent, Quarter, Gibbous, Full].into_iter().flat_map(|p| [(p, true), (p, false)]) {
                fits(l.moon(phase, more), 28.0, Weight::Bold);
            }
            (0..=100).for_each(|p| fits(&l.lit(p), 23.0, Weight::Medium));
            for (month, day) in (0..12).flat_map(|m| (1..=31).map(move |d| (m, d))) {
                fits(&l.moon_on(Full, false, (month, day, 2)), 23.0, Weight::Medium);
                fits(&l.moon_on(New, true, (month, day, day as usize % 7)), 23.0, Weight::Medium);
            }
            for clock24 in [true, false] {
                let r = Report { clock24, ..stormy() };
                (0..24).for_each(|h| [true, false].iter().for_each(|&up| fits(&l.moon_turns(up, &r.time(h * 60 + 47)), 23.0, Weight::Medium)));
            }
        }
    }
}
