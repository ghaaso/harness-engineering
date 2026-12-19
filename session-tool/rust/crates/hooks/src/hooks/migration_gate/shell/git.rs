//! Git as the JavaScript runs it (`execFileSync('git', ...)`, 30 s, stderr ignored), the area keys (SHA-256 of the
//! staged or committed migration files), the pass tokens, the floor gate and rule 3 on commits, merges and pulls.

use super::scan::{self, add, chars, low, text};
use super::{CK, MIG, PROTECTED, RUST};
use crate::shared::{js, paths};
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

fn ignore<T, E>(r: Result<T, E>) -> Option<T> {
    r.ok()
}

/// `execFileSync('git', args, {cwd, timeout: 30000})`: its output, or the error message Node gives.
pub(super) fn git(cwd: &Path, args: &[&str]) -> Result<String, String> {
    let mut child = Command::new("git")
        .args(args)
        .current_dir(cwd)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .map_err(|e| format!("spawnSync git {e}"))?;
    let mut out = child.stdout.take();
    let reader = std::thread::spawn(move || {
        let mut buf = Vec::new();
        if let Some(o) = out.as_mut()
            && o.read_to_end(&mut buf).is_err()
        {
            buf.clear();
        }
        buf
    });
    let start = Instant::now();
    let status = loop {
        match child.try_wait() {
            Ok(Some(s)) => break Some(s),
            Ok(None) if start.elapsed() > Duration::from_secs(30) => {
                ignore(child.kill());
                ignore(child.wait());
                break None;
            }
            Ok(None) => std::thread::sleep(Duration::from_millis(3)),
            Err(_) => break None,
        }
    };
    let buf = reader.join().unwrap_or_default();
    match status {
        Some(s) if s.success() => Ok(String::from_utf8_lossy(&buf).into_owned()),
        Some(_) => Err(format!("Command failed: git {}", args.join(" "))),
        None => Err("spawnSync git ETIMEDOUT".to_owned()),
    }
}

/// `gitTry`: the output, or `None` when git fails.
pub(super) fn git_try(cwd: &Path, args: &[&str]) -> Option<String> {
    git(cwd, args).ok()
}

/// `lines`: split on `\n`, each trimmed, blank ones dropped.
pub(super) fn lines(s: &str) -> Vec<String> {
    s.split('\n')
        .map(|x| js::trim(x).to_owned())
        .filter(|x| !x.is_empty())
        .collect()
}

/// `rawLines`: split on `\n`, one trailing `\r` dropped, blank ones dropped.
fn raw_lines(s: &str) -> Vec<String> {
    s.split('\n')
        .map(|x| x.strip_suffix('\r').unwrap_or(x).to_owned())
        .filter(|x| !js::trim(x).is_empty())
        .collect()
}

/// `l.slice(3)`: the path of a `status --porcelain` line.
fn after3(l: &str) -> String {
    l.char_indices()
        .nth(3)
        .and_then(|(i, _)| l.get(i..))
        .unwrap_or("")
        .to_owned()
}

/// `inArea`: under rust/ or migration/, and not under checks/runs or checks/work.
pub(super) fn in_area(p: &str) -> bool {
    let s = low(p);
    (s.starts_with(&format!("{RUST}/")) || s.starts_with(&format!("{MIG}/")))
        && !s.starts_with(&format!("{CK}/runs/"))
        && !s.starts_with(&format!("{CK}/work/"))
}

/// `levelOf`: 3 for crates/hooks, 2 for crates/picture or glue, else 1; the highest touched.
pub(super) fn level_of(files: &[String]) -> u8 {
    files.iter().fold(1, |l, f| {
        let s = low(f);
        if s.starts_with(&format!("{RUST}/crates/hooks/")) {
            l.max(3)
        } else if s.starts_with(&format!("{RUST}/crates/picture/"))
            || s.starts_with(&format!("{RUST}/glue/"))
        {
            l.max(2)
        } else {
            l
        }
    })
}

/// `started(top, extra)`: rust/Cargo.toml exists, or is among `extra`.
fn started(top: &Path, extra: &[String]) -> bool {
    top.join(RUST).join("Cargo.toml").exists()
        || extra.iter().any(|f| low(f) == format!("{RUST}/cargo.toml"))
}

