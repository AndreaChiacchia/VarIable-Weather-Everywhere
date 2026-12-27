# The mod in short

How the mod works, what its weather is like, and what to keep in mind when changing it. Start here. The details are
in [weather.md](weather.md) (how it plays), [how-it-works.md](how-it-works.md) (what it does inside the game) and
[development.md](development.md) (building, tests, tools).

State: 1.2.0, not released yet.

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
                    ▲                  ├─► the schedule file    schedule.rs
game's clock ───────┘                  └─► kept over restarts   state.rs
(clock.rs, skip.rs)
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

| Spell | Share of the time | Lasts | Weather in it |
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
5. **Which weather.** There are 24 kinds. The odds are the spell's table × the hour of the day × how close it is to the
   weather before. Clouds mostly come before rain, and rain eases off before the sun is back.
6. **Version.** The game has most kinds in several versions: general, seasonal, cool, thin, thick. Each is as
   likely.
7. **Length, shares and fade.** Usually 8 to 24 minutes of play. The shares of a mix wander while it lasts. The fade
   takes 2.5 to 24 minutes, a longer way longer.

The hour counts: mist towards dawn, fog overnight, haze at midday, thunderstorms in the afternoon.

## Seasons

**In the code today:** a version is drawn at random, whatever its season. The game itself is kept on the season of the
story's chapter, which shows only where the mod has let go of the weather, as in missions.

**Being built for 1.2.0:** a season cycle of the mod's own. This part will be written from the code once it is there.

## The plan and the clock

* **Today and tomorrow are sure.** Behind them are six days of draft. At each midnight one more day becomes sure, and
  some of the draft may be drawn anew, the last days most often. There are steady and restless periods for that.
* **The chances** for the draft days are counted: a copy of the engine plays them 240 times.
* **The plan goes by the game's clock.** A weather planned for 15:00 comes at 15:00, however fast that clock runs.
* **Sleep** moves the weather on. **A loaded save** or a mission that sets the clock leaves the plan at its hours.
* **Missions.** The mod steps aside once a mission sets its own weather. Afterwards it keeps the mission's sky for a
  moment, and then fades to what the plan has.
* **Restarts, updates, new settings.** `VarIableWeather.state` keeps the plan. New settings count from the draft on.

## What the weather is like: a simulation

28,000 in-game days (about 6 years of play) with the default settings, played by the mod's own engine without the
game. A mix counts for both of its weathers, by their shares. In the second table rain and storms count from 35% of the
sky, sun from half of it.

| Sky | Share of the time |
|---|---|
| Open (sunny, clear, high pressure) | 32% |
| Some clouds | 19% |
| Overcast | 18% |
| Drizzle, showers, rain | 16% |
| Thunder, thunderstorms | 5% |
| Mist, fog | 4% |
| Heavy rain | 3% |
| Heat haze | 2% |
| Tropical storm, hurricane | 1% |

| Days | |
|---|---|
| With a storm or heavy rain at some time | 42%. In two weeks 6, mostly between 3 and 9 |
| Without any rain | 25%. In two weeks 3, mostly between 1 and 6 |
| With rain for more than half of the day | 18% |
| Sunny for at least half of the time from 8:00 to 20:00 | 29% |
| Without sun from 8:00 to 20:00 | 29% |
| With fog | One in 14 |
| With a tropical storm | One in 20 |
| With a hurricane | One in 100 |

The sky changes about 7 times a day. A storm or heavy rain grows straight out of the sun about every seven or eight
days.

## Examples

All of these came up in one simulated run of 150 days. The times are in-game, and are when the sky begins to turn.
`Clouds + Overcast (35%)` is a mix with 35% overcast. `(40 to 90%)` means that the second weather grows from 40 to 90%
while the mix lasts. Shares under 5% are left out.

**A week in a row**

