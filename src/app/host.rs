//! The app's place on the phone: PengVIn's `phone` table (ABI v1.7, 0.3.2 or newer), and what it calls.
//! Every call from it comes on the game's script thread and returns at once.

use std::panic::{AssertUnwindSafe, catch_unwind};
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use std::sync::{LazyLock, Mutex};
use std::thread::JoinHandle;

use super::draw::{Font, tile};
use super::pages::Art;
use super::sound::Sound;
use super::words::Language;
use super::{App, NAME};
use crate::pengvin::{self, HostApi, Utf8};
use crate::{dlog, log, os, runtime};

/// The app's own name for its place on the phone, the same from run to run.
const KEY: &str = "weather";
/// The game's Weather app, which ours has the place of on the phone.
const GAMES: u32 = 0x5E18_DE2B;
/// The side of its icon.
const ICON: u32 = 256;

/// An app, for the host to add.
#[repr(C)]
struct PhoneApp {
    size: u32,
    flags: u32,
    key: Utf8,
    name: Utf8,
    icon: *const u8,
    icon_width: u32,
    icon_height: u32,
    title_icon: u64,
    title_app: u32,
    /// (`reserved` to a PengVIn that doesn't know it, which refuses an app with anything there.)
    replaces: u32,
    on_chosen: Option<unsafe extern "C" fn(user: usize)>,
    on_opened: Option<unsafe extern "C" fn(user: usize)>,
    on_press: Option<unsafe extern "C" fn(user: usize, press: u32, again: bool) -> bool>,
    on_wheel: Option<unsafe extern "C" fn(user: usize, notches: i32)>,
    on_closed: Option<unsafe extern "C" fn(user: usize, why: u32)>,
    user: usize,
}

/// A tile of the phone, the game's or a mod's.
#[repr(C)]
#[derive(Clone, Copy)]
struct PhoneTile {
    id: u32,
    flags: u32,
    label: u32,
    folder: u32,
    icon: u64,
    name: [u8; 96],
}

#[repr(C)]
#[derive(Clone, Copy)]
struct PhoneApi {
    ctx: usize,
    _prepare: usize,
    add: unsafe extern "C" fn(ctx: usize, app: *const PhoneApp) -> u32,
    remove: unsafe extern "C" fn(ctx: usize, id: u32) -> bool,
    _mark: usize,
    paint: unsafe extern "C" fn(ctx: usize, id: u32, rgba: *const u8, len: usize) -> bool,
    _open_close_state: [usize; 3],
    tiles: unsafe extern "C" fn(ctx: usize, out: *mut PhoneTile, stride: u32, cap: u32) -> u32,
}

/// Where the host's table has it.
const PHONE: usize = 1624;

const _: () = {
    use std::mem::offset_of;
    assert!(size_of::<PhoneApi>() == 80);
    assert!(offset_of!(PhoneApi, add) == 16);
    assert!(offset_of!(PhoneApi, paint) == 40);
    assert!(offset_of!(PhoneApi, tiles) == 72);
    assert!(size_of::<PhoneApp>() == 120);
    assert!(offset_of!(PhoneApp, icon) == 40);
    assert!(offset_of!(PhoneApp, title_icon) == 56);
    assert!(offset_of!(PhoneApp, replaces) == 68);
    assert!(offset_of!(PhoneApp, on_chosen) == 72);
    assert!(offset_of!(PhoneApp, user) == 112);
    assert!(size_of::<PhoneTile>() == 120);
};

static APP: LazyLock<App> = LazyLock::new(App::default);
/// Its id on the phone, 0 while it isn't there.
static ID: AtomicU32 = AtomicU32::new(0);
/// Whether it is there instead of the game's.
static INSTEAD: AtomicBool = AtomicBool::new(false);
/// Wanted on the next tick: the phone's sounds made ready, and those to play.
static OPENS: AtomicBool = AtomicBool::new(false);
static SOUNDS: Mutex<Vec<Sound>> = Mutex::new(Vec::new());
/// The language the app's name on the phone is in, and when the game's was last asked (ms).
static NAMED: Mutex<(Language, u64)> = Mutex::new((Language::English, 0));
/// Why it closed: by Back, to the phone's home.
const BY_BACK: u32 = 0;
/// The thread that draws it, from the first time it is opened.
static PAINTER: Mutex<Option<JoinHandle<()>>> = Mutex::new(None);