/// `branchOf`: the branch checked out at `top`, `""` when detached or unreadable.
fn branch_of(top: &Path) -> String {
    js::trim(&git_try(top, &["symbolic-ref", "--short", "-q", "HEAD"]).unwrap_or_default())
        .to_owned()
}

/// `inScope`: `None` (cannot be read) or one of [`PROTECTED`].
pub(super) fn in_scope(branch: Option<&str>) -> bool {
    branch.is_none_or(|b| PROTECTED.contains(&b))
}

// ---- keys and passes ------------------------------------------------------------------------------------------------

const K: [u32; 64] = [
    0x428a_2f98,
    0x7137_4491,
    0xb5c0_fbcf,
    0xe9b5_dba5,
    0x3956_c25b,
    0x59f1_11f1,
    0x923f_82a4,
    0xab1c_5ed5,
    0xd807_aa98,
    0x1283_5b01,
    0x2431_85be,
    0x550c_7dc3,
    0x72be_5d74,
    0x80de_b1fe,
    0x9bdc_06a7,
    0xc19b_f174,
    0xe49b_69c1,
    0xefbe_4786,
    0x0fc1_9dc6,
    0x240c_a1cc,
    0x2de9_2c6f,
    0x4a74_84aa,
    0x5cb0_a9dc,
    0x76f9_88da,
    0x983e_5152,
    0xa831_c66d,
    0xb003_27c8,
    0xbf59_7fc7,
    0xc6e0_0bf3,
    0xd5a7_9147,
    0x06ca_6351,
    0x1429_2967,
    0x27b7_0a85,
    0x2e1b_2138,
    0x4d2c_6dfc,
    0x5338_0d13,
    0x650a_7354,
    0x766a_0abb,
    0x81c2_c92e,
    0x9272_2c85,
    0xa2bf_e8a1,
    0xa81a_664b,
    0xc24b_8b70,
    0xc76c_51a3,
    0xd192_e819,
    0xd699_0624,
    0xf40e_3585,
    0x106a_a070,
    0x19a4_c116,
    0x1e37_6c08,
    0x2748_774c,
    0x34b0_bcb5,
    0x391c_0cb3,
    0x4ed8_aa4a,
    0x5b9c_ca4f,
    0x682e_6ff3,
    0x748f_82ee,
    0x78a5_636f,
    0x84c8_7814,
    0x8cc7_0208,
    0x90be_fffa,
    0xa450_6ceb,
    0xbef9_a3f7,
    0xc671_78f2,
];

/// SHA-256 of `data` in lower-case hex (Node's `createHash('sha256').update(s).digest('hex')`).
pub(super) fn sha256_hex(data: &[u8]) -> String {
    let mut h: [u32; 8] = [
        0x6a09_e667,
        0xbb67_ae85,
        0x3c6e_f372,
        0xa54f_f53a,
        0x510e_527f,
        0x9b05_688c,
        0x1f83_d9ab,
        0x5be0_cd19,
    ];
    let bits = u64::try_from(data.len())
        .unwrap_or(u64::MAX)
        .wrapping_mul(8);
    let mut msg = data.to_vec();
    msg.push(0x80);
    while msg.len().checked_rem(64) != Some(56) {
        msg.push(0);
    }
    msg.extend_from_slice(&bits.to_be_bytes());
    for chunk in msg.as_chunks::<64>().0 {
        let mut w: Vec<u32> = chunk
            .as_chunks::<4>()
            .0
            .iter()
            .map(|b| u32::from_be_bytes(*b))
            .collect();
        let mut ring = [0u32; 16];
        for (slot, v) in ring.iter_mut().zip(&w) {
            *slot = *v;
        }
        for _ in 16..64 {
            let [r0, r1, _, _, _, _, _, _, _, r9, _, _, _, _, r14, _] = ring;
            let s0 = r1.rotate_right(7) ^ r1.rotate_right(18) ^ r1.wrapping_shr(3);
            let s1 = r14.rotate_right(17) ^ r14.rotate_right(19) ^ r14.wrapping_shr(10);
            let nw = r0.wrapping_add(s0).wrapping_add(r9).wrapping_add(s1);
            ring.rotate_left(1);
            if let Some(last) = ring.last_mut() {
                *last = nw;
            }
            w.push(nw);
        }
        let [mut a, mut b, mut c, mut d, mut e, mut f, mut g, mut hh] = h;
        for (k, wi) in K.iter().zip(&w) {
            let s1 = e.rotate_right(6) ^ e.rotate_right(11) ^ e.rotate_right(25);
            let ch = (e & f) ^ (!e & g);
            let t1 = hh
                .wrapping_add(s1)
                .wrapping_add(ch)
                .wrapping_add(*k)
                .wrapping_add(*wi);
            let s0 = a.rotate_right(2) ^ a.rotate_right(13) ^ a.rotate_right(22);
            let maj = (a & b) ^ (a & c) ^ (b & c);
            let t2 = s0.wrapping_add(maj);
            hh = g;
            g = f;
            f = e;
            e = d.wrapping_add(t1);
            d = c;
            c = b;
            b = a;
            a = t1.wrapping_add(t2);
        }
        for (slot, v) in h.iter_mut().zip([a, b, c, d, e, f, g, hh]) {
            *slot = slot.wrapping_add(v);
        }
    }
    h.iter().map(|x| format!("{x:08x}")).collect()
}

