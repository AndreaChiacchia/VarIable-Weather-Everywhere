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
| Storm system | 17% | the same | Overcast, rain, thunder, storms, a rare hurricane |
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
7. **Length, shares and fade.** Usually 8 to 24 minutes of play. The shares of a mix wander while it lasts. The fade
   takes 2.5 to 24 minutes, a longer way longer.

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
| Autumn | Grey, wet, and the hardest to foretell |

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
  possible in the rest of the year.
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
| Sunny, clear, high pressure | 44% | 34% | 36% | 21% | 34% |
| Clouds and haze | 21% | 24% | 21% | 16% | 21% |
| Overcast | 17% | 16% | 13% | 23% | 17% |
| Mist and fog | 5% | 4% | 1% | 5% | 4% |
| Drizzle and showers | 6% | 12% | 10% | 15% | 10% |
| Rain and heavy rain | 5% | 6% | 9% | 13% | 8% |
| Thunder and storms | 2% | 4.5% | 10% | 8% | 6% |

| Of a season's 14 days | Winter | Spring | Summer | Autumn | Year |
|---|---|---|---|---|---|
| With a storm or heavy rain at some time | 2 (0 to 5) | 4 (2 to 7) | 8 (4 to 11) | 7 (4 to 10) | 5 (2 to 9) |
| Without any rain | 8 (5 to 10) | 4 (2 to 7) | 3 (1 to 6) | 2 (0 to 5) | 4 (1 to 8) |
| Sunny for half of the daytime or more | 6 (4 to 9) | 4 (2 to 7) | 5 (2 to 7) | 3 (1 to 5) | 5 (2 to 7) |
| Without sun in the daytime | 2 (1 to 4) | 3 (1 to 6) | 4 (2 to 6) | 7 (5 to 10) | 4 (1 to 8) |

| | Winter | Spring | Summer | Autumn | Year |
|---|---|---|---|---|---|
| Hours of rain a day | 3 | 5½ | 7½ | 9 | 6 |
| Storms and heavy rain straight out of the sun, in a season | 1.2 | 2 | 3.5 | 1.5 | 2 |
| Days with fog | 6% | 5% | 2% | 10% | 6% |
| Days with a tropical storm | 2% | 2% | 6% | 7% | 4% |
| Days of 32 °C or more | 1% | 2% | 58% | 11% | 18% |
| Seasons with a hurricane | 2% | 3% | 16% | 22% | 11% |
| Warmest hours of its sunny weathers | 25 to 28 °C | 28 to 29 °C | 32 to 34 °C | 29 to 32 °C | |

| Now and then | How often | What it is like |
|---|---|---|
| A cold front | In 8 winters of 10 | A band of rain or thunder, then a settled sunny spell in cooler air |
| A heat wave | In more than half of the summers | About three days. Open sky for 59% of the time, 32 °C or more on 85% of its days and 34 °C on 45%, a storm or heavy rain on one in five. On the day behind it there is one in 7 of 10 cases |
| Late summer days | In 4 autumns of 10 | About three days. Open sky for 55% of the time, 32 °C or more on 38% of its days |
| A shower out of an open sky in winter | In 4 winters of 10 | A short, light one. The other seasons have about two each |

The number of days is the usual one, and in brackets is what eight in ten seasons have. Rain and storms count from 35% of
the sky, sun from half of it, daytime is 8:00 to 20:00. The warmest hours are read from the game's own curves, not
simulated. The sky changes six or seven times a day.

## Examples

All of these but one came up in one simulated run of two years, picked out of 600 because it has a cold front, a heat
wave, late summer days and a hurricane. Most pairs of years have only some of these.

### Two years at a glance

One sign for each in-game day, by the strongest weather in it: 🌀 hurricane, ⛈️ a storm or heavy rain at some time, 🌧️ rain
for half of the daytime, 🌦️ an hour of rain or more. Without those, what there was most of in the daytime: ☀️ open sky,
⛅ some clouds or haze, ☁️ overcast, 🌫️ mist or fog.

