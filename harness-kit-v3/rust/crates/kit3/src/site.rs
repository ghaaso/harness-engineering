//! S2: the site at the chosen commit and crate.
//!
//! - **The fixed folder** `<work>/fixed`: the repository at the commit, exported as plain files (no `.git`, so a
//!   worker's start-up text holds no git status or commit messages), with every place set back to the parent's
//!   text. It is made read-only and its content hash is recorded; it is never written again.
//! - **The site record** `step1/site/record.md`: the exact text of each place with file:line, the signatures of what
//!   the places use (cut by [`crate::rs`], each validated, implementation detail 3), the site's conventions, its checks
//!   and its account (empty). The joins are kept apart (`step1/reference/join.diff`), to be appended after the prefix.
//! - **The reference** `step1/reference/`: the commit's whole diff, the join's diff, and one diff per place.
//! - **Suitability** per place: the checks pass at the commit, fail with that place set back, and its signatures are
//!   unambiguous. Suitable places are the tasks, put in a seeded random order (`step1/site/tasks.json`).

use crate::check::{self, clone_dir, remove};
use crate::commits::{self, Place};
use crate::config::Config;
use crate::git;
use crate::rs::{How, Item, Kind, Scanner, Use};
use crate::util::{Res, Rng, cmd, now, read, read_json, tree_hash, write, write_json};
use serde_json::{Value, json};
use std::collections::BTreeMap;
use std::path::Path;
use std::process::{Command, Stdio};

/// One definition in the index.
#[derive(Debug, Clone)]
struct Def {
    /// File from the repository root.
    file: String,
    /// `kit_core` for kit-core's files, `crate` for the site's own crate.
    krate: &'static str,
    /// The module the file is (its stem; `""` for `main.rs` / `lib.rs`).
    module: String,
    /// The item.
    item: Item,
}

/// Every item of the site's crate and of kit-core, as the fixed folder holds them, and what each file imports.
struct Index {
    defs: Vec<Def>,
    src: BTreeMap<String, String>,
    /// Per file: (local name or `*`, the `use` path it comes from).
    imports: BTreeMap<String, Vec<(String, Vec<String>)>>,
}

/// How a name the place uses resolved.
enum Found {
    /// Not a name to resolve (a field, a local, a standard macro).
    Skip,
    /// Not defined in the workspace.
    External,
    /// Exactly one definition.
    One(usize),
    /// Several definitions: ambiguous.
    Many(Vec<usize>),
}

/// What a file's `use` statements bring into scope: (local name, path), and (`*`, module path) for a glob.
fn imports(text: &str) -> Vec<(String, Vec<String>)> {
    let masked = String::from_utf8_lossy(&crate::rs::mask(text)).into_owned();
    let mut out = Vec::new();
    let mut stmt: Option<String> = None;
    for l in masked.lines() {
        let t = l.trim();
        if stmt.is_none() {
            let body = t
                .strip_prefix("use ")
                .or_else(|| t.strip_prefix("pub use "))
                .or_else(|| t.strip_prefix("pub(crate) use "));
            if let Some(b) = body {
                stmt = Some(String::new());
                if let Some(s) = stmt.as_mut() {
                    s.push_str(b);
                }
            }
        } else if let Some(s) = stmt.as_mut() {
            s.push(' ');
            s.push_str(t);
        }
        if stmt.as_deref().is_some_and(|s| s.contains(';')) {
            let s = stmt.take().unwrap_or_default();
            use_tree(&[], s.split(';').next().unwrap_or_default(), &mut out);
        }
    }
    out
}