/// `areaKey`: the hash of the sorted entries whose path is in the area.
fn area_key(entries: &[String]) -> String {
    let mut kept: Vec<&str> = entries
        .iter()
        .map(String::as_str)
        .filter(|e| in_area(e.split('\t').nth(1).unwrap_or("")))
        .collect();
    kept.sort_by(|a, b| js::cmp_utf16(a, b));
    sha256_hex(kept.join("\n").as_bytes())
}

/// `(\d+) ` or `(\w+) ` at the start of `s`: the field and the rest after the space.
fn field(s: &str, ok: fn(char) -> bool) -> Option<(&str, &str)> {
    let (d, r) = s.split_once(' ')?;
    (!d.is_empty() && d.chars().all(ok)).then_some((d, r))
}

fn digit(c: char) -> bool {
    c.is_ascii_digit()
}

/// `ls-files -s` line `/^(\d+) (\w+) \d+\t(.*)$/` as `mode sha\tpath`.
fn index_parts(l: &str) -> Option<String> {
    let (mode, r) = field(l, digit)?;
    let (sha, r) = field(r, scan::is_word)?;
    let (stage, path) = r.split_once('\t')?;
    (!stage.is_empty() && stage.chars().all(digit) && !path.chars().any(scan::is_line_term))
        .then(|| format!("{mode} {sha}\t{path}"))
}

/// `ls-tree -r` line `/^(\d+) \w+ (\w+)\t(.*)$/` as `mode sha\tpath`.
fn tree_parts(l: &str) -> Option<String> {
    let (mode, r) = field(l, digit)?;
    let (_, r) = field(r, scan::is_word)?;
    let (sha, path) = r.split_once('\t')?;
    (!sha.is_empty() && sha.chars().all(scan::is_word) && !path.chars().any(scan::is_line_term))
        .then(|| format!("{mode} {sha}\t{path}"))
}

/// `keyIndex(top)`: the key of the staged migration files.
pub(super) fn key_index(top: &Path) -> Result<String, String> {
    let out = git(top, &["ls-files", "-s", "--", RUST, MIG])?;
    let entries: Vec<String> = lines(&out)
        .iter()
        .map(|l| index_parts(l).unwrap_or_else(|| l.clone()))
        .collect();
    Ok(area_key(&entries))
}

/// `keyRev(top, rev)`: the key of the migration files of a commit.
fn key_rev(top: &Path, rev: &str) -> Result<String, String> {
    let out = git(top, &["ls-tree", "-r", rev, "--", RUST, MIG])?;
    let entries: Vec<String> = lines(&out)
        .iter()
        .map(|l| tree_parts(l).unwrap_or_else(|| l.clone()))
        .collect();
    Ok(area_key(&entries))
}

