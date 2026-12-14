//! The desktop app: a window onto the daemon's client.

use std::path::Path;
use std::process::ExitCode;
use std::time::{Duration, Instant};

use desktop::placed::{self, Kept, Rect, Screen, Seen};
use desktop::{Ask, Edge, Framing};
use tao::dpi::{LogicalPosition, LogicalSize, PhysicalPosition};
use tao::event::{Event, WindowEvent};
use tao::event_loop::{ControlFlow, EventLoopBuilder};
use tao::monitor::MonitorHandle;
use tao::window::{Fullscreen, Icon, ResizeDirection, Theme, Window, WindowBuilder};
use wry::WebViewBuilder;

/// What the window's loop is told: what the client asks of the window, and, once the window knows it, where it is to
/// go (or what is wrong), which is asked off the window's thread.
enum Heard {
    Asked(Ask),
    Opening(Result<String, String>),
}

fn main() -> ExitCode {
    let began = Instant::now();
    let times = desktop::says_times(std::env::var(brand::env_var("WINDOW_TIMES")).ok().as_deref());
    let say_time = move |what: &str| {
        if times {
            eprintln!("{}", desktop::time_line(what, began.elapsed()));
        }
    };
    let args: Vec<String> = std::env::args().skip(1).collect();
    let asked = match desktop::Asked::read(&args) {
        Ok(asked) => asked,
        Err(err) => {
            eprintln!("error: {err}");
            return ExitCode::from(2);
        }
    };
    if asked.help {
        println!(
            "{name}: the desktop app.\n\n\
             usage: desktop [--url ADDRESS] [--no-start] [--wsl] [--link LINK] [--system-frame]\n\n\
             Opens the client in a window. The daemon is looked for at --url, then\n\
             {prefix}_URL, then where you last signed in, then {default}. If it is\n\
             on this machine and not running, it is started, and it keeps running\n\
             after the window is closed.\n\n\
             --no-start starts nothing: the window opens onto a daemon that is\n\
             answering at the address already, and where none is it says so and\n\
             ends. For an address that only looks as if it is on this machine, as\n\
             a daemon in WSL does from Windows (--url http://127.0.0.1:7700).\n\n\
             --wsl is for the window on Windows and the daemon in WSL: it starts\n\
             nothing, and signs in by a link it asks WSL's own {cli} for, as\n\
             `{cli} open --link` gives one there (127.0.0.1:7700 unless --url says).\n\n\
             --link LINK opens a link `{cli} open --link` printed, signed in by it,\n\
             onto the daemon it is of. It is good once, within a minute.\n\n\
             The window draws its own top bar. --system-frame gives it the\n\
             system's title bar instead, for a system on which that works better.\n\n\
             It opens at once on the loading screen and goes to the client once\n\
             it has the link. {prefix}_WINDOW_TIMES=1 has it say on its error\n\
             stream how long each part took: the window shown, the link, the page.",
            name = brand::DISPLAY,
            cli = brand::CLI,
            prefix = brand::ENV_PREFIX,
            default = brand::DEFAULT_URL
        );
        return ExitCode::SUCCESS;
    }
    let env = std::env::var(brand::env_var("URL")).ok();
    let saved = desktop::saved_address(&brand::config_dir());
    // A sign-in link carries its daemon's address; told nothing, the window on Windows given `--wsl` is for WSL's.
    let url = match &asked.link {
        Some(link) => desktop::link_address(link).unwrap_or_else(|| brand::DEFAULT_URL.to_string()),
        None if asked.wsl => desktop::address(asked.url.as_deref(), None, None),
        None => desktop::address(asked.url.as_deref(), env.as_deref(), saved.as_deref()),
    };

    // With links followed: the app is installed as a copy in a folder of
    // its own, beside the daemon it starts, and run through a link to it.
    let beside = std::env::current_exe()
        .ok()
        .map(|exe| kernel::whole::whole(&exe).unwrap_or(exe))
        .and_then(|exe| exe.parent().map(std::path::Path::to_path_buf));
    let program = desktop::daemon_program(beside.as_deref());
    if asked.starts_none() {
        // Asked of the address and of nothing else, and before anything
        // of a window is made: where nobody answers, nothing is shown. It
        // is quick (a connection on this machine), so it is asked first.
        if !desktop::answers(&url) {
            eprintln!("error: {}", desktop::unanswered(&url));
            return ExitCode::FAILURE;
        }
        say_time("the daemon answered");
    }
    let framing = Framing::choose(asked.system_frame);

    // The client's messages arrive in the middle of the web view's own
    // work; they are handed to the loop below, which owns the window.
    // What the window calls itself to the desktop, before anything of the toolkit is made: the name its menu entry and
    // icon are filed under (`app_id` in brand.toml), so that a desktop that finds a window's icon by its entry (Wayland,
    // and WSLg showing it on the Windows taskbar) draws the product's and not a generic one. Set as the program's name,
    // not as an application id, which would make a second window hand itself to the first.
    #[cfg(target_os = "linux")]
    gtk::glib::set_prgname(Some(brand::APP_ID));
    let event_loop = EventLoopBuilder::<Heard>::with_user_event().build();
    let to_window = event_loop.create_proxy();
    let told_where = event_loop.create_proxy();
    // The window's own icon, where a system gives a window one (Linux and
    // Windows; on macOS it is the application's, which a bundle carries).
    // Without it the window is still a window.
    let icon = Icon::from_rgba(desktop::ICON.to_vec(), desktop::ICON_SIDE, desktop::ICON_SIDE).ok();
    // As it was left, where that is still somewhere to be (`placed`).
    let settings = brand::config_dir();
    let mut kept = placed::load(&settings);
    let monitors: Vec<MonitorHandle> = event_loop.available_monitors().collect();
    let primary = event_loop.primary_monitor();
    let screens: Vec<Screen> = monitors.iter().map(|monitor| screen(monitor, primary.as_ref())).collect();
    let placing = placed::opening(kept.as_ref(), &screens);
    let window_builder = WindowBuilder::new()
        .with_title(brand::DISPLAY)
        .with_window_icon(icon)
        .with_inner_size(LogicalSize::new(f64::from(placing.width), f64::from(placing.height)))
        .with_min_inner_size(LogicalSize::new(f64::from(placed::MIN.0), f64::from(placed::MIN.1)))
        .with_maximized(placing.maximized)
        // The client draws the top of the window; the system's bar would be
        // a second one above it.
        .with_decorations(framing != Framing::Page);
    let window_builder = match placing.at {
        // The desktop's units are pixels on Windows and points elsewhere.
        Some((x, y)) if cfg!(windows) => window_builder.with_position(PhysicalPosition::new(x, y)),
        Some((x, y)) => window_builder.with_position(LogicalPosition::new(f64::from(x), f64::from(y))),
        None => window_builder,
    };
    let window_builder = if placing.fullscreen {
        let on = placing.screen.and_then(|index| monitors.get(index).cloned());
        window_builder.with_fullscreen(Some(Fullscreen::Borderless(on)))
    } else {
        window_builder
    };
    #[cfg(target_os = "macos")]
    let window_builder = if framing == Framing::Overlay {
        use tao::platform::macos::WindowBuilderExtMacOS;
        window_builder
            .with_titlebar_transparent(true)
            .with_fullsize_content_view(true)
            .with_title_hidden(true)
    } else {
        window_builder
    };
    let window = match window_builder.build(&event_loop) {
        Ok(window) => window,
        Err(err) => {
            eprintln!("error: could not open a window: {err}");
            return ExitCode::FAILURE;
        }
    };
    // At once on the loading screen (card 1310): whatever is slow, a daemon started or a link asked of WSL's program
    // (a cold `wsl.exe` takes seconds), is waited on with the window already shown, and it goes on from there.
    let first = kernel::booting::first(kernel::booting::shipped().len());
    // A profile of its own, by its daemon's address: no other program's window shares its cookies (card 1392).
    let mut profile = wry::WebContext::new(Some(desktop::web_profile(&brand::config_dir(), &url)));
    let builder = WebViewBuilder::new_with_web_context(&mut profile).with_html(desktop::loading_page(first));
    let builder =
        builder.with_initialization_script(desktop::page_setup(framing)).with_ipc_handler(move |request| {
            if let Some(ask) = Ask::from_message(request.body()) {
                let _ = to_window.send_event(Heard::Asked(ask));
            }
        });
    // How long until the client's page has loaded, its script in: a page of the daemon's, not the loading screen.
    // From then on the loading screen's own kind of address is nobody's to go to (`desktop::going`).
    let opened = std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false));
    let loaded = opened.clone();
    let builder = builder.with_on_page_load_handler(move |event, at| {
        if at.starts_with("http") {
            loaded.store(true, std::sync::atomic::Ordering::SeqCst);
        }
        if matches!(event, wry::PageLoadEvent::Finished) && at.starts_with("http") {
            say_time("page loaded");
        }
    });
    let is_open = move || opened.load(std::sync::atomic::Ordering::SeqCst);
    let also_open = is_open.clone();
    // The window shows the daemon it was opened for and nothing else. A
    // page of somewhere else is for the system's browser, which has no
    // session of this daemon's and no say over this window.
    let daemon = url.clone();
    let builder = builder.with_navigation_handler(move |to| match desktop::going(&daemon, &to, is_open()) {
        desktop::Going::Here => true,
        desktop::Going::Outside => {
            desktop::open_outside(&to);
            false
        }
        desktop::Going::Nowhere => false,
    });
    let daemon = url.clone();
    // The same for a window a page asks to have opened: one of the
    // daemon's own is the web view's to open as it does, anything else is
    // not opened here.
    let builder =
        builder.with_new_window_req_handler(move |to, _| match desktop::going(&daemon, &to, also_open()) {
            desktop::Going::Here => wry::NewWindowResponse::Allow,
            desktop::Going::Outside => {
                desktop::open_outside(&to);
                wry::NewWindowResponse::Deny
            }
            desktop::Going::Nowhere => wry::NewWindowResponse::Deny,
        });
    // Light or dark as the system is set, where the web view would get that
    // wrong left to itself.
    if let Some(dark) = desktop::system_dark() {
        window.set_theme(Some(if dark { Theme::Dark } else { Theme::Light }));
    }
    #[cfg(not(target_os = "linux"))]
    let webview = builder.build(&window);
    #[cfg(target_os = "linux")]
    let webview = {
        use tao::platform::unix::WindowExtUnix;
        use wry::WebViewBuilderExtUnix;
        match window.default_vbox() {
            Some(container) => builder.build_gtk(container),
            None => builder.build(&window),
        }
    };
    let webview = match webview {
        Ok(webview) => std::rc::Rc::new(webview),
        Err(err) => {
            eprintln!("error: this system's web view could not be started: {err}");
            eprintln!("The client is also at {url} in any browser.");
            return ExitCode::FAILURE;
        }
    };
    // GTK moves the keyboard between widgets with Ctrl and Tab, Shift or not,
    // and the web view never hears Ctrl, Shift and Tab: the window takes both
    // first and turns the client's tabs, as a browser turns its own.
    #[cfg(target_os = "linux")]
    {
        use gtk::prelude::*;
        use tao::platform::unix::WindowExtUnix;
        let turning = std::rc::Rc::clone(&webview);
        window.gtk_window().connect_key_press_event(move |_, key| {
            let held = key.state();
            let ctrl = held.contains(gtk::gdk::ModifierType::CONTROL_MASK);
            let other =
                held.intersects(gtk::gdk::ModifierType::MOD1_MASK | gtk::gdk::ModifierType::SUPER_MASK);
            let named = key.keyval();
            let step = if !ctrl || other {
                0
            } else if named == gtk::gdk::keys::constants::ISO_Left_Tab {
                -1
            } else if named == gtk::gdk::keys::constants::Tab {
                if held.contains(gtk::gdk::ModifierType::SHIFT_MASK) { -1 } else { 1 }
            } else {
                0
            };
            if step == 0 {
                return gtk::glib::Propagation::Proceed;
            }
            let _ = turning.evaluate_script(&format!("window.__turnTabs && window.__turnTabs({step})"));
            gtk::glib::Propagation::Stop
        });
    }
    say_time("window shown");
    // Where it is to go, asked off the window's thread, which goes on drawing the loading screen meanwhile.
    {
        let (url, link, wsl, starts_none) = (url.clone(), asked.link.clone(), asked.wsl, asked.starts_none());
        std::thread::spawn(move || {
            let trouble = if starts_none {
                None
            } else {
                desktop::ensure_running(&url, &program, Duration::from_secs(15)).err()
            };
            // Opened signed in, by a link the daemon's own program asks for.
            let opening = desktop::opening(trouble, link.as_deref(), || {
                if wsl {
                    desktop::signed_in_through_wsl(&url)
                } else {
                    desktop::signed_in_address(&url, &program)
                }
            });
            say_time(if opening.is_ok() { "link" } else { "no daemon" });
            let _ = told_where.send_event(Heard::Opening(opening));
        });
    }

    let mut settling = placed::Settling::default();
    event_loop.run(move |event, _, control_flow| {
        // The profile lives as long as its web view.
        let _ = &profile;
        match event {
            Event::UserEvent(Heard::Opening(opening)) => {
                let gone = match &opening {
                    Ok(to) => webview.load_url(to),
                    Err(message) => webview.load_html(&desktop::trouble_page(message)),
                };
                if let Err(err) = gone {
                    eprintln!("error: the window could not go to the client: {err}");
                    eprintln!("The client is also at {url} in any browser.");
                }
            }
            // Only the window closes. The daemon is the fleet's conductor
            // and carries on.
            Event::WindowEvent { event: WindowEvent::CloseRequested, .. }
            | Event::UserEvent(Heard::Asked(Ask::Close)) => {
                keep(&window, &settings, &mut kept);
                *control_flow = ControlFlow::Exit;
                return;
            }
            // A drag is many moves: only where it ends is written.
            Event::WindowEvent {
                event:
                    WindowEvent::Moved(_) | WindowEvent::Resized(_) | WindowEvent::ScaleFactorChanged { .. },
                ..
            } => settling.stirred(Instant::now()),
            // The client's bar standing in for the system's. Each of these
            // can be refused by the system (a tiling one will not be
            // dragged), and then nothing happens, which is right.
            Event::UserEvent(Heard::Asked(Ask::Drag)) => {
                let _ = window.drag_window();
            }
            Event::UserEvent(Heard::Asked(Ask::Resize(edge))) => {
                let _ = window.drag_resize_window(match edge {
                    Edge::North => ResizeDirection::North,
                    Edge::South => ResizeDirection::South,
                    Edge::East => ResizeDirection::East,
                    Edge::West => ResizeDirection::West,
                    Edge::NorthEast => ResizeDirection::NorthEast,
                    Edge::NorthWest => ResizeDirection::NorthWest,
                    Edge::SouthEast => ResizeDirection::SouthEast,
                    Edge::SouthWest => ResizeDirection::SouthWest,
                });
            }
            Event::UserEvent(Heard::Asked(Ask::Minimize)) => window.set_minimized(true),
            Event::UserEvent(Heard::Asked(Ask::Maximize)) => window.set_maximized(!window.is_maximized()),
            _ => {}
        }
        if settling.settled(Instant::now()) {
            keep(&window, &settings, &mut kept);
        }
        *control_flow = settling.deadline().map_or(ControlFlow::Wait, ControlFlow::WaitUntil);
    })
}