/// One `use` tree under `prefix`.
fn use_tree(prefix: &[String], s: &str, out: &mut Vec<(String, Vec<String>)>) {
    let s = s.trim();
    if let Some(open) = s.find('{') {
        let mut segs = prefix.to_vec();
        segs.extend(
            s.get(..open)
                .unwrap_or_default()
                .split("::")
                .map(str::trim)
                .filter(|x| !x.is_empty())
                .map(str::to_owned),
        );
        let inner = s.get(open.saturating_add(1)..s.rfind('}').unwrap_or(s.len())).unwrap_or_default();
        let mut depth = 0i32;
        let mut part = String::new();
        for c in inner.chars() {
            match c {
                '{' => depth = depth.saturating_add(1),
                '}' => depth = depth.saturating_sub(1),
                ',' if depth == 0 => {
                    use_tree(&segs, &part, out);
                    part.clear();
                    continue;
                }
                _ => {}
            }
            part.push(c);
        }
        use_tree(&segs, &part, out);
        return;
    }
    if s.is_empty() {
        return;
    }
    let (path, alias) = match s.split_once(" as ") {
        Some((p, a)) => (p.trim(), Some(a.trim())),
        None => (s, None),
    };
    let mut segs = prefix.to_vec();
    segs.extend(path.split("::").map(str::trim).filter(|x| !x.is_empty()).map(str::to_owned));
    match segs.last().map(String::as_str) {
        Some("*") => {
            segs.pop();
            out.push(("*".to_owned(), segs));
        }
        Some("self") => {
            segs.pop();
            let name = alias.map_or_else(|| segs.last().cloned().unwrap_or_default(), str::to_owned);
            out.push((name, segs));
        }
        Some(last) => {
            let name = alias.unwrap_or(last).to_owned();
            out.push((name, segs));
        }
        None => {}
    }
}

impl Index {
    /// Reads the `.rs` files under `dirs` (from the repository root) of the folder `root`.
    fn new(sc: &Scanner, root: &Path, dirs: &[String]) -> Res<Self> {
        let mut defs = Vec::new();
        let mut src = BTreeMap::new();
        let mut imps = BTreeMap::new();
        for d in dirs {
            let out = cmd("find", &[&root.join(d).to_string_lossy(), "-name", "*.rs"], None)?;
            let mut files: Vec<&str> = out.lines().collect();
            files.sort_unstable();
            for f in files {
                let rel = Path::new(f)
                    .strip_prefix(root)
                    .map(kit_core::paths::slashes)
                    .map_err(|e| e.to_string())?;
                let text = read(Path::new(f))?;
                let stem = Path::new(f)
                    .file_stem()
                    .map(|s| s.to_string_lossy().into_owned())
                    .unwrap_or_default();
                let module = if stem == "main" || stem == "lib" { String::new() } else { stem };
                let krate = if rel.contains("/kit-core/") { "kit_core" } else { "crate" };
                for item in sc.items(&text) {
                    defs.push(Def {
                        file: rel.clone(),
                        krate,
                        module: module.clone(),
                        item,
                    });
                }
                imps.insert(rel.clone(), imports(&text));
                src.insert(rel, text);
            }
        }
        Ok(Self { defs, src, imports: imps })
    }

    /// The definitions that pass `keep`.
    fn find(&self, keep: impl Fn(&Def) -> bool) -> Vec<usize> {
        self.defs
            .iter()
            .enumerate()
            .filter(|(_, d)| keep(d))
            .map(|(i, _)| i)
            .collect()
    }

    /// None, one or several.
    fn pick(found: Vec<usize>, none: Found) -> Found {
        match found.as_slice() {
            [] => none,
            [one] => Found::One(*one),
            _ => Found::Many(found),
        }
    }

    /// The (crate, module) a `use` path names as the home of its last segment; `None` outside the workspace.
    fn home(&self, path: &[String], here_krate: &str) -> Option<(&'static str, String)> {
        let first = path.first()?.as_str();
        let module_at = |i: usize| -> String {
            if path.len() > i.saturating_add(1) { path.get(i).cloned().unwrap_or_default() } else { String::new() }
        };
        match first {
            "kit_core" => Some(("kit_core", module_at(1))),
            "crate" if here_krate == "crate" => Some(("crate", module_at(1))),
            _ if path.len() >= 2 && self.defs.iter().any(|d| d.krate == "crate" && d.module == first) => {
                Some(("crate", first.to_owned()))
            }
            _ => None,
        }
    }

    /// A module path's (crate, module), for a whole-module `use` or a glob.
    fn module_home(&self, path: &[String]) -> Option<(&'static str, String)> {
        match path.first().map(String::as_str) {
            Some("kit_core") => Some(("kit_core", path.get(1).cloned().unwrap_or_default())),
            Some("crate") => Some(("crate", path.get(1).cloned().unwrap_or_default())),
            Some(m) if self.defs.iter().any(|d| d.krate == "crate" && d.module == m) => Some(("crate", m.to_owned())),
            _ => None,
        }
    }