fn passes_file(root: &Path) -> PathBuf {
    root.join(".claude")
        .join("logs")
        .join("migration-gate")
        .join("passes.jsonl")
}

/// `hasPass(key, L)`.
pub(super) fn has_pass(root: &Path, key: &str, level: u8) -> bool {
    let body = std::fs::read(passes_file(root)).unwrap_or_default();
    String::from_utf8_lossy(&body).split('\n').any(|l| {
        serde_json::from_str::<serde_json::Value>(l).is_ok_and(|o| {
            o.get("key").and_then(serde_json::Value::as_str) == Some(key)
                && o.get("level").and_then(serde_json::Value::as_u64) == Some(u64::from(level))
        })
    })
}

/// `addPass(key, L, top)`: one line in `passes.jsonl`.
fn add_pass(root: &Path, key: &str, level: u8, top: &str) {
    let file = passes_file(root);
    if let Some(dir) = file.parent() {
        ignore(std::fs::create_dir_all(dir));
    }
    let q = |s: &str| serde_json::to_string(s).unwrap_or_default();
    let line = format!(
        "{{\"t\":{},\"key\":{},\"level\":{level},\"top\":{}}}\n",
        js::now_ms(),
        q(key),
        q(top)
    );
    if let Ok(mut f) = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(&file)
    {
        ignore(f.write_all(line.as_bytes()));
    }
}

/// `absOf(p, cwd)`: `\\?\` dropped, `/c/x` read as `c:/x`, resolved against `cwd`.
pub(super) fn abs_of(p: &str, cwd: &Path) -> PathBuf {
    let t = js::trim(p);
    let s = t
        .strip_prefix("\\\\?\\")
        .or_else(|| t.strip_prefix("//?/"))
        .unwrap_or(t);
    let c = chars(s);
    let drive = (scan::at(&c, 0) == Some('/')
        && scan::at(&c, 1).is_some_and(|x| x.is_ascii_alphabetic())
        && scan::at(&c, 2) == Some('/')
        && !c.iter().any(|&x| scan::is_line_term(x)))
    .then(|| format!("{}:/{}", text(&c, 1, 2), text(&c, 3, c.len())));
    paths::resolve(cwd, &[drive.as_deref().unwrap_or(s)])
}

// ---- the floor gate -------------------------------------------------------------------------------------------------

/// `gate(cwd, levelArg)` with the command line's catch: an error lets the commit through with its message.
pub(super) fn gate(root: &Path, cwd: &Path, level: Option<u8>) -> (u8, String) {
    gate_inner(root, cwd, level)
        .unwrap_or_else(|e| (0, format!("error, let through: {}", js_cut(&e, 160))))
}

fn js_cut(s: &str, n: usize) -> String {
    s.chars().take(n).collect()
}

