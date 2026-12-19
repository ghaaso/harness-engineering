//! One real path for every written form of a path: the JavaScript's `real`, `winForm`, `isSelf` and `canonical`,
//! and the test for the journal tool's seal. The file system is asked only through `crate::shared::guard`.

use super::cut;
use crate::hooks::record_guard::Refusal;
use crate::shared::guard::real_path;
use crate::shared::paths;
use std::net::{IpAddr, SocketAddr, UdpSocket};
use std::path::{Path, PathBuf};

/// Whether the rules of Windows paths apply (the JavaScript's `WIN`).
const WIN: bool = cfg!(windows);

fn is_slash(c: char) -> bool {
    c == '/' || c == '\\'
}

/// Node's `path.toNamespacedPath`: a drive path as `\\?\C:\...` and a UNC path as `\\?\UNC\host\share\...`, so that
/// the file system takes each name as written (a name of dots, a trailing dot) as Node's `realpathSync.native` does.
fn namespaced(p: &Path) -> PathBuf {
    if !WIN {
        return p.to_path_buf();
    }
    let s = p.to_string_lossy();
    if after_device_prefix(&s).is_some() {
        return p.to_path_buf();
    }
    if let Some(rest) = s.strip_prefix("\\\\") {
        return PathBuf::from(format!("\\\\?\\UNC\\{rest}"));
    }
    if starts_with_drive(&s) && s.chars().nth(2).is_some_and(is_slash) {
        return PathBuf::from(format!("\\\\?\\{s}"));
    }
    p.to_path_buf()
}

/// The JavaScript's `real(p)`: the deepest part of `p` that exists resolved by the file system (8.3 names, links,
/// case), the rest kept as written; `p` itself when no part resolves.
pub(super) fn real(p: &Path) -> PathBuf {
    let mut head = p.to_path_buf();
    let mut tail = Vec::new();
    for _ in 0..256 {
        if let Ok(mut out) = real_path(&namespaced(&head)) {
            for name in tail.iter().rev() {
                out.push(name);
            }
            return out;
        }
        let (Some(up), Some(name)) = (head.parent(), head.file_name()) else {
            return p.to_path_buf();
        };
        tail.push(name.to_os_string());
        head = up.to_path_buf();
    }
    p.to_path_buf()
}

/// Trailing dots and spaces cut off (Windows drops them from a name).
fn trim_dots_spaces(x: &str) -> &str {
    x.trim_end_matches(['.', ' '])
}

/// The JavaScript's `cannotTell(p, what)`.
fn cannot_tell(p: &str, what: &str) -> Refusal {
    let shown = cut(p, 200);
    Refusal {
        what: shown.clone(),
        why: format!(
            "record guard (CLAUDE.md rule 1): {shown} is {what}, which the guard cannot bring to a local path, so \
             whether it is archived evidence or the journal cannot be told. Use the local path (C:\\...)."
        ),
    }
}

/// `^[\\/]{2}[?.][\\/]`: the rest after such a four-character prefix.
fn after_device_prefix(s: &str) -> Option<&str> {
    let mut it = s.chars();
    let ok = it.next().is_some_and(is_slash)
        && it.next().is_some_and(is_slash)
        && it.next().is_some_and(|c| c == '?' || c == '.')
        && it.next().is_some_and(is_slash);
    if ok { Some(it.as_str()) } else { None }
}

/// `^[a-zA-Z]:(?:[\\/]|$)`.
fn starts_with_drive(s: &str) -> bool {
    let mut it = s.chars();
    it.next().is_some_and(|c| c.is_ascii_alphabetic())
        && it.next() == Some(':')
        && it.next().is_none_or(is_slash)
}

/// `^[\\/]{2}([^\\/]+)[\\/]([^\\/]+)`: the host, the share and the rest after the share.
fn unc_head(s: &str) -> Option<(&str, &str, &str)> {
    let mut it = s.chars();
    if !(it.next().is_some_and(is_slash) && it.next().is_some_and(is_slash)) {
        return None;
    }
    let body = it.as_str();
    let (host, rest) = body.split_once(['/', '\\'])?;
    if host.is_empty() {
        return None;
    }
    let end = rest.find(['/', '\\']).unwrap_or(rest.len());
    let share = rest.get(..end)?;
    if share.is_empty() {
        return None;
    }
    Some((host, share, rest.get(end..).unwrap_or("")))
}

