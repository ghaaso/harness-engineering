//! The session tool's window: one program that runs the session tool's server on its own thread (127.0.0.1:7419 by
//! default) and shows its page in one window. The page is built into the program; it keeps its HTTP calls, and no
//! Tauri command is registered.
//!
//! Arguments are the server's (`--port`, `--repo`, `--home`, `--logs`, `--front`, `--now`, and the same variables).
//! Without `--repo` the repository is the folder the program was started in (the plugin starts it in the project);
//! without `--front` the outbox lives in the program's own data folder.
//!
//! FM-33: when 7419 is taken by another program, the server takes the next free port of `server::app::PORTS` on
//! 127.0.0.1 (the sessions' relay mod asks the same list, so it finds the program there) and the window loads
//! that. The page's origin then differs, so what the page keeps in `localStorage` also lives in a file the program
//! owns (`page-settings.json` in its data folder): restored into the page before its scripts run, saved on each change.
//!
//! Started with `SESSION_TOOL_WINDOW=background` (the checks and builders do; owner: r58-0050), the window opens out of
//! sight: placed wholly left of every monitor, shown without taking the focus, left out of the taskbar, and never brought
//! forward by a second start. It stays a normal shown window, so WebView2 keeps drawing and its debugging port answers.
//!
//! One copy runs at a time (its one-copy port 7449), except for the checks: a background start with
//! `SESSION_TOOL_LANE=2`, `3` or `4` is the copy of that lane, with its own one-copy port (7450 to 7452) and its own data
//! folder (`lane-<n>` in the program's), beside the copy on lane 1. Its server and debugging ports come from the checks
//! as for lane 1 (`--port`, `WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS`).
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use std::io::Write;
use std::net::{Ipv4Addr, SocketAddr, TcpListener, TcpStream};
use std::path::{Path, PathBuf};

use server::app::{self, Options, Page};
use server::error::ServeError;
use server::live;
use tauri::{AppHandle, Manager, WebviewUrl, WebviewWindowBuilder};

/// The page, built into the program (`front/index.html`, made by the build from the tool's page).
const PAGE: &[u8] = include_bytes!("../front/index.html");

/// The file, in the program's data folder, that keeps the page's `localStorage`.
const SETTINGS_FILE: &str = "page-settings.json";

/// Runs in the window before the page's own scripts, on the program's server only (a page that answers no
/// `GET /settings` is left alone). It puts the file's settings into `localStorage` (the file wins; with no file yet,
/// what the origin holds is written to it), then saves the whole of `localStorage` after each `setItem`,
/// `removeItem` and `clear`. Requests are synchronous so a change is in the file before the call returns.
const KEEP_SETTINGS: &str = r"(function () {
  if (location.hostname !== '127.0.0.1') return;
  var ls;
  try { ls = window.localStorage; } catch (e) { return; }
  function ask(method, body) {
    var x = new XMLHttpRequest();
    x.open(method, '/settings', false);
    if (body !== undefined) x.setRequestHeader('content-type', 'application/json');
    x.send(body === undefined ? null : body);
    return x;
  }
  var got;
  try { got = ask('GET'); } catch (e) { return; }
  if (got.status !== 200) return;
  var S = Storage.prototype, setItem = S.setItem, removeItem = S.removeItem, clear = S.clear, getItem = S.getItem;
  function save() {
    var all = {};
    for (var i = 0; i < ls.length; i++) { var k = ls.key(i); all[k] = getItem.call(ls, k); }
    try { ask('POST', JSON.stringify(all)); } catch (e) { return; }
  }
  var kept = null;
  try { kept = JSON.parse(got.responseText); } catch (e) { kept = null; }
  if (kept && typeof kept === 'object') {
    clear.call(ls);
    Object.keys(kept).forEach(function (k) { setItem.call(ls, k, String(kept[k])); });
  } else if (ls.length) {
    save();
  }
  function watched(f) {
    return function () { var r = f.apply(this, arguments); if (this === ls) save(); return r; };
  }
  S.setItem = watched(setItem);
  S.removeItem = watched(removeItem);
  S.clear = watched(clear);
})();";

/// The loopback port that keeps one copy running: the first copy listens, a second start
/// connects, asks the first to come forward and exits.
const SINGLE_PORT: u16 = 7449;

