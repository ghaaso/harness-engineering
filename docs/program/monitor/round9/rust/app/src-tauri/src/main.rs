//! The session tool's window: one program that runs the session tool's server on its own thread (127.0.0.1:7419 by
//! default) and shows its page in one window. The page is built into the program; it keeps its HTTP calls, and no
//! Tauri command is registered.
//!
//! Arguments are the server's (`--port`, `--repo`, `--home`, `--logs`, `--front`, `--now`, and the same variables).
//! Without `--repo` the repository is the folder the program was started in (the plugin starts it in the project);
//! without `--front` the outbox lives in the program's own data folder.
//!
//! FM-33: when 7419 is taken by another program, the server takes another free port on 127.0.0.1 and the window loads
//! that. The page's origin then differs, so what the page keeps in `localStorage` also lives in a file the program
//! owns (`page-settings.json` in its data folder): restored into the page before its scripts run, saved on each change.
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

fn single_addr() -> SocketAddr {
    SocketAddr::from((Ipv4Addr::LOCALHOST, SINGLE_PORT))
}

/// Brings the open window forward.
fn bring_forward(app: &AppHandle) {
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

/// The server's options from the program's arguments; the repository defaults to the folder it was started in.
fn options(front: PathBuf) -> Result<Options, Box<dyn std::error::Error>> {
    let all: Vec<String> = std::env::args().collect();
    let mut argv = all.get(1..).unwrap_or_default().to_vec();
    if !argv.iter().any(|a| a == "--repo") {
        let here = std::env::current_dir()?;
        argv.push("--repo".to_owned());
        argv.push(here.to_string_lossy().into_owned());
    }
    let default_front = move || front.clone();
    Ok(app::parse_options_from(
        &argv,
        &|k| std::env::var(k).ok(),
        &default_front,
    )?)
}

/// Binds `port` on 127.0.0.1; when another program holds it, another free port there (FM-33).
fn bind_or_free(port: u16) -> Result<TcpListener, ServeError> {
    app::bind(port).or_else(|taken| {
        live::log(&format!("{taken}; the server takes another free port"));
        app::bind(0)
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
    let Ok(single) = TcpListener::bind(single_addr()) else {
        TcpStream::connect(single_addr())
            .and_then(|mut stream| stream.write_all(b"show"))
            .ok();
        return Ok(());
    };
    tauri::Builder::default()
        .setup(move |app| {
            let data = app.path().app_local_data_dir()?;
            let opts = options(data.clone())?;
            let port = start_server(&opts, &data.join(SETTINGS_FILE));
            let handle = app.handle().clone();
            std::thread::spawn(move || {
                for _connection in single.incoming().flatten() {
                    bring_forward(&handle);
                }
            });
            let url = page_url(port).parse()?;
            WebviewWindowBuilder::new(app, "main", WebviewUrl::External(url))
                .title("Session tool")
                .inner_size(1600.0, 1000.0)
                .initialization_script(KEEP_SETTINGS)
                .build()?;
            Ok(())
        })
        .run(tauri::generate_context!())?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::{Options, PAGE, Page, app, bind_or_free};
    use std::io::{Read, Write};
    use std::net::TcpStream;
    use std::path::Path;
    use std::time::Duration;

    fn port_of(l: &std::net::TcpListener) -> u16 {
        l.local_addr().map_or(0, |a| a.port())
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
            std::thread::spawn(move || app::serve_window(&listener, &opts, Page::Built(PAGE), &file));
            port
        };
        let first = start(&file);
        assert_eq!(body_of(&ask(first, "GET", "")), "null", "no file yet");
        let saved = ask(first, "POST", r#"{"__checks_kept":"yes"}"#);
        assert!(saved.starts_with("HTTP/1.1 200"), "saved: {saved}");
        assert!(ask(first, "POST", "[1]").starts_with("HTTP/1.1 400"));
        let second = start(&file);
        assert_ne!(first, second);
        assert_eq!(body_of(&ask(second, "GET", "")), r#"{"__checks_kept":"yes"}"#);
        std::fs::remove_dir_all(&d).ok();
    }
}
