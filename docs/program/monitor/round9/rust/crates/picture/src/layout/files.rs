//! The opened session's files at level 3 (draw.js "that session's files, by the folder they live in"): the files it and
//! its running helpers used, with reads and writes; the picked file's links (files it names, files that name it), those
//! the session did not use folded into a count unless `cfg.unfold`; folders (`folderOf`, small subfolders merged up),
//! columns of files inside a folder, folders in rows no wider than `maxW` with a lane under each row for link lines;
//! the folder and file nodes and `anchors.file`.

use super::draw::{Attr, Layer, Seg, Tag, Val};
use super::hits::FileAnchor;
use super::input::{Link, Part, PathUse, ReadWrite, Session};
use super::js;
use super::parts::{part_has_file, part_is_file};
use super::shapes::{TextSpec, colors, icon, text};
use super::text::{fit, tw};
use super::tree::{HelperSlot, Tree};
use super::wall::Wall;
use super::{Ctx, Out, Put};
use std::cmp::Ordering;
use std::collections::BTreeMap;

/// Why a file is drawn that the session did not use.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum Extra {
    /// Used by the session or its helpers.
    #[default]
    No,
    /// The picked file itself.
    Sel,
    /// Named by the picked file.
    Out,
    /// Names the picked file.
    In,
}

/// One file (`fm[p]`).
#[derive(Debug, Clone, Default)]
pub struct FileSlot {
    pub id: String,
    pub lit: bool,
    pub self_used: bool,
    pub helpers: f64,
    pub rw: Option<ReadWrite>,
    /// The path as the session's call gave it, for a file known by its path and named by no part (its id is
    /// [`path_id`] of it); `None` for a part's file.
    pub path: Option<String>,
    pub extra: Extra,
    /// Index into `Files::folders`.
    pub folder: usize,
    pub h: f64,
    pub dx: f64,
    pub dy: f64,
}

/// One folder box.
#[derive(Debug, Clone, Default)]
pub struct Folder {
    pub name: String,
    /// Indices into `Files::files`, sorted by name.
    pub files: Vec<usize>,
    pub writes: bool,
    pub extra: Extra,
    pub cols: f64,
    pub w: f64,
    pub h: f64,
    pub x: f64,
    pub y: f64,
    pub row: usize,
    /// Its column among the folders of its row.
    pub ci: usize,
}

/// Where a drawn file sits (`pos[id]`).
#[derive(Debug, Clone, Copy, Default)]
pub struct FilePos {
    pub x: f64,
    pub y: f64,
    pub w: f64,
    pub h: f64,
    pub folder: usize,
    /// Its middle height (`my`).
    pub my: f64,
}

/// What the files section placed, for the tracks and labels.
#[derive(Debug, Clone, Default)]
pub struct Files {
    pub files: Vec<FileSlot>,
    pub folders: Vec<Folder>,
    /// The picked file's links to drawn files, in their order.
    pub lout: Vec<(String, Link)>,
    pub lin: Vec<(String, Link)>,
    /// Linked files folded into one count.
    pub n_fold: f64,
    pub all_w: f64,
    pub y_f: f64,
    pub files_bottom: f64,
    /// Space under each row of folders for link lines (`LANE`).
    pub lane: f64,
    pub pos: Vec<(String, FilePos)>,
}

/// `folderOf(file)`: `outside the repository`, `repository root`, or the first two folders of the path.
#[must_use]
pub fn folder_of(file: &str) -> String {
    if file.starts_with("C:") || file.starts_with('~') {
        return "outside the repository".to_string();
    }
    let head = file
        .find(['{', '*', '<', ','])
        .and_then(|cut| file.get(..cut))
        .unwrap_or(file);
    match head.rfind('/').and_then(|i| head.get(..i)) {
        None => "repository root".to_string(),
        Some(dir) => dir.split('/').take(2).collect::<Vec<_>>().join("/"),
    }
}

/// The id of a file known by its path, not by a part: `path:` and the path with forward slashes.
#[must_use]
pub fn path_id(path: &str) -> String {
    format!("path:{}", path.replace('\\', "/"))
}