fn gate_inner(root: &Path, cwd: &Path, level: Option<u8>) -> Result<(u8, String), String> {
    let level = level.filter(|l| (1..=3).contains(l));
    let top_s =
        js::trim(&git_try(cwd, &["rev-parse", "--show-toplevel"]).unwrap_or_default()).to_owned();
    if top_s.is_empty() {
        return Ok((0, "not a git checkout".to_owned()));
    }
    let top = PathBuf::from(&top_s);
    if level.is_none() {
        let b = branch_of(&top);
        if !in_scope(Some(&b)) {
            let named = if b.is_empty() {
                "a detached HEAD"
            } else {
                b.as_str()
            };
            return Ok((
                0,
                format!(
                    "outside the gated branches: {named} (the gate holds bilal/rust-move, bilal/build and main)"
                ),
            ));
        }
    }
    let staged = lines(&git(&top, &["diff", "--cached", "--name-only"])?);
    let area: Vec<String> = staged.iter().filter(|f| in_area(f)).cloned().collect();
    if level.is_none() && area.is_empty() {
        return Ok((0, "the commit touches no migration file".to_owned()));
    }
    if !started(&top, &staged) {
        return Ok((
            0,
            "the migration has not started (no rust/Cargo.toml)".to_owned(),
        ));
    }
    let status = git(
        &top,
        &[
            "status",
            "--porcelain=v1",
            "--untracked-files=all",
            "--",
            RUST,
            MIG,
        ],
    )?;
    let dirty: Vec<String> = raw_lines(&status)
        .into_iter()
        .filter(|l| (l.starts_with("??") || l.chars().nth(1) != Some(' ')) && in_area(&after3(l)))
        .collect();
    if !dirty.is_empty() {
        let shown: Vec<String> = dirty.iter().take(4).map(|l| after3(l)).collect();
        return Ok((
            1,
            format!(
                "migration gate: {} file(s) under rust/ or migration/ differ from what is staged ({}); the tested tree must be the committed tree: stage them or remove them, then commit.",
                dirty.len(),
                shown.join(", ")
            ),
        ));
    }
    let l = level.unwrap_or_else(|| level_of(&area));
    let key = match key_index(&top) {
        Ok(k) => k,
        Err(e) => {
            return Ok((
                1,
                format!(
                    "migration gate: the staged migration files cannot be read ({}); refused.",
                    js_cut(&e, 80)
                ),
            ));
        }
    };
    if has_pass(root, &key, l) {
        return Ok((0, format!("level {l} passed before on these exact files")));
    }
    let run = top.join(CK).join("run.mjs");
    if !run.exists() {
        return Ok((
            1,
            format!(
                "migration gate: {CK}/run.mjs is missing; nothing counts as done without the floor check."
            ),
        ));
    }
    let code = Command::new("node")
        .arg(&run)
        .args(["--level", &l.to_string()])
        .current_dir(&top)
        .stdin(Stdio::null())
        .status()
        .ok()
        .and_then(|s| s.code());
    if code == Some(0) {
        add_pass(root, &key, l, &top_s);
        return Ok((0, format!("level {l} floor check passed")));
    }
    let shown = code.map_or_else(|| "null".to_owned(), |c| c.to_string());
    Ok((
        1,
        format!(
            "migration gate: checks/run.mjs --level {l} failed (exit {shown}); a commit touching the migration is refused while a floor fails (nothing counts as done before)."
        ),
    ))
}

// ---- switches, commits, merges, pulls -------------------------------------------------------------------------------

/// `switchTarget(sub, args, top)`: `None` when the call switches nothing, `Some(None)` when its target cannot be
/// read (counts as protected), `Some(Some(""))` for a detached HEAD, else the branch.
pub(super) fn switch_target(sub: &str, args: &str, top: &Path) -> Option<Option<String>> {
    let words: Vec<String> = scan::split_ws(&args.replace(['"', '\''], " "))
        .into_iter()
        .filter(|w| !w.is_empty())
        .collect();
    if sub == "checkout" && words.iter().any(|w| w == "--") {
        return None;
    }
    for (i, w) in words.iter().enumerate() {
        if ["-b", "-B", "-c", "-C", "--orphan"].contains(&w.as_str()) {
            return Some(words.get(add(i, 1)).filter(|x| !x.is_empty()).cloned());
        }
        if ["--orphan=", "--create=", "--force-create="]
            .iter()
            .any(|p| w.starts_with(p))
        {
            return Some(
                w.split('=')
                    .nth(1)
                    .filter(|x| !x.is_empty())
                    .map(str::to_owned),
            );
        }
        if w == "--detach" || w == "-d" {
            return Some(Some(String::new()));
        }
    }
    let previous = |w: &String| {
        w.strip_prefix("@{-")
            .and_then(|r| r.strip_suffix('}'))
            .is_some_and(|d| !d.is_empty() && d.chars().all(digit))
    };
    if words.iter().any(|w| w == "-" || previous(w)) {
        return Some(None);
    }
    let t = words.iter().find(|w| !w.starts_with('-'))?;
    let found = git_try(
        top,
        &[
            "rev-parse",
            "--verify",
            "--quiet",
            &format!("refs/heads/{t}"),
        ],
    );
    Some(found.filter(|s| !s.is_empty()).map(|_| t.clone()))
}