/// The variable that puts a check's copy on a lane of its own (2, 3 or 4), beside the copy on lane 1. Only a background
/// start reads it (the checks start every copy in the background; owner: r58-0050), so a normal start keeps one copy.
const LANE_VAR: &str = "SESSION_TOOL_LANE";

/// The one-copy port of each lane. Lane 1's is the normal start's; the checks keep all four free for the program.
const LANE_PORTS: [(u8, u16); 4] = [(1, SINGLE_PORT), (2, 7450), (3, 7451), (4, 7452)];

/// The lane of this start: 1, unless a background start names lane 2, 3 or 4. A value that names no lane is an error,
/// so the caller can say so (the copy then runs as lane 1).
fn lane_of(value: Option<&str>, quiet: bool) -> Result<u8, String> {
    let Some(value) = value.filter(|_| quiet) else {
        return Ok(1);
    };
    value
        .trim()
        .parse::<u8>()
        .ok()
        .filter(|n| LANE_PORTS.iter().any(|&(lane, _)| lane == *n))
        .ok_or_else(|| {
            format!("{LANE_VAR}={value} names no lane of 1 to 4; this copy runs as lane 1")
        })
}

/// The one-copy port of a lane (lane 1's for a lane not listed).
fn single_port(lane: u8) -> u16 {
    LANE_PORTS
        .iter()
        .find(|&&(l, _)| l == lane)
        .map_or(SINGLE_PORT, |&(_, port)| port)
}

fn single_addr(lane: u8) -> SocketAddr {
    SocketAddr::from((Ipv4Addr::LOCALHOST, single_port(lane)))
}

/// The data folder of a lane: the program's own for lane 1; `lane-<n>` inside it for the others, which then holds that
/// copy's settings file, its outbox (without `--front`) and its WebView2 data. Two copies on one WebView2 data folder
/// share one browser process, so the second would open no debugging port of its own and its page would be the first's.
fn lane_data(base: &Path, lane: u8) -> PathBuf {
    if lane == 1 {
        base.to_path_buf()
    } else {
        base.join(format!("lane-{lane}"))
    }
}

/// The variable that starts the window out of sight, and its value (owner: r58-0050).
const WINDOW_VAR: &str = "SESSION_TOOL_WINDOW";
const BACKGROUND: &str = "background";

/// The window's size, in logical pixels.
const WIDTH: f64 = 1600.0;
const HEIGHT: f64 = 1000.0;

/// The size of a background window, in logical pixels: the page size every floor of SRS.md is measured at (1870 x 1050),
/// so the whole page the checks emulate lies inside the window and an event anywhere on it reaches the page.
const BACKGROUND_WIDTH: f64 = 1870.0;
const BACKGROUND_HEIGHT: f64 = 1050.0;

/// Physical pixels kept between the out-of-sight window (its frame included) and the leftmost monitor.
const MARGIN: f64 = 2000.0;

/// What wry passes to WebView2 when no arguments are given; kept, as the program always gives its own.
const WRY_FEATURES: &str = "msWebOOUI,msPdfOOUI,msSmartScreenProtection";

/// The runtime's account features, off on every start (R-054, C-046 d). At start the WebView2 browser process itself
/// signs in through OneAuth on the Web Account Manager (over WinHTTP) and reaches Microsoft's account servers (the
/// substrate.office.com front ends). That path is outside Chromium's network stack, so no proxy, resolver or
/// background-networking switch holds it. Either feature on keeps the connection; both off stop it (measured
/// 2026-12-01). The page needs no account.
const ACCOUNT_FEATURES: &str = "msOneAuthWAM,msForceOneAuthWAM";

/// Keeps an out-of-sight window drawing: Chromium's own occlusion count would otherwise mark it hidden and slow its
/// timers and frames.
const AWAKE_FEATURES: &str = "CalculateNativeWinOcclusion";
const AWAKE_SWITCHES: &str = "--disable-background-timer-throttling --disable-backgrounding-occluded-windows --disable-renderer-backgrounding";

/// Whether this start is a background one (`SESSION_TOOL_WINDOW=background`).
fn background() -> bool {
    std::env::var(WINDOW_VAR).is_ok_and(|v| v == BACKGROUND)
}