/// Writes what is to be kept of the window as it is now, where that is
/// anything new. Not kept is not an error: the window opens at its usual
/// size next time, and it is said once for each change that was not.
fn keep(window: &Window, settings: &Path, kept: &mut Option<Kept>) {
    let primary = window.primary_monitor();
    let scale = window.scale_factor();
    let size = window.inner_size().to_logical::<f64>(scale);
    let seen = Seen {
        width: size.width.round() as u32,
        height: size.height.round() as u32,
        at: window.outer_position().ok().map(|at| (units(at.x, scale), units(at.y, scale))),
        maximized: window.is_maximized(),
        fullscreen: window.fullscreen().is_some(),
        minimized: window.is_minimized(),
        screen: window.current_monitor().map(|monitor| screen(&monitor, primary.as_ref())),
    };
    if let Some(now) = placed::keeping(kept.as_ref(), &seen) {
        if let Err(err) = placed::save(settings, &now) {
            eprintln!("The window's size and place could not be kept in {}: {err}", settings.display());
        }
        *kept = Some(now);
    }
}

/// A physical pixel of a screen or window at `scale` as the desktop's
/// units: itself on Windows, which places windows by pixels; over the
/// scale on Linux and macOS, which place them by points.
fn units(pixels: i32, scale: f64) -> i32 {
    if cfg!(windows) { pixels } else { (f64::from(pixels) / scale).round() as i32 }
}