/// The last name of a path and the folder it lies in, slashes either way.
fn split_path(path: &str) -> (&str, &str) {
    let p = path.trim_end_matches(['/', '\\']);
    match p.rfind(['/', '\\']) {
        Some(i) => (
            p.get(i.saturating_add(1)..).unwrap_or(p),
            p.get(..i).unwrap_or(""),
        ),
        None => (p, ""),
    }
}

/// The part a path names, by the rule "the path is the part's file, or ends with `/` and it" (worked out): only a part
/// that is one file of at least two names (`a/b.md`, no pattern), so a bare name in another project is not taken for it.
fn part_of_path<'a>(parts: &'a BTreeMap<String, Part>, path: &str) -> Option<&'a str> {
    let p = path.replace('\\', "/");
    parts
        .iter()
        .find(|(_, part)| {
            part.file.as_deref().is_some_and(|f| {
                f.contains('/')
                    && !f.contains(['{', '*', '<', ','])
                    && (p == f || p.ends_with(&format!("/{f}")))
            })
        })
        .map(|(id, _)| id.as_str())
}

/// One file a session read or wrote, by path: its key (a part id or [`path_id`]), the path (`None` for a part), its
/// reads and writes, its last use.
#[derive(Debug, Clone, PartialEq)]
pub struct PathRw {
    pub key: String,
    pub path: Option<String>,
    pub rw: ReadWrite,
    pub last: f64,
}

/// A session's reads and writes by file, from its own `read` and `wrote` lists (recorded in its transcript), first used
/// first; only uses that began by `until`. One rule for the picture and the glue.
#[must_use]
pub fn session_rw(parts: &BTreeMap<String, Part>, s: &Session, until: f64) -> Vec<PathRw> {
    let mut out: Vec<(f64, PathRw)> = Vec::new();
    let mut add = |u: &PathUse, write: bool| {
        if u.path.is_empty() || u.start > until {
            return;
        }
        let (key, path) = match part_of_path(parts, &u.path) {
            Some(id) => (id.to_owned(), None),
            None => (path_id(&u.path), Some(u.path.clone())),
        };
        let at = match out.iter().position(|(_, x)| x.key == key) {
            Some(at) => at,
            None => {
                out.push((
                    u.start,
                    PathRw {
                        key,
                        path,
                        rw: ReadWrite::default(),
                        last: u.end,
                    },
                ));
                out.len().saturating_sub(1)
            }
        };
        if let Some((first, x)) = out.get_mut(at) {
            if write {
                x.rw.write += u.n;
            } else {
                x.rw.read += u.n;
            }
            *first = js::min(*first, u.start);
            x.last = js::max(x.last, u.end);
        }
    };
    for u in &s.read {
        add(u, false);
    }
    for u in &s.wrote {
        add(u, true);
    }
    js_sort(out, |a, b| js::cmp_num(a.0, b.0))
        .into_iter()
        .map(|(_, x)| x)
        .collect()
}

/// The folder box of a file known by its path: the name of the folder it lies in, or that folder's whole path when
/// another drawn path lies in a different folder of the same name.
fn path_folder(path: &str, all: &[&str]) -> String {
    let (_, dir) = split_path(path);
    let (last, _) = split_path(dir);
    if dir.is_empty() {
        return "no folder named".to_owned();
    }
    let clash = all.iter().any(|o| {
        let (_, d) = split_path(o);
        d != dir && split_path(d).0 == last
    });
    if clash {
        dir.replace('\\', "/")
    } else {
        last.to_owned()
    }
}

/// A file's width, the gap between its columns, the folder's left and right padding, the gap between folders.
const FW: f64 = 170.0;
const FG: f64 = 8.0;
const PADL: f64 = 20.0;
const PADR: f64 = 10.0;
const PG: f64 = 14.0;

/// How many link lines fit at once (`LMAX`): the tracks in the three zones of the gap between two columns.
fn track_count() -> f64 {
    let gap = PADR + PG + PADL;
    let zones = [
        (5.0, PADR - 5.0),
        (PADR + 5.0, PADR + PG - 5.0),
        (PADR + PG + 5.0, gap - 5.0),
    ];
    let mut n = 0.0;
    for (from, to) in zones {
        let mut g = from;
        while g <= to {
            n += 1.0;
            g += 7.0;
        }
    }
    n
}