| Day | |
|---|---|
| 1, fine | Sunny → 03:00 Clouds → 05:50 Clear → 18:00 Sunny → 21:00 High pressure → 22:50 Clouds |
| 2, grey, then it clears | Clouds → 03:20 Overcast → 10:10 Dark overcast → 13:30 Light overcast → 15:50 Clouds → 17:40 Clear + Clouds (83 to 35%) |
| 3, a long grey spell | Clear + Clouds → 02:40 High pressure → 08:10 Overcast → 10:10 Clouds + Overcast (36%) → 12:20 Clouds → 15:20 Overcast → 17:10 Clouds → 21:00 Overcast + Clouds (35%) → 23:30 Clouds |
| 4, a little rain, then sun and clouds | Clouds → 03:50 Clear → 07:00 Heavy mixed sky + Clear (27%) → 09:20 Heavy mixed sky → 10:40 Drizzle → 12:00 Clouds → 15:10 Clear + Clouds (44%) → 16:50 Clouds + Sunny (43%) → 18:30 Sunny → 20:00 Clouds + Sunny (12%) → 22:10 Clear + Clouds (17%) |
| 5, misty | Clear + Clouds → 01:00 Clear → 03:30 Light overcast + Clear (42 to 27%) → 08:20 Light overcast → 09:40 Misty → 18:00 Misty + Overcast (19%) → 19:20 Overcast → 22:30 Dark overcast |
| 6, a storm grows out of the sun | Dark overcast → 07:50 Scattered clouds → 09:40 Scattered clouds + Sunny (43%) → 13:10 Clear + Heat haze (21%) → 15:30 Clear + Thunderstorm (40 to 90%) → 20:40 Thunderstorm → 23:00 Thunderstorm + Rain (33%) |
| 7, the storm goes on, sun in the evening | Thunderstorm + Rain → 04:10 Thunderstorm + Clear (26%) → 06:50 Thunderstorm → 10:20 Heavy rain + Thunderstorm (8%) → 12:10 Heavy rain → 14:30 Heavy rain + Sunny (19%) → 19:30 Sunny |

**Other days**

| | |
|---|---|
| Sunny all day | Clear + Light overcast → 03:40 Clear → 14:30 Sunny → 19:10 Scattered clouds → 21:40 Drizzle |
| Hot at midday | High pressure → 03:50 Clouds → 07:40 Clear → 12:10 Heat haze → 16:00 Clear |
| Sun and clouds by turns | 06:10 Clouds → 08:20 Sunny → 11:00 Clouds → 13:30 Sunny → 15:40 Light overcast → 18:10 Scattered clouds → 20:40 Clouds → 22:30 Clear |
| Showers with sun between them | Clouds → 05:00 Clear-sky shower → 07:10 Sunny → 11:00 Clouds + Sunny (16 to 3%) → 14:50 Clouds → 18:50 Clear-sky shower → 22:20 Scattered clouds + Sunny (10%) |
| Fog that lifts | 01:10 Clear → 02:50 Clear + Fog (32%) → 05:40 Light overcast + Fog (42%) → 07:20 Light overcast → 11:10 Clear-sky shower |
| Heavy rain beside the sun, and gone again | 05:00 Sunny → 07:00 Sunny + Heavy rain (32 to 61%) → 09:20 Sunny → 11:00 Overcast → 16:00 Clouds → 17:50 Misty |
| A storm that builds up slowly | 06:00 Clear → 07:40 Heavy mixed sky + Clear (28%) → 10:10 Heavy mixed sky → 14:10 Dark overcast → 17:10 Thunder → *next day* 01:10 Thunder + Rain (44%) → 02:50 High pressure + Rain (32 to 4%) → 12:00 High pressure |
| A storm that rolls off | 04:50 Dark overcast → 08:30 Thunder → 11:00 Thunder + Tropical storm (51%) → 15:10 Dark overcast → 17:50 Clouds → 20:30 Misty → 23:20 High pressure |
| A day of rain | 01:20 Rain → 11:20 Thunder + Rain (35%) → 13:50 Thunder and lightning → 20:00 Heavy mixed sky |
| A long rainy spell | 15:50 Drizzle → 20:30 Shower → *next day* 03:10 Thunder + Shower (32%) → 10:50 Rain + Thunder (22%) → 13:00 Rain |
| A long sunny spell | 05:00 Clear + Overcast (9%) → 11:10 Clear → 14:00 Clouds → 16:30 High pressure → 22:10 Light overcast + Clouds (21%) |
| A hurricane | 10:40 Rain → 13:40 Drizzle → 20:10 Rain → 22:00 Tropical storm → 23:30 Hurricane → *next day* 03:00 Tropical storm → 05:30 Thunder + Tropical storm (52 to 42%) → 07:30 Thunder + Sunny (22%) → 10:10 Thunder and lightning + Sunny (32%) → 13:20 Clouds → 15:40 Heat haze |