/// A screen as `placed` takes it.
fn screen(monitor: &MonitorHandle, primary: Option<&MonitorHandle>) -> Screen {
    let scale = monitor.scale_factor();
    let (at, size) = (monitor.position(), monitor.size());
    let length = |pixels: u32| units(i32::try_from(pixels).unwrap_or(i32::MAX), scale).max(0) as u32;
    let area = Rect {
        x: units(at.x, scale),
        y: units(at.y, scale),
        width: length(size.width),
        height: length(size.height),
    };
    Screen {
        name: monitor.name(),
        area,
        work: work_area(monitor).unwrap_or(area),
        scale: if cfg!(windows) { scale } else { 1.0 },
        primary: primary == Some(monitor),
    }
}

/// What a screen leaves for windows once its bars and docks are taken
/// off, in points. GTK says; `tao` does not, and on Windows and macOS
/// asking the system is unsafe code, which is not written here, so there
/// the whole screen is taken.
#[cfg(target_os = "linux")]
fn work_area(monitor: &MonitorHandle) -> Option<Rect> {
    use gtk::gdk::prelude::MonitorExt;
    use tao::platform::unix::MonitorHandleExtUnix;
    let work = monitor.gdk_monitor().workarea();
    let length = |points: i32| u32::try_from(points).ok().filter(|points| *points > 0);
    Some(Rect { x: work.x(), y: work.y(), width: length(work.width())?, height: length(work.height())? })
}

#[cfg(not(target_os = "linux"))]
fn work_area(_: &MonitorHandle) -> Option<Rect> {
    None
}