/// The logical position that puts the whole window left of every monitor, given each monitor's left edge in physical
/// pixels and its scale factor. Tao turns the position into physical pixels with the scale of the window's monitor, so
/// the smallest scale is divided by (the result only moves further left) and the widest window (the largest scale) is
/// cleared. Tao drops a position on no monitor when it creates a window, so this one is given to the window after.
fn out_of_sight(monitors: &[(i32, f64)]) -> (f64, f64) {
    let left = monitors
        .iter()
        .map(|&(x, _)| f64::from(x))
        .fold(0.0, f64::min);
    let largest = monitors.iter().map(|&(_, s)| s).fold(1.0, f64::max);
    let smallest = monitors
        .iter()
        .map(|&(_, s)| s)
        .filter(|s| *s > 0.0)
        .fold(largest, f64::min);
    let physical = left - BACKGROUND_WIDTH * largest - MARGIN;
    (physical / smallest, 0.0)
}

/// The browser arguments of every start: wry's own, the account features off, for a background start the ones that
/// keep an out-of-sight window drawing, and whatever `WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS` gives (the checks'
/// `--remote-debugging-port`), its `--disable-features` lists merged into one (Chromium keeps only the last of a
/// repeated switch).
fn browser_args(given: Option<&str>, quiet: bool) -> String {
    let mut features = vec![WRY_FEATURES.to_owned(), ACCOUNT_FEATURES.to_owned()];
    if quiet {
        features.push(AWAKE_FEATURES.to_owned());
    }
    let mut rest = Vec::new();
    for word in given.unwrap_or_default().split_whitespace() {
        match word.strip_prefix("--disable-features=") {
            Some(list) if !list.is_empty() => features.push(list.to_owned()),
            Some(_) => {}
            None => rest.push(word),
        }
    }
    let mut args = format!("--disable-features={}", features.join(","));
    if quiet {
        args.push(' ');
        args.push_str(AWAKE_SWITCHES);
    }
    for word in rest {
        args.push(' ');
        args.push_str(word);
    }
    args
}

/// Brings the open window forward; a background window stays where it is.
fn bring_forward(app: &AppHandle, quiet: bool) {
    if quiet {
        return;
    }
    if let Some(window) = app.get_webview_window("main") {
        window.show().ok();
        window.unminimize().ok();
        window.set_focus().ok();
    }
}

/// The address the window loads: the server's port on 127.0.0.1 (FM-33: 7419 unless told otherwise). Debug builds
/// may take another one from `SESSION_TOOL_URL` (development only).
fn page_url(port: u16) -> String {
    if cfg!(debug_assertions)
        && let Ok(url) = std::env::var("SESSION_TOOL_URL")
    {
        return url;
    }
    format!("http://{}:{port}", app::HOST)
}

/// The repository a start folder belongs to: the nearest folder at or above it that holds `.git` (a folder or, in a
/// work tree, a file), as today's server takes the repository the tool sits in; the folder itself when none does.
fn repository_root(start: &Path) -> PathBuf {
    start
        .ancestors()
        .find(|d| d.join(".git").exists())
        .unwrap_or(start)
        .to_path_buf()
}

/// The server's options from the program's arguments; the repository defaults to the root of the one the start folder is in.
fn options(front: PathBuf) -> Result<Options, Box<dyn std::error::Error>> {
    let all: Vec<String> = std::env::args().collect();
    let mut argv = all.get(1..).unwrap_or_default().to_vec();
    if !argv.iter().any(|a| a == "--repo") {
        let here = std::env::current_dir()?;
        // started in a project: that project. Started anywhere else (the Start menu starts it in its own folder): the
        // repository whose sessions were written last, so the page is never empty for want of a folder
        let home = argv
            .iter()
            .position(|a| a == "--home")
            .and_then(|k| argv.get(k.saturating_add(1)).cloned())
            .or_else(|| std::env::var("USERPROFILE").ok())
            .or_else(|| std::env::var("HOME").ok())
            .unwrap_or_default();
        let started_in = repository_root(&here);
        let repo = if app::has_sessions(&started_in, &home) {
            started_in
        } else {
            app::last_project(&home).unwrap_or(started_in)
        };
        argv.push("--repo".to_owned());
        argv.push(repo.to_string_lossy().into_owned());
    }
    let default_front = move || front.clone();
    Ok(app::parse_options_from(
        &argv,
        &|k| std::env::var(k).ok(),
        &default_front,
    )?)
}

