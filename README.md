# VarIable Weather Everywhere

![A forced hurricane: flooded street, debris in the wind, dark storm sky](docs/hurricane.jpg)

More weather, and more varied weather, for a game running on PC
under **larp** and its forks (LarpCity and others). One DLL dropped into larp's `mods` folder: no
launcher, no script hook, no mod menu. On Linux it is a native `.so` for **PengVIn**.

On the games version the weather barely changes. The game picks each day's weather from a *season*, and the
season comes from the story chapter you've reached. Chapter 1 is a mostly clear winter, and on this
build the story never moves the season on, so most playthroughs see sun, sun and more sun.

This mod fixes that, without making you play further into the story. The weather comes in
**spells**, timed in minutes of play:

| Spell | Share of the time | Weather in it | For example |
|---|---|---|---|
| **Fair** | about 23% (`fair_share`) | Settled: long stretches of sunny, clear or high pressure skies, with scattered clouds, a few clouds, some haze or an early morning mist passing through | High pressure → scattered clouds → sunny |
| **Light** | about 18% (`light_share`) | On the move: sunny, clear, scattered clouds, clouds, sometimes a light overcast, a little haze or mist | Sunny → clouds → sunny |
| **Changeable** | about 34% | Anything from sunny breaks (`sunny_breaks`) to thunderstorms, with mixed skies and showers under an open sky | Sunny → clouds → overcast → sunny → clouds → showers |
| **Storm system** | about 17% | Overcast, a heavy mixed sky, rain, heavy rain, thunder, storms, a rare hurricane; no sun, but for a very rare mix with it | Overcast → rain → thunderstorm → rain |
| **Long spell** (rare) | about 8% (`long_spells`) | One of three, for half an in-game day to two: *rainy* (drizzle, showers and rain, with short overcast breaks), *grey* (overcast, clouds and mist) or *sunny* (sunny, clear and high pressure skies, with a few clouds); no storms | Drizzle → rain → shower → overcast → rain |

All of it is the mod's: the game's own weather for the chapter no longer plays in free roam, so a
fair spell is the same in every chapter. Missions keep their own weather.

* **Nothing is a fixed preset.** Each next weather in a spell is drawn, so no two spells are the
  same. It moves back and forth freely, not in a line, and similar weathers are likelier.
* **Now and then the weather settles in.** About once in 10 in-game days a long spell comes: rainy
  (almost half of them), grey or sunny. It lasts half an in-game day to a day, one in seven up to two, so
  it can rain for a day or two on end. The weather still changes every few minutes, but only among that
  spell's few (one in a mix may be from outside them, mostly a close one). There is no thunder and no storm in one, never two in a row, and a rainy one doesn't
  come next to a storm system. The phone shows it coming, and sleep takes you through it.
  (`long_spells`: `off`, `rare` or `sometimes`, one in about 4 days.)
* **Mixes of two.** About one weather in three is two at once: clouds 60% and overcast 40%, say. Who
  goes with whom is a matter of odds, with nothing ruled out for being odd: mostly a close one, one in
  five or so a step further off, a few further still, and once in a long while sun with a storm. The
  shares wander while the mix lasts, some hardly at all, some so far that the other weather becomes
  the stronger one. (`mixes`: the percentage of weathers that are one. In a long spell neither of
  the two is a storm.)
* **Every version of a weather.** The game has most weathers in up to four versions: a general one and
  one each for spring, summer and autumn. The mod uses them all in every chapter: each time a weather
  comes, it is one of its versions at random. How likely each weather is stays the same (`seasonal`).
* **Changes develop.** The sun goes in behind clouds, mist or an overcast, never straight into rain.
  It comes back out of clouds or a passing shower: steady rain or a storm eases off first, also
  when a fair spell follows. A shower under an open sky comes out of clouds too.
