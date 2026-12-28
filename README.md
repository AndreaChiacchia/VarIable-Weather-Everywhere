# VarIable Weather Everywhere

![A forced hurricane: flooded street, debris in the wind, dark storm sky](docs/hurricane.jpg)

More weather, and more varied weather, for a game running on Linux under **PengVIn**. Left alone, the
game barely changes its weather: it picks each day's from the season of the story chapter you are in,
and most playthroughs see sun, sun and more sun. This mod brings its own weather to free roam, from
the first chapter on, and leaves missions alone.

This is a modified version of [VarIable Weather
Everywhere](https://github.com/Adstar123/VarIable-Weather-Everywhere) by **Adstar123**, changed since
24 December 2026. It starts from the original's version 0.2.3 and has its own version numbers from
1.0.0 on. [What is different](#what-is-different-from-the-original) and [who made what](#credits) are
below.

## What you get

The weather comes in **spells** of 20 minutes to 3 hours of play:

| Spell | Share of the time | What it is like |
|---|---|---|
| **Fair** | about 23% | Settled: long sunny or clear stretches, with a few clouds or some haze passing through |
| **Light** | about 18% | Sun and clouds by turns |
| **Changeable** | about 34% | Anything from sunny breaks to thunderstorms |
| **Storm system** | about 17% | Overcast, rain, thunder, storms, now and then a hurricane |
| **Long spell** | about 8% | Rare: rain, grey skies or sun that settles in for half an in-game day to two |

* **Seasons of its own.** Winter, spring, summer and autumn follow each other, two in-game weeks each. They only shift
  the odds: winter has the most sun and now and then a cold front, summer sudden storms and some heat waves, autumn
  long rain and a forecast that is hard to trust. Rain, storms and sun stay possible at any time, one season goes over into the next,
  and no two years are alike. The sun rises and sets by them too, from 17:45 in the middle of winter to 20:29 in the
  middle of summer.

* **No two spells are the same.** Each next weather is drawn, not taken from a list. The time of day counts:
  mist towards dawn, haze at midday, thunderstorms in the afternoon.
* **One sky grows out of the other.** Clouds mostly come before rain, and rain mostly eases off before the sun is
  back. Storms build up slowly, or now and then grow straight out of a blue sky.
* **Slow, smooth changes.** The whole sky fades, over 2.5 to 24 minutes, mostly about 6.
* **Mixes.** About one weather in three is two at once, such as 60% clouds and 40% overcast, and the
  shares wander while it lasts. A storm is mostly seen over a part of the sky, with the sun beside it.
* **Every version the game has of a weather**: those for a season come in it, and the general, cool, thin and thick
  ones all year, whatever the chapter.
* **The phone's Weather app forecasts it**, for the next five hours and for tomorrow. The mod plans
  its weather ahead and keeps to the plan.
* **An app of its own, Weather+**, on the phone instead of the game's or beside it: what the weather is
  a mix of, when it rains and how much, the next 24 hours, the next seven days, and a warning a day ahead of a
  hurricane. Tomorrow is sure, hour by hour. The six days after it may still change, each more than the one
  before, much in some weeks and hardly in others: a line by each day is calm or wavy for how sure it is. They
  have a chance of rain and storms that holds. It has tabs for the temperature, the sun and moon, the best
  moments of the day (a perfect day, a sunset, the calm before a storm), the alerts and the settings, and a page
  for the season: how far along it is, what it is like, and how the days get longer or shorter. In English,
  and in Italian as Meteo+.
* **Alerts** on the phone about an hour of the game's before rain, storms, heat or fog, hours before a
  hurricane, and just before a good sunset or a night for the stars. In the evening they tell tomorrow's weather,
  and in the days before when a storm has become likely or the forecast has changed. Each kind has a switch.
* **It moves on while you sleep.** You wake up in the weather the forecast had for that hour.
* **It carries on** where it was when you load a save or restart the game.
* **Missions keep their own weather.** The mod steps aside for it, and comes back after the mission.

More about each of these, and how often each weather comes:
[docs/weather.md](https://github.com/AndreaChiacchia/VarIable-Weather-Everywhere/blob/main/docs/weather.md).

## Install

You need PengVIn 0.3.2 or newer. An older one with native mods runs the mod too, but without Weather+,
and before 0.3.1 also without the phone's forecast and the sleep. The alerts look like the phone's own
notifications with PengVIn-fixes 0.3.3-f2 or newer, and are cards on the right without it.

1. Unpack `VarIableWeather-<version>-pengvin.zip` and copy the `VarIableWeather` folder into your mods
   folder.
2. Turn the mod on in **PengVIn Launcher → Mods** (new mods start off).
3. If your PengVIn has a stuck weather watchdog, turn it off (`weather_watchdog = false` under
   `[title]` in PengVIn's config). It lets go of any weather held for two minutes, which is what this
   mod does.
4. Start the game.

**To update**, replace the files in that folder, but keep your own `VarIableWeather.ini` if you
changed it: the one in the ZIP has the default settings. A setting your file doesn't have yet gets its
default. The weather planned stays as it was ([when it doesn't](#settings)).

**To uninstall**, delete the `VarIableWeather` folder, and `.pengvin/data/VarIableWeather/` in the
mods folder.

On Windows, use [the original mod](https://github.com/Adstar123/VarIable-Weather-Everywhere). The code
for it is still here, but this version hasn't been built or tried there:
[docs/windows.md](https://github.com/AndreaChiacchia/VarIable-Weather-Everywhere/blob/main/docs/windows.md).

## Settings

The last tab of Weather+ has those that change how it plays, and they count without a restart
([more](https://github.com/AndreaChiacchia/VarIable-Weather-Everywhere/blob/main/docs/weather.md#settings-on-the-phone)).
All of them are in `VarIableWeather.ini`, in the mod's folder, with a note on each. Change a value there, save,
and restart the game.

Today and tomorrow in the game are planned for sure, and that plan stays when you change the settings or
update the mod. New spell, weather and mix settings count for the days after it, also those that turn something
off (hurricanes, sunny breaks, a kind of spell, mixes, the seasons). To have all of it drawn anew at once, choose New forecast
in the settings of Weather+, or delete `VarIableWeather.state` ([where it is](#files)) while the game is closed.

| Setting | Default | |
|---|---|---|
| `enabled` | `1` | `0` turns the whole mod off. |
| `fair_share` | `25` | Percent of the time in fair spells, leaving out the long spells. For more storms, lower this and `light_share`. |
| `light_share` | `20` | Percent of the time in light spells, leaving out the long spells. `0`: none. |
| `sunny_breaks` | `normal` | Sun in changeable spells: `off`, `few`, `normal` or `many`. |
| `spell_minutes_min`, `spell_minutes_max` | `20`, `180` | How long a spell lasts, in real minutes of play. (`10` and `90`, from a settings file up to 1.0.0, count as these.) |
| `long_spells` | `rare` | `off`, `rare` (one in about 10 in-game days) or `sometimes` (one in about 4). |
| `variance` | `high` | How restless the weather is: `low` (each lasts 12 to 32 minutes, few storm systems), `medium` (10 to 28), `high` (8 to 24, storm systems often) or `extreme` (6 to 16, storm systems half the time). |
| `fades` | `varied` | How long a change takes: `varied` (2.5 to 24 minutes, a typical one about 6) or `even` (always 45 to 90 seconds). |
| `mixes` | `33` | Percent of the weathers that are a mix of two. `0`: none. |
| `hurricanes` | `1` | Now and then a hurricane in a storm system: with the seasons about one in 85 hours of play. |
| `seasons` | `1` | The mod's own [seasons](https://github.com/AndreaChiacchia/VarIable-Weather-Everywhere/blob/main/docs/weather.md#the-seasons). `0`: the same odds all year. |
| `season_days` | `14` | How many in-game days a season lasts, 4 to 120. |
| `first_season` | `chapter` | The one it begins with: that of your `chapter`, `winter`, `spring`, `summer`, `autumn` or `random`. Changing it begins the year anew. |
| `sun_times` | `1` | Sunrise and sunset by the seasons. `0`: the game's own times. |
| `seasonal` | `1` | The seasonal, cool, thin and thick versions too. `0`: the general ones only. |
| `rain_fix` | `0` | `1`: for a game where rain weathers bring clouds but no rain. Under PengVIn it rains without it. |
| `phone_forecast` | `1` | The phone's Weather app forecasts the mod's weather. `0`: the game's own forecast. |
| `phone_app` | `1` | The mod's own app on the phone, Weather+. `0`: no such app. |
| `alerts` | `1` | Alerts of the weather to come, with Weather+. `0`: none. The settings under it have a switch for each kind, from how many degrees on heat is told, and how they look ([the alerts](https://github.com/AndreaChiacchia/VarIable-Weather-Everywhere/blob/main/docs/weather.md#alerts)). |
| `sleep` | `1` | The weather moves on while you sleep or skip time. `0`: it waits for you. |
| `schedule` | `1` | Keep a readable [schedule](#files) of the weather. `0`: no such file. |
| `force` | `none` | One weather all the time, such as `Thunderstorm` or `Shower (thin, summer)` ([all names](docs/weather.md#names-of-the-weathers)), or one mix, such as `Clouds 60% + Overcast 40%`. The plan waits until it is `none` again. |
| `dev` | `0` | [Development mode](https://github.com/AndreaChiacchia/VarIable-Weather-Everywhere/blob/main/docs/development.md): keys to change the weather, and a detailed log. |

## Files

All of these are in the mods folder:

| File | |
|---|---|
| `VarIableWeather/VarIableWeather.ini` | The settings. |
| `.pengvin/logs/` | The mod's log. Look there first if something seems off. |
| `.pengvin/data/VarIableWeather/VarIableWeather.schedule.txt` | The weather now, to come and before, and what the phone was told against what then came ([how to read it](https://github.com/AndreaChiacchia/VarIable-Weather-Everywhere/blob/main/docs/weather.md#the-schedule)). |
| `.pengvin/data/VarIableWeather/VarIableWeather.state` | Where the weather was and what is planned. Updates and new settings leave it as it is. Delete it, with the game closed, to start the weather afresh. |
| `.pengvin/data/VarIableWeather/VarIableWeather.alerts` | Which alerts were told for whole days, so that a restart doesn't tell them again. |
| `.pengvin/data/VarIableWeather/VarIableWeather.days` | What the weather was like in this season and the last one, for Weather+'s page on how it was. |

## Known limits

* A mission that holds exactly the weather the mod is holding can't be told from the mod by it, so the
  mod's next change goes over it.
* A mission that only holds a weather, in the middle of one of the mod's fades, makes the sky cut to
  it.
* An older save loaded, from another day than any the mod has been in since the game was started, has the
  planned weathers at their times of day, but not on their dates.

## What is different from the original

The original's fair spells hand the weather back to the game, and its changes use the game's own timed
transition. On top of its version 0.2.3, this one has:

* fair spells of its own, so that it controls all the weather in free roam, and light and long spells
* seasons of its own, with moving sunrises and sunsets
* ten more kinds of weather, all their versions, and mixes of two
* fades that move the whole sky, each with its own length
* a plan for the days ahead, with the phone's forecast, sleep and the schedule file following it
* free roam told apart from missions by the game's mission flag

The [changelog](https://github.com/AndreaChiacchia/VarIable-Weather-Everywhere/blob/main/CHANGELOG.md)
has the details.

## Building and how it works

On Linux you need only Rust. `scripts/package.sh` runs the tests, builds the library and puts the
mod's folder and its ZIP in `dist/`.
[docs/overview.md](https://github.com/AndreaChiacchia/VarIable-Weather-Everywhere/blob/main/docs/overview.md)
has the mod in short, with a simulation and many example days.
[docs/development.md](https://github.com/AndreaChiacchia/VarIable-Weather-Everywhere/blob/main/docs/development.md)
has the rest of the building, and
[docs/how-it-works.md](https://github.com/AndreaChiacchia/VarIable-Weather-Everywhere/blob/main/docs/how-it-works.md)
says what the mod does inside the game.

## Credits

* **Adstar123** made [VarIable Weather
  Everywhere](https://github.com/Adstar123/VarIable-Weather-Everywhere) (GPL-3.0-or-later), which this
  is built on. The screenshot is from there too.
* **hlriffel** wrote its Linux library for PengVIn, and **Coalmeow** the more realistic weather inside
  the spells (the original's pull request 7).
* **AndreaChiacchia** made this version, with Claude Code.

The original builds on, and so does this:

* **VIper community Weather Fix** (GPL-3.0-or-later, github.com/viper-mods/mod-weather-fix): the
  season commands, and the chapter season table it credits to the authors of a PS5 "Weather fix" patch
  (ZiZc3, TaPiOn-, idarius). Its former v0.1 dynamic weather (mission handling, weather kinds), and
  its notes on how 1.0.2.1 hands blends back to the cycle, shaped how blends are driven and held here.
* **VIper** (GPL-3.0-or-later, github.com/viper-community/viper): the verified 1.0.2.1 layout (engine
  sites, the weather and script thread tables, the mission controller's script hash) and the command
  signatures.
* **ViceHook** by Ethan Aldrich (MIT, github.com/0x000NULL/vicehook): finding the image under the
  layer, binding commands by their IDs, and ticking from `PLAYER_PED_ID`.
* **Larp Universal Rain Fix** by KetcappDev (MIT, github.com/KetcappDev/Larp-Universal-Rain-Fix): why
  the rain weathers don't rain (their presets are dry), the type and preset layout, and which of the
  game's presets each rainy kind takes.
* **VODKA's Rain Fix** (GPL-3.0-or-later, github.com/skuza-oss/vodka, #2326 by kGierek, from Enlil's
  fix): the kinds it covers, and giving the game's presets back in missions.
* **MinHook** by Tsuda Kageyu (BSD-2-Clause), via the `minhook` crate (MIT).

Weather+ is drawn with **tiny-skia** (BSD-3-Clause), **ttf-parser** and **zune-jpeg** (MIT), in the font
**Inter Tight** (SIL Open Font License). Their licences are in `THIRD-PARTY.txt`.

## Licence

GPL-3.0-or-later, as the original (see
[LICENSE](https://github.com/AndreaChiacchia/VarIable-Weather-Everywhere/blob/main/LICENSE)).

Offline story mode only. This contains no game files or game code.
