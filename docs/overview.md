# The mod in short

How the mod works, what its weather is like, and what to keep in mind when changing it. Start here. The details are
in [weather.md](weather.md) (how it plays), [how-it-works.md](how-it-works.md) (what it does inside the game) and
[development.md](development.md) (building, tests, tools).

State: 1.2.0, not released yet. The seasons haven't been tried in the game so far.

1. [What it does](#what-it-does)
2. [How a weather is drawn](#how-a-weather-is-drawn)
3. [Seasons](#seasons)
4. [The plan and the clock](#the-plan-and-the-clock)
5. [What the weather is like: a simulation](#what-the-weather-is-like-a-simulation)
6. [Examples](#examples)
7. [Rules that must hold](#rules-that-must-hold)
8. [Where to change what](#where-to-change-what)

## What it does

The mod makes all the weather in free roam. It draws it days ahead, writes that down as a plan, and moves the game's
sky along the plan. The phone, the alerts, the schedule file and a night's sleep all read the same plan, so what they
tell is what comes. Missions keep their own weather.

```
settings ───────► engine ─────► plan ──┬─► the sky              runtime.rs, fade.rs
(config.rs,       (brain.rs,           ├─► Weather+, alerts     app/
 settings.rs)      flow.rs)            ├─► the game's own app   phone.rs
                    ▲     ▲            ├─► the schedule file    schedule.rs
game's clock ───────┘     │            └─► kept over restarts   state.rs
(clock.rs, skip.rs)       │
                       seasons ──────► sunrise and sunset       sun.rs
                       (season.rs)
```

`Runtime::frame` in `src/runtime.rs` runs every frame on the game's script thread: it looks at the game (mission,
clock, sky), lets the engine decide (`Engine::tick` gives an `Act`), and does that.

| Time | |
|---|---|
| In-game day | About 2 hours of play, uneven from hour to hour |
| In-game hour | About 5 minutes of play |
| Weather minute | What the engine counts in: 30 to a minute of play, 2.5 to an in-game minute, 3,600 to an in-game day |

## How a weather is drawn

Weather comes in **spells**. A spell sets which weathers are likely, not which ones come.

| Spell | Share of a year | Lasts | Weather in it |
|---|---|---|---|
| Fair | 23% | 20 min to 3 h of play | Long sunny or clear stretches, a few clouds or haze |
| Light | 18% | the same | Sun and clouds by turns |
| Changeable | 34% | the same | Anything from sun to thunderstorms |
| Storm system | 17% | the same | Overcast, rain, thunder, storms, now and then a hurricane |
| Long: rainy, grey or sunny | 8% | half an in-game day to two | A few weathers of one sort, by turns |

After a fair or light spell comes a changeable one or a storm system. A long spell comes about once in 10 days.

When a weather is over, the next one is drawn in this order:

1. **Spell.** If it is over too, a new one is drawn.
2. **Storm out of the sun.** Now and then a sunny sky goes straight into a storm or heavy rain.
3. **Alone or mixed.** About one weather in three is a mix of two (`mixes`).
4. **Out of the sky before.** After a mix, the next sky keeps one of its two weathers in 78 to 100% of the cases.
5. **Which weather.** There are 24 kinds. The odds are the spell's table × the season × the hour of the day × how close
   it is to the weather before. Clouds mostly come before rain, and rain eases off before the sun is back.
6. **Version.** The game has most kinds in several versions: general, seasonal, cool, thin, thick. One is drawn that
   goes with the season and the air of the spell.
7. **Length, shares and fade.** Usually 8 to 24 minutes of play. The shares of a mix wander while it lasts. A typical
   fade takes about 6 minutes, a quick one 2.5, one in nine 10 to 24, and a longer way takes longer.

The hour counts: mist towards dawn, fog overnight, haze at midday, thunderstorms in the afternoon. The
[season](#seasons) moves the odds in steps 1, 2, 5 and 6. The rest is the same all year.

## Seasons

Winter, spring, summer and autumn follow each other, 14 in-game days each, a day being about two hours of play. The
first is that of the story's chapter. From there they go on by themselves (`src/season.rs`).

| Season | What it is like |
|---|---|
| Winter | Mostly fair and easy to foretell. Rain comes in bands, often with clear cool days behind it. Mist and fog |
| Spring | Mild and changeable: showers, and sun in between |
| Summer | Hot and sunny, with a storm every couple of days, many of them straight out of the sun |
| Autumn | The wettest and the hardest to foretell, often grey, with some sun in between |

* **Odds, not rules.** A season adds to the odds or takes from them (`Climate`): sun, storm systems, long spells, storms
  out of the sun, restless forecasts, cooler air, and each of the 24 kinds. Rain, storms and sun can come at any
  time. Only the versions that the game made for one season keep to it. For the winter it made no showers out of a clear
  or a mixed sky, so spring's come then, as a rare thing.
* **Soft borders.** Around each change, for a tenth to a quarter of a season to either side, both seasons count.
* **No two years are alike.** Each season has a mood: calmer or stormier, sunnier or greyer than others of its name.
* **Cold fronts.** In winter about every other band of rain or thunder ends in a settled sunny spell with cooler air. An
  alert tells of the first one.
* **Heat waves** in some summers, **late summer days** in the middle of some autumns (`Stretch`): about three days in a
  row on which sun and heat are much likelier, and storms less. Behind a heat wave a storm is likelier. These are odds,
  too: a storm can break them early.
* **Hurricanes** and tropical storms are likeliest from late summer to the middle of autumn (`tropics`), and rare but
  possible in the rest of the year. Over a year there is a hurricane about every 85 hours of play and a tropical storm
  about every 45, with other settings for the spells as well (`Climate::with_tropics`).
* **Sunrise and sunset** move by some minutes a day, from 7:10 and 17:45 in the middle of winter to 6:26 and 20:29 in the
  middle of summer (`src/sun.rs`). Whether the game leaves these times alone hasn't been seen in play yet. The log
  tells, in lines that begin with "the sun:".
* **In Weather+:** a page for the season there is, and "How summer was" for the one that is over, with a short alert. The
  days for that are kept in a file of their own, `VarIableWeather.days` (`src/app/recap.rs`). Nothing in the plan goes
  by it.
* **What stays the same all year:** how the spells work, how long everything lasts, the mixes and the fades.
* **Settings:** `seasons`, `season_days`, `first_season`, `sun_times`, `alert_season`.

## The plan and the clock

* **Today and tomorrow are sure.** Behind them are six days of draft. At each midnight one more day becomes sure, and
  some of the draft may be drawn anew, the last days most often. There are steady and restless periods for that,
  more steady ones in winter and more restless ones in autumn.
* **The chances** for the draft days are counted: a copy of the engine plays them 240 times.
* **The plan goes by the game's clock.** A weather planned for 15:00 comes at 15:00, however fast that clock runs.
* **Sleep** moves the weather on. **A loaded save** or a mission that sets the clock leaves the plan at its hours.
* **Missions.** The mod steps aside once a mission sets its own weather. Afterwards it keeps the mission's sky for a
  moment, and then fades to what the plan has.
* **Restarts, updates, new settings.** `VarIableWeather.state` keeps the plan. New settings count from the draft on.

## What the weather is like: a simulation

4,000 years, which are 224,000 in-game days, with the default settings, played by the mod's own engine without the game.
A mix counts for both of its weathers, by their shares.

| Share of the time | Winter | Spring | Summer | Autumn | Year |
|---|---|---|---|---|---|
| Sunny, clear, high pressure | 44% | 34% | 36% | 25% | 35% |
| Clouds and haze | 21% | 24% | 21% | 17% | 21% |
| Overcast | 17% | 16% | 13% | 20% | 17% |
| Mist and fog | 5% | 4% | 1% | 5% | 4% |
| Drizzle and showers | 5% | 12% | 9% | 14% | 10% |
| Rain and heavy rain | 5% | 6% | 8% | 12% | 8% |
| Thunder and storms | 2% | 4.5% | 11% | 8.5% | 6.5% |

| Of a season's 14 days | Winter | Spring | Summer | Autumn | Year |
|---|---|---|---|---|---|
| With a storm or heavy rain at some time | 2 (0 to 5) | 4 (2 to 7) | 8 (4 to 11) | 7 (4 to 10) | 5 (2 to 9) |
| Without any rain | 8 (4 to 10) | 4 (2 to 7) | 3 (1 to 6) | 3 (1 to 5) | 4 (1 to 8) |
| Sunny for half of the daytime or more | 6 (4 to 9) | 4 (2 to 7) | 5 (3 to 7) | 3 (1 to 5) | 5 (2 to 8) |
| Without sun in the daytime | 2 (1 to 4) | 3 (2 to 6) | 4 (2 to 6) | 6 (4 to 9) | 4 (1 to 7) |

| | Winter | Spring | Summer | Autumn | Year |
|---|---|---|---|---|---|
| Hours of rain a day | 3 | 5½ | 7½ | 8½ | 6 |
| Storms and heavy rain straight out of the sun, in a season | 1.2 | 2 | 3.5 | 1.7 | 2 |
| Days with fog | 6% | 5% | 2% | 9% | 6% |
| Days of 32 °C or more | 1% | 2% | 58% | 12% | 18% |
| Hours of play from one tropical storm to the next | 130 | 85 | 30 | 27 | 45 |
| Hours of play from one hurricane to the next | 420 | 340 | 52 | 46 | 85 |
| Seasons with a hurricane | 6% | 8% | 41% | 46% | 25% |
| Warmest hours of its sunny weathers | 25 to 28 °C | 28 to 29 °C | 32 to 34 °C | 29 to 32 °C | |

| Now and then | How often | What it is like |
|---|---|---|
| A cold front | In 8 winters of 10 | A band of rain or thunder, then a settled sunny spell in cooler air |
| A heat wave | In more than half of the summers | About three days. Open sky for 59% of the time, 32 °C or more on 85% of its days and 34 °C on 45%, a storm or heavy rain on one in five. On the day behind it there is one in 7 of 10 cases |
| Late summer days | In 4 autumns of 10 | About three days. Open sky for 57% of the time, 32 °C or more on 40% of its days |
| A shower out of an open sky in winter | In 4 winters of 10 | A short, light one. The other seasons have about two each |

The number of days is the usual one, and in brackets is what eight in ten seasons have. Rain and storms count from 35% of
the sky, sun from half of it, daytime is 8:00 to 20:00. The warmest hours are read from the game's own curves, not
simulated. The sky changes six or seven times a day and is on the move for about a third of the time. A year of 14-day
seasons is about 112 hours of play.

## Examples

All of these but one came up in one simulated run of two years, picked out of 400 because it has cold fronts, a heat
wave, late summer days and hurricanes. More than half of all pairs of years lack one of these.

### Two years at a glance

One sign for each in-game day, by the strongest weather in it: 🌀 hurricane, ⛈️ a storm or heavy rain at some time, 🌧️ rain
for half of the daytime, 🌦️ an hour of rain or more. Without those, what there was most of in the daytime: ☀️ open sky,
⛅ some clouds or haze, ☁️ overcast, 🌫️ mist or fog.

| Year | Season | Days 1 to 14 |
|---|---|---|
| 1 | A winter like most, with cold fronts (6 and 8) | ⛅ 🌦️ ⛅ 🌦️ 🌦️ 🌧️ ⛅ ⛈️ ☁️ ☀️ 🌦️ ⛈️ ☀️ ☀️ |
| 1 | A spring like most | ⛅ ⛅ 🌦️ ⛈️ ⛈️ ⛈️ 🌦️ ⛅ 🌦️ ☀️ ☀️ 🌧️ ⛈️ ⛈️ |
| 1 | A summer like most, with a hurricane (11) | 🌦️ 🌦️ ⛈️ 🌧️ 🌦️ 🌦️ 🌦️ ⛅ ⛈️ ⛈️ 🌀 🌦️ ⛈️ ☀️ |
| 1 | A stormy autumn, with late summer days (5 to 7) | ⛈️ ⛈️ ⛈️ ☀️ ☀️ ☀️ ⛅ ☀️ ⛈️ ⛈️ 🌫️ ⛈️ ☀️ 🌧️ |
| 2 | A sunny winter, with cold fronts (1 and 13) | 🌦️ 🌦️ ⛅ ☀️ ☁️ ☁️ ☀️ ☁️ ☀️ ⛈️ 🌦️ 🌦️ ☀️ ☀️ |
| 2 | A sunny spring | ☀️ 🌦️ ⛈️ ⛈️ ⛈️ 🌦️ 🌦️ 🌦️ 🌦️ ☁️ 🌫️ ⛅ 🌦️ ⛅ |
| 2 | A summer like most, with a heat wave (7 to 9) and a hurricane (11) | ⛈️ ⛈️ ⛈️ 🌦️ ⛈️ ⛈️ ☀️ ☀️ ☀️ ⛈️ 🌀 ☀️ ⛈️ 🌦️ |
| 2 | A sunny autumn, with late summer days (7 and 8) | ⛈️ ⛈️ ⛈️ ⛈️ ⛅ ⛈️ ⛈️ ☀️ ☀️ 🌦️ 🌦️ ☀️ ⛈️ 🌦️ |

### Day by day

The times are in-game, and are when the sky begins to turn. A typical change then takes about an in-game hour. The first
weather is the one at midnight. `Clouds + Clear (36%)` is a mix with 36% clear sky. `(23 to 82%)` means that the second
weather grows from 23 to 82% while the mix lasts. Only the example of the cold front names the versions. *Warmest* is
the highest temperature of each day, in °C.

**Winter**

| Year, day | | Warmest | |
|---|---|---|---|
| 2, 4 | Settled and sunny | 25° | Clear → 01:30 Scattered clouds → 04:00 High pressure → 14:50 Scattered clouds + Dark overcast (22%) → 17:40 High pressure |
| 1, 2 | Fog in the morning, a short shower, then sun | 25° | Light overcast + Mixed sky (41%) → 01:00 Light overcast → 05:00 Fog → 10:40 Shower → 12:20 Clouds → 15:30 High pressure |
| 2, 6 | Grey and dry | 28° | Overcast + Light overcast (32%) → 03:50 Overcast → 05:50 Misty → 09:20 Dark overcast → 11:40 Overcast → 14:40 Misty → 17:00 Clouds → 19:00 Light overcast → 21:00 High pressure + Clouds (5%) |
| 1, 8 | A cold front, with the versions named: heavy rain, then clear air | 25° | Scattered clouds (winter) → 00:10 High pressure (cool) → 05:40 Scattered clouds (winter) → 08:40 Heavy rain → 12:30 Heavy rain + Clear (winter) (48%) → 16:50 Clear (winter) → 19:20 High pressure (cool) → 21:10 Mixed sky (winter) |
|  | A shower out of a clear sky, rare in winter (from another run) | 28° | Scattered clouds → 01:20 Misty → 04:50 Clouds → 06:50 Clear-sky shower → 08:00 Overcast → 10:50 Misty → 13:50 Sunny + Misty (29%) → 19:00 Sunny → 21:20 Clear |

**Spring**

| Year, day | | Warmest | |
|---|---|---|---|
| 1, 11 | Sunny, clouds in the evening | 28° | High pressure → 04:50 Clear → 15:20 Scattered clouds → 20:40 Dark overcast + Scattered clouds (37%) → 22:20 Scattered clouds |
| 2, 12 | Sun and clouds by turns | 28° | Clear → 04:00 Clouds + Clear (57 to 24%) → 08:50 Clouds → 11:40 Sunny + Clouds (27 to 10%) → 15:20 Sunny → 17:10 Scattered clouds + Sunny (4%) → 19:20 Scattered clouds → 21:30 Sunny |
| 1, 12 | Showers until the evening | 25° | Drizzle → 03:10 Shower → 06:10 Clear-sky shower → 09:50 Shower → 16:30 Rain + Shower (40%) → 19:40 Light overcast → 22:10 Clear |
| 1, 13 | Clouds that build up to thunder, then sun | 28° | Misty → 02:00 Overcast + Misty (47%) → 04:10 Clear → 05:50 Clouds → 07:40 Overcast → 10:50 Dark overcast → 14:00 Thunder + Dark overcast (17%) → 16:00 Thunder + Sunny (19%) → 17:40 Sunny → 21:40 High pressure |

**Summer**

| Year, day | | Warmest | |
|---|---|---|---|
| 1, 6 | Showers in the morning and in the evening, sun between them | 32° | Clouds → 00:10 Scattered clouds → 03:40 Overcast → 05:30 Clear-sky shower → 07:30 Mixed sky → 09:20 High pressure → 15:50 Clouds → 19:00 Clear-sky shower → 22:10 Rain + Clear-sky shower (54%) |
| 1, 3 | A storm out of a clear sky, gone in three hours | 31° | Clear + High pressure (21%) → 04:10 High pressure → 07:30 Scattered clouds → 10:40 Clear → 13:40 Clear + Thunder (34 to 60%) → 16:40 Heat haze + Clear (15%) → 19:00 Heat haze → 22:30 Mixed sky |
| 1, 9 | Hot and sunny, heavy rain in the evening | 34° | Sunny → 02:50 Scattered clouds + Sunny (32%) → 04:30 Scattered clouds → 06:30 Sunny + Scattered clouds (38%) → 10:50 Sunny + Mixed-sky shower (17 to 30%) → 13:50 Sunny → 16:30 Heavy rain → 23:20 Shower |
| 2, 7 to 10 | A heat wave, and the storm that ends it | 32°, 33°, 33°, 32° | Sunny → 01:10 Clear → 02:30 Heat haze → 05:10 Sunny → 10:30 Heat haze → 13:10 Clear → 21:50 Clear + Heavy mixed sky (68 to 36%) → *next day* 07:50 Sunny → 10:30 Heat haze → 12:30 Sunny + Heat haze (19%) → 20:00 Sunny → *next day* 01:20 Clear → 07:10 Sunny → 13:20 Heat haze → 19:50 Sunny + Heat haze (36%) → 23:10 Scattered clouds + Sunny (38%) → *next day* 00:50 Scattered clouds + Clouds (22%) → 02:30 Scattered clouds → 05:00 Clear → 10:00 Clear + Thunderstorm (32 to 74%) → 13:50 Thunderstorm + Sunny (17%) → 17:00 Thunderstorm + Clear (20%) → 21:20 Clear → 23:30 Sunny |
| 2, 11 | A hurricane, on the day after that | 29° | Sunny → 03:10 Sunny + Thunderstorm (61 to 86%) → 05:50 Thunderstorm → 07:30 Thunderstorm + Tropical storm (49%) → 11:10 Hurricane → 20:50 Clouds → 23:20 Clear |

**Autumn**

| Year, day | | Warmest | |
|---|---|---|---|
| 1, 11 | Misty until the afternoon | 28° | Misty → 01:30 Misty + Light overcast (44%) → 03:40 Misty + Overcast (30%) → 06:20 Misty → 15:30 Overcast → 18:10 Scattered clouds → 23:20 Dark overcast |
| 2, 13 | Rain all day | 25° | Overcast → 00:20 Drizzle → 05:10 Rain → 20:20 Heavy rain + Rain (45 to 35%) → 22:50 Clouds |
| 1, 12 | Sun at noon, thunder in the evening | 31° | Dark overcast → 06:40 Clouds → 09:50 Sunny → 13:20 Heavy mixed sky + Sunny (21%) → 15:00 Heavy mixed sky → 17:10 Dark overcast → 20:50 Thunder and lightning + Thunderstorm (27%) |
| 1, 3 | A tropical storm in the afternoon | 32° | Dark overcast → 05:50 Clouds → 14:40 Tropical storm → 19:00 Thunder and lightning + Tropical storm (35%) → 21:50 Clear + High pressure (41%) |
| 1, 5 to 7 | Late summer days | 29°, 32°, 28° | Scattered clouds → 12:50 High pressure → 23:00 Clear → *next day* 09:40 Sunny → 19:10 Scattered clouds → 23:50 Clear → *next day* 06:40 Sunny → 11:20 Clouds → 14:30 Clear + Clouds (54 to 41%) → 20:20 Scattered clouds + Clear (5%) → 22:20 Scattered clouds |

## Rules that must hold

1. **What is sure doesn't move.** No update and no setting changes today and tomorrow. Only "New forecast" in the
   app, deleting the state file, or a weather that this game lacks does.
2. **Odds, not hard rules.** Unlikely things stay possible, in every season. Two exceptions: fair and light spells have
   no rain or storm of their own, only in a mix, and the versions made for one season come only in it
   (but winter borrows spring's showers out of an open sky).
3. **Side effects don't change how common a weather is.** Mixes, skies that grow out of each other, versions, redrawn
   days and restless periods leave the shares as the spells' tables and the season have them. `FITTED` in `src/flow.rs`
   makes up for the mixes, and doesn't know the seasons.
4. **Nothing told is made up.** App, alerts and schedule read the plan. Chances are counted with the engine's own rules.
5. **The sky never jumps in plain sight.** All of it fades, and the sun gets its new times when it doesn't show. Only
   loading and dark screens are instant.
6. **Missions keep their weather,** and the game's own sunrise and sunset.
7. **Every state file from 1.0.0 on can be read.** Something new gets a line of its own, and a value for when it is
   missing. The seasons need one line: moods, borders and heat waves follow from the season's number.
8. **The engine makes no game calls.** `brain.rs`, `flow.rs`, `season.rs` and what the app tells are tested without the
   game.
9. **The game's memory is checked first.** Where the bytes aren't those of 1.0.2.1, that feature switches off.
10. **Nothing slow on the script thread.** The app is drawn on a thread of its own, and long work goes in small parts.
11. **Everything the player reads is in English and Italian** (`src/app/words.rs`).

## Where to change what

| To change | Look at | And then |
|---|---|---|
| How likely a weather is in a spell, or by the hour | `base_weight`, `hour_percent` in `src/brain.rs` | The new shares go into the test `each_weather_is_as_common_as_without_all_that`, and `FITTED` in `src/flow.rs` is fitted by simulating until it passes. Raise `ODDS` there, which redraws the draft |
| Which spell comes, and how often | `draw_spell_kind`, `draw_long` in `src/brain.rs` | Raise `ODDS`, simulate |
| What follows what, mixes, storms out of the sun | `src/flow.rs`, `draw_on` and `draw_storm` in `src/brain.rs` | The same as in the first line |
| What a season is like | `Climate::made_of`, `percent`, `tropics`, `Stretch` in `src/season.rs` | `examples/seasons.rs`: what it says goes into `Cycle::against_the_year`, `USUAL` in `src/app/recap.rs` and the table in `weather.md`. Raise `ODDS`. `FITTED` stays |
| Sunrise and sunset | `sun_at` in `src/season.rs`, `src/sun.rs` | Look at the log's lines "the sun:" in the game |
| How long weathers and fades last | `weather_minutes`, `fade_ms` in `src/brain.rs` | `examples/clock_speeds.rs` |
| The versions of a weather | `GAME_TYPE_NAMES` in `src/brain.rs` | A curve in `src/heat.rs`, the names in `weather.md`, raise `ODDS` |
| How sure the days are | `REDRAWN`, `Unrest` in `src/brain.rs` | Never let it depend on the weather: that would make some weathers rarer |
| A setting | `src/config.rs`, `VarIableWeather.ini` | For the phone: `src/settings.rs`, `src/app/pages/settings.rs`. If the weather goes by it: `Tuning::words` |
| An alert | `src/app/alerts.rs` | Its switch, as a setting. `examples/alerts.rs` counts them |
| A page of Weather+ | `src/app/pages/` | `examples/app_pages.rs` draws them as pictures |
| What is saved | `src/state.rs`, `Saved` in `src/brain.rs` | A test with an old file |

For each change: `cargo test --release`, a line in `CHANGELOG.md`, and the figures and examples here and in `weather.md`
if they moved. `examples/simulate.rs` shows the shares of the time for any settings, without seasons, and
`examples/seasons.rs` those of each season.
