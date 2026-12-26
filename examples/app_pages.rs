//! Draws the pages of the mod's phone app, Weather+, as pictures of the phone's screen (no game is
//! started): `cargo run --release --example app_pages -- <folder> [it]`

#[cfg(target_os = "linux")]
fn main() {
    linux::main();
}

#[cfg(not(target_os = "linux"))]
fn main() {
    println!("The app is for PengVIn, on Linux.");
}

#[cfg(target_os = "linux")]
mod linux {
    use VarIableWeather::app::alerts::{Alerts, Past, Told};
    use VarIableWeather::app::draw::{Font, HEIGHT, WIDTH, tile};
    use VarIableWeather::app::pages::{self, Art};
    use VarIableWeather::app::report::{DAY, HOURS, Report, Sky, Span, Whose};
    use VarIableWeather::app::words::Language;
    use VarIableWeather::app::{Card, Page, Ui};
    use VarIableWeather::brain::Kind::{self, *};
    use VarIableWeather::brain::{clock_minutes, joaat};
    use VarIableWeather::config::Config;
    use VarIableWeather::heat::{ByHour, Heat};
    use VarIableWeather::moon::Moon;

    type Part = (i64, Kind, Option<(Kind, u8)>, i32);

    /// A report from `now` on (minutes of the day), with these weathers from so many minutes on.
    fn report(now: i64, parts: &[Part]) -> Report {
        // 27 August 2019, a Tuesday.
        let now = clock_minutes(2019, 7, 27, 0, 0) + now;
        let spans: Vec<Span> = parts
            .iter()
            .map(|&(min, kind, mix, t)| Span { from: now + min, play: min / 12, sky: Some(Sky { kind, mix, heat: Some(Heat::Now(t)) }), spell: None })
            .collect();
        Report {
            language: Language::kept(),
            place: Some("Vice-Dale County".into()),
            now,
            clock24: true,
            metric: true,
            sun: (6 * 60 + 50, 19 * 60 + 30),
            wind: Some(24),
            whose: Whose::Mod,
            sky: spans[0].sky.clone(),
            spans,
            end: now + (HOURS * 60.0) as i64,
            alerts: None,
            // As the real one was then.
            moon: Some(Moon { speed: 0.966_104_4, lean: 180.0, beside: -0.5, sway: 0.0, sways: 0.0 }),
        }
    }

    /// The same with the temperatures of summer, which go with the hours.
    fn summer(mut r: Report, fahrenheit: bool) -> Report {
        let of = |k: Kind| {
            let name = match k {
                Sunny => "am_sunny_su",
                HighPressure => "am_highpressure_su",
                Clear => "am_clear_su",
                ScatteredClouds => "am_scattered_clouds_su",
                Clouds => "am_clouds_su",
                Haze => "am_haze_su",
                Thunderstorm => "am_thunder_storm_su",
                Fog => "am_fog",
                Rain | HeavyRain | TropicalStorm | Hurricane => "am_rain",
                _ => "am_shower_su",
            };
            joaat(name)
        };
        for sky in r.spans.iter_mut().filter_map(|s| s.sky.as_mut()) {
            sky.heat = ByHour::new(of(sky.kind), sky.mix.map(|(k, share)| (of(k), share)), 0, fahrenheit).map(Heat::ByHour);
        }
        r.sky = r.spans[0].sky.clone();
        r
    }

