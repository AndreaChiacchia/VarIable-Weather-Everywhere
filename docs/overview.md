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
  time. Only the versions that the game made for one season keep to it. Two kinds have none for the winter, so it goes
  without them: the showers out of a clear and out of a mixed sky.
* **Soft borders.** Around each change, for a tenth to a quarter of a season to either side, both seasons count.
* **No two years are alike.** Each season has a mood: calmer or stormier, sunnier or greyer than others of its name.
* **Cold fronts.** In winter about every other band of rain or thunder ends in a settled sunny spell with cooler air.
* **Hurricanes** and tropical storms are likeliest from late summer to the middle of autumn (`tropics`), and rare but
  possible in the rest of the year.
* **Sunrise and sunset** move by some minutes a day, from 7:10 and 17:45 in the middle of winter to 6:26 and 20:29 in the
  middle of summer (`src/sun.rs`). Whether the game leaves these times alone hasn't been seen in play yet. The log
  tells, in lines that begin with "the sun:".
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

1,000 years, which are 56,000 in-game days, with the default settings, played by the mod's own engine without the game.
A mix counts for both of its weathers, by their shares.

| Share of the time | Winter | Spring | Summer | Autumn | Year |
|---|---|---|---|---|---|
| Sunny, clear, high pressure | 44% | 34% | 35% | 19% | 33% |
| Clouds and haze | 21% | 24% | 22% | 16% | 21% |
| Overcast | 18% | 16% | 14% | 24% | 18% |
| Mist and fog | 5% | 3% | 1% | 5% | 4% |
| Drizzle and showers | 5% | 12% | 9% | 15% | 10% |
| Rain and heavy rain | 5% | 6% | 8% | 13% | 8% |
| Thunder and storms | 2% | 4.5% | 9.5% | 8% | 6% |

| Of a season's 14 days | Winter | Spring | Summer | Autumn | Year |
|---|---|---|---|---|---|
| With a storm or heavy rain at some time | 2 (0 to 5) | 4 (2 to 7) | 8 (5 to 11) | 7 (4 to 10) | 5 (2 to 9) |
| Without any rain | 8 (5 to 11) | 4 (1 to 7) | 3 (1 to 5) | 2 (0 to 4) | 4 (1 to 9) |
| Sunny for half of the daytime or more | 6 (4 to 9) | 5 (2 to 7) | 5 (2 to 7) | 2 (1 to 4) | 4 (2 to 7) |
| Without sun in the daytime | 2 (1 to 4) | 3 (2 to 6) | 3 (1 to 5) | 7 (5 to 10) | 4 (1 to 8) |

| | Winter | Spring | Summer | Autumn | Year |
|---|---|---|---|---|---|
| Hours of rain a day | 3 | 5½ | 7 | 9 | 6 |
| Days with fog | 7% | 6% | 2% | 10% | 6% |
| Days with a tropical storm | 2% | 2% | 5% | 7% | 4% |
| Seasons with a hurricane | 2% | 3% | 19% | 20% | 11% |
| Warmest hours of its sunny weathers | 25 to 28 °C | 28 to 29 °C | 32 to 34 °C | 29 to 32 °C | |

The number of days is the usual one, and in brackets is what eight in ten seasons have. Rain and storms count from 35% of
the sky, sun from half of it, daytime is 8:00 to 20:00. The warmest hours are read from the game's own curves, not
simulated. The sky changes six or seven times a day.

## Examples

All of these came up in one simulated run of two years, picked out of 200 because its two summers are so different.

### Two years at a glance

One sign for each in-game day, by the strongest weather in it: 🌀 hurricane, ⛈️ a storm or heavy rain at some time, 🌧️ rain
for half of the daytime, 🌦️ an hour of rain or more. Without those, what there was most of in the daytime: ☀️ open sky,
⛅ some clouds or haze, ☁️ overcast, 🌫️ mist or fog.

| Year | Season | Days 1 to 14 |
|---|---|---|
| 1 | A calm winter | 🌧️ ☀️ 🌦️ ☀️ 🌦️ ⛈️ ⛈️ 🌦️ ☀️ ☀️ ☀️ 🌦️ 🌦️ 🌦️ |
| 1 | A spring like most | 🌦️ ⛅ ☀️ ☀️ 🌦️ ⛈️ ⛈️ 🌦️ ⛈️ ⛈️ 🌦️ 🌦️ ⛈️ ⛈️ |
| 1 | A summer like most | ⛈️ ⛈️ ⛈️ 🌦️ ⛈️ ⛈️ ⛈️ ⛈️ ⛈️ 🌦️ ⛈️ ⛈️ 🌦️ ⛈️ |
| 1 | An autumn like most | ☀️ 🌧️ 🌧️ ⛈️ 🌫️ ⛈️ 🌦️ 🌦️ ⛈️ ⛈️ ⛈️ ⛈️ 🌦️ 🌦️ |
| 2 | A winter like most | ☀️ ☀️ ☁️ ☁️ ☀️ ⛅ ⛈️ ⛈️ ⛈️ 🌦️ 🌦️ ☁️ 🌦️ 🌦️ |
| 2 | A stormy spring | 🌦️ 🌦️ ☀️ ⛅ ⛈️ ⛈️ ⛈️ 🌦️ 🌦️ 🌦️ 🌦️ 🌦️ 🌦️ ⛅ |
| 2 | A calm summer | 🌧️ ⛅ ☀️ ☀️ 🌦️ 🌦️ ⛈️ ☀️ ☀️ ☀️ ☀️ ☀️ ☀️ ⛈️ |
| 2 | A sunny autumn | ⛈️ 🌀 ⛈️ ⛈️ ⛈️ ☀️ 🌧️ 🌦️ ⛈️ 🌧️ 🌧️ ⛈️ 🌦️ 🌦️ |