/// Binds `port` on 127.0.0.1; when another program holds it, the first free port of [`app::PORTS`] (FM-33), the list the
/// plug-in's relay mod asks in the same order, so the mod finds the program wherever it is; when every one is held, any
/// free port (the window still opens; the mod cannot find it, and the log says so).
fn bind_or_free(port: u16) -> Result<TcpListener, ServeError> {
    app::bind(port).or_else(|taken| {
        live::log(&format!(
            "{taken}; the server takes the first free port of {:?}",
            app::PORTS
        ));
        app::PORTS
            .iter()
            .filter(|&&p| p != port)
            .find_map(|&p| app::bind(p).ok())
            .map_or_else(
                || {
                    live::log(
                        "every port of the list is held: the server takes any free port, which the sessions' relay cannot find",
                    );
                    app::bind(0)
                },
                Ok,
            )
    })
}

/// Binds the server's port (or another free one) and serves on a thread of its own. Returns the port bound; when
/// none could be bound, the asked one, so the window still opens.
fn start_server(opts: &Options, settings: &Path) -> u16 {
    std::fs::create_dir_all(opts.front.join("live")).ok();
    let listener = match bind_or_free(opts.port) {
        Ok(l) => l,
        Err(e) => {
            live::log(&e.to_string());
            return opts.port;
        }
    };
    let port = listener.local_addr().map_or(opts.port, |a| a.port());
    let opts = opts.clone();
    let settings = settings.to_path_buf();
    let started = std::thread::Builder::new()
        .name("server".into())
        .spawn(move || {
            if let Err(e) = app::serve_window(&listener, &opts, Page::Built(PAGE), &settings) {
                live::log(&e.to_string());
            }
        });
    if let Err(e) = started {
        live::log(&format!("the server could not start: {e}"));
    }
    port
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let quiet = background();
    let lane = lane_of(std::env::var(LANE_VAR).ok().as_deref(), quiet).unwrap_or_else(|why| {
        live::log(&why);
        1
    });
    let Ok(single) = TcpListener::bind(single_addr(lane)) else {
        if !quiet {
            TcpStream::connect(single_addr(lane))
                .and_then(|mut stream| stream.write_all(b"show"))
                .ok();
        }
        return Ok(());
    };
    tauri::Builder::default()
        .setup(move |app| {
            let data = lane_data(&app.path().app_local_data_dir()?, lane);
            let opts = options(data.clone())?;
            let port = start_server(&opts, &data.join(SETTINGS_FILE));
            let handle = app.handle().clone();
            std::thread::spawn(move || {
                for _connection in single.incoming().flatten() {
                    bring_forward(&handle, quiet);
                }
            });
            let url = page_url(port).parse()?;
            let given = std::env::var("WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS").ok();
            let mut window = WebviewWindowBuilder::new(app, "main", WebviewUrl::External(url));
            if lane != 1 {
                window = window.data_directory(data);
            }
            let window = window
                .title("Session tool")
                .inner_size(
                    if quiet { BACKGROUND_WIDTH } else { WIDTH },
                    if quiet { BACKGROUND_HEIGHT } else { HEIGHT },
                )
                .initialization_script(KEEP_SETTINGS)
                .additional_browser_args(&browser_args(given.as_deref(), quiet));
            if !quiet {
                window.build()?;
                return Ok(());
            }
            // Made hidden and unable to take the focus (WS_EX_NOACTIVATE, so showing it never activates it), moved
            // out of sight, then shown: a shown window keeps WebView2 drawing and keeps its title for C-043.
            let window = window
                .visible(false)
                .focused(false)
                .focusable(false)
                .skip_taskbar(true)
                .build()?;
            let monitors: Vec<(i32, f64)> = app
                .available_monitors()?
                .iter()
                .map(|m| (m.position().x, m.scale_factor()))
                .collect();
            let (x, y) = out_of_sight(&monitors);
            window.set_position(tauri::LogicalPosition::new(x, y))?;
            window.show()?;
            // The taskbar adds a button when a window is shown; take it off again.
            window.set_skip_taskbar(true)?;
            Ok(())
        })
        .run(tauri::generate_context!())?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::{
        ACCOUNT_FEATURES, BACKGROUND_WIDTH, MARGIN, Options, PAGE, Page, SINGLE_PORT, app,
        bind_or_free, browser_args, lane_data, lane_of, out_of_sight, repository_root, single_port,
    };
    use std::io::{Read, Write};
    use std::net::TcpStream;
    use std::path::Path;
    use std::time::Duration;

    fn port_of(l: &std::net::TcpListener) -> u16 {
        l.local_addr().map_or(0, |a| a.port())
    }

    #[test]
    fn the_repository_is_the_nearest_folder_holding_git() {
        let base = std::env::temp_dir().join(format!("st-repo-root-{}", std::process::id()));
        let deep = base.join("a").join("b");
        assert!(std::fs::create_dir_all(&deep).is_ok());
        assert!(std::fs::create_dir_all(base.join(".git")).is_ok());
        assert_eq!(repository_root(&deep), base);
        let lone = std::env::temp_dir().join(format!("st-no-git-{}", std::process::id()));
        assert!(std::fs::create_dir_all(&lone).is_ok());
        let got = repository_root(&lone);
        assert!(got == lone || got.join(".git").exists());
        std::fs::remove_dir_all(&base).ok();
        std::fs::remove_dir_all(&lone).ok();
    }

    #[test]
    fn a_taken_port_falls_back_to_another_free_one() {
        let held = app::bind(0);
        assert!(held.is_ok(), "cannot bind 127.0.0.1:0");
        let Ok(held) = held else { return };
        let taken = port_of(&held);
        let got = bind_or_free(taken);
        assert!(got.is_ok(), "a free port is taken instead");
        let Ok(got) = got else { return };
        let other = port_of(&got);
        assert_ne!(other, taken);
        assert_ne!(other, 0);
        assert!(
            app::PORTS.contains(&other),
            "{other} is not in the list the relay mod asks"
        );
        drop(held);
        drop(got);
        let free = app::bind(0).map(|l| port_of(&l));
        let Ok(free) = free else { return };
        let again = bind_or_free(free).map(|l| port_of(&l));
        assert_eq!(again.ok(), Some(free), "a free port is kept as asked");
    }

    fn ask(port: u16, method: &str, body: &str) -> String {
        let stream = TcpStream::connect(("127.0.0.1", port));
        assert!(stream.is_ok(), "the server answers");
        let Ok(mut stream) = stream else {
            return String::new();
        };
        stream.set_read_timeout(Some(Duration::from_secs(10))).ok();
        let head = format!(
            "{method} /settings HTTP/1.1\r\nHost: 127.0.0.1:{port}\r\nOrigin: http://127.0.0.1:{port}\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
            body.len()
        );
        assert!(stream.write_all(head.as_bytes()).is_ok());
        let mut out = String::new();
        stream.read_to_string(&mut out).ok();
        out
    }

    fn body_of(reply: &str) -> &str {
        reply.split_once("\r\n\r\n").map_or("", |(_, b)| b)
    }

    #[test]
    fn settings_saved_on_one_port_come_back_on_another() {
        let d = std::env::temp_dir().join(format!("session-tool-settings-{}", std::process::id()));
        std::fs::remove_dir_all(&d).ok();
        for sub in ["home", "repo", "front"] {
            std::fs::create_dir_all(d.join(sub)).ok();
        }
        let opts = Options {
            port: 0,
            repo: d.join("repo").to_string_lossy().into_owned(),
            home: d.join("home").to_string_lossy().into_owned(),
            logs: d.join("repo").join("logs"),
            front: d.join("front"),
            now: None,
        };
        let file = d.join("data").join("page-settings.json");
        let start = |file: &Path| {
            let listener = bind_or_free(0);
            assert!(listener.is_ok());
            let Ok(listener) = listener else { return 0 };
            let port = port_of(&listener);
            let (opts, file) = (opts.clone(), file.to_path_buf());
            std::thread::spawn(move || {
                app::serve_window(&listener, &opts, Page::Built(PAGE), &file)
            });
            port
        };
        let first = start(&file);
        assert_eq!(body_of(&ask(first, "GET", "")), "null", "no file yet");
        let saved = ask(first, "POST", r#"{"__checks_kept":"yes"}"#);
        assert!(saved.starts_with("HTTP/1.1 200"), "saved: {saved}");
        assert!(ask(first, "POST", "[1]").starts_with("HTTP/1.1 400"));
        let second = start(&file);
        assert_ne!(first, second);
        assert_eq!(
            body_of(&ask(second, "GET", "")),
            r#"{"__checks_kept":"yes"}"#
        );
        std::fs::remove_dir_all(&d).ok();
    }

    #[test]
    fn the_background_window_lies_left_of_every_monitor() {
        let sets: [&[(i32, f64)]; 4] = [
            &[],
            &[(0, 1.0)],
            &[(0, 1.5), (-2560, 1.0)],
            &[(1920, 2.0), (0, 1.25), (-3840, 1.5)],
        ];
        for monitors in sets {
            let (x, _) = out_of_sight(monitors);
            let left = monitors
                .iter()
                .map(|&(l, _)| f64::from(l))
                .fold(0.0, f64::min);
            let scales = monitors.iter().map(|&(_, s)| s);
            for scale in scales.chain(monitors.is_empty().then_some(1.0)) {
                let right = x * scale + BACKGROUND_WIDTH * scale;
                assert!(
                    right <= left - MARGIN + 0.5,
                    "{monitors:?} at scale {scale}: {right} vs {left}"
                );
            }
        }
    }

    #[test]
    fn background_arguments_keep_the_debugging_port_and_merge_features() {
        let none = browser_args(None, true);
        assert!(none.starts_with(&format!(
            "--disable-features=msWebOOUI,msPdfOOUI,msSmartScreenProtection,{ACCOUNT_FEATURES},CalculateNativeWinOcclusion "
        )));
        assert!(none.contains("--disable-backgrounding-occluded-windows"));
        let given = browser_args(
            Some("--remote-debugging-port=9342 --disable-features=Foo"),
            true,
        );
        assert!(given.ends_with(" --remote-debugging-port=9342"), "{given}");
        assert_eq!(given.matches("--disable-features=").count(), 1, "{given}");
        assert!(
            given.contains(",CalculateNativeWinOcclusion,Foo "),
            "{given}"
        );
    }

    #[test]
    fn every_start_turns_the_account_features_off() {
        let plain = browser_args(None, false);
        assert_eq!(
            plain,
            format!(
                "--disable-features=msWebOOUI,msPdfOOUI,msSmartScreenProtection,{ACCOUNT_FEATURES}"
            )
        );
        let given = browser_args(Some("--remote-debugging-port=9342"), false);
        assert!(
            given.ends_with(&format!("{ACCOUNT_FEATURES} --remote-debugging-port=9342")),
            "{given}"
        );
        assert!(!given.contains("CalculateNativeWinOcclusion"), "{given}");
        for start in [plain, browser_args(None, true)] {
            for feature in ACCOUNT_FEATURES.split(',') {
                assert!(start.contains(feature), "{feature} in {start}");
            }
        }
    }

    #[test]
    fn a_normal_start_is_lane_one_whatever_the_lane_setting_says() {
        assert_eq!(lane_of(None, false), Ok(1));
        assert_eq!(lane_of(Some("3"), false), Ok(1));
        assert_eq!(lane_of(Some("x"), false), Ok(1));
        assert_eq!(single_port(1), SINGLE_PORT);
    }

    #[test]
    fn a_background_start_takes_the_lane_it_names() {
        assert_eq!(lane_of(None, true), Ok(1));
        for (lane, port) in [(1, 7449), (2, 7450), (3, 7451), (4, 7452)] {
            assert_eq!(lane_of(Some(&lane.to_string()), true), Ok(lane));
            assert_eq!(single_port(lane), port);
        }
        assert_eq!(lane_of(Some(" 2 "), true), Ok(2));
    }

    #[test]
    fn a_lane_setting_that_names_no_lane_is_an_error() {
        for bad in ["0", "5", "x", "", "-1"] {
            assert!(lane_of(Some(bad), true).is_err(), "{bad}");
        }
    }

    #[test]
    fn each_lane_past_the_first_has_its_own_data_folder() {
        let base = Path::new("C:/data/session-tool");
        assert_eq!(lane_data(base, 1), base);
        let folders: std::collections::BTreeSet<_> =
            (2..=4).map(|lane| lane_data(base, lane)).collect();
        assert_eq!(folders.len(), 3, "three different folders");
        assert!(folders.contains(&base.join("lane-2")));
        assert!(folders.iter().all(|f| f.starts_with(base) && f != base));
    }
}