* **The day has a shape.** The time of day weighs each weather. Mist gathers towards dawn and
  thins by day, fog forms overnight and is gone by mid-morning (10 o'clock), heat haze hangs
  over the midday hours. Thunderstorms build through the afternoon and fade overnight; showers
  favour the morning and the afternoon, and heavy rain comes in the afternoon. And a storm has
  to build: out of a light sky (mist, haze, low cloud or overcast) thunder and worse never
  drop straight away. Clouds thicken, or rain starts first, and the storm follows. (Loading
  partway into a storm can still land on any weather.)
* A spell lasts **10 to 90 minutes of play** (about 35 on average). Within it a weather usually
  lasts 4 to 12 minutes (`variance = high`), now and then up to about 45, storms most of all; a
  sunny break in a changeable spell lasts 4 to 8. In a fair spell the open sky lasts 12 to 30
  minutes at a time, and what passes through it 4 to 8. A fair or light spell is always
  followed by a changeable one or a storm system (unless their shares come to more than half), and
  one stretch of steady rain and storms never outlasts about an hour and a half. (A long spell lasts
  longer, by the game's clock: an in-game day is two to three hours of play. Its rain eases to
  showers and drizzle in between.)
* **It is planned a day ahead.** The mod draws its weathers about a day of the game's ahead, writes
  the plan down and keeps to it: new ones are only ever added at its end. The phone's forecast, the
  schedule and a night's sleep all go by it. It follows the game's clock, so a dark screen or a
  cutscene doesn't shift it. If the game's clock is set (a mission, a loaded save), the weathers
  planned stay the same, at other times of day. Changing the settings for the spells, the weathers
  or the fades draws a new plan.
* **The weather carries on.** Loading a save, a mission setting the time, or quitting and
  restarting the game doesn't start it over: it picks up where it was (`VarIableWeather.state`,
  next to the DLL, remembers it). When you load in, the weather is there straight away instead
  of building up from clear skies. The very first time, it starts partway through a spell, so
  you may load straight into a storm.
* **No two fades alike.** Every change takes its own time, whatever the two weathers are: about
  three quarters take 1 to 3 minutes, 75 seconds at the quickest, and one in eight or nine is a slow one
  of 5 to 12. A fade takes
  half of the time the new weather lasts at most, a slow one two thirds. Only for a weather that is over
  within two minutes it is quicker, down to half a minute
  (`fades = even`: always 45 to 90 seconds). The
  mod moves the sky along a little every frame, the way the game's own weather changes go, so that
  all of it fades and nothing jumps at the end (only loading in and dark screens are instant). The log says
  how each fade went.
* Thundery weathers add lightning flashes, each at its own pace: now and then in plain thunder,
  closer together in thunder and lightning, and close and steady in a thunderstorm, a tropical storm
  or a hurricane. They start and stop halfway through a fade. In a mix with a thundery weather they come
  further apart, the smaller its share.
* **Help for a game that stays dry.** Under larp most of the game's rain weathers brought the clouds but
  no rain: the precipitation presets they point at are dry. With `rain_fix = 1` (off by default)
  the mod gives each of them the game's own rainy preset of its kind (drizzle, rain, shower,
  thunderstorm, hurricane). Under PengVIn it rains without that.
* **Missions are left alone.** When a mission sets its own weather, the mod hands the weather
  back so the mission plays with it, and takes over again about 20 seconds after the mission
  ends. It goes on from the sky the mission left: over a clear or cloudy one the clouds build
  first, so rain or a storm from before the mission doesn't drop straight back in. Then it is back to
  the plan, mostly within an hour of the game's. Side jobs that leave the weather alone keep the
  mod's weather. Loading screens, fades and character switches pause it without undoing anything.
* **A weather left behind is taken back.** If a mission or a script leaves a weather held when it is
  over, the mod fades back to its own, whatever the spell. That includes a weather you hold with a
  menu. Where it could still be a mission's, it waits first ([how long](#how-it-works)).
* **The phone knows.** Under PengVIn the phone's Weather app forecasts the mod's weather: the next
  five hours and tomorrow (`phone_forecast`). Of a mix it shows the stronger one. A mission can still hold it up, or move it by setting
  the clock.
* **The weather doesn't wait while you sleep.** Under PengVIn it moves on with the clock, so you
  sleep through the rain and wake up in the weather the forecast had for that hour (`sleep`). The
  same goes for anything else that skips time in free roam. Loading a save, or a mission that sets
  the clock, leaves the weather as it is.