/// The JavaScript's `isSelf(host)`: whether a host name in a UNC path reaches this PC: `localhost`, 127.x.x.x, `::1`,
/// its own name (alone or with a domain), or one of its addresses (an address this PC can bind to).
fn is_self(host: &str) -> bool {
    let lower = host.to_lowercase();
    let h = trim_dots_spaces(&lower);
    let mut names = vec![
        "localhost".to_owned(),
        "::1".to_owned(),
        "[::1]".to_owned(),
        "0--1.ipv6-literal.net".to_owned(),
    ];
    if let Ok(name) = std::env::var("COMPUTERNAME")
        && !name.is_empty()
    {
        names.push(name.to_lowercase());
    }
    if names.iter().any(|n| n == h) || is_loopback_v4_text(h) || is_own_address(h) {
        return true;
    }
    names.iter().any(|x| {
        x.starts_with(|c: char| c.is_ascii_lowercase())
            && h.strip_prefix(x.as_str())
                .is_some_and(|t| t.starts_with('.'))
    })
}

/// `/^127\.\d{1,3}\.\d{1,3}\.\d{1,3}$/`.
fn is_loopback_v4_text(h: &str) -> bool {
    let parts: Vec<&str> = h.split('.').collect();
    parts.len() == 4
        && parts.first() == Some(&"127")
        && parts
            .iter()
            .all(|p| (1..=3).contains(&p.len()) && p.bytes().all(|b| b.is_ascii_digit()))
}

/// Whether `h` is written as Node writes one of this PC's interface addresses: an address in its usual text form
/// that a socket can be bound to here.
fn is_own_address(h: &str) -> bool {
    let Ok(ip) = h.parse::<IpAddr>() else {
        return false;
    };
    ip.to_string() == h && !ip.is_unspecified() && UdpSocket::bind(SocketAddr::new(ip, 0)).is_ok()
}

/// The JavaScript's `winForm(s)`: `\??\x`, `\\?\x`, `\\.\x` and `//?/x` brought to one form (a drive path stays a
/// drive path; any other device path is kept whole with `\\?\`), `\\?\UNC\h\s\x` is `\\h\s\x`, and an admin share
/// `\\h\c$\x` is `c:\x`. A share of this PC that is not a drive's is refused.
pub(super) fn win_form(s: &str) -> Result<String, Refusal> {
    let mut s = match s.strip_prefix("\\??\\") {
        Some(rest) => format!("\\\\?\\{rest}"),
        None => s.to_owned(),
    };
    if let Some(rest) = after_device_prefix(&s) {
        let mut it = rest.chars();
        let unc = it.by_ref().take(3).collect::<String>();
        if unc.eq_ignore_ascii_case("UNC") && it.next().is_some_and(is_slash) {
            s = format!("\\\\{}", it.as_str());
        }
    }
    if let Some(rest) = after_device_prefix(&s) {
        if starts_with_drive(rest) {
            return Ok(rest.to_owned());
        }
        return Ok(format!("\\\\?\\{}", rest.replace('/', "\\")));
    }
    if let Some((host, share, rest)) = unc_head(&s) {
        let mut sc = share.chars();
        if let (Some(letter), Some('$'), None) = (sc.next(), sc.next(), sc.next())
            && letter.is_ascii_alphabetic()
        {
            return Ok(format!("{letter}:\\{}", rest.trim_start_matches(is_slash)));
        }
        if is_self(host) {
            return Err(cannot_tell(&s, &format!("on the share {share} of this PC")));
        }
    }
    Ok(s)
}

/// `^\/(?:cygdrive\/|mnt\/)?([a-zA-Z])(?=\/|$)`: Git Bash's, Cygwin's or WSL's drive form as `X:\rest`.
fn bash_drive(s: &str) -> Option<String> {
    let body = s.strip_prefix('/')?;
    for prefix in ["cygdrive/", "mnt/", ""] {
        let Some(rest) = body.strip_prefix(prefix) else {
            continue;
        };
        let mut it = rest.chars();
        if let Some(letter) = it.next().filter(char::is_ascii_alphabetic) {
            let after = it.as_str();
            if after.is_empty() || after.starts_with('/') {
                let tail = after.strip_prefix('/').unwrap_or(after);
                return Some(format!("{letter}:\\{tail}"));
            }
        }
    }
    None
}

/// The length of `^(?:[a-zA-Z]:|[\\/]{2}[^\\/]+[\\/][^\\/]+)`.
fn head_len(s: &str) -> usize {
    let mut it = s.chars();
    if it.next().is_some_and(|c| c.is_ascii_alphabetic()) && it.next() == Some(':') {
        return 2;
    }
    match unc_head(s) {
        Some((_, _, rest)) => s.len().saturating_sub(rest.len()),
        None => 0,
    }
}

/// Each name of the path after its head: a stream (`name:stream`) belongs to its file, and trailing dots and spaces
/// are dropped from a name that is not all dots.
fn clean_names(s: &str) -> String {
    let n = head_len(s);
    let (head, rest) = (s.get(..n).unwrap_or(""), s.get(n..).unwrap_or(s));
    let names: Vec<&str> = rest
        .split(['\\', '/'])
        .map(|c| {
            let x = c.split_once(':').map_or(c, |(a, _)| a);
            if !x.is_empty() && x.chars().all(|ch| ch == '.') {
                x
            } else {
                trim_dots_spaces(x)
            }
        })
        .collect();
    format!("{head}{}", names.join("\\"))
}