    pub fn main() {
        let folder = std::path::PathBuf::from(std::env::args().nth(1).expect("a folder for the pictures"));
        if std::env::args().nth(2).as_deref() == Some("it") {
            Language::Italian.keep();
        }
        std::fs::create_dir_all(&folder).expect("make the folder");
        let evening = [
            (0, Thunderstorm, Some((Thunder, 44)), 28),
            (30, Clouds, Some((Drizzle, 38)), 30),
            (79, ScatteredClouds, None, 31),
            (153, Clear, None, 26),
            (244, Clouds, Some((Haze, 15)), 24),
            (428, Clear, Some((Clouds, 43)), 29),
            (686, Clear, None, 26),
            (840, Overcast, None, 27),
            (971, Drizzle, Some((Thunder, 11)), 26),
            (1_132, Sunny, None, 29),
            (1_255, HighPressure, None, 28),
            (1_489, Sunny, None, 30),
            (1_700, Clear, None, 26),
        ];
        let storm = report(18 * 60 + 3, &evening);
        let hurricane = report(
            15 * 60 + 20,
            &[
                (0, DarkOvercast, None, 27),
                (55, Rain, Some((HeavyRain, 30)), 25),
                (160, Thunderstorm, None, 24),
                (300, TropicalStorm, None, 23),
                (1_010, Hurricane, None, 22),
                (1_130, HeavyRain, None, 22),
                (1_300, Overcast, None, 24),
            ],
        );
        let sunny = report(11 * 60 + 40, &[(0, Sunny, None, 31), (500, Clear, None, 27), (1_300, ScatteredClouds, Some((Sunny, 40)), 30), (1_700, Haze, None, 33)]);
        let night = report(23 * 60 + 12, &[(0, Clear, Some((Clouds, 25)), 22), (300, Fog, None, 20), (560, Sunny, None, 27), (1_100, ShowerMixed, None, 24)]);
        let rainy_night = report(60 + 5, &[(0, HeavyRain, None, 21), (90, Shower, Some((Clouds, 20)), 21), (1_500, Overcast, None, 20)]);
        let half = Report { clock24: false, metric: false, place: None, ..report(18 * 60 + 3, &evening) };
        let mission = Report { whose: Whose::Mission, sky: Some(Sky { kind: Rain, mix: None, heat: Some(Heat::Now(25)) }), spans: Vec::new(), ..report(18 * 60 + 3, &evening) };

        // Every kind, and two that came the day before.
        let samples = Alerts::samples(&storm);
        let told = |i: usize, ago: i64| Told { at: storm.now - ago, alert: samples[i].clone() };
        let past = |told: Vec<Told>| Some(Past { told, unseen: true });
        let alerts = Report { alerts: past(vec![told(0, 25), told(3, 190), told(7, 300), told(9, 660), told(6, 1_300), told(9, 660 + DAY)]), ..storm.clone() };
        let all = Report { alerts: past((0..samples.len()).map(|i| told(i, i as i64 * 41)).collect()), ..half.clone() };
        let no_alerts = Report { alerts: past(Vec::new()), ..storm.clone() };

        let warm = [&storm, &sunny, &night, &hurricane].map(|r| summer(r.clone(), false));
        let warm_half = summer(half.clone(), true);
        // The moon by day, up in the evening, late in the night, and full.
        let on = |days: i64, hour: i64| {
            let mut r = report(hour * 60 + 12, &[(0, Clear, Some((Clouds, 25)), 22), (300, Sunny, None, 27), (1_100, Clear, None, 24)]);
            r.now += days * DAY;
            r.end += days * DAY;
            r.spans.iter_mut().for_each(|s| s.from += days * DAY);
            r
        };
        let moons = [on(9, 16), on(11, 21), on(-4, 22), on(-4, 26), on(18, 22), on(-4, 9)];
        let no_moon = Report { moon: None, ..storm.clone() };
        let at = |page, card| Ui { page, card, ..Ui::default() };
        let mut off = Config::default();
        off.alerts.on = false;
        let pages: [(&str, Option<&Report>, Ui); 55] = [
            ("now", Some(&storm), at(Page::Now, Card::Rain)),
            ("now-hours", Some(&storm), at(Page::Now, Card::Hours)),
            ("now-end", Some(&storm), at(Page::Now, Card::Days)),
            ("rain", Some(&storm), at(Page::Rain, Card::Rain)),
            ("rain-end", Some(&storm), Ui { scroll: 9_999.0, ..at(Page::Rain, Card::Rain) }),
            ("hours", Some(&storm), at(Page::Hours, Card::Hours)),
            ("hours-end", Some(&storm), Ui { scroll: 9_999.0, ..at(Page::Hours, Card::Hours) }),
            ("tomorrow", Some(&storm), at(Page::Tomorrow, Card::Days)),
            ("tomorrow-end", Some(&storm), Ui { scroll: 9_999.0, ..at(Page::Tomorrow, Card::Days) }),
            ("warning", Some(&hurricane), at(Page::Now, Card::Warning)),
            ("warning-rain", Some(&hurricane), at(Page::Now, Card::Rain)),
            ("sunny", Some(&sunny), at(Page::Now, Card::Rain)),
            ("sunny-rain", Some(&sunny), at(Page::Rain, Card::Rain)),
            ("night", Some(&night), at(Page::Now, Card::Rain)),
            ("night-rain", Some(&rainy_night), at(Page::Now, Card::Rain)),
            ("half-day-clock", Some(&half), at(Page::Now, Card::Rain)),
            ("half-day-clock-hours", Some(&half), at(Page::Now, Card::Hours)),
            ("half-day-clock-rain", Some(&half), at(Page::Rain, Card::Rain)),
            ("mission", Some(&mission), at(Page::Now, Card::Rain)),
            ("alerts", Some(&alerts), at(Page::Alerts, Card::Rain)),
            ("alerts-all", Some(&all), at(Page::Alerts, Card::Rain)),
            ("alerts-all-end", Some(&all), Ui { scroll: 9_999.0, ..at(Page::Alerts, Card::Rain) }),
            ("alerts-none", Some(&no_alerts), at(Page::Alerts, Card::Rain)),
            ("alerts-off", Some(&storm), at(Page::Alerts, Card::Rain)),
            ("temperature", Some(&warm[0]), at(Page::Temperature, Card::Rain)),
            ("temperature-end", Some(&warm[0]), Ui { scroll: 9_999.0, ..at(Page::Temperature, Card::Rain) }),
            ("temperature-sunny", Some(&warm[1]), at(Page::Temperature, Card::Rain)),
            ("temperature-night", Some(&warm[2]), at(Page::Temperature, Card::Rain)),
            ("half-day-clock-temperature", Some(&warm_half), at(Page::Temperature, Card::Rain)),
            ("sky", Some(&sunny), at(Page::Sky, Card::Rain)),
            ("sky-end", Some(&sunny), Ui { scroll: 9_999.0, ..at(Page::Sky, Card::Rain) }),
            ("sky-night", Some(&night), at(Page::Sky, Card::Rain)),
            ("sky-moon-day", Some(&moons[0]), at(Page::Sky, Card::Rain)),
            ("sky-moon-evening", Some(&moons[1]), at(Page::Sky, Card::Rain)),
            ("sky-moon-to-rise", Some(&moons[2]), at(Page::Sky, Card::Rain)),
            ("sky-moon-late", Some(&moons[3]), at(Page::Sky, Card::Rain)),
            ("sky-moon-full", Some(&moons[4]), at(Page::Sky, Card::Rain)),
            ("sky-moon-morning", Some(&moons[5]), at(Page::Sky, Card::Rain)),
            ("sky-no-moon", Some(&no_moon), at(Page::Sky, Card::Rain)),
            ("half-day-clock-sky", Some(&half), at(Page::Sky, Card::Rain)),
            ("moments", Some(&warm[1]), at(Page::Moments, Card::Rain)),
            ("moments-end", Some(&warm[1]), Ui { scroll: 9_999.0, ..at(Page::Moments, Card::Rain) }),
            ("moments-grey", Some(&warm[3]), at(Page::Moments, Card::Rain)),
            ("moments-night", Some(&half), at(Page::Moments, Card::Rain)),
            ("moments-none", Some(&mission), at(Page::Moments, Card::Rain)),
            ("settings", Some(&storm), at(Page::Settings, Card::Rain)),
            ("settings-new", Some(&sunny), Ui { row: 2, redrawn: true, ..at(Page::Settings, Card::Rain) }),
            ("settings-weather", Some(&storm), Ui { row: 5, ..at(Page::WeatherSettings, Card::Rain) }),
            ("settings-weather-end", Some(&sunny), Ui { row: 9, ..at(Page::WeatherSettings, Card::Rain) }),
            ("settings-weather-first", Some(&night), at(Page::WeatherSettings, Card::Rain)),
            ("settings-alerts", Some(&storm), Ui { row: 2, ..at(Page::AlertSettings, Card::Rain) }),
            ("settings-alerts-middle", Some(&half), Ui { row: 9, ..at(Page::AlertSettings, Card::Rain) }),
            ("settings-alerts-off", Some(&sunny), Ui { settings: off, ..at(Page::AlertSettings, Card::Rain) }),
            ("settings-unsaved", Some(&night), Ui { row: 16, unsaved: true, ..at(Page::AlertSettings, Card::Rain) }),
            ("not-running", None, Ui::default()),
        ];
        let mut art = Art::new().expect("the font");
        for (name, report, mut ui) in pages {
            let began = std::time::Instant::now();
            let picture = pages::draw(&mut art, report, &mut ui).expect("the page");
            let ms = began.elapsed().as_secs_f32() * 1_000.0;
            save(&folder.join(format!("{name}.png")), WIDTH, HEIGHT, picture.bytes());
            println!("{name}: {ms:.1} ms, down {} of {}", ui.scroll, ui.most);
        }
        let icon = tile(&Font::new().expect("the font"), 256).expect("the icon");
        save(&folder.join("icon.png"), 256, 256, &icon);
    }

    /// (Straight alpha, as the phone takes it.)
    fn save(path: &std::path::Path, width: u32, height: u32, rgba: &[u8]) {
        let mut map = tiny_skia::Pixmap::new(width, height).expect("a size");
        for (to, p) in map.pixels_mut().iter_mut().zip(rgba.as_chunks::<4>().0) {
            *to = tiny_skia::ColorU8::from_rgba(p[0], p[1], p[2], p[3]).premultiply();
        }
        map.save_png(path).expect("write the picture");
    }
}