* **You can read it.** `VarIableWeather.schedule.txt` lists the weather to come, and holds what the
  phone was told against what then came ([below](#the-schedule), `schedule`).

The game's weather drifts across the map: after a change, the new clouds and rain form nearby and
roll over you within a couple of real minutes, so each weather lasts long enough for its clouds
to arrive. Without the rain fix, a tour of the rain and storm types under larp (development mode, `tour = 1`)
found that only the tropical storm and the hurricane put real rain on the player: rain, heavy
rain and thunder brought clouds and nothing else. Under PengVIn heavy rain (summer), a type with a dry
preset, rained for as long as it was up. So the presets don't tell what rains, and no spell is chosen by
them. The log tells how much rain there was at the camera under each rain weather, once it is over.

Over 30,000 simulated hours of play at `variance = high` (`cargo run --release --example simulate
-- high 30000`), the time comes out as: clear 13%, sunny 13%, clouds 9.5%, overcast 8%, high
pressure 7.5%, scattered clouds 6.5%, rain 5%, showers 4.5%, light overcast 4.5%, dark overcast 4.5%,
drizzle 3.5%, heavy rain 3%, mist 3%, heavy mixed sky 2%, mixed sky 2%, thunder 2%, thunderstorms
1.5%, heat haze 1.5%, thunder and lightning 1.5%, fog 1%, clear-sky showers 1%, mixed-sky showers 1%,
tropical storms 0.5%, hurricanes 0.1%. So the sky is open (sunny, clear or high pressure) for
about a third of the time in every chapter, and rain and storms take about 24%. The long spells
change little about that: without them rain and storms take 23%. For more storms, lower `fair_share`
and `light_share`.

## Install

1. Copy `VarIableWeather.dll` and `VarIableWeather.ini` into larp's `mods` folder. That is the
   folder beside `bin`, `series-x.cmd` and `options.ini` (create it if it isn't there). larp loads
   every DLL in it at start.
2. Start the game as usual.

To uninstall, delete `VarIableWeather.dll`, `VarIableWeather.ini`, `VarIableWeather.state` and the
`VarIableWeather.schedule` files.
Your saves keep whatever season they were last on. To start the weather afresh, delete
`VarIableWeather.state` alone.

`VarIableWeather.log`, written next to the DLL, says what the mod found and everything it changes.
Look there first if something seems off.

### Under VODKA (untested, should work)

VODKA is a fork of the same larp code, so the mod should work the same way. This is a best guess
from VODKA's source: it hasn't been tested under VODKA yet. Two things differ:

* **The mods folder is beside `vodka.exe`**, not beside a `bin` folder: put both files in
  `<your VODKA folder>\mods` (create it if it isn't there). VODKA's launcher can also point at
  another mods folder (`LARP_MODS_DIR`); then use that one.
* **Leave VODKA's "Weather Fix" toggle off** (it is off by default). It runs its own weather
  progression and season sync, and its watchdog lets go of any held weather after two minutes in
  free roam, which ends each of this mod's weathers early. The two would pull the weather in
  different directions.
* **VODKA's "Rain Fix" toggle can stay on or off.** It repairs the same dry rain presets as this
  mod's `rain_fix`, and the two take turns without fighting: each leaves alone a weather that
  already rains. VODKA's also sets the falling rain straight from the current weather, so with it
  on, rain can start falling before the clouds have arrived.

Everything else is the same: the game image is named the same way, the script commands are found
the same way, and the settings file and `VarIableWeather.log` sit next to the DLL. If it works (or
doesn't) for you under VODKA, please open an issue with your `VarIableWeather.log`.

### Under larp-more-better

The mods folder is the usual one, beside `bin` and `options.ini`. **Turn off its built-in weather
fix**: it is the same one as VODKA's Weather Fix and lets go of held weather after two minutes.
`weather_fix = off` in `options.ini` (Weather correction in its Desktop Launcher) does it, but its
presets turn it back on, so the sure way is this line in `env.ini`, beside `options.ini` (create
the file if it isn't there):

```
LARP_WEATHER_FIX = 0
```

### Under PengVIn (Linux)

This needs a PengVIn with native mods.

1. Unpack `VarIableWeather-<version>-pengvin.zip` and copy the `VarIableWeather` folder (`libVarIableWeather.so`, `mod.toml` and
   `VarIableWeather.ini`) into your mods folder.
2. Turn the mod on in **PengVIn Launcher → Mods** (new mods start off), then start the game.

The settings are in the `VarIableWeather.ini` in that folder. The log is in `.pengvin/logs/` in the
mods folder. `VarIableWeather.state` and the schedule are in `.pengvin/data/VarIableWeather/`, so they
stay when you replace the mod's folder. The development keys show a short message instead of a beep.

If your PengVIn has a stuck weather watchdog, turn it off (`weather_watchdog = false`): it lets go of
any weather held for two minutes in free roam, which is what this mod does, and the mod then has to
fade back to its own.

## Settings (`VarIableWeather.ini`)

| Setting | Default | |
|---|---|---|
| `enabled` | `1` | `0` turns the whole mod off. |
| `fair_share` | `25` | Percent of the time in fair spells (settled, mostly sun), leaving out the long spells. |
| `light_share` | `20` | Percent of the time in light spells (sun and clouds by turns), leaving out the long spells. `0`: none. |
| `sunny_breaks` | `normal` | Sun in changeable spells: `off`, `few`, `normal` (about a tenth of them) or `many`. |
| `spell_minutes_min` / `spell_minutes_max` | `10` / `90` | How long a spell lasts, in real minutes of play. |
| `long_spells` | `rare` | Rainy, grey or sunny weather that settles in for half an in-game day to two: `off`, `rare` (one in about 10 in-game days) or `sometimes` (one in about 4). |
| `variance` | `high` | How restless the weather is: `low` (each weather lasts 6–16 minutes, few storm systems), `medium` (5–14), `high` (4–12, storm systems often), `extreme` (3–8, storm systems half the time). |
| `fades` | `varied` | How long the change from one weather to the next takes: `varied` (each its own, 75 seconds to 12 minutes, about three quarters of them 1 to 3) or `even` (always 45 to 90 seconds). |
| `mixes` | `33` | Percent of the weathers that are a mix of two. `0`: none. |
| `hurricanes` | `1` | A rare hurricane in storm systems. |
| `seasonal` | `1` | The weathers also come in the game's spring, summer and autumn versions, at random and in any chapter. `0`: the general versions only. |
| `rain_fix` | `0` | `1`: rain weathers whose precipitation preset is dry get the game's own rainy one, so the rain falls. Missions that set their own weather keep the game's presets. `0`: the presets are left alone. It can rain all the same (under PengVIn it does); the log tells how much it did. |
| `phone_forecast` | `1` | The phone's Weather app forecasts the mod's weather (PengVIn 0.3.1 or newer). `0`: the game's own forecast, which knows nothing of the mod. |
| `sleep` | `1` | The weather moves on while you sleep, or skip time some other way (PengVIn 0.3.1 or newer). `0`: it waits, as it was when you went to bed. |
| `schedule` | `1` | Keep `VarIableWeather.schedule.txt` up to date as you play ([below](#the-schedule)). `0`: no such file. |
| `force` | `none` | One weather all the time instead of the spells, e.g. `Thunderstorm` or `Rain (summer)`, or one mix, e.g. `Clouds 60% + Overcast 40%`. |
| `dev` | `0` | Development mode (below). |

## The schedule

`VarIableWeather.schedule.txt` is a plain text file beside `VarIableWeather.state`. The mod writes it
again every 15 seconds and whenever something in it changes. All its times are the game's clock:

```
NOW
  15:06              Changeable: Thunder and lightning, until 15:40 (in 4 min of play)

COMING UP, unless a mission or a loaded save changes it
  15:40              Changeable: Rain                     in 4 min of play
  16:55              Changeable: Clouds 60% + Overcast 40% in 10 min of play
  tomorrow 00:40     Fair: Sunny                          in 1h07 of play

THE PHONE'S WEATHER APP: what it was told, and what then came
  So far: 1 right, 0 right but up to 15 min early or late, 0 wrong, 0 changed by a mission.
  Asked 14:05, weather then: Shower
    in 1 h  15:05              Thunder and lightning, 19°   right
    in 24 h tomorrow 14:05     Sunny, 25°                   not yet

EARLIER: the weather the game showed, newest first
  14:06              Changeable: Thunder and lightning
  14:00              Changeable: Shower
```

* **Coming up** goes a day of the game ahead, as far as the phone does.
* **The phone's app** gets a new entry when you open it, and one an hour while it stays open. It asks
  for 1 to 5 hours from the minute it asks, and its tomorrow is 24 hours on. The weather that came is
  read from the game, not from the mod's plans. The names are the mod's: the app may word them
  differently.
* **Earlier** has the last 60 weathers, a mission's own included. A mix has the share its stronger
  weather had meanwhile, such as `Clouds 51 to 70% + Overcast`.

The file from the last time you played becomes `VarIableWeather.schedule.previous.txt`.

## Development mode

Set `dev = 1` to see it working straight away:

* With `fast = 1`, the mod's timing runs twice as fast, and fades take about half as long
  (20–30 seconds with `fades = even`).
* Keys (they work only while the game window is in front, and beep when pressed):

  | Key | |
  |---|---|
  | Page Up | The next weather now |
  | Page Down | A storm system now (`storm =` sets which weather it starts with) |
  | Home | End the spell now (fair or light ↔ changeable or a storm system) |
  | End | The mod off / on (off = the game's own weather) |
  | Delete | Write a status line to the log |

* With `tour = 1`, it first runs a tour of the game's rain and storm types (`am_rain`,
  `am_thunder_storm`, `am_tropical_storm`...): each is held 45 s while the log measures the rain
  that reaches the camera (the weather engine's rain value LarpCity measured in #5574). Stay
  outside in free roam for its 21 minutes.
* The log records every spell and change, the rain at the camera, the game's weather whenever it changes, and a status
  line every 30 seconds.

Set `dev = 0` again for normal play.

## How it works

larp loads the DLL before the game starts. A thread waits for larp to map the game's image, then:

1. **Binds the game's own script commands by their IDs.** Every command handler starts with a
   check whose cold path stores the command's 64-bit ID, so reading that back maps IDs to handlers
   without any address table. This is ViceHook's method: on 1.0.2.1 it binds 6,820 of 6,829.
2. **Checks the engine sites it reads, byte for byte.** These are the weather type table, the held
   weather, the script thread table and the season table, from VIper's verified layout for
   1.0.2.1. The globals are computed from the checked instructions themselves. Anything that
   doesn't match is left alone, and the feature that needs it switches off.
3. **Detours `PLAYER_PED_ID`.** Nearly every game script calls it every frame, so about 30 times a
   second the mod runs on a game script thread, where the script commands may be called.

Under PengVIn the mod host does most of this: it says where the game is, looks script commands up by
ID, and calls the mod every frame on the game's script thread, so there is no detour. The engine
sites are checked the same way. `src/os/` holds what differs between the two.

Weather changes go through the game's own commands, each of which takes the game's weather lock:

* A change is stepped every frame with `SET_CURR_WEATHER_STATE` (from, to, how far). That sets the
  state the game's own cycle moves, which everything the weather drives reads, and it goes before a
  hold. At the end the state is put wholly on the new weather, and that is held with
  `SET_WEATHER_TYPE(now, hold)`. Both weathers are checked against the game's type table first,
  because the game stores their indices unchecked.
* The game's timed transition (`SET_WEATHER_TYPE` with blend and seconds) isn't used any more. It
  lays the new weather over that state with a weight of its own, and many of the functions that read
  the state don't look at it: what they drive stays on the old weather and jumps when the new one is
  held. A hold over a state that is still on another weather also takes an
  extra step in the game (at `0x1D9081B`, a hard cut by the look of it), which is why stepping used
  to snap at the hold: it was held with the state still between the two.
* A mix is that state left part way: from Clouds to Overcast, 40% of the way, sent again every frame, a
  little further or back as the shares wander. (The game's cycle passes through the same states, but
  never stays in one.) The state has room for two weathers, so a change out of a mix goes by way of one
  of the two, and one into a mix by one of its two, all at an even speed. While a mix is up, the
  first of its two is held under it (`SET_WEATHER_TYPE`, hold but not now), which leaves the sky as it
  is: by that hold the mod tells whether a mission takes the weather or clears it.
* A game that doesn't keep a mix or a change where the mod puts it for ten seconds, or that breaks off
  three mixes in a row (a weather held by a mission or a menu doesn't count), gets no more mixes and no
  slow fades until it is started again: the mod fades to single weathers and the log says so. The log
  also has the shares each mix went through.
* A change left alone would be finished by the game in a minute, and then the game goes its own way.
  So it waits, re-sent as it is, while the screen is dark, and is ended at once if a mission takes
  the weather or the mod is switched off.
* Holding a weather ends a timed change of something else's (a mission's script). So a change that is
  done while one runs is held only after it, or after five minutes.
* Each fade is logged when it is done: how many of its steps the game took, what the game showed a
  quarter, half and three quarters of the way, and the largest step it showed. A real fade has nearly
  all its steps taken, about 25%, 50% and 75% (more where the sky was partway there already), and
  steps well under 1%.
* The weather is handed back with `CLEAR_WEATHER_TYPE_PERSIST`, which blends back to the natural
  cycle.

The rain fix reads the weather type table (0x38-byte records): a type names its kind at +0x30 and
its precipitation preset at +0x28, and the preset's `f32` at +0x18 is how hard it rains. (That number
isn't all: the game works the rain at the camera out anew each frame from other values, and takes the
preset's only where the weather is cut to. So it can rain under a dry preset.) Every
rainy type whose preset is dry is pointed at the preset of the base type that rains like it: rain
and thunder at rain's, heavy rain and thunderstorms at the thunderstorm's, showers at the
shower's, drizzle at the drizzle's, tropical storms at the hurricane's. Nothing changes unless
those base presets are found by name and rain. Each change is an atomic compare-and-swap, so a
value the game wrote is never overwritten, and missions that set their own weather get the game's presets back.

The weathers are drawn about a day of the game's ahead and kept as a plan, which only grows at its
end. A weather gives way only where it can't come any more: one that can't come out of the sky a
mission left, or fog planned for what has become midday. Then a short one leads back to the plan.

Spells last minutes of play, but they are timed on the game's clock, so that a weather planned for
15:00 comes at 15:00. Each in-game minute counts for the play time it takes, which the mod times for
each hour of the day (the game tells only a base speed, and the clock has been seen running slower than
that). An hour's new figure counts once that hour is over, so it doesn't shift what is coming next. When
the game's clock jumps (a loaded save, a checkpoint, a mission), the mod's own doesn't, and when it
stands still for over five minutes of play, the weather goes on by play time. The plan and the mod's clock
are saved to `VarIableWeather.state`. Time slept is added to the mod's clock (below).

Long spells are the exception: they are drawn in in-game days, by the length of a day as the mod has
timed it (taken as 4 hours of play at most, so a clock slowed down to real time doesn't make it rain
for two days of play). The odds that the next spell is a long one follow from that length too, so
that they come as far apart with any spell lengths and at any speed of the clock.

The season still counts wherever the mod has let go of the weather, so with
`SET_SEASON_AND_CYCLE` (the command the game's own season script uses) the mod puts the game on the
season of the chapter the save has reached (from the game's story flags, read with the read-only
`IS_STORY_FLAG_SET`), as that script would. It does so only while nothing holds the weather: when the
game starts, and in the moments after a mission that had it.

The game's type table holds every season's types at once (`am_rain_su`, `am_fog_au`...), so the mod can
hold any of them in any chapter. The spells are drawn in kinds of weather, and the version is drawn
when a weather is planned, so the plan, the phone, the schedule and the state file all know it. Three
kinds have a general version only (light overcast, heavy mixed sky, dark overcast), and half of the rest
lack a season or two. The showers under an open sky exist only as seasonal types, so spring's stand in
for a general one.

Most weathers have two names. "drizzle" is another name for the game's type `am_drizzle`: the game takes
both, and reports `am_drizzle` back. The mod asks for the plain names, so it puts what the game
reports back into those before it compares (`src/names.rs`). The log lists the pairs.

Missions are recognised by the game's mission flag (`GET_MISSION_FLAG`, what `SET_MISSION_FLAG` sets), once it
has been seen off in the session and for no more than an hour on end, since only scripts clear it. The
mod steps aside only once the mission sets its own weather (or clears the mod's), until the mission ends.
The mission controller module being loaded (one of the modules a script thread links, found as VIper finds
it) only says that there may be one: the game has it loaded in free roam too. Then the mod steps aside only
for a weather that something else holds, and takes the weather again once nothing has held one for a minute,
or the same one has been held for 20 (a minute, once the flag has told a mission in this session). A loaded
save clears the mod's hold. That is no mission's doing: the mod's weather is there again as the screen
clears. Where the flag can't be read, the
module counts as a mission.

The phone's Weather app shows the weather the game runs as the weather now, so that part follows the
mod by itself. Its next hours and tomorrow come from `GET_WEATHER_FORECAST`, which reads the game's
own calendar. Under PengVIn the mod watches the scripts' calls of that command (the host's native
watch) and, once the game has answered, writes its own coming weather and that weather's temperature
over the answer. The coming weather is read off the plan, each weather from halfway through the
fade to it, and of a mix the one that has the larger share at that minute. If the command can't be watched, the log says so and the app keeps the game's forecast.

Sleeping makes the game's clock jump, and so do loaded saves and missions. They are told apart by who
moves the clock: scripts do it with a few commands (`SET_CLOCK_TIME`, `ADD_TO_CLOCK_TIME` and others),
and a load, as far as the decompiled scripts show, without them. The mod watches those calls too and
adds up how far each one moved the clock. Once it has rested for half a second and the screen is light
again (or for three seconds in plain sight), and no mission flag and no loading screen, that time
was skipped: the mod's clock goes on by as much, and the weather is the one the plan has there. On a
dark screen that weather is there at once, else it fades in over 15 seconds. A move back, or of less
than five minutes or more than two days, doesn't count. The log has a line for each of five minutes or
more.

Every call into the game is wrapped in structured exception handling (`src/guard.c`), or under
PengVIn made through its guarded calls. A command
that faults is logged instead of crashing the game, and after 20 faults the mod stops itself.

The weather logic in `src/brain.rs` makes no game calls, so it is unit-tested: `cargo test`.
So is the schedule (`src/schedule.rs`).
`examples/simulate.rs` shows a timeline, the time shares, the mixes and the fade lengths over any
number of hours of play.
`examples/offline_check.rs` runs the binding and site checks against a `game_scarlett_master.exe`
on disk without starting it.

## Build

```powershell
cargo test --release
cargo build --release          # target\release\VarIableWeather.dll
powershell -ExecutionPolicy Bypass -File scripts\package.ps1   # dist\ with the files to copy
cargo run --release --example offline_check -- "G:\game_scarlett_master.exe"
```

This needs Rust (MSVC toolchain) and the Visual Studio C++ build tools (for MinHook and
`guard.c`).

On Linux it needs only Rust. `scripts/package.sh` tests, builds `target/release/libVarIableWeather.so`
and puts the folder to copy in `dist/`. `.github/workflows/pengvin.yml` does the same for each
published release and adds the ZIP to it.

## Credits

* **VIper community Weather Fix** (GPL-3.0-or-later, github.com/viper-mods/mod-weather-fix): the
  season commands, and the chapter season table it credits to the authors of a PS5 "Weather fix" patch
  authors (ZiZc3, TaPiOn-, idarius). Its former v0.1 dynamic weather (mission handling, weather
  kinds), and its notes on how 1.0.2.1 hands blends back to the cycle, shaped how blends are
  driven and held here.
* **VIper** (GPL-3.0-or-later, github.com/viper-community/viper): the verified 1.0.2.1 layout
  (engine sites, the weather and script thread tables, the mission controller's script hash) and
  the command signatures.
* **ViceHook** by Ethan Aldrich (MIT, github.com/0x000NULL/vicehook): finding the image under the
  layer, binding commands by their IDs, and ticking from `PLAYER_PED_ID`.
* **Larp Universal Rain Fix** by KetcappDev (MIT, github.com/KetcappDev/Larp-Universal-Rain-Fix):
  why the rain weathers don't rain (their presets are dry), the type and preset layout, and which
  of the game's presets each rainy kind takes.
* **VODKA's Rain Fix** (GPL-3.0-or-later, github.com/skuza-oss/vodka, #2326 by @kGierek, from
  Enlil's fix): the kinds it covers, and giving the game's presets back in missions.
* **MinHook** by Tsuda Kageyu (BSD-2-Clause), via the `minhook` crate (MIT).

## Licence

GPL-3.0-or-later (see `LICENSE`), as the VIper work it builds on.

Offline story mode only. This contains no game files or game code.
