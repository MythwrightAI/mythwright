//! Where the window opens: as it was left, where that is still somewhere
//! to be.
//!
//! The window's size, its place, whether it was maximised or full screen
//! and the screen it was on are kept in a small file in the user's
//! settings folder ([`FILE`]), written as the window is closed and once a
//! move or resize has settled ([`Settling`]). As it opens it is put back
//! ([`opening`]): on the screen it was on where that screen is still
//! there, else at its size in the middle of the main screen. What the file
//! says is a wish, never a reason not to open: a file missing or broken is
//! no file, and a size too small or too big for the screen is made to fit.
//!
//! Everything here is a function of plain values, so that it is tested
//! with no window. Places are in the desktop's own units, which are what a
//! system places windows by: pixels on Windows, and points (pixels over
//! the screen's scale) on Linux and macOS. A [`Screen`] says how many of
//! those one of the window's own (logical) pixels is there.

use std::path::Path;
use std::time::{Duration, Instant};

use serde_json::{Value, json};

/// The file in the user's settings folder that keeps the window's place.
pub const FILE: &str = "window.json";
/// The size the window opens at when nothing is kept, in its own pixels.
pub const DEFAULT: (u32, u32) = (1360, 860);
/// The smallest the window is let be, in its own pixels.
pub const MIN: (u32, u32) = (880, 560);
/// How long the window is to be still after a move or resize before its
/// place is written: a drag is many moves, and only where it ends is kept.
pub const QUIET: Duration = Duration::from_millis(600);
/// How much of the window's top must be on a screen for the window to be
/// there: the strip it is moved by, so that it can be taken hold of.
const GRIP: (u32, u32) = (120, 24);

/// A rectangle in the desktop's units.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Rect {
    pub x: i32,
    pub y: i32,
    pub width: u32,
    pub height: u32,
}

impl Rect {
    fn right(self) -> i64 {
        i64::from(self.x) + i64::from(self.width)
    }

    fn bottom(self) -> i64 {
        i64::from(self.y) + i64::from(self.height)
    }

    /// How much of `self` and `other` overlap, as width and height.
    fn overlap(self, other: Rect) -> (i64, i64) {
        let width = self.right().min(other.right()) - i64::from(self.x.max(other.x));
        let height = self.bottom().min(other.bottom()) - i64::from(self.y.max(other.y));
        (width.max(0), height.max(0))
    }
}

/// A screen there is, as the system says.
#[derive(Clone, Debug, PartialEq)]
pub struct Screen {
    /// What the system calls it, where it says.
    pub name: Option<String>,
    /// All of it.
    pub area: Rect,
    /// What is left for windows once the system's own bars and docks are
    /// taken off. Where the system does not say, all of it.
    pub work: Rect,
    /// How many of the desktop's units one of the window's pixels is here.
    pub scale: f64,
    /// Whether it is the main screen.
    pub primary: bool,
}

/// Which screen a window was on: its name and where it is among the
/// others, which together tell two screens of one model apart.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ScreenNamed {
    pub name: Option<String>,
    pub x: i32,
    pub y: i32,
}

impl Screen {
    fn named(&self) -> ScreenNamed {
        ScreenNamed { name: self.name.clone(), x: self.area.x, y: self.area.y }
    }
}

/// What is kept of the window.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Kept {
    /// Its size when it is neither maximised nor full screen, in its own
    /// pixels: what it goes back to when it is let out of either.
    pub width: u32,
    pub height: u32,
    /// Where its top left corner was then, in its own pixels from the top
    /// left corner of the screen it was on.
    pub x: i32,
    pub y: i32,
    pub maximized: bool,
    pub fullscreen: bool,
    /// The screen it was on, where the system said.
    pub screen: Option<ScreenNamed>,
}

/// How the window is to be opened.
#[derive(Clone, Debug, PartialEq)]
pub struct Opening {
    /// In its own pixels.
    pub width: u32,
    pub height: u32,
    /// Its top left corner, in the desktop's units; `None` leaves it to
    /// the system.
    pub at: Option<(i32, i32)>,
    pub maximized: bool,
    pub fullscreen: bool,
    /// Which of the screens it opens on, by its place in the list it was
    /// given.
    pub screen: Option<usize>,
}

/// The window as it is now, to be kept.
#[derive(Clone, Debug, PartialEq)]
pub struct Seen {
    /// In its own pixels.
    pub width: u32,
    pub height: u32,
    /// Its top left corner in the desktop's units, where the system says.
    pub at: Option<(i32, i32)>,
    pub maximized: bool,
    pub fullscreen: bool,
    pub minimized: bool,
    /// The screen it is on, where the system says.
    pub screen: Option<Screen>,
}