/// `Array.prototype.sort` with a comparator that may be inconsistent for equal names: a stable binary insertion sort.
fn js_sort<T>(items: Vec<T>, cmp: impl Fn(&T, &T) -> Ordering) -> Vec<T> {
    let mut sorted: Vec<T> = Vec::with_capacity(items.len());
    for pivot in items {
        let (mut left, mut right) = (0_usize, sorted.len());
        while left < right {
            let mid = left.saturating_add(right.saturating_sub(left) / 2);
            let before = sorted
                .get(mid)
                .is_some_and(|m| cmp(&pivot, m) == Ordering::Less);
            if before {
                right = mid;
            } else {
                left = mid.saturating_add(1);
            }
        }
        sorted.insert(left, pivot);
    }
    sorted
}

/// A number as JavaScript writes it into a string.
fn num_str(x: f64) -> String {
    if x.is_finite() && js::feq(x.fract(), 0.0) {
        format!("{x:.0}")
    } else {
        format!("{x}")
    }
}

/// The files being collected: `fm` and `flist` of draw.js.
struct Gather<'a> {
    ctx: Ctx<'a>,
    slots: Vec<FileSlot>,
    at: BTreeMap<String, usize>,
}

impl Gather<'_> {
    /// `fget(p, any)`: the file of a part, made when there is none; `None` for a part that is not a file.
    fn get(&mut self, id: &str, any: bool) -> Option<usize> {
        let part = self.ctx.day.parts.get(id);
        let ok = if any {
            part_has_file(part)
        } else {
            part_is_file(part)
        };
        if !ok {
            return None;
        }
        if let Some(&i) = self.at.get(id) {
            return Some(i);
        }
        let i = self.slots.len();
        self.slots.push(FileSlot {
            id: id.to_string(),
            ..FileSlot::default()
        });
        self.at.insert(id.to_string(), i);
        Some(i)
    }

    /// The file of a path no part names, made when there is none.
    fn get_path(&mut self, id: &str, path: &str) -> usize {
        if let Some(&i) = self.at.get(id) {
            return i;
        }
        let i = self.slots.len();
        self.slots.push(FileSlot {
            id: id.to_string(),
            path: Some(path.to_owned()),
            ..FileSlot::default()
        });
        self.at.insert(id.to_string(), i);
        i
    }

    fn slot(&mut self, i: Option<usize>) -> Option<&mut FileSlot> {
        i.and_then(|i| self.slots.get_mut(i))
    }
}

/// The links of the picked file to parts that have a file: one entry per part, the last link of a part winning, in the
/// order the parts first appeared (`lout` and `lin` of draw.js).
fn links_of(ctx: &Ctx<'_>, from: Option<&Vec<Link>>) -> Vec<(String, Link)> {
    let mut out: Vec<(String, Link)> = Vec::new();
    for l in from.into_iter().flatten() {
        if !part_has_file(ctx.day.parts.get(&l.0)) {
            continue;
        }
        match out.iter_mut().find(|(k, _)| *k == l.0) {
            Some(slot) => slot.1 = l.clone(),
            None => out.push((l.0.clone(), l.clone())),
        }
    }
    out
}

fn part_name<'a>(ctx: &'a Ctx<'_>, id: &str) -> &'a str {
    ctx.day.parts.get(id).map_or("", |p| p.name.as_str())
}

/// The name a file slot shows: its part's name, or the last name of its path.
fn slot_name<'a>(ctx: &'a Ctx<'_>, e: &'a FileSlot) -> &'a str {
    match &e.path {
        Some(p) => split_path(p).0,
        None => part_name(ctx, &e.id),
    }
}

fn part_file<'a>(ctx: &'a Ctx<'_>, id: &str) -> &'a str {
    ctx.day
        .parts
        .get(id)
        .and_then(|p| p.file.as_deref())
        .unwrap_or("")
}