/// Puts the app on the phone. Only while the mod loads. Whether it is there.
pub fn add(h: &HostApi) -> bool {
    let Some(api) = pengvin::table::<PhoneApi>(h, PHONE) else { return false };
    // (The game isn't up yet to tell its language.)
    INSTEAD.store(true, Ordering::Relaxed);
    let mut id = put(&api, Language::English);
    if id == 0 {
        INSTEAD.store(false, Ordering::Relaxed);
        id = put(&api, Language::English);
    }
    ID.store(id, Ordering::Release);
    match (id, INSTEAD.load(Ordering::Relaxed)) {
        (0, _) => {}
        (_, true) => log!("{NAME} is on the phone instead of the game's Weather app, as long as the mod runs"),
        (_, false) => log!("{NAME} is on the phone beside the game's Weather app: this PengVIn can't put it in that one's place"),
    }
    id != 0
}

/// Adds the app under its name in this language, or changes the one that is there. Its id, 0 for none.
fn put(api: &PhoneApi, l: Language) -> u32 {
    static ICON_DRAWN: LazyLock<Option<Vec<u8>>> = LazyLock::new(|| Font::new().and_then(|f| tile(&f, ICON)));
    let icon = ICON_DRAWN.as_ref();
    let app = PhoneApp {
        size: size_of::<PhoneApp>() as u32,
        flags: 0,
        key: Utf8::new(KEY),
        name: Utf8::new(l.app()),
        // (Without an icon of its own it gets one of PengVIn's.)
        icon: icon.map_or(std::ptr::null(), |i| i.as_ptr()),
        icon_width: if icon.is_some() { ICON } else { 0 },
        icon_height: if icon.is_some() { ICON } else { 0 },
        title_icon: 0,
        title_app: 0,
        replaces: if INSTEAD.load(Ordering::Relaxed) { GAMES } else { 0 },
        on_chosen: Some(chosen),
        on_opened: Some(opened),
        on_press: Some(press),
        on_wheel: Some(wheel),
        on_closed: Some(closed),
        user: 0,
    };
    // SAFETY: the host copies the app and what it points to; the functions live as long as the
    // library, which is never unloaded.
    unsafe { (api.add)(api.ctx, &app) }
}

/// Calls the app on the phone as the game's language has it, once that is known or when it changes.
fn name(now: u64) {
    const EVERY_MS: u64 = 1_000;
    let mut named = NAMED.lock().unwrap_or_else(|e| e.into_inner());
    if now.wrapping_sub(named.1) < EVERY_MS {
        return;
    }
    named.1 = now;
    let Some(l) = runtime::language().filter(|l| *l != named.0) else { return };
    named.0 = l;
    let put = api().map_or(0, |api| put(&api, l));
    log!("the app is called {} on the phone{}", l.app(), if put == 0 { ": the phone didn't take that name" } else { "" });
}

/// Gives the game's Weather app its place back, beside ours: the mod has stopped, and ours tells no more.
fn step_aside() {
    if !INSTEAD.swap(false, Ordering::Relaxed) {
        return;
    }
    let l = NAMED.lock().unwrap_or_else(|e| e.into_inner()).0;
    if let Some(api) = api() {
        put(&api, l);
    }
}

fn api() -> Option<PhoneApi> {
    pengvin::table(pengvin::host()?, PHONE)
}

/// Something of the app panicked: it goes off the phone, and the rest of the mod carries on.
fn fail(what: &str) {
    let id = ID.swap(0, Ordering::AcqRel);
    APP.end();
    if id == 0 {
        return;
    }
    log!("a panic in {NAME} ({what}): the app is off the phone until the game starts again; the weather carries on");
    if let Some(api) = api() {
        // SAFETY: plain values. Nothing of ours is locked here.
        unsafe { (api.remove)(api.ctx, id) };
    }
}

fn guarded<R>(what: &str, f: impl FnOnce() -> R) -> Option<R> {
    let r = catch_unwind(AssertUnwindSafe(f));
    if r.is_err() {
        fail(what);
    }
    r.ok()
}

unsafe extern "C" fn chosen(_user: usize) {
    static LOGGED: AtomicBool = AtomicBool::new(false);
    if !LOGGED.load(Ordering::Relaxed) {
        guarded("chosen", || LOGGED.store(log_tiles(), Ordering::Relaxed));
    }
}