/// Where the window opens, given what was kept of it and the screens
/// there are now.
///
/// - On the screen it was on, at the place and size it had, where that
///   screen is still there (found by name and place, else by a name only
///   it has) and the window's top would be on a screen to take hold of.
/// - Otherwise at its size in the middle of the main screen (the first
///   there is, where none is said to be the main one).
/// - Its size is made to fit the screen's room for windows, and is never
///   under [`MIN`]. Maximised and full screen are kept wherever it opens.
/// - With nothing kept it opens at [`DEFAULT`], in the middle of the main
///   screen; with no screens known at all, wherever the system puts it.
pub fn opening(kept: Option<&Kept>, screens: &[Screen]) -> Opening {
    let size = kept.map_or(DEFAULT, |kept| (kept.width, kept.height));
    let (maximized, fullscreen) = kept.map_or((false, false), |kept| (kept.maximized, kept.fullscreen));
    let was_on = kept.and_then(|kept| Some((kept, find(kept.screen.as_ref()?, screens)?)));
    if let Some((kept, index)) = was_on {
        let screen = &screens[index];
        let (width, height) = fit(size, screen);
        let at = (
            screen.area.x.saturating_add(units(kept.x, screen.scale)),
            screen.area.y.saturating_add(units(kept.y, screen.scale)),
        );
        if reachable(at, width, screens, screen.scale) {
            return Opening { width, height, at: Some(at), maximized, fullscreen, screen: Some(index) };
        }
    }
    let Some(index) = screens.iter().position(|screen| screen.primary).or((!screens.is_empty()).then_some(0))
    else {
        let (width, height) = (size.0.max(MIN.0), size.1.max(MIN.1));
        return Opening { width, height, at: None, maximized, fullscreen, screen: None };
    };
    let screen = &screens[index];
    let (width, height) = fit(size, screen);
    Opening {
        width,
        height,
        at: Some(centred(width, height, screen)),
        maximized,
        fullscreen,
        screen: Some(index),
    }
}

/// What is to be kept of the window as it is now, given what was kept
/// before; `None` where nothing is to be written.
///
/// A window maximised or full screen keeps the size and place it had
/// before, which it goes back to; on a screen other than that one, the same
/// size in the middle of it. A window minimised is not where it will be
/// shown again, and nothing is kept of it. Nothing is written that is
/// written already.
pub fn keeping(before: Option<&Kept>, seen: &Seen) -> Option<Kept> {
    if seen.minimized {
        return None;
    }
    let named = seen.screen.as_ref().map(Screen::named);
    let kept = if seen.maximized || seen.fullscreen {
        let same_screen = before.is_some_and(|before| before.screen == named);
        match (before, &seen.screen) {
            (Some(before), _) if same_screen => {
                Kept { maximized: seen.maximized, fullscreen: seen.fullscreen, ..before.clone() }
            }
            (before, Some(screen)) => {
                let (width, height) =
                    fit(before.map_or(DEFAULT, |before| (before.width, before.height)), screen);
                let (x, y) = centred(width, height, screen);
                Kept {
                    width,
                    height,
                    x: pixels(x - screen.area.x, screen.scale),
                    y: pixels(y - screen.area.y, screen.scale),
                    maximized: seen.maximized,
                    fullscreen: seen.fullscreen,
                    screen: named,
                }
            }
            (Some(before), None) => {
                Kept { maximized: seen.maximized, fullscreen: seen.fullscreen, ..before.clone() }
            }
            (None, None) => Kept {
                width: DEFAULT.0,
                height: DEFAULT.1,
                x: 0,
                y: 0,
                maximized: seen.maximized,
                fullscreen: seen.fullscreen,
                screen: None,
            },
        }
    } else {
        let (origin, scale) = seen
            .screen
            .as_ref()
            .map_or(((0, 0), 1.0), |screen| ((screen.area.x, screen.area.y), screen.scale));
        let (x, y) = match seen.at {
            Some((x, y)) => (pixels(x - origin.0, scale), pixels(y - origin.1, scale)),
            None => before.map_or((0, 0), |before| (before.x, before.y)),
        };
        Kept {
            width: seen.width.max(1),
            height: seen.height.max(1),
            x,
            y,
            maximized: false,
            fullscreen: false,
            screen: named,
        }
    };
    (before != Some(&kept)).then_some(kept)
}

/// Reads what was kept; anything that is not all of it is nothing.
pub fn read(text: &str) -> Option<Kept> {
    let value: Value = serde_json::from_str(text).ok()?;
    let whole = |name: &str| value.get(name)?.as_u64().and_then(|n| u32::try_from(n).ok());
    let signed = |value: &Value, name: &str| value.get(name)?.as_i64().and_then(|n| i32::try_from(n).ok());
    let screen = match value.get("screen") {
        None | Some(Value::Null) => None,
        Some(screen) => Some(ScreenNamed {
            name: match screen.get("name") {
                None | Some(Value::Null) => None,
                Some(name) => Some(name.as_str()?.to_string()),
            },
            x: signed(screen, "x")?,
            y: signed(screen, "y")?,
        }),
    };
    Some(Kept {
        width: whole("width")?,
        height: whole("height")?,
        x: signed(&value, "x")?,
        y: signed(&value, "y")?,
        maximized: value.get("maximized")?.as_bool()?,
        fullscreen: value.get("fullscreen")?.as_bool()?,
        screen,
    })
}