/// Collects the files and folders and places them.
#[must_use]
pub fn lay_files(ctx: &Ctx<'_>, tree: &Tree, hs: &[HelperSlot]) -> Files {
    let Some(foc) = tree.focus.and_then(|i| tree.all.get(i)) else {
        return Files::default();
    };
    let sel = ctx.cfg.sel.as_str();
    let mut g = Gather {
        ctx: *ctx,
        slots: Vec::new(),
        at: BTreeMap::new(),
    };
    for u in &ctx.cfg.files_of {
        let i = g.get(&u.part, false);
        if let Some(e) = g.slot(i)
            && ctx.cfg.now - u.last <= 10.0
        {
            e.lit = true;
            e.self_used = true;
        }
    }
    let session_helpers = ctx.day.sessions.get(foc.session).map(|s| &s.helpers);
    for q in hs {
        let parts = session_helpers
            .and_then(|h| h.get(q.helper))
            .map(|h| h.parts.as_slice())
            .unwrap_or_default();
        for p in parts {
            let i = g.get(p, false);
            if let Some(e) = g.slot(i)
                && q.run
            {
                e.lit = true;
                e.helpers += 1.0;
            }
        }
    }
    if let Some(rw) = ctx.files.rw.get(&foc.id) {
        for (p, v) in rw {
            let i = g.get(p, true);
            if let Some(e) = g.slot(i) {
                e.rw = Some(*v);
            }
        }
    }
    // every file the session (and the files joined into it) read or wrote by a call, whatever project it lies in
    let own = ctx.day.sessions.get(foc.session);
    let joined = own.and_then(|s| s.joined.as_deref());
    for s in ctx.day.sessions.iter().filter(|s| {
        own.is_some_and(|o| std::ptr::eq(*s, o))
            || (joined.is_some() && s.joined.as_deref() == joined)
    }) {
        for u in session_rw(&ctx.day.parts, s, ctx.cfg.now) {
            let i = match &u.path {
                Some(p) => Some(g.get_path(&u.key, p)),
                None => g.get(&u.key, true),
            };
            let lit = ctx.cfg.now - u.last <= 10.0;
            if let Some(e) = g.slot(i) {
                let mut rw = e.rw.unwrap_or_default();
                rw.read = js::max(rw.read, u.rw.read);
                rw.write = js::max(rw.write, u.rw.write);
                e.rw = Some(rw);
                e.self_used = true;
                if lit {
                    e.lit = true;
                }
            }
        }
    }
    let mut lout: Vec<(String, Link)> = Vec::new();
    let mut lin: Vec<(String, Link)> = Vec::new();
    let mut n_fold = 0.0;
    if !sel.is_empty() {
        lout = links_of(ctx, ctx.files.links.out.get(sel));
        lin = links_of(ctx, ctx.files.links.inn.get(sel));
        let mut wanted: Vec<&str> = vec![sel];
        for (k, _) in lout.iter().chain(lin.iter()) {
            if !wanted.contains(&k.as_str()) {
                wanted.push(k.as_str());
            }
        }
        for p in wanted {
            if g.at.contains_key(p) {
                continue;
            }
            if p != sel && !ctx.cfg.unfold {
                n_fold += 1.0;
                continue;
            }
            let i = g.get(p, true);
            let extra = if p == sel {
                Extra::Sel
            } else if lout.iter().any(|(k, _)| k == p) {
                Extra::Out
            } else {
                Extra::In
            };
            if let Some(e) = g.slot(i) {
                e.extra = extra;
            }
        }
    }
    let mut slots = g.slots;
    let sn = if sel.is_empty() {
        ""
    } else {
        part_name(ctx, sel)
    };
    let paths: Vec<&str> = slots.iter().filter_map(|e| e.path.as_deref()).collect();
    let first: Vec<String> = slots
        .iter()
        .map(|e| match e.extra {
            Extra::No => match &e.path {
                Some(p) => path_folder(p, &paths),
                None => folder_of(part_file(ctx, &e.id)),
            },
            Extra::Sel => format!("picked, not used by {}", foc.shown()),
            Extra::Out => format!("{sn} names these too (not used by {})", foc.shown()),
            Extra::In => format!("these name {sn} (not used by {})", foc.shown()),
        })
        .collect();
    let mut count: BTreeMap<&str, usize> = BTreeMap::new();
    for n in &first {
        let c = count.entry(n.as_str()).or_insert(0);
        *c = c.saturating_add(1);
    }
    let names: Vec<String> = slots
        .iter()
        .zip(&first)
        .map(|(e, n)| {
            let few = count.get(n.as_str()).is_some_and(|&c| c < 3);
            let slash = n.find('/').is_some_and(|i| i > 0);
            if e.extra == Extra::No && e.path.is_none() && slash && few {
                n.split('/').next().unwrap_or("").to_string()
            } else {
                n.clone()
            }
        })
        .collect();
    let mut folders: Vec<Folder> = Vec::new();
    for (i, (e, n)) in slots.iter().zip(&names).enumerate() {
        let at = match folders.iter().position(|f| f.name == *n) {
            Some(at) => at,
            None => {
                folders.push(Folder {
                    name: n.clone(),
                    extra: e.extra,
                    ..Folder::default()
                });
                folders.len().saturating_sub(1)
            }
        };
        if let Some(f) = folders.get_mut(at) {
            f.files.push(i);
            if e.rw.is_some_and(|r| js::truthy(r.write)) {
                f.writes = true;
            }
        }
    }
    let rank = |f: &Folder| -> f64 {
        if f.extra != Extra::No {
            2.0
        } else if f.name.starts_with("outside") {
            1.0
        } else {
            0.0
        }
    };
    let mut folders = js_sort(folders, |a, b| {
        js::cmp_num(rank(a), rank(b)).then_with(|| js::cmp_str_lt(&a.name, &b.name))
    });
    let max_w = ctx.cfg.max_w.filter(|w| js::truthy(*w)).unwrap_or(1e9);
    let f_max = js::max(max_w, 240.0);
    let y_f = tree.tree_bottom + 104.0;
    let lmax = track_count();
    let has_links = !lout.is_empty() || !lin.is_empty();
    let sel_used = !sel.is_empty() && slots.iter().any(|e| e.id == sel);
    let lane = if sel_used && has_links {
        8.0 + 7.0 * lmax
    } else {
        0.0
    };
    let (mut prx, mut pry, mut prh) = (0.0, y_f, 0.0);
    let (mut frow, mut fci, mut all_w) = (0_usize, 0_usize, 0.0);
    for (fi, f) in folders.iter_mut().enumerate() {
        let by_name = |a: &usize, b: &usize| {
            let name = |i: &usize| slots.get(*i).map_or("", |e| slot_name(ctx, e));
            js::cmp_str_lt(name(a), name(b))
        };
        f.files = js_sort(std::mem::take(&mut f.files), by_name);
        f.cols = if f.extra == Extra::No {
            1.0
        } else {
            js::max(
                1.0,
                js::min(
                    (js::num(f.files.len()) / 6.0).ceil(),
                    ((f_max - PADL - PADR) / (FW + FG)).floor(),
                ),
            )
        };
        f.w = PADL + f.cols * (FW + FG) - FG + PADR;
        let ncols = js::index(f.cols).unwrap_or(1);
        let mut cy: Vec<f64> = vec![34.0; ncols];
        for &i in &f.files {
            let mut c = 0_usize;
            for k in 1..ncols {
                if cy.get(k).copied().unwrap_or(0.0) < cy.get(c).copied().unwrap_or(0.0) {
                    c = k;
                }
            }
            if let Some(e) = slots.get_mut(i) {
                e.h = if e.rw.is_some() { 62.0 } else { 46.0 };
                e.dx = PADL + js::num(c) * (FW + FG);
                e.dy = cy.get(c).copied().unwrap_or(0.0);
                e.folder = fi;
                if let Some(slot) = cy.get_mut(c) {
                    *slot += e.h + FG;
                }
            }
        }
        f.h = js::max_of(&cy) + 4.0;
        if prx > 0.0 && prx + f.w > f_max {
            prx = 0.0;
            pry += prh + 16.0 + lane;
            prh = 0.0;
            frow = frow.saturating_add(1);
            fci = 0;
        }
        f.x = prx;
        f.y = pry;
        f.row = frow;
        f.ci = fci;
        fci = fci.saturating_add(1);
        prx += f.w + PG;
        prh = js::max(prh, f.h);
        all_w = js::max(all_w, prx - PG);
    }
    Files {
        files: slots,
        folders,
        lout,
        lin,
        n_fold,
        all_w,
        y_f,
        files_bottom: pry + prh + lane,
        lane,
        pos: Vec::new(),
    }
}