    /// An unqualified name by Rust's scoping: defined in the file itself; else imported by name; else through a glob
    /// import; else outside the workspace (the prelude, std, another crate).
    fn scoped(&self, n: &str, here: &Def, keep: &dyn Fn(&Def) -> bool) -> Found {
        let local = self.find(|d| d.file == here.file && d.item.owner.is_none() && d.item.name == n && keep(d));
        if !local.is_empty() {
            return Self::pick(local, Found::External);
        }
        let imps = self.imports.get(&here.file).map(Vec::as_slice).unwrap_or_default();
        if let Some((name, path)) = imps.iter().find(|(name, _)| name == n) {
            let item = path.last().map(String::as_str).unwrap_or(name.as_str());
            let Some((k, m)) = self.home(path, here.krate) else {
                return Found::External;
            };
            return Self::pick(
                self.find(|d| d.krate == k && d.module == m && d.item.owner.is_none() && d.item.name == item && keep(d)),
                Found::External,
            );
        }
        let mut via_glob = Vec::new();
        for (_, path) in imps.iter().filter(|(name, _)| name == "*") {
            if let Some((k, m)) = self.module_home(path) {
                via_glob.extend(self.find(|d| d.krate == k && d.module == m && d.item.owner.is_none() && d.item.name == n && keep(d)));
            }
        }
        Self::pick(via_glob, Found::External)
    }

    /// The (crate, module) a path's qualifier `q` names: an imported module, or a module of the site's crate.
    fn qualifier(&self, q: &str, here: &Def) -> Option<(&'static str, String)> {
        let imps = self.imports.get(&here.file).map(Vec::as_slice).unwrap_or_default();
        if let Some((_, path)) = imps.iter().find(|(name, _)| name == q) {
            return self.module_home(path);
        }
        if q == "crate" {
            return Some(("crate", String::new()));
        }
        self.defs
            .iter()
            .any(|d| d.krate == here.krate && d.module == q)
            .then(|| (here.krate, q.to_owned()))
    }

    /// Resolves one use of a name in the place `here`.
    fn resolve(&self, u: &Use, here: &Def) -> Found {
        let n = u.name.as_str();
        let owner = here.item.owner.as_deref();
        let in_tests = here.item.module == "tests";
        let upper = n.chars().next().is_some_and(char::is_uppercase);
        let all_caps = n.len() > 1 && n.chars().all(|c| c.is_ascii_uppercase() || c.is_ascii_digit() || c == '_');
        let visible = |d: &Def| in_tests || d.item.module != "tests";
        let is_fn = |d: &Def| d.item.kind == Kind::Fn && visible(d);
        let is_type = |d: &Def| d.item.kind.is_type();
        let is_const = |d: &Def| matches!(d.item.kind, Kind::Const | Kind::Static);
        match &u.how {
            How::Field | How::Macro => Found::Skip,
            How::Method => {
                let all = self.find(|d| d.item.kind == Kind::Fn && d.item.owner.is_some() && d.item.name == n && visible(d));
                let mine: Vec<usize> = all
                    .iter()
                    .copied()
                    .filter(|&i| owner.is_some() && self.defs.get(i).and_then(|d| d.item.owner.as_deref()) == owner)
                    .collect();
                if mine.len() == 1 {
                    return Self::pick(mine, Found::External);
                }
                Self::pick(all, Found::External)
            }
            How::Path(q) => {
                let q = if q == "Self" { owner.unwrap_or_default() } else { q.as_str() };
                if q.chars().next().is_some_and(char::is_uppercase) {
                    let methods = self.find(|d| d.item.owner.as_deref() == Some(q) && d.item.name == n && visible(d));
                    if !methods.is_empty() {
                        return Self::pick(methods, Found::External);
                    }
                    // `Type::Variant`: the type itself, when the workspace defines it.
                    return self.scoped(q, here, &is_type);
                }
                match self.qualifier(q, here) {
                    Some((k, m)) => Self::pick(
                        self.find(|d| d.krate == k && d.module == m && d.item.owner.is_none() && d.item.name == n && visible(d)),
                        Found::External,
                    ),
                    None => Found::External,
                }
            }
            How::Call if upper => self.scoped(n, here, &is_type),
            How::Call => self.scoped(n, here, &is_fn),
            How::Plain if all_caps => self.scoped(n, here, &is_const),
            How::Plain if upper => self.scoped(n, here, &is_type),
            How::Plain => Found::Skip,
        }
    }