/// What [`read`] reads.
pub fn written(kept: &Kept) -> String {
    let screen =
        kept.screen.as_ref().map(|screen| json!({ "name": screen.name, "x": screen.x, "y": screen.y }));
    let value = json!({
        "width": kept.width,
        "height": kept.height,
        "x": kept.x,
        "y": kept.y,
        "maximized": kept.maximized,
        "fullscreen": kept.fullscreen,
        "screen": screen,
    });
    let mut text = serde_json::to_string_pretty(&value).unwrap_or_default();
    text.push('\n');
    text
}

/// What is kept in the settings folder `dir`, if anything readable is.
pub fn load(dir: &Path) -> Option<Kept> {
    read(&std::fs::read_to_string(dir.join(FILE)).ok()?)
}

/// Keeps `kept` in the settings folder `dir`, made if it is not there, in
/// one step: whatever reads it reads the old or the new, never half.
pub fn save(dir: &Path, kept: &Kept) -> std::io::Result<()> {
    std::fs::create_dir_all(dir)?;
    kernel::given::put_in_place(&dir.join(FILE), written(kept).as_bytes())
}

/// Waits for the window to be still: told of each move and resize, it is
/// due once nothing has been told for [`QUIET`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Settling {
    due: Option<Instant>,
}

impl Settling {
    /// The window moved or changed size at `now`.
    pub fn stirred(&mut self, now: Instant) {
        self.due = Some(now + QUIET);
    }

    /// Whether the window has been still long enough at `now`; once it
    /// says so it waits for the next stir.
    pub fn settled(&mut self, now: Instant) -> bool {
        let settled = self.due.is_some_and(|due| now >= due);
        if settled {
            self.due = None;
        }
        settled
    }

    /// When it will be due, if it is waiting.
    pub fn deadline(&self) -> Option<Instant> {
        self.due
    }
}

/// The screen of `screens` that is the one named: by name and place, else
/// the only one by that name (the screens were arranged anew).
fn find(named: &ScreenNamed, screens: &[Screen]) -> Option<usize> {
    if let Some(index) = screens.iter().position(|screen| screen.named() == *named) {
        return Some(index);
    }
    named.name.as_ref()?;
    let mut alike = screens.iter().enumerate().filter(|(_, screen)| screen.name == named.name);
    match (alike.next(), alike.next()) {
        (Some((index, _)), None) => Some(index),
        _ => None,
    }
}

/// A size in the window's pixels made to fit the screen's room for
/// windows, and then raised to [`MIN`] where that is more.
fn fit(size: (u32, u32), screen: &Screen) -> (u32, u32) {
    let room = |units: u32| (f64::from(units) / screen.scale.max(0.1)).floor() as u32;
    (size.0.min(room(screen.work.width)).max(MIN.0), size.1.min(room(screen.work.height)).max(MIN.1))
}

/// Where a window of this size stands in the middle of the screen's room
/// for windows, never above or left of it.
fn centred(width: u32, height: u32, screen: &Screen) -> (i32, i32) {
    let work = screen.work;
    let spare =
        |room: u32, size: u32| ((i64::from(room) - i64::from(units_of(size, screen.scale))) / 2).max(0);
    let x = i64::from(work.x) + spare(work.width, width);
    let y = i64::from(work.y) + spare(work.height, height);
    (clamp(x), clamp(y))
}

/// Whether a window whose top left corner is at `at` and is `width` wide
/// has the strip along its top on some screen, enough to take hold of.
fn reachable(at: (i32, i32), width: u32, screens: &[Screen], scale: f64) -> bool {
    let grip = Rect { x: at.0, y: at.1, width: units_of(width, scale), height: units_of(GRIP.1, scale) };
    screens.iter().any(|screen| {
        let (wide, high) = grip.overlap(screen.work);
        let need = |size: u32, of: u32| i64::from(units_of(size.min(of), screen.scale));
        wide >= need(GRIP.0, width) && high >= need(GRIP.1, GRIP.1)
    })
}

/// The window's pixels as the desktop's units.
fn units(pixels: i32, scale: f64) -> i32 {
    clamp((f64::from(pixels) * scale).round() as i64)
}

fn units_of(pixels: u32, scale: f64) -> u32 {
    (f64::from(pixels) * scale).round().clamp(0.0, f64::from(u32::MAX)) as u32
}

/// The desktop's units as the window's pixels.
fn pixels(units: i32, scale: f64) -> i32 {
    clamp((f64::from(units) / scale.max(0.1)).round() as i64)
}

fn clamp(value: i64) -> i32 {
    value.clamp(i64::from(i32::MIN), i64::from(i32::MAX)) as i32
}