/// A stroked, unfilled curve written to the `lines` buffer.
fn push_curve(out: &mut Out, d: &[Seg], stroke: &str, width: f64) {
    let before = out.list.layer;
    out.list.set_layer(Layer::Lines);
    out.list.open(
        Tag::Path,
        &[
            (Attr::D, Val::Path(d)),
            (Attr::Fill, Val::Str("none")),
            (Attr::Stroke, Val::Str(stroke)),
            (Attr::StrokeWidth, Val::Num(width)),
        ],
    );
    out.list.end();
    out.list.set_layer(before);
}

/// One `<text>` in the open node.
fn put_text(out: &mut Out, at: (f64, f64), t: &str, style: (f64, f64, &str)) {
    text(
        &mut out.list,
        &TextSpec {
            x: at.0,
            y: at.1,
            text: t,
            size: style.0,
            weight: style.1,
            fill: style.2,
            anchor: None,
            halo: false,
        },
    );
}

/// The pen drawn on a folder or file that was written to.
fn pen(out: &mut Out, x: f64, y: f64) {
    let d = [
        Seg::M(x, y),
        Seg::RelL(2.2, -6.6),
        Seg::RelL(8.6, -8.6),
        Seg::RelL(4.4, 4.4),
        Seg::RelL(-8.6, 8.6),
        Seg::RelZ,
    ];
    out.list.open(
        Tag::Path,
        &[
            (Attr::D, Val::Path(&d)),
            (Attr::Fill, Val::Str("none")),
            (Attr::Stroke, Val::Str(colors::INK)),
            (Attr::StrokeWidth, Val::Num(1.4)),
            (Attr::StrokeLinejoin, Val::Str("round")),
        ],
    );
    out.list.end();
}