### Day by day

The times are in-game, and are when the sky begins to turn. The first weather is the one at midnight.
`Clouds + Clear (36%)` is a mix with 36% clear sky. `(23 to 82%)` means that the second weather grows from 23 to 82% while
the mix lasts. Only the example of the cold front names the versions.

**Winter**

| Year, day | | |
|---|---|---|
| 1, 4 | Sunny all day | Clear → 08:00 High pressure + Clear (36 to 9%) → 12:00 High pressure → 13:40 Sunny + High pressure (24%) → 15:20 Sunny → 18:40 Clouds → 21:20 Clear |
| 1, 3 | Fog in the morning, sun in the evening | High pressure → 00:40 Sunny + High pressure (37%) → 04:10 Sunny → 06:00 Fog → 11:30 Dark overcast + Shower (49%) → 16:00 Sunny → 20:20 Scattered clouds → 23:20 Clear |
| 1, 1 to 2 | A cold front, with the versions named: the last rain of the autumn, then clear, cool winter air | 00:50 Heavy mixed sky → 06:40 Rain (autumn) → 12:50 Overcast (autumn) → 15:40 Shower → 20:20 Heavy mixed sky (autumn) → *next day* 04:40 High pressure (winter) → 09:20 Clear (cool) + High pressure (winter) (47 to 26%) → 15:20 High pressure (winter) → 18:50 High pressure (winter) + Heat haze (cool) (43%) → 21:40 High pressure (winter) |
| 2, 4 | Grey and dry | Misty → 00:50 Scattered clouds + Misty (46%) → 03:30 Scattered clouds → 06:00 Clouds → 09:40 Light overcast → 18:10 Misty → 20:40 High pressure |
| 2, 7 | Thunder beside the sun, rare in winter | Clear + Sunny (26%) → 01:20 Sunny → 03:00 Clouds + Sunny (40%) → 05:00 Clouds → 06:40 Sunny → 08:10 Sunny + Misty (36%) → 09:50 Sunny → 11:50 Thunder + Sunny (21%) → 14:10 Sunny + High pressure (4 to 16%) → 20:10 Sunny |

**Spring**

| Year, day | | |
|---|---|---|
| 2, 14 | Sun and clouds by turns | Clouds → 03:00 Clear → 07:40 Scattered clouds + Clear (39%) → 09:40 Scattered clouds + Sunny (15%) → 12:30 Clear + Scattered clouds (48%) → 14:30 Scattered clouds → 16:00 Scattered clouds + Clear (25%) → 17:40 Scattered clouds → 19:50 Light overcast → 22:20 Clouds |
| 2, 11 | A shower in the morning, then sun and clouds | Clouds + Overcast (31%) → 00:20 Clouds → 02:00 Clouds + Rain (36%) → 04:10 Clouds → 07:40 Shower → 10:40 Sunny + Clouds (30%) → 13:00 Clouds → 15:40 Clouds + Clear (15 to 40%) → 20:40 Clouds |
| 1, 7 | A storm out of a clear morning, showers after it | Fog + Heavy rain (35%) → 03:50 High pressure + Fog (9%) → 08:10 High pressure + Thunderstorm (56 to 79%) → 11:00 Clear-sky shower + High pressure (26%) → 13:50 Heat haze + Clear-sky shower (11%) → 16:00 Clear-sky shower → 18:00 Dark overcast → 21:20 Light overcast |
| 2, 5 to 7 | Two days of rain and thunder, then the sun is back | 04:30 Overcast → 07:10 Fog → 10:20 Drizzle → 15:00 Rain → 22:10 Thunderstorm + Rain (30%) → 23:50 Misty → *next day* 00:40 Dark overcast → 03:50 Tropical storm → 06:00 Shower → 10:20 Rain → 14:00 Thunder + Rain (21%) → 20:00 Thunder + Sunny (33%) → 22:30 Thunder + Shower (32%) → *next day* 00:50 Clouds → 03:30 High pressure |