/// Node's `path.win32.isAbsolute`.
fn is_absolute_win(s: &str) -> bool {
    s.starts_with(is_slash) || starts_with_drive(s) && s.chars().nth(2).is_some_and(is_slash)
}

/// Node's `path.resolve(cwd, s)` on Windows, with a drive-relative `X:name`.
fn resolve_win(s: &str, cwd: &Path) -> PathBuf {
    if is_absolute_win(s) {
        return paths::resolve(&paths::cwd(), &[s]);
    }
    let mut it = s.chars();
    if let (Some(letter), Some(':')) = (it.next().filter(char::is_ascii_alphabetic), it.next()) {
        let rest = it.as_str();
        let same_drive = cwd
            .to_string_lossy()
            .chars()
            .next()
            .is_some_and(|c| c.eq_ignore_ascii_case(&letter))
            && cwd.to_string_lossy().chars().nth(1) == Some(':');
        if same_drive {
            return paths::resolve(cwd, &[rest]);
        }
        return paths::resolve(Path::new(&format!("{letter}:\\")), &[rest]);
    }
    paths::resolve(cwd, &[s])
}

/// `^[\\/]{2}[?.][\\/]([^\\/]*)`: the device name of a device path.
fn device_name(s: &str) -> Option<&str> {
    let rest = after_device_prefix(s)?;
    let end = rest.find(['/', '\\']).unwrap_or(rest.len());
    rest.get(..end)
}

/// `/^(nul|con|prn|aux|com\d|lpt\d|conin\$|conout\$|pipe|mailslot)$/i`: devices that are no file of a checkout.
fn is_benign_device(name: &str) -> bool {
    let low = name.to_ascii_lowercase();
    let numbered = |p: &str| {
        low.strip_prefix(p).is_some_and(|d| {
            let mut ds = d.chars();
            ds.next().is_some_and(|c| c.is_ascii_digit()) && ds.next().is_none()
        })
    };
    matches!(
        low.as_str(),
        "nul" | "con" | "prn" | "aux" | "conin$" | "conout$" | "pipe" | "mailslot"
    ) || numbered("com")
        || numbered("lpt")
}

/// The JavaScript's `canonical(p, cwd)`; an empty path for its `null`.
pub(super) fn canonical(p: &str, cwd: &Path) -> Result<PathBuf, Refusal> {
    if p.is_empty() || p.contains('\0') {
        return Ok(PathBuf::new());
    }
    if !WIN {
        return Ok(real(&paths::resolve(cwd, &[p])));
    }
    let mut s = win_form(p)?;
    if let Some(drive) = bash_drive(&s) {
        s = drive;
    }
    let s = clean_names(&s);
    let mut r = real(&resolve_win(&s, cwd));
    let text = r.to_string_lossy().into_owned();
    let mut it = text.chars();
    let unc = it.next().is_some_and(is_slash)
        && it.next().is_some_and(is_slash)
        && it
            .next()
            .is_some_and(|c| !is_slash(c) && c != '?' && c != '.');
    if unc {
        // a drive letter mapped to a share comes back from the file system as \\host\share\...: brought once more
        let t = win_form(&text)?;
        if t != text {
            r = real(&paths::resolve(&paths::cwd(), &[&t]));
        }
    }
    let text = r.to_string_lossy();
    if device_name(&text).is_some_and(|d| !is_benign_device(d)) {
        return Err(cannot_tell(
            p,
            "a device path the file system does not resolve",
        ));
    }
    Ok(r)
}

/// The JavaScript's `isSealPath(abs)`: `/[\\/]\.git[\\/](?:worktrees[\\/][^\\/]+[\\/])?journal-(?:seal|tool)/i`.
pub(super) fn is_seal_path(abs: &str) -> bool {
    let low = abs.to_ascii_lowercase();
    let seal = |t: &str| t.starts_with("journal-seal") || t.starts_with("journal-tool");
    low.match_indices(".git").any(|(i, _)| {
        let before = i
            .checked_sub(1)
            .and_then(|j| low.get(j..i))
            .is_some_and(|c| c == "/" || c == "\\");
        let Some(after) = low.get(i.saturating_add(4)..) else {
            return false;
        };
        let Some(rest) = after.strip_prefix(['/', '\\']) else {
            return false;
        };
        if !before {
            return false;
        }
        if seal(rest) {
            return true;
        }
        rest.strip_prefix("worktrees")
            .and_then(|t| t.strip_prefix(['/', '\\']))
            .and_then(|t| t.split_once(['/', '\\']))
            .is_some_and(|(name, tail)| !name.is_empty() && seal(tail))
    })
}