/// How a linked file says it is linked.
fn rel_of(files: &Files, id: &str, sn: &str) -> String {
    let named = files.lout.iter().any(|(k, _)| k == id);
    let names = files.lin.iter().any(|(k, _)| k == id);
    if named && names {
        format!("names {sn} · named by it")
    } else if named {
        format!("named by {sn}")
    } else {
        format!("names {sn}")
    }
}

/// The tooltip of a file known by its path: the path, how it is known, its reads and writes in the session's run.
fn path_tip(path: &str, rw: Option<ReadWrite>) -> String {
    let rw = rw.unwrap_or_default();
    format!(
        "{path} · recorded: the session's tool calls read it {} times and wrote it {} times in its run · double-click shows it at the side",
        num_str(rw.read),
        num_str(rw.write)
    )
}

/// The tooltip of a file: its path, its reads and writes, its links.
fn file_tip(e: &FileSlot, path: &str, lo: Option<&Link>, li: Option<&Link>) -> String {
    let mut tip = path.to_string();
    if let Some(rw) = e.rw {
        tip.push_str(&format!(
            " · read {} times, written {} times today",
            num_str(rw.read),
            num_str(rw.write)
        ));
    }
    if let Some(l) = lo {
        tip.push_str(&format!(" · named in {} line {}", l.2, num_str(l.3)));
    }
    if let Some(l) = li {
        tip.push_str(&format!(
            " · it names this in {} line {}",
            l.2,
            num_str(l.3)
        ));
    }
    tip.push_str(" · double-click opens it at the side");
    tip
}