unsafe extern "C" fn opened(_user: usize) {
    guarded("opened", || {
        start_painter();
        OPENS.store(true, Ordering::Relaxed);
        APP.opened();
        dlog!("{NAME} is open");
    });
}

unsafe extern "C" fn press(_user: usize, press: u32, _again: bool) -> bool {
    guarded("a press", || {
        let (used, sound) = APP.press(press);
        hear(sound);
        used
    })
    .unwrap_or(false)
}

/// Has a sound played on the next tick.
fn hear(sound: Option<Sound>) {
    /// More at once than anybody hears apart.
    const MOST: usize = 4;
    let mut sounds = SOUNDS.lock().unwrap_or_else(|e| e.into_inner());
    if sounds.len() < MOST {
        sounds.extend(sound);
    }
}

unsafe extern "C" fn wheel(_user: usize, notches: i32) {
    guarded("the wheel", || hear(APP.wheel(notches)));
}

unsafe extern "C" fn closed(_user: usize, why: u32) {
    // (Put away, or with a call or a menu over it, the game has its own sound for that.)
    guarded("closed", || {
        hear((why == BY_BACK).then_some(Sound::Back));
        APP.closed();
    });
}

fn start_painter() {
    let mut painter = PAINTER.lock().unwrap_or_else(|e| e.into_inner());
    if painter.is_some() {
        return;
    }
    let run = || {
        guarded("the drawing", || {
            let Some(mut art) = Art::new() else {
                log!("{NAME} can't read its font: it stays dark");
                return;
            };
            let mut first = true;
            APP.paint_until_ended(&mut art, |rgba, ms| {
                let Some(api) = api() else { return };
                // SAFETY: the picture is ours, and as long as it says; the host copies it. (It takes
                // none once the app has closed.)
                let shown = unsafe { (api.paint)(api.ctx, ID.load(Ordering::Acquire), rgba.as_ptr(), rgba.len()) };
                if std::mem::take(&mut first) {
                    log!("{NAME} drew its first page in {ms} ms{}", if shown { "" } else { ", but the phone didn't take it" });
                }
            });
        });
    };
    match std::thread::Builder::new().name("weather-app".into()).spawn(run) {
        Ok(t) => *painter = Some(t),
        Err(e) => log!("{NAME} can't be drawn: {e}"),
    }
}

/// On the game's script thread, after a tick: what the app tells, if it is open.
pub fn feed() {
    if ID.load(Ordering::Relaxed) == 0 {
        return;
    }
    let now = os::ticks_ms();
    guarded("the weather it tells", || {
        if APP.wants_report(now)
            && let Some(report) = runtime::report()
        {
            APP.tell(report, now);
        }
        if OPENS.load(Ordering::Relaxed) && runtime::app_opened().is_some() {
            OPENS.store(false, Ordering::Relaxed);
        }
        let mut sounds = SOUNDS.lock().unwrap_or_else(|e| e.into_inner());
        if !sounds.is_empty() && runtime::play(&sounds).is_some() {
            sounds.clear();
        }
        drop(sounds);
        if crate::hook::stopped() {
            step_aside();
        } else {
            name(now);
        }
    });
}

/// The game is closing: no thread of the app's outlives this.
pub fn end() {
    APP.end();
    let painter = PAINTER.lock().unwrap_or_else(|e| e.into_inner()).take();
    if let Some(t) = painter {
        let _ = t.join();
    }
}

/// The phone's own apps, once, for the log: which one is the game's Weather app. Whether there were any
/// (not while the phone's home is away).
fn log_tiles() -> bool {
    let Some(api) = api() else { return false };
    let none = PhoneTile { id: 0, flags: 0, label: 0, folder: 0, icon: 0, name: [0; 96] };
    let mut tiles = vec![none; 96];
    // SAFETY: room for as many tiles as it says, of the size it says.
    let n = unsafe { (api.tiles)(api.ctx, tiles.as_mut_ptr(), size_of::<PhoneTile>() as u32, tiles.len() as u32) };
    let named = |t: &PhoneTile| {
        let end = t.name.iter().position(|&b| b == 0).unwrap_or(t.name.len());
        format!("{} {:#010x}", String::from_utf8_lossy(&t.name[..end]), t.id)
    };
    let list: Vec<String> = tiles.iter().take(n as usize).map(named).collect();
    if !list.is_empty() {
        log!("the phone's apps: {}", list.join(", "));
    }
    !list.is_empty()
}