| Year | Season | Days 1 to 14 |
|---|---|---|
| 1 | A sunny winter | ⛈️ 🌦️ ☀️ ☀️ ⛅ ⛅ ☁️ ☀️ ☀️ ☀️ 🌦️ 🌦️ ☁️ 🌦️ |
| 1 | A stormy spring | ⛈️ ☀️ ⛅ ☀️ 🌦️ 🌦️ 🌦️ ☀️ ⛈️ ⛈️ ⛈️ 🌦️ 🌦️ ⛈️ |
| 1 | A stormy summer | ⛈️ 🌦️ ⛈️ ⛈️ ⛈️ 🌦️ ⛈️ ⛈️ ⛈️ 🌧️ ⛈️ ⛈️ ⛈️ 🌦️ |
| 1 | An autumn like most, with late summer days (8 to 10) | 🌦️ ⛈️ ⛈️ ⛈️ 🌦️ ⛈️ ☁️ ☀️ ☀️ ☀️ ☀️ ⛈️ 🌧️ 🌧️ |
| 2 | A stormy winter, with a cold front (11) | 🌦️ 🌫️ ☀️ 🌧️ 🌦️ ☀️ ☁️ ☁️ 🌦️ ⛈️ ⛈️ 🌦️ ☀️ ⛅ |
| 2 | A calm spring | ☀️ 🌧️ ⛈️ ☁️ 🌦️ ⛅ 🌦️ 🌧️ 🌦️ ☀️ 🌦️ 🌦️ ☁️ ⛈️ |
| 2 | A summer like most, with a heat wave (6 to 8) | 🌦️ 🌧️ ⛈️ ⛈️ 🌦️ ⛅ ☀️ ☀️ ⛈️ ⛈️ ⛈️ 🌦️ 🌦️ ⛈️ |
| 2 | An autumn like most, with a hurricane (10) | ☀️ 🌧️ 🌦️ 🌧️ ⛅ 🌦️ 🌧️ ⛈️ ⛈️ 🌀 ⛈️ ⛈️ ⛈️ 🌧️ |

### Day by day

The times are in-game, and are when the sky begins to turn. The first weather is the one at midnight.
`Clouds + Clear (36%)` is a mix with 36% clear sky. `(23 to 82%)` means that the second weather grows from 23 to 82% while
the mix lasts. Only the example of the cold front names the versions. *Warmest* is the highest temperature of each day,
in °C.

**Winter**

| Year, day | | Warmest | |
|---|---|---|---|
| 1, 4 | Sun, and a few clouds passing | 28° | High pressure → 05:20 Clouds → 07:50 Sunny → 12:50 Scattered clouds + Sunny (35%) → 14:40 Scattered clouds → 16:20 Sunny + Scattered clouds (45 to 14%) → 23:10 Sunny |
| 2, 2 | Misty by day | 25° | Dark overcast + Mixed-sky shower (34%) → 01:50 Dark overcast → 05:40 Light overcast → 07:30 Misty → 16:00 Light overcast → 20:30 Clear |
| 1, 12 | Rain in the night, sun in the afternoon | 27° | Rain → 03:50 Shower + Rain (4%) → 06:20 Shower → 08:10 Dark overcast → 11:30 Clouds → 15:00 Sunny → 17:10 Sunny + Drizzle (19 to 39%) → 21:10 Sunny |
| 2, 10 to 11 | The first cold front, with the versions named: thunder, then clear air | 29°, 28° | Shower (winter) → 01:10 Drizzle (winter) → 06:10 High pressure (winter) → 15:20 Thunder and lightning → 23:50 Thunder and lightning + Sunny (winter) (19%) → *next day* 01:40 Clouds + Clear (cool) (39%) → 04:50 Clear (winter) → 12:40 Sunny (winter) → 19:10 High pressure |
|  | A shower out of a clear sky, rare in winter (from another run) | 25° | High pressure → 04:20 High pressure + Heavy mixed sky (2 to 39%) → 12:20 Clear-sky shower → 14:20 Scattered clouds → 17:00 Clear → 22:00 Clouds |

**Spring**

| Year, day | | Warmest | |
|---|---|---|---|
| 1, 4 | Fog in the night, sun all afternoon | 28° | Clouds → 01:20 Fog → 03:30 Overcast → 05:50 Misty → 07:50 Clouds → 10:40 Sunny → 21:30 Sunny + High pressure (41%) |
| 1, 11 | Showers with sun between them | 25° | Clear + Thunder and lightning (24 to 44%) → 02:20 Clear → 04:10 Clear + Clouds (26 to 65%) → 06:00 Clouds → 07:40 Clear-sky shower → 11:00 Clear + Rain (44%) → 13:20 Clear → 16:30 Scattered clouds → 19:50 Clear-sky shower → 23:30 Light overcast |
| 2, 2 | Clouds, rain, and clear again by the night | 25° | Clear + Scattered clouds (33%) → 00:50 Scattered clouds → 04:30 Sunny → 08:30 Clouds → 10:50 Dark overcast → 13:30 Rain → 16:30 Shower → 18:10 Drizzle → 21:00 Clear |
| 2, 14 | A thunderstorm out of the sun, gone in four hours | 27° | Overcast → 02:00 Scattered clouds → 04:50 Sunny + Fog (32%) → 11:10 High pressure → 15:50 High pressure + Thunderstorm (40 to 68%) → 17:40 Sunny + Thunderstorm (16%) → 19:40 Sunny → 21:50 Clouds |