/// The folder curves from the session, the `fold:` and `p:` nodes, `anchors.file`.
pub fn draw_files(ctx: &Ctx<'_>, tree: &Tree, wall: &Wall, files: &mut Files, out: &mut Out) {
    let Some(foc) = tree.focus.and_then(|i| tree.all.get(i)) else {
        return;
    };
    let sel = ctx.cfg.sel.as_str();
    let sel_used = !sel.is_empty() && files.files.iter().any(|e| e.id == sel);
    let sn = if sel.is_empty() {
        ""
    } else {
        part_name(ctx, sel)
    };
    let m = ctx.measure;
    let mut pos: Vec<(String, FilePos)> = Vec::new();
    for (fi, f) in files.folders.iter().enumerate() {
        let x0 = f.x - files.all_w / 2.0;
        let gx = js::r1(x0 + 9.0);
        let my = (wall.y_a + f.y) / 2.0;
        let extra = f.extra != Extra::No;
        if f.row == 0 && !extra {
            let d = [
                Seg::M(0.0, wall.y_a),
                Seg::C(0.0, my + 26.0, gx, my - 26.0, gx, f.y),
            ];
            push_curve(out, &d, "#c3c9d2", 1.4);
        }
        let wlw = if f.writes { 22.0 } else { 0.0 };
        let tip = if f.writes {
            format!("{} or its helpers wrote to files here today", foc.shown())
        } else {
            String::new()
        };
        out.begin_put(&Put {
            key: &format!("fold:{}", f.name),
            kind: "fold",
            x: x0,
            y: f.y,
            w: f.w,
            h: f.h,
            act: "",
            back: true,
            tip: &tip,
        });
        let mut attrs = vec![
            (Attr::X, Val::Num(0.0)),
            (Attr::Y, Val::Num(0.0)),
            (Attr::Width, Val::Num(f.w)),
            (Attr::Height, Val::Num(f.h)),
            (Attr::Rx, Val::Num(10.0)),
            (Attr::Fill, Val::Str(colors::SOFTER)),
            (
                Attr::Stroke,
                Val::Str(if extra { "#c3c9d2" } else { "#e1e4e9" }),
            ),
        ];
        if extra {
            attrs.push((Attr::StrokeDasharray, Val::Str("5 4")));
        }
        out.list.open(Tag::Rect, &attrs);
        out.list.end();
        let label = format!("{}{}", f.name, if f.name.contains(' ') { "" } else { "/" });
        let shown = fit(m, &label, 13.5, 600.0, f.w - PADL - 6.0 - wlw);
        put_text(out, (PADL, 21.0), &shown, (13.5, 600.0, colors::GREY));
        if f.writes {
            pen(out, f.w - 24.0, 24.0);
        }
        out.list.end();
        for &i in &f.files {
            let Some(e) = files.files.get(i) else {
                continue;
            };
            let part = ctx.day.parts.get(&e.id);
            let pname = slot_name(ctx, e);
            let pfile = match &e.path {
                Some(p) => p.as_str(),
                None => part.and_then(|p| p.file.as_deref()).unwrap_or(""),
            };
            let group = part.map_or("", |p| p.group.as_str());
            let bx = x0 + e.dx;
            let by = f.y + e.dy;
            let tail = match &e.path {
                Some(p) => split_path(p).1,
                None => pfile.strip_prefix(&format!("{}/", f.name)).unwrap_or(pfile),
            };
            let is_sel = e.id == sel;
            let lo = files.lout.iter().find(|(k, _)| *k == e.id).map(|(_, l)| l);
            let li = files.lin.iter().find(|(k, _)| *k == e.id).map(|(_, l)| l);
            let linked = lo.is_some() || li.is_some();
            let dim = sel_used && !is_sel && !linked;
            let bold = e.lit || is_sel;
            let stroke = if is_sel {
                colors::INK
            } else if linked || (e.lit && !js::truthy(e.helpers)) {
                "#3d4a5c"
            } else if js::truthy(e.helpers) {
                colors::WORK
            } else {
                "#d3d8df"
            };
            let sw = if is_sel {
                3.0
            } else if linked || e.lit {
                2.0
            } else {
                1.2
            };
            out.begin_put(&Put {
                key: &format!("p:{}", e.id),
                kind: "file",
                x: bx,
                y: by,
                w: FW,
                h: e.h,
                act: &format!("f:{}", e.id),
                back: false,
                tip: &match &e.path {
                    Some(p) => path_tip(p, e.rw),
                    None => file_tip(e, pfile, lo, li),
                },
            });
            if dim {
                out.list.open(Tag::G, &[(Attr::Opacity, Val::Num(0.38))]);
            }
            let mut rect = vec![
                (Attr::Class, Val::Str("hit")),
                (Attr::X, Val::Num(0.0)),
                (Attr::Y, Val::Num(0.0)),
                (Attr::Width, Val::Num(FW)),
                (Attr::Height, Val::Num(e.h)),
                (Attr::Rx, Val::Num(7.0)),
                (
                    Attr::Fill,
                    Val::Str(if is_sel { "#eef2f8" } else { "#fff" }),
                ),
                (Attr::Stroke, Val::Str(stroke)),
                (Attr::StrokeWidth, Val::Num(sw)),
            ];
            if e.extra != Extra::No {
                rect.push((Attr::StrokeDasharray, Val::Str("5 3")));
            }
            out.list.open(Tag::Rect, &rect);
            out.list.end();
            let icon_col = if bold { colors::GREY } else { colors::FAINT };
            icon(&mut out.list, group, 10.0, 8.0, icon_col);
            let weight = if bold { 600.0 } else { 400.0 };
            let name = fit(m, pname, 14.0, weight, FW - 38.0 - e.helpers * 11.0);
            let fill = if bold || linked {
                colors::INK
            } else {
                colors::GREY
            };
            put_text(out, (31.0, 20.0), &name, (14.0, weight, fill));
            if linked && sel_used {
                let rel = fit(m, &rel_of(files, &e.id, sn), 12.5, 400.0, FW - 18.0);
                put_text(out, (10.0, 38.0), &rel, (12.5, 400.0, colors::INK));
            } else {
                let t = fit(m, tail, 12.5, 400.0, FW - 18.0);
                let fill = if e.lit { colors::GREY } else { colors::FAINT };
                put_text(out, (10.0, 38.0), &t, (12.5, 400.0, fill));
            }
            let mut d = 0.0;
            while d < e.helpers {
                out.list.open(
                    Tag::Circle,
                    &[
                        (Attr::Cx, Val::Num(FW - 11.0 - d * 11.0)),
                        (Attr::Cy, Val::Num(15.0)),
                        (Attr::R, Val::Num(4.2)),
                        (Attr::Fill, Val::Str(colors::WORK)),
                    ],
                );
                out.list.end();
                d += 1.0;
            }
            if let Some(rw) = e.rw {
                let mut rx = 10.0;
                let reads = js::truthy(rw.read);
                let writes = js::truthy(rw.write);
                if reads {
                    put_text(out, (rx, 54.0), "reads", (12.5, 400.0, colors::GREY));
                    rx += tw(m, "reads", 12.5, 400.0);
                }
                if reads && writes {
                    put_text(out, (rx + 4.0, 54.0), "·", (12.5, 400.0, colors::FAINT));
                    rx += 12.0;
                }
                if writes {
                    put_text(out, (rx, 54.0), "writes", (12.5, 700.0, colors::INK));
                    pen(out, FW - 24.0, 56.0);
                }
            }
            if dim {
                out.list.end();
            }
            out.list.end();
            pos.push((
                e.id.clone(),
                FilePos {
                    x: js::r1(bx),
                    y: by,
                    w: FW,
                    h: e.h,
                    folder: fi,
                    my: by + e.h / 2.0,
                },
            ));
            out.anchors.file.push((
                e.id.clone(),
                FileAnchor {
                    x: js::r1(bx),
                    y: by + e.h / 2.0,
                    gx,
                    top: f.y,
                    x0: js::r1(bx),
                    y0: by,
                    w: FW,
                    h: e.h,
                },
            ));
        }
    }
    files.pos = pos;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn folders_are_the_first_two_names_of_the_path() {
        assert_eq!(folder_of("C:/x/y.md"), "outside the repository");
        assert_eq!(folder_of("~/notes.md"), "outside the repository");
        assert_eq!(folder_of("README.md"), "repository root");
        assert_eq!(folder_of("a/b/c/d.rs"), "a/b");
        assert_eq!(folder_of("a/b*/c.rs"), "a");
        assert_eq!(folder_of("a/b.rs"), "a");
    }

    #[test]
    fn four_tracks_fit_between_two_columns() {
        assert!(js::feq(track_count(), 4.0));
    }

    #[test]
    fn the_sort_keeps_equal_names_in_order() {
        let v = vec![("a", 1), ("a", 2), ("b", 3), ("a", 4)];
        let s = js_sort(v, |x, y| js::cmp_str_lt(x.0, y.0));
        assert_eq!(s, vec![("a", 1), ("a", 2), ("a", 4), ("b", 3)]);
    }

    #[test]
    fn numbers_print_as_javascript_does() {
        assert_eq!(num_str(12.0), "12");
        assert_eq!(num_str(1.5), "1.5");
    }
}