    /// The signature of definition `i`, checked: it balances, and the source re-read at its file and lines starts
    /// with exactly the cut text. `Err` says why it is not valid.
    fn signature(&self, i: usize) -> Result<(String, usize, String), String> {
        let d = self.defs.get(i).ok_or("no such definition")?;
        let src = self.src.get(&d.file).ok_or("source missing")?;
        let sig = d.item.signature(src).to_owned();
        if !d.item.balanced || sig.is_empty() {
            return Err(format!("{}:{} `{}` does not cut cleanly", d.file, d.item.line, d.item.qual()));
        }
        let reread: String = src
            .lines()
            .skip(d.item.line.saturating_sub(1))
            .take(d.item.signature_last_line().saturating_add(1).saturating_sub(d.item.line))
            .collect::<Vec<_>>()
            .join("\n");
        if !reread.starts_with(&sig) {
            return Err(format!("{}:{} `{}` differs when read again", d.file, d.item.line, d.item.qual()));
        }
        Ok((d.file.clone(), d.item.line, sig))
    }
}

/// The site's checks as a list, the same words in the site record and in every worker's message.
#[must_use]
pub fn checks_md(cfg: &Config) -> String {
    let mut r = String::new();
    for c in cfg.v.get("checks").and_then(Value::as_array).map(Vec::as_slice).unwrap_or_default() {
        let argv: Vec<&str> = c.get("cmd").and_then(Value::as_array).map(|a| a.iter().filter_map(Value::as_str).collect()).unwrap_or_default();
        let env: Vec<String> = c.get("env").and_then(Value::as_object).map(|m| m.iter().map(|(k, v)| format!("{k}={}", v.as_str().unwrap_or_default())).collect()).unwrap_or_default();
        r.push_str(&format!(
            "- {}: `{}{}` in `{}`\n",
            c.get("name").and_then(Value::as_str).unwrap_or_default(),
            if env.is_empty() { String::new() } else { format!("{} ", env.join(" ")) },
            argv.join(" "),
            c.get("cwd").and_then(Value::as_str).unwrap_or(".")
        ));
    }
    r
}

/// A unified diff of two texts (`diff -u`, labels `a/<rel>` and `b/<rel>`); empty when equal.
pub fn udiff(work: &Path, rel: &str, a: &str, b: &str) -> Res<String> {
    let fa = work.join("diff-a.tmp");
    let fb = work.join("diff-b.tmp");
    write(&fa, a)?;
    write(&fb, b)?;
    let la = format!("a/{rel}");
    let lb = format!("b/{rel}");
    let o = Command::new("diff")
        .args(["-u", "--label", &la, "--label", &lb])
        .arg(&fa)
        .arg(&fb)
        .stdin(Stdio::null())
        .output()
        .map_err(|e| format!("diff: {e}"))?;
    match o.status.code() {
        Some(0 | 1) => Ok(String::from_utf8_lossy(&o.stdout).into_owned()),
        _ => Err(format!("diff {rel}: {}", String::from_utf8_lossy(&o.stderr))),
    }
}

/// `text` with the byte range `a..z` replaced by `with`.
fn splice(text: &str, a: usize, z: usize, with: &str) -> String {
    format!(
        "{}{with}{}",
        text.get(..a).unwrap_or_default(),
        text.get(z..).unwrap_or_default()
    )
}

/// A task id from a place: its function's qualified name, made file-safe.
fn task_id(p: &Place) -> String {
    p.qual.replace("::", ".")
}

/// The set-back facts of one place.
struct SetBack {
    place: Place,
    /// The place's function in the commit text.
    at_commit: Item,
    /// The parent's body text.
    parent_body: String,
}