/// `gitDecision(text, cwd, related)`: rule 3 on the commits, merges and pulls of a command. `escape` is
/// `ownerRecord([seg], OWNER_CMD)` of a segment.
pub(super) fn git_decision(
    root: &Path,
    escape: &dyn Fn(&str) -> bool,
    cmd: &str,
    cwd0: &Path,
    related: &mut bool,
) -> Result<Option<String>, String> {
    if !scan::has_word(cmd, "git")
        || !["commit", "merge", "pull"]
            .iter()
            .any(|w| scan::has_word(cmd, w))
    {
        return Ok(None);
    }
    let mut cwd = cwd0.to_path_buf();
    let mut assumed: Vec<(String, Option<String>)> = Vec::new();
    let top_at = |glob: &str, now: &Path| {
        let dir = scan::dash_c_dir(glob).map_or_else(|| now.to_path_buf(), |d| abs_of(&d, now));
        js::trim(&git_try(&dir, &["rev-parse", "--show-toplevel"]).unwrap_or_default()).to_owned()
    };
    for seg0 in scan::segments(&cmd.replace('\\', "/")) {
        let seg = js::trim(&seg0).to_owned();
        if let Some(d) = scan::cd_target(&seg) {
            cwd = abs_of(&d, &cwd);
            continue;
        }
        let c = chars(&seg);
        if let Some(co) = scan::git_call(&c, &["checkout", "switch"]) {
            let t = top_at(&co.glob, &cwd);
            if !t.is_empty()
                && let Some(b) = switch_target(&co.sub, &co.rest, Path::new(&t))
            {
                let k = low(&t);
                assumed.retain(|(x, _)| *x != k);
                assumed.push((k, b));
            }
            continue;
        }
        let Some(m) = scan::git_call(&c, &["commit", "merge", "pull"]) else {
            continue;
        };
        let top_s = top_at(&m.glob, &cwd);
        if top_s.is_empty() {
            continue;
        }
        let top = PathBuf::from(&top_s);
        let k = low(&top_s);
        let branch = match assumed.iter().find(|(x, _)| *x == k) {
            Some((_, b)) => b.clone(),
            None => Some(branch_of(&top)),
        };
        if !in_scope(branch.as_deref()) {
            continue;
        }
        let esc = escape(&seg);
        if m.sub == "commit" {
            if let Some(why) = commit_rule(root, cmd, &top, &m, esc, related) {
                return Ok(Some(why));
            }
            continue;
        }
        if m.sub == "pull" {
            if !started(&top, &[]) {
                continue;
            }
            *related = true;
            if esc {
                continue;
            }
            return Ok(Some("git pull merges what it fetches without the floor gate seeing it; git fetch, then git merge <ref> (the gate checks a merge).".to_owned()));
        }
        if let Some(why) = merge_rule(root, &top, &m, esc, related)? {
            return Ok(Some(why));
        }
    }
    Ok(None)
}

fn commit_rule(
    root: &Path,
    cmd: &str,
    top: &Path,
    m: &scan::GitCall,
    escape: bool,
    related: &mut bool,
) -> Option<String> {
    let staged = lines(&git_try(top, &["diff", "--cached", "--name-only"]).unwrap_or_default());
    let flags = scan::quoteless(&m.rest);
    let widen = git_then_add(cmd)
        || scan::any_token(&flags, |t| {
            scan::dash_letters_with(t, 'a')
                || ["--all", "--include", "--only", "-i", "-o", "--"].contains(&t)
        });
    let dirty: Vec<String> = if widen {
        let out = git_try(
            top,
            &[
                "status",
                "--porcelain=v1",
                "--untracked-files=all",
                "--",
                RUST,
                MIG,
            ],
        );
        raw_lines(&out.unwrap_or_default())
            .iter()
            .map(|l| after3(l))
            .collect()
    } else {
        Vec::new()
    };
    let touch = staged.iter().chain(&dirty).any(|f| in_area(f));
    if !touch || !started(top, &staged) {
        return None;
    }
    *related = true;
    if escape {
        return None;
    }
    let bypass = scan::any_token(&scan::strip_messages(&flags), |t| {
        t == "--no-verify" || t == "-n" || scan::dash_letters_with(t, 'n')
    }) || m.glob.to_ascii_lowercase().contains("core.hookspath");
    if bypass {
        return Some("a commit touching the migration must pass through the pre-commit floor gate: no --no-verify, -n or core.hooksPath override.".to_owned());
    }
    let hp = js::trim(&git_try(top, &["config", "core.hooksPath"]).unwrap_or_default()).to_owned();
    let wired = !hp.is_empty()
        && String::from_utf8_lossy(
            &std::fs::read(abs_of(&hp, top).join("pre-commit")).unwrap_or_default(),
        )
        .contains("migration-gate");
    (!wired).then(|| {
        format!(
            "the pre-commit hook here does not run the migration gate, so this commit would skip the floor check; wire it first: git config core.hooksPath \"{}\".",
            root.join("tools").join("git-hooks").display()
        )
    })
}