**Summer**

| Year, day | | Warmest | |
|---|---|---|---|
| 2, 12 | Hot, with a shower at midday | 33° | Sunny → 02:30 High pressure → 10:20 Clouds → 12:20 Clear-sky shower → 16:30 Overcast → 19:10 Sunny → 21:40 Heat haze |
| 1, 3 | Rain at dawn, then a storm that grows out of the sun | 34° | Rain → 02:50 Heavy rain → 05:00 Clear + Heavy rain (14%) → 08:00 Overcast → 11:10 Sunny → 15:50 Sunny + Thunder (29 to 59%) → 17:50 Thunder → 21:10 Thunderstorm + Thunder and lightning (24%) |
| 1, 11 | A fine day with a storm in the evening | 32° | Sunny → 05:40 Misty → 10:30 High pressure → 17:40 High pressure + Thunderstorm (9 to 71%) |
| 2, 6 to 9 | A heat wave, and the rain that ends it | 34°, 34°, 34°, 29° | Clear → 08:00 Clouds → 11:30 Clouds + Sunny (36%) → 13:10 Sunny → 15:50 Heat haze → 18:40 Sunny → 21:50 Clear → *next day* 01:30 Light overcast → 14:20 Sunny → 22:50 Clear → *next day* 08:40 Sunny → 16:40 Clouds → 18:50 Sunny → 23:10 Light overcast → *next day* 01:30 Scattered clouds → 06:00 Light overcast → 11:10 Heavy rain → 14:00 Shower + Heavy rain (41%) → 15:00 Shower → 16:50 Rain → 20:50 Thunder and lightning + Rain (11%) |

**Autumn**

| Year, day | | Warmest | |
|---|---|---|---|
| 2, 5 | Grey and dry | 25° | Clear + Overcast (24 to 12%) → 02:40 Clear → 05:50 Overcast → 09:50 Clouds → 12:10 Light overcast → 14:30 Clouds → 19:30 Overcast → 22:10 Clouds + Overcast (19%) → 23:30 Clear + Clouds (16%) |
| 1, 14 | Rain for most of the day | 26° | Light overcast → 01:30 Drizzle → 08:50 Rain → 13:30 Drizzle → 15:30 Clouds → 17:30 Sunny → 21:40 Overcast + Sunny (18%) |
| 2, 4 | Fog, then rain | 26° | Clear + Clouds (23%) → 01:40 Clouds → 03:30 Sunny → 05:30 Fog → 08:30 Dark overcast → 12:40 Rain → 16:30 Shower + Rain (11%) → 20:20 Overcast + Shower (24%) → 23:50 Clear + Overcast (24 to 12%) |
| 1, 8 to 10 | Late summer days | 31°, 32°, 32° | Sunny + Heavy rain (18%) → 01:20 Sunny → 05:40 Misty + Sunny (27 to 2%) → 07:30 Misty → 09:20 Sunny + Misty (41%) → 11:30 Sunny → 15:50 Clear → 19:30 Scattered clouds → 21:40 Sunny + Scattered clouds (31%) → *next day* 04:10 Sunny + Light overcast (38%) → 06:10 Sunny → 07:50 Clear + Sunny (36%) → 09:40 Clear → 11:20 Light overcast → 13:30 Sunny → 20:20 Clouds → 22:30 Clear → *next day* 07:50 High pressure → 14:30 Sunny → 15:40 Sunny + Scattered clouds (39%) → 19:00 Sunny + Clouds (52%) → 21:20 Light overcast + Sunny (24%) → 23:00 Light overcast |
| 2, 9 to 10 | A fine morning, and a hurricane the day after | 26°, 28° | Scattered clouds → 02:40 High pressure + Scattered clouds (49%) → 06:50 Scattered clouds → 08:50 Clear → 14:50 Clear + Thunder and lightning (28 to 68%) → 19:20 Heavy rain + Clear (20 to 4%) → 21:50 Rain → *next day* 01:30 Tropical storm → 08:10 Hurricane + Tropical storm (23%) → 10:00 Hurricane → 11:30 Clouds → 15:20 Drizzle → 18:30 Thunder |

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