/// `kit2 site --config <step1/config.json>`.
pub fn main(args: &[String]) -> Res<String> {
    let cfg = Config::load(args)?;
    let sc = Scanner::new()?;
    let (parent, commit) = (cfg.parent(), cfg.commit.clone());
    let site = commits::analyse(&sc, &cfg.repo, &parent, &commit, &cfg.crate_dir()?)?;
    let mut report = format!(
        "# S2 stop: the site `{}` at {}\n\nMade {} by `kit2 site`.\n\n",
        cfg.krate,
        commit.get(..8).unwrap_or_default(),
        crate::util::iso(now())
    );
    if site.notes.iter().any(|n| n.contains("could not cut")) {
        return Err(format!("the join cannot be cut cleanly, so the commit is rejected: {:?}", site.notes));
    }

    // The commit's tree, exported once.
    let tree = cfg.w("commit-tree");
    if !tree.exists() {
        std::fs::create_dir_all(&tree).map_err(|e| e.to_string())?;
        cmd(
            "sh",
            &[
                "-c",
                "git -C \"$1\" archive \"$2\" | tar -x -C \"$3\"",
                "export",
                &cfg.repo.to_string_lossy(),
                &commit,
                &tree.to_string_lossy(),
            ],
            None,
        )?;
    }

    // Set-back texts: per place (only it set back) and per file (every place set back).
    let mut by_file: BTreeMap<String, Vec<SetBack>> = BTreeMap::new();
    for p in &site.places {
        let ptext = git::show(&cfg.repo, &parent, &p.file).unwrap_or_default();
        let ctext = git::show(&cfg.repo, &commit, &p.file).unwrap_or_default();
        let same = |i: &Item| i.kind == Kind::Fn && i.qual() == p.qual && i.module == p.module;
        let at_commit = sc.items(&ctext).into_iter().find(same).ok_or_else(|| format!("{} not found at the commit", p.qual))?;
        let at_parent = sc.items(&ptext).into_iter().find(same).ok_or_else(|| format!("{} not found in the parent", p.qual))?;
        by_file.entry(p.file.clone()).or_default().push(SetBack {
            place: p.clone(),
            parent_body: at_parent.body_of(&ptext).to_owned(),
            at_commit,
        });
    }
    let mut commit_text: BTreeMap<String, String> = BTreeMap::new();
    let mut fixed_text: BTreeMap<String, String> = BTreeMap::new();
    let mut task_text: BTreeMap<String, (String, String)> = BTreeMap::new();
    for (file, sbs) in &mut by_file {
        let c = git::show(&cfg.repo, &commit, file).unwrap_or_default();
        sbs.sort_by_key(|s| std::cmp::Reverse(s.at_commit.start));
        let mut all = c.clone();
        for s in sbs.iter() {
            let (a, z) = (s.at_commit.head_end.saturating_sub(1), s.at_commit.end);
            all = splice(&all, a, z, &s.parent_body);
            task_text.insert(task_id(&s.place), (file.clone(), splice(&c, a, z, &s.parent_body)));
        }
        fixed_text.insert(file.clone(), all);
        commit_text.insert(file.clone(), c);
    }

    // The fixed folder: made once, then only checked.
    let fixed = cfg.w("fixed");
    let fixed_rec = cfg.out("site/fixed.json");
    if fixed.exists() {
        let (h, n) = tree_hash(&fixed)?;
        let want = read_json(&fixed_rec)?;
        if want.get("hash").and_then(Value::as_str) != Some(h.as_str()) {
            return Err(format!("the fixed folder changed: hash {h} ({n} files), recorded {want}"));
        }
        report.push_str(&format!("Fixed folder `{}` unchanged: hash {h}, {n} files.\n\n", fixed.display()));
    } else {
        clone_dir(&tree, &fixed)?;
        for (file, text) in &fixed_text {
            write(&fixed.join(file), text)?;
        }
        cmd("chmod", &["-R", "a-w", &fixed.to_string_lossy()], None)?;
        let (h, n) = tree_hash(&fixed)?;
        write_json(
            &fixed_rec,
            &json!({"path": fixed, "hash": h, "files": n, "made": crate::util::iso(now()), "commit": commit}),
        )?;
        report.push_str(&format!("Fixed folder `{}` made: hash {h}, {n} files, read-only.\n\n", fixed.display()));
    }

    // The reference: the whole commit, the join, and one diff per place; each checked to rebuild the commit.
    let whole = git::git(&cfg.repo, &["diff", &parent, &commit])?;
    write(&cfg.out("reference/commit.diff"), &whole)?;
    let mut join_diff = String::new();
    for file in git::changed(&cfg.repo, &parent, &commit, &cfg.crate_dir()?)? {
        let p = git::show(&cfg.repo, &parent, &file).unwrap_or_default();
        let f = match fixed_text.get(&file) {
            Some(t) => t.clone(),
            None => git::show(&cfg.repo, &commit, &file).unwrap_or_default(),
        };
        join_diff.push_str(&udiff(&cfg.work, &file, &p, &f)?);
    }
    write(&cfg.out("reference/join.diff"), &join_diff)?;
    let mut ref_ok = true;
    for (id, (file, sb)) in &task_text {
        let c = commit_text.get(file).cloned().unwrap_or_default();
        let d = udiff(&cfg.work, file, sb, &c)?;
        write(&cfg.out(&format!("reference/{id}.diff")), &d)?;
        ref_ok &= patched(&cfg, file, sb, &d)? == c;
    }
    for (file, f) in &fixed_text {
        let p = git::show(&cfg.repo, &parent, file).unwrap_or_default();
        let d = udiff(&cfg.work, file, &p, f)?;
        ref_ok &= patched(&cfg, file, &p, &d)? == *f;
    }
    report.push_str(&format!(
        "Reference diffs in `step1/reference/`: they rebuild the commit when applied: {}.\n\n",
        if ref_ok { "yes" } else { "NO" }
    ));

    // Signatures (detail 3), per place, from the fixed folder.
    let mut dirs = vec![format!("{}/src", cfg.crate_dir()?)];
    dirs.extend(cfg.list("signature_dirs"));
    let index = Index::new(&sc, &fixed, &dirs)?;
    let mut sigs: BTreeMap<String, Vec<(String, usize, String, String)>> = BTreeMap::new();
    let mut ambiguous: BTreeMap<String, Vec<String>> = BTreeMap::new();
    let mut external: BTreeMap<String, Vec<String>> = BTreeMap::new();
    let mut place_text: BTreeMap<String, (String, usize, String)> = BTreeMap::new();
    for p in &site.places {
        let id = task_id(p);
        let ftext = fixed_text.get(&p.file).cloned().unwrap_or_default();
        let it = sc
            .items(&ftext)
            .into_iter()
            .find(|i| i.kind == Kind::Fn && i.qual() == p.qual && i.module == p.module)
            .ok_or_else(|| format!("{} not found in the fixed folder", p.qual))?;
        place_text.insert(id.clone(), (p.file.clone(), it.line, it.text(&ftext).to_owned()));
        let uses_file = uses_external(&ftext);
        let mut seen: Vec<usize> = Vec::new();
        let here = Def {
            file: p.file.clone(),
            krate: "crate",
            module: String::new(),
            item: it.clone(),
        };
        for u in sc.uses(it.text(&ftext)) {
            match index.resolve(&u, &here) {
                Found::Skip => {}
                Found::External => {
                    if let Some(from) = uses_file.get(&u.name) {
                        let e = external.entry(id.clone()).or_default();
                        let line = format!("`{}` ({from})", u.name);
                        if !e.contains(&line) {
                            e.push(line);
                        }
                    }
                }
                Found::One(i) => {
                    let d = index.defs.get(i);
                    let is_self = d.is_some_and(|d| d.file == p.file && d.item.qual() == p.qual && d.item.kind == Kind::Fn);
                    if is_self || seen.contains(&i) {
                        continue;
                    }
                    seen.push(i);
                    match index.signature(i) {
                        Ok((file, line, sig)) => {
                            let qual = d.map(|d| format!("{} `{}`", d.item.kind.word(), d.item.qual())).unwrap_or_default();
                            sigs.entry(id.clone()).or_default().push((file, line, qual, sig));
                        }
                        Err(why) => ambiguous.entry(id.clone()).or_default().push(why),
                    }
                }
                Found::Many(is) => {
                    let wheres: Vec<String> = is
                        .iter()
                        .filter_map(|&i| index.defs.get(i))
                        .map(|d| format!("{}:{} `{}`", d.file, d.item.line, d.item.qual()))
                        .collect();
                    let line = format!("`{}` ({:?}) has {} definitions: {}", u.name, u.how, is.len(), wheres.join(", "));
                    let a = ambiguous.entry(id.clone()).or_default();
                    if !a.contains(&line) {
                        a.push(line);
                    }
                }
            }
        }
    }

    // Suitability: the checks pass at the commit and fail with the place set back.
    let base = check::prepare(&cfg)?;
    report.push_str(&format!(
        "Checks at the commit (baseline build cache made from this run): {} in {} s ({}).\n\n",
        if base.passed { "pass" } else { "FAIL" },
        crate::util::secs(base.t1.saturating_sub(base.t0)),
        base.steps.iter().map(|s| format!("{} {} s {}", s.name, crate::util::secs(s.ms), if s.ok { "ok" } else { "failed" })).collect::<Vec<_>>().join(", ")
    ));
    if !base.passed {
        write_json(&cfg.out("site/baseline-check.json"), &base.json())?;
        return Err(format!("the checks fail at the commit itself; see step1/site/baseline-check.json\n\n{report}"));
    }
    let mut rows = Vec::new();
    let mut suitable: Vec<String> = Vec::new();
    for p in &site.places {
        let id = task_id(p);
        let (file, text) = task_text.get(&id).cloned().unwrap_or_default();
        let run = check::check(&cfg, &[(file, text)], now().saturating_add(3_600_000))?;
        let failed_at = run.steps.iter().find(|s| !s.ok).map(|s| s.name.clone());
        let amb = ambiguous.get(&id).cloned().unwrap_or_default();
        let ok = failed_at.is_some() && amb.is_empty();
        let why = if !amb.is_empty() {
            "signature extraction ambiguous".to_owned()
        } else if failed_at.is_none() {
            "the checks pass with the place set back".to_owned()
        } else {
            String::new()
        };
        if ok {
            suitable.push(id.clone());
        }
        rows.push(json!({
            "id": id, "place": p.qual, "file": p.file, "line_commit": p.line, "uses_joins": p.mentions,
            "set_back_fails_at": failed_at, "feedback_when_set_back": run.feedback(),
            "signatures": sigs.get(&id).map_or(0, Vec::len), "ambiguous": amb,
            "external_not_cut": external.get(&id).cloned().unwrap_or_default(),
            "suitable": ok, "why_not": why,
        }));
    }

    // The seeded task order, and the task facts the run needs.
    let seed = cfg.need("seed", "the seed")?;
    let mut order = suitable.clone();
    Rng::new(seed).shuffle(&mut order);
    let tasks: Vec<Value> = order
        .iter()
        .map(|id| {
            let (file, line, _) = place_text.get(id).cloned().unwrap_or_default();
            let qual = site.places.iter().find(|p| task_id(p) == *id).map(|p| p.qual.clone()).unwrap_or_default();
            json!({"id": id, "file": file, "line": line, "qual": qual})
        })
        .collect();
    for id in &order {
        if let Some((file, text)) = task_text.get(id) {
            write(&cfg.w(&format!("setback/{id}.json")), &json!({"file": file, "text": text}).to_string())?;
        }
    }
    write_json(
        &cfg.out("site/tasks.json"),
        &json!({"seed": seed, "T": order.len(), "order": tasks, "places": rows}),
    )?;

    // The site record the loader reads once.
    let record = record_text(&cfg, &commit, &site.places, &place_text, &sigs, &external)?;
    write(&cfg.out("site/record.md"), &record)?;

    report.push_str(&format!(
        "**T = {} suitable places** (the pilot's minimum is 3, OD2). Seeded order (seed {seed}): {}.\n\n",
        order.len(),
        order.join(", ")
    ));
    report.push_str("| place | file:line (commit) | uses joins | set back, fails at | signatures | ambiguous | suitable |\n|---|---|---|---|---|---|---|\n");
    for r in &rows {
        report.push_str(&format!(
            "| `{}` | {}:{} | {} | {} | {} | {} | {} |\n",
            r.get("place").and_then(Value::as_str).unwrap_or_default(),
            r.get("file").and_then(Value::as_str).unwrap_or_default(),
            r.get("line_commit").and_then(Value::as_u64).unwrap_or_default(),
            r.get("uses_joins").map(|v| v.to_string()).unwrap_or_default(),
            r.get("set_back_fails_at").and_then(Value::as_str).unwrap_or("passes"),
            r.get("signatures").and_then(Value::as_u64).unwrap_or_default(),
            r.get("ambiguous").and_then(Value::as_array).map_or(0, Vec::len),
            if r.get("suitable").and_then(Value::as_bool) == Some(true) { "yes".to_owned() } else { format!("no: {}", r.get("why_not").and_then(Value::as_str).unwrap_or_default()) }
        ));
    }
    report.push_str("\nJoins (`step1/reference/join.diff`):\n\n");
    for j in &site.joins {
        report.push_str(&format!("- {} `{}` at {}:{}{}\n", j.kind.word(), j.qual, j.file, j.line, if j.new { " (new)" } else { "" }));
    }
    for (id, amb) in &ambiguous {
        report.push_str(&format!("\nAmbiguous in `{id}`:\n"));
        for a in amb {
            report.push_str(&format!("- {a}\n"));
        }
    }
    report.push_str("\nEvery extracted signature, beside its source lines, is in `step1/site/record.md` (each was re-read from its file and matched exactly).\n");
    write(&cfg.out("site/S2-STOP.md"), &report)?;
    Ok(report)
}