## Rules that must hold

1. **What is sure doesn't move.** No update and no setting changes today and tomorrow. Only "New forecast" in the
   app, deleting the state file, or a weather that this game lacks does.
2. **Odds, not hard rules.** Unlikely things stay possible. The exception: fair and light spells have no rain or storm
   of their own, only in a mix.
3. **Side effects don't change how common a weather is.** Mixes, skies that grow out of each other, versions, redrawn
   days and restless periods leave the shares as the spells' tables have them. `FITTED` in `src/flow.rs` makes up for
   the mixes.
4. **Nothing told is made up.** App, alerts and schedule read the plan. Chances are counted with the engine's own rules.
5. **The sky never jumps in plain sight.** All of it fades. Only loading and dark screens are instant.
6. **Missions keep their weather.**
7. **Every state file from 1.0.0 on can be read.** Something new gets a line of its own, and a value for when it is missing.
8. **The engine makes no game calls.** `brain.rs`, `flow.rs` and what the app tells are tested without the game.
9. **The game's memory is checked first.** Where the bytes aren't those of 1.0.2.1, that feature switches off.
10. **Nothing slow on the script thread.** The app is drawn on a thread of its own, and long work goes in small parts.
11. **Everything the player reads is in English and Italian** (`src/app/words.rs`).

## Where to change what

| To change | Look at | And then |
|---|---|---|
| How likely a weather is in a spell, or by the hour | `base_weight`, `hour_percent` in `src/brain.rs` | The new shares go into the test `each_weather_is_as_common_as_without_all_that`, and `FITTED` in `src/flow.rs` is fitted by simulating until it passes. Raise `ODDS` there, which redraws the draft |
| Which spell comes, and how often | `draw_spell_kind`, `draw_long` in `src/brain.rs` | Raise `ODDS`, simulate |
| What follows what, mixes, storms out of the sun | `src/flow.rs`, `draw_on` and `draw_storm` in `src/brain.rs` | The same as in the first line |
| How long weathers and fades last | `weather_minutes`, `fade_ms` in `src/brain.rs` | `examples/clock_speeds.rs` |
| The versions of a weather | `GAME_TYPE_NAMES` in `src/brain.rs` | A curve in `src/heat.rs`, the names in `weather.md`, raise `ODDS` |
| How sure the days are | `REDRAWN`, `Unrest` in `src/brain.rs` | Never let it depend on the weather: that would make some weathers rarer |
| A setting | `src/config.rs`, `VarIableWeather.ini` | For the phone: `src/settings.rs`, `src/app/pages/settings.rs`. If the weather goes by it: `Tuning::words` |
| An alert | `src/app/alerts.rs` | Its switch, as a setting. `examples/alerts.rs` counts them |
| A page of Weather+ | `src/app/pages/` | `examples/app_pages.rs` draws them as pictures |
| What is saved | `src/state.rs`, `Saved` in `src/brain.rs` | A test with an old file |

For each change: `cargo test --release`, a line in `CHANGELOG.md`, and the figures and examples here and in `weather.md`
if they moved. `examples/simulate.rs` shows the shares of the time for any settings.