/// `/\bgit\b[^;&|\n]*\badd\b/`.
fn git_then_add(cmd: &str) -> bool {
    let c = chars(cmd);
    let runs = scan::word_runs(&c);
    runs.iter()
        .filter(|&&(a, b)| text(&c, a, b) == "git")
        .any(|&(_, g)| {
            let stop = scan::run(&c, g, |ch| !matches!(ch, ';' | '&' | '|' | '\n'));
            runs.iter()
                .any(|&(a, b)| a >= g && a < stop && text(&c, a, b) == "add")
        })
}

fn merge_rule(
    root: &Path,
    top: &Path,
    m: &scan::GitCall,
    escape: bool,
    related: &mut bool,
) -> Result<Option<String>, String> {
    let words: Vec<String> = scan::split_ws(&scan::quoteless(&m.rest))
        .into_iter()
        .filter(|w| !w.is_empty())
        .collect();
    if words.iter().any(|w| {
        ["--no-commit", "--squash", "--abort", "--quit", "--continue"].contains(&w.as_str())
    }) {
        return Ok(None);
    }
    let mut revs: Vec<String> = Vec::new();
    let mut operand = false;
    for w in &words {
        if operand {
            operand = false;
            continue;
        }
        if [
            "-m",
            "-F",
            "-s",
            "-X",
            "--strategy",
            "--strategy-option",
            "--file",
        ]
        .contains(&w.as_str())
        {
            operand = true;
            continue;
        }
        if !w.starts_with('-') && w != "\"\"" {
            revs.push(w.clone());
        }
    }
    if revs.is_empty() {
        revs.push("@{u}".to_owned());
    }
    for rev in revs {
        let ok = git_try(
            top,
            &[
                "rev-parse",
                "--verify",
                "--quiet",
                &format!("{rev}^{{commit}}"),
            ],
        );
        if ok.is_none_or(|s| s.is_empty()) {
            if started(top, &[]) {
                *related = true;
                if !escape {
                    return Ok(Some(format!(
                        "the merge source {rev} cannot be read, so the gate cannot tell whether it brings migration changes."
                    )));
                }
            }
            continue;
        }
        let diff = |range: String| -> Vec<String> {
            lines(
                &git_try(top, &["diff", "--name-only", &range, "--", RUST, MIG])
                    .unwrap_or_default(),
            )
            .into_iter()
            .filter(|f| in_area(f))
            .collect()
        };
        let inc = diff(format!("HEAD...{rev}"));
        let rev_started = git_try(
            top,
            &["cat-file", "-e", &format!("{rev}:{RUST}/Cargo.toml")],
        )
        .is_some();
        if inc.is_empty() || !(started(top, &[]) || rev_started) {
            continue;
        }
        *related = true;
        if escape {
            continue;
        }
        if !diff(format!("{rev}...HEAD")).is_empty() {
            return Ok(Some(format!(
                "both this branch and {rev} changed the migration files; merge with --no-commit, then commit, so the pre-commit gate runs the floor check on the merged files."
            )));
        }
        let l = level_of(&inc);
        let key = key_rev(top, &rev)?;
        if !has_pass(root, &key, l) {
            return Ok(Some(format!(
                "{rev} brings migration changes whose files never passed the level {l} floor check; check it out, run node .claude/hooks/migration-gate.mjs --gate --level {l}, then merge."
            )));
        }
    }
    Ok(None)
}