/// `text` (the file `rel`) with `diff` applied by `patch`.
fn patched(cfg: &Config, rel: &str, text: &str, diff: &str) -> Res<String> {
    let dir = cfg.w("patch-check");
    remove(&dir)?;
    write(&dir.join(rel), text)?;
    write(&cfg.w("patch-check.diff"), diff)?;
    if !diff.is_empty() {
        cmd(
            "patch",
            &["-p1", "-s", "--fuzz=0", "-d", &dir.to_string_lossy(), "-i", &cfg.w("patch-check.diff").to_string_lossy()],
            None,
        )?;
    }
    read(&dir.join(rel))
}

/// Names a file imports with `use` from outside the workspace, each with its `use` path.
fn uses_external(text: &str) -> BTreeMap<String, String> {
    let mut out = BTreeMap::new();
    for l in text.lines() {
        let t = l.trim();
        let Some(rest) = t.strip_prefix("use ").or_else(|| t.strip_prefix("pub use ")) else {
            continue;
        };
        let path = rest.trim_end_matches(';');
        let root = path.split("::").next().unwrap_or_default();
        if ["crate", "self", "super", "kit_core"].contains(&root) {
            continue;
        }
        for name in path
            .split(|c: char| !(c.is_ascii_alphanumeric() || c == '_'))
            .filter(|s| !s.is_empty() && *s != root && *s != "as")
        {
            out.insert(name.to_owned(), path.to_owned());
        }
    }
    out
}