**Summer**

| Year, day | | |
|---|---|---|
| 2, 9 | Hot at midday, dry | Sunny → 02:10 Clouds → 06:00 Sunny → 13:00 Heat haze → 16:10 High pressure |
| 1, 9 | A thunderstorm in the afternoon, soon gone | Clear + Clouds (36 to 8%) → 02:00 Clear → 03:40 Clouds → 07:10 Clear → 09:10 Sunny → 12:40 Sunny + Thunderstorm (42 to 86%) → 15:30 Sunny → 17:20 Scattered clouds → 20:50 Clear |
| 1, 2 to 3 | A storm that grows out of the sun and stays for the night | High pressure → 05:40 Sunny + High pressure (31%) → 10:20 Sunny → 13:00 Sunny + Thunder and lightning (23 to 82%) → 16:20 Thunder and lightning + Clear (15%) → 19:40 Thunder and lightning + Sunny (31 to 48%) → *next day* 01:20 Sunny |
| 1, 8 | Heavy rain with the sun coming through | Heavy rain + Shower (30%) → 04:20 Heavy rain + Clear (2 to 30%) → 15:00 Clear → 17:30 Heat haze → 19:20 Clear + Heat haze (8%) → 21:30 Clear → 23:30 Clear + Clouds (36 to 8%) |
| 2, 7 | A rainy spell | Shower → 01:40 Rain → 04:20 Shower → 07:50 Overcast → 09:40 Shower → 13:10 Thunder → 15:30 Shower → 19:40 Sunny + Heat haze (23%) → 23:40 Sunny |

**Autumn**

| Year, day | | |
|---|---|---|
| 2, 6 | A fine day | Clouds → 02:20 Misty → 04:30 Light overcast → 08:10 Sunny → 13:30 Sunny + Clouds (40%) → 16:30 Sunny → 18:40 Sunny + Clouds (20%) → 20:30 Sunny → 22:10 Sunny + Clouds (41%) |
| 1, 7 | Mist and overcast, rain in the evening | Thunder and lightning + Rain (61 to 32%) → 00:10 Misty + Thunder and lightning (16%) → 02:20 Misty → 04:00 Misty + Clouds (8%) → 06:30 Misty → 09:00 Overcast + Dark overcast (34%) → 12:40 Overcast → 14:40 Overcast + Mixed-sky shower (24 to 34%) → 16:20 Overcast → 19:00 Mixed-sky shower |
| 1, 6 | Rain and thunder all day | Dark overcast + Rain (5 to 15%) → 02:30 Dark overcast → 04:30 Rain → 08:10 Thunderstorm → 11:20 Rain → 19:50 Thunder and lightning + Rain (61 to 32%) |
| 2, 10 | Showers now and then | Overcast → 01:30 Dark overcast → 06:00 Shower → 10:10 Mixed-sky shower → 12:40 Mixed-sky shower + Thunder and lightning (12%) → 14:30 Mixed-sky shower → 18:20 Clouds |
| 2, 2 to 3 | A hurricane, and the storms behind it | Clear → 00:20 Mixed sky → 07:00 Misty + Mixed sky (31%) → 09:20 Hurricane → 12:40 Thunderstorm → 20:40 Thunderstorm + Clear (29%) → *next day* 08:50 Thunderstorm → 10:30 Shower + Thunderstorm (18%) → 12:20 Shower + Drizzle (44%) → 14:50 Shower → 18:30 Heavy rain + Shower (81 to 17%) |

## Rules that must hold

1. **What is sure doesn't move.** No update and no setting changes today and tomorrow. Only "New forecast" in the
   app, deleting the state file, or a weather that this game lacks does.
2. **Odds, not hard rules.** Unlikely things stay possible, in every season. Two exceptions: fair and light spells have
   no rain or storm of their own, only in a mix, and the versions made for one season come only in it (so
   winter has no showers out of a clear or a mixed sky).
3. **Side effects don't change how common a weather is.** Mixes, skies that grow out of each other, versions, redrawn
   days and restless periods leave the shares as the spells' tables and the season have them. `FITTED` in `src/flow.rs`
   makes up for the mixes, and doesn't know the seasons.
4. **Nothing told is made up.** App, alerts and schedule read the plan. Chances are counted with the engine's own rules.
5. **The sky never jumps in plain sight.** All of it fades, and the sun gets its new times when it doesn't show. Only
   loading and dark screens are instant.
6. **Missions keep their weather,** and the game's own sunrise and sunset.
7. **Every state file from 1.0.0 on can be read.** Something new gets a line of its own, and a value for when it is
   missing. The seasons need one line: moods and borders follow from the season's number.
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
| What a season is like | `Climate::made_of`, `percent`, `tropics` in `src/season.rs` | `examples/seasons.rs`: what it says goes into `Cycle::against_the_year` and the table in `weather.md`. Raise `ODDS`. `FITTED` stays |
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