/// The site record's text.
fn record_text(
    cfg: &Config,
    commit: &str,
    places: &[Place],
    place_text: &BTreeMap<String, (String, usize, String)>,
    sigs: &BTreeMap<String, Vec<(String, usize, String, String)>>,
    external: &BTreeMap<String, Vec<String>>,
) -> Res<String> {
    let mut r = format!(
        "# Site record: `{}` (repository at {}, its places as they are now)\n\nMade by programs (`kit2 site`). The place texts and signatures below are exact copies of the files in this folder.\n\n## Places\n\n",
        cfg.krate,
        commit.get(..8).unwrap_or_default()
    );
    for p in places {
        if let Some((file, line, text)) = place_text.get(&task_id(p)) {
            r.push_str(&format!("### `{}`, {file}:{line}\n\n```rust\n{text}\n```\n\n", p.qual));
        }
    }
    r.push_str("## Signatures of what the places use (cut out by a program, each checked against its source)\n\n");
    let mut shown: Vec<(String, usize)> = Vec::new();
    for p in places {
        for (file, line, qual, sig) in sigs.get(&task_id(p)).map(Vec::as_slice).unwrap_or_default() {
            if shown.contains(&(file.clone(), *line)) {
                continue;
            }
            shown.push((file.clone(), *line));
            r.push_str(&format!("### {qual}, {file}:{line}\n\n```rust\n{sig}\n```\n\n"));
        }
    }
    let ext: Vec<String> = places
        .iter()
        .flat_map(|p| external.get(&task_id(p)).cloned().unwrap_or_default())
        .fold(Vec::new(), |mut v, x| {
            if !v.contains(&x) {
                v.push(x);
            }
            v
        });
    if !ext.is_empty() {
        r.push_str(&format!("External, not cut: {}.\n\n", ext.join(", ")));
    }
    r.push_str("## Conventions\n\n");
    for f in cfg.list("conventions") {
        let text = read(&cfg.w("fixed").join(&f))?;
        r.push_str(&format!("### {f}\n\n````\n{}\n````\n\n", text.trim_end()));
    }
    r.push_str("## Checks (each place must pass them, in this order)\n\n");
    r.push_str(&checks_md(cfg));
    r.push_str("\n## Account\n\nNothing has been changed or decided at this site yet.\n");
    Ok(r)
}
