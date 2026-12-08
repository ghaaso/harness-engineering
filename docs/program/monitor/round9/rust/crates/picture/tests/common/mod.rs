//! Shared by the oracle tests of the layout units. Runs the Rust layout on the layouts of the oracle's input files, puts
//! its result in the normal form of `oracle/common.mjs` (nodes with their elements, lines, over, places, header), and
//! compares the part a unit owns with what draw.js returned. Numbers agree to 1e-6 (relative above 1); strings exactly;
//! a number written as a string on one side is read as a number.
//!
//! What the approved design redraws (fp-B7, PLAN.md step 7.9; tests/RETIRED.md lists each retired class with its SRS line):
//! - The session tree (cards, pills, times, waits, bands, `you`, the lines layer, the session anchors and boxes, the
//!   extent, `header.rails`, `header.tags`) is judged by property checks written from the SRS lines ([`TreeLine`]),
//!   their expected values taken from the input facts, never from the Rust output. No JavaScript draws the new rules.
//! - The first page's hooks are one block, judged by the SRS lines he approved for it ([`BlockLine`]).
//! - Everything else keeps parity with draw.js on the round8 cases (`input.json`, `<group>.json`) and, for `whole` and
//!   `group`, on fp-B3's cases (`fp-input.json`, `fp-<group>.json`), up to one move per layout ([`Shift`]): a part
//!   below the tree moves as a whole when the tree above it changes height.
//!
//! Run the unit's oracle first: `node crates/picture/oracle/<group>.mjs` (and `node crates/picture/oracle/fp.mjs`).

use picture::layout::draw::{Decoded, Element, Layer, mark_class};
use picture::layout::hits::{Bounds, BoxKind};
use picture::layout::input::{Config, Day, FileFacts, Level, Memory, SessionState, State};
use picture::layout::text::ApproxMeasure;
use picture::layout::{Ctx, Picture, layout_picture};
use picture::logic::views::View;
use serde::de::{DeserializeOwned, Error as _};
use serde::{Deserialize, Deserializer};
use serde_json::{Map, Value, json};
use std::path::Path;
use truth::{Basis, Known, Starter, Statement, Status};

/// `expected/input.json`.
#[derive(Deserialize)]
pub struct Inputs {
    pub day: Day,
    #[serde(deserialize_with = "file_facts")]
    pub files: FileFacts,
    pub layouts: Vec<LayoutIn>,
}

/// One layout's configuration and state.
#[derive(Deserialize)]
pub struct LayoutIn {
    pub cfg: Config,
    pub state: State,
}

/// `expected/fp-input.json`: `input.json`'s shape, with the first-page oracle's facts beside it.
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FirstPageInputs {
    #[serde(deserialize_with = "first_page_day")]
    pub day: Day,
    #[serde(deserialize_with = "file_facts")]
    pub files: FileFacts,
    pub layouts: Vec<LayoutIn>,
    /// Each session's starter and status as the oracle knows them (crates/truth's `Known`).
    pub facts: Vec<Fact>,
}

/// One session's facts in the first-page oracle.
#[derive(Deserialize)]
pub struct Fact {
    pub id: String,
    pub starter: Known<Starter>,
    pub status: Known<Status>,
}

/// `files` of an input file. `fp.mjs` writes `rw: []` for its `cfg.rw`, which returns nothing for every session: no
/// session has reads or writes, which `FileFacts` holds as an empty map.
fn file_facts<'de, D: Deserializer<'de>>(d: D) -> Result<FileFacts, D::Error> {
    let mut v = Value::deserialize(d)?;
    if let Some(rw) = v
        .get_mut("rw")
        .filter(|rw| rw.as_array().is_some_and(Vec::is_empty))
    {
        *rw = Value::Object(Map::new());
    }
    FileFacts::deserialize(v).map_err(D::Error::custom)
}

/// `day` of `fp-input.json`. `fp.mjs` writes `dayNames` as `[day index, name]` pairs for the days it has (the first
/// page's data starts on day 12 of the week clock); `Day` holds the names by day index. A day the file names no name
/// for is left empty, so a layout that reads one differs from draw.js and shows it.
fn first_page_day<'de, D: Deserializer<'de>>(d: D) -> Result<Day, D::Error> {
    let mut v = Value::deserialize(d)?;
    if let Some(names) = v.get_mut("dayNames") {
        let pairs: Option<Vec<(usize, String)>> = names.as_array().map(|ns| {
            ns.iter()
                .filter_map(|p| {
                    let i = p.get(0)?.as_u64().and_then(|i| usize::try_from(i).ok())?;
                    Some((i, p.get(1)?.as_str()?.to_string()))
                })
                .collect()
        });
        if let Some(pairs) = pairs.filter(|p| !p.is_empty()) {
            let len = pairs
                .iter()
                .map(|(i, _)| i.saturating_add(1))
                .max()
                .unwrap_or(0);
            let mut by_day = vec![String::new(); len];
            for (i, name) in pairs {
                if let Some(slot) = by_day.get_mut(i) {
                    *slot = name;
                }
            }
            *names = json!(by_day);
        }
    }
    Day::deserialize(v).map_err(D::Error::custom)
}

/// Reads `oracle/expected/<name>`.
pub fn read_json<T: DeserializeOwned>(name: &str) -> Result<T, String> {
    let file = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("oracle")
        .join("expected")
        .join(name);
    let text = std::fs::read_to_string(&file).map_err(|e| {
        format!(
            "{}: {e} (run node crates/picture/oracle/<group>.mjs first)",
            file.display()
        )
    })?;
    serde_json::from_str(&text).map_err(|e| format!("{}: {e}", file.display()))
}

/// Which state of `fp-input.json` a first-page check runs on, like with like (coordinator 7205b3b3, 01:00).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FpState {
    /// The state draw.js ran on: today's state as `fp.mjs` wrote it (31 sessions on Hooks), each entry given its
    /// starter and status from the facts, no entry added. For the checks whose expected values are draw.js's output:
    /// the parity cases, `FewerLines` (its bound is draw.js's line count) and the block lines that read draw.js's case.
    Drawn,
    /// The full facts: [`FpState::Drawn`], and each session the layout draws that has facts and no entry gets one.
    /// For the checks whose expected values come from the facts alone (`FiveWords`, `NameWhole`, the starter lines).
    Facts,
}

/// `fp-input.json` in the state `form` names. Every entry of today's state takes its starter and status from the
/// oracle's facts. With [`FpState::Facts`] the layout's drawn sessions are added too: the layout draws the day's sessions
/// started by its minute and not ended before its day began (draw.js's list); today's state holds only some of them (a
/// finished one has no entry), so a drawn session with facts and no entry gets one made from its facts and the day's
/// tag, nothing else. A drawn session with no facts gets no entry: its starter and status stay not known.
pub fn first_page_inputs(form: FpState) -> Result<FirstPageInputs, String> {
    let mut fp: FirstPageInputs = read_json("fp-input.json")?;
    for l in &mut fp.layouts {
        for x in &mut l.state.sessions {
            let f = fp
                .facts
                .iter()
                .find(|f| f.id == x.id)
                .ok_or_else(|| format!("fp-input.json: session {} has no facts", x.id))?;
            x.starter = f.starter.clone();
            x.status = f.status.clone();
        }
        if form == FpState::Drawn {
            continue;
        }
        let now = l.cfg.now;
        let day0 = (now / 1440.0).floor() * 1440.0;
        for s in fp
            .day
            .sessions
            .iter()
            .filter(|s| s.times.on_show(now, day0))
        {
            if l.state.sessions.iter().any(|x| x.id == s.id) {
                continue;
            }
            let Some(f) = fp.facts.iter().find(|f| f.id == s.id) else {
                continue;
            };
            l.state.sessions.push(SessionState {
                id: s.id.clone(),
                tag: s.tag.clone(),
                starter: f.starter.clone(),
                status: f.status.clone(),
                ..SessionState::default()
            });
        }
    }
    Ok(fp)
}

/// The Rust layout of one layout.
fn lay(day: &Day, files: &FileFacts, l: &LayoutIn) -> Result<Picture, String> {
    let ctx = Ctx {
        day,
        state: &l.state,
        cfg: &l.cfg,
        files,
        measure: &ApproxMeasure,
    };
    let mut mem = Memory::default();
    layout_picture(&ctx, &mut mem).map_err(|e| e.to_string())
}

fn bounds(b: &Bounds) -> Value {
    json!({ "x0": b.x0, "y0": b.y0, "x1": b.x1, "y1": b.y1 })
}

fn decoded(d: &Decoded) -> Value {
    match d {
        Decoded::Num(n) => json!(n),
        Decoded::Str(s) => json!(s),
        Decoded::Path(segs) => Value::Array(
            segs.iter()
                .map(|(c, args)| {
                    let mut v = vec![json!(c.to_string())];
                    v.extend(args.iter().map(|a| json!(a)));
                    Value::Array(v)
                })
                .collect(),
        ),
    }
}

fn element(e: &Element) -> Value {
    let mut o = Map::new();
    o.insert("t".into(), json!(e.tag));
    o.insert(
        "a".into(),
        Value::Object(
            e.attrs
                .iter()
                .map(|(k, v)| (k.clone(), decoded(v)))
                .collect(),
        ),
    );
    if let Some(s) = e.text.as_deref().filter(|s| !s.is_empty()) {
        o.insert("s".into(), json!(s));
    }
    if !e.children.is_empty() {
        o.insert(
            "c".into(),
            Value::Array(e.children.iter().map(element).collect()),
        );
    }
    Value::Object(o)
}

fn node(e: &Element) -> Result<Value, String> {
    if e.tag != "node" {
        return Err(format!("the nodes buffer holds a {} outside a node", e.tag));
    }
    let mut o: Map<String, Value> = e
        .attrs
        .iter()
        .map(|(k, v)| (k.clone(), decoded(v)))
        .collect();
    let back = o
        .get("back")
        .is_some_and(|b| b.as_f64().is_some_and(|n| n != 0.0) || b.as_bool() == Some(true));
    o.insert("back".into(), json!(back));
    o.insert(
        "el".into(),
        Value::Array(e.children.iter().map(element).collect()),
    );
    Ok(Value::Object(o))
}

/// The Rust result in the normal form of `oracle/common.mjs`.
pub fn picture_json(p: &Picture) -> Result<Value, String> {
    if p.missing {
        return Ok(json!({ "missing": true }));
    }
    let list = |l: Layer| p.list.decode(l).map_err(|e| e.to_string());
    let nodes = list(Layer::Nodes)?
        .iter()
        .map(node)
        .collect::<Result<Vec<_>, _>>()?;
    let lines: Vec<Value> = list(Layer::Lines)?.iter().map(element).collect();
    let over: Vec<Value> = list(Layer::Over)?.iter().map(element).collect();
    let a = &p.anchors;
    let sess: Vec<Value> = a
        .sess
        .iter()
        .map(|(id, s)| {
            let mut o = json!({ "x": s.x, "y": s.y, "ya": s.ya, "tag": s.tag });
            if let (Some(pre), Some(m)) = (s.pre, o.as_object_mut()) {
                m.insert("pre".into(), json!(pre));
            }
            json!([id, o])
        })
        .collect();
    let hook: Vec<Value> = a
        .hook
        .iter()
        .map(|(id, h)| json!([id, { "x": h.x, "y": h.y, "x0": h.x0, "w": h.w, "h": h.h }]))
        .collect();
    let file: Vec<Value> = a
        .file
        .iter()
        .map(|(id, f)| json!([id, { "x": f.x, "y": f.y, "gx": f.gx, "top": f.top, "x0": f.x0, "y0": f.y0, "w": f.w, "h": f.h }]))
        .collect();
    let boxes: Vec<Value> = p
        .boxes
        .iter()
        .map(|b| match b.kind {
            BoxKind::Session => json!({ "k": "s", "id": b.id, "tag": b.tag, "x0": b.at.x0, "y0": b.at.y0, "x1": b.at.x1, "y1": b.at.y1 }),
            BoxKind::Hook => json!({ "k": "h", "id": b.id, "tags": b.tags, "x0": b.at.x0, "y0": b.at.y0, "x1": b.at.x1, "y1": b.at.y1 }),
        })
        .collect();
    let h = &p.header;
    let sel = h.sel.as_ref().map(|s| {
        json!({ "id": s.id, "out": s.out, "inn": s.inn, "lines": s.lines, "marked": s.marked, "folded": s.folded, "most": s.most })
    });
    Ok(json!({
        "missing": false, "nodes": nodes, "lines": lines, "over": over, "bb": bounds(&p.bb),
        "anchors": { "sess": sess, "hook": hook, "file": file }, "boxes": boxes,
        "keep": p.keep.iter().map(bounds).collect::<Vec<_>>(),
        "header": { "clock": h.clock, "day": h.day, "working": h.working, "helpers": h.helpers, "waitingTags": h.waiting_tags,
            "failHooks": h.fail_hooks, "failTags": h.fail_tags, "group": h.group, "rel": h.rel,
            "fails": h.fails.iter().map(|(t, p)| json!([t, p])).collect::<Vec<_>>(), "focus": h.focus,
            "focusState": h.focus_state, "rails": h.rails, "sel": sel, "tags": h.tags }
    }))
}

fn num(v: &Value) -> Option<f64> {
    v.as_f64()
        .or_else(|| v.as_str().and_then(|s| s.parse::<f64>().ok()))
}

/// Records where `got` differs from `want`.
pub fn same(want: &Value, got: &Value, at: &str, bad: &mut Vec<String>) {
    match (want, got) {
        (Value::Array(w), Value::Array(g)) => {
            if w.len() != g.len() {
                bad.push(format!(
                    "{at}: {} entries in draw.js, {} in Rust",
                    w.len(),
                    g.len()
                ));
            }
            for (i, (a, b)) in w.iter().zip(g).enumerate() {
                same(a, b, &format!("{at}[{i}]"), bad);
            }
        }
        (Value::Object(w), Value::Object(g)) => {
            for (k, a) in w {
                match g.get(k) {
                    Some(b) => same(a, b, &format!("{at}.{k}"), bad),
                    None => bad.push(format!("{at}.{k}: missing in Rust")),
                }
            }
            for k in g.keys().filter(|k| !w.contains_key(*k)) {
                bad.push(format!("{at}.{k}: not in draw.js"));
            }
        }
        _ => match (num(want), num(got), want.is_string() && got.is_string()) {
            (Some(a), Some(b), false) => {
                if (a - b).abs() > 1e-6 * a.abs().max(b.abs()).max(1.0) {
                    bad.push(format!("{at}: {a} in draw.js, {b} in Rust"));
                }
            }
            _ => {
                if want != got {
                    bad.push(format!("{at}: {want} in draw.js, {got} in Rust"));
                }
            }
        },
    }
}

/// A dotted path; `boxes|k=h` keeps the entries whose `k` is `h`.
fn at_path(v: &Value, path: &str) -> Value {
    let (route, filt) = path
        .split_once('|')
        .map_or((path, None), |(r, f)| (r, Some(f)));
    let mut cur = Some(v);
    for k in route.split('.') {
        cur = cur.and_then(|c| c.get(k));
    }
    let found = cur.cloned().unwrap_or(Value::Null);
    match (filt.and_then(|f| f.split_once('=')), found) {
        (Some((fk, fv)), Value::Array(items)) => Value::Array(
            items
                .into_iter()
                .filter(|e| {
                    e.get(fk)
                        .map(|x| x.as_str().map_or_else(|| x.to_string(), str::to_string))
                        .as_deref()
                        == Some(fv)
                })
                .collect(),
        ),
        (_, other) => other,
    }
}

fn matches_prefix(key: &str, prefixes: &[Value]) -> bool {
    prefixes
        .iter()
        .filter_map(Value::as_str)
        .any(|p| p == "*" || key == p || (p.ends_with(':') && key.starts_with(p)))
}

/// The key of a node in the normal form.
fn key_of(n: &Value) -> &str {
    n.get("k").and_then(Value::as_str).unwrap_or_default()
}

/// Whether a node of the normal form is today's hooks wall or one of its hooks (`wall`, `h:<part>`).
fn is_wall_or_hook(n: &Value) -> bool {
    let k = key_of(n);
    k == "wall" || k.starts_with("h:")
}

/// The hooks part of a first-page picture, which the block's SRS lines judge instead of draw.js ([`BlockLine`]): today's
/// wall and hooks, the block (the node at the one hook box), the hook anchors, the hook boxes and `keep` (the wall's
/// heading and captions, the block's frame: nothing else is kept).
struct HooksPart {
    /// Where the block's node sits, `(x, y)` of the hook box, in the Rust result.
    block_at: Vec<(f64, f64)>,
}

impl HooksPart {
    fn of(got: &Value) -> Self {
        let block_at = got
            .get("boxes")
            .and_then(Value::as_array)
            .map(|bs| {
                bs.iter()
                    .filter(|b| b.get("k").and_then(Value::as_str) == Some("h"))
                    .filter_map(|b| Some((num(b.get("x0")?)?, num(b.get("y0")?)?)))
                    .collect()
            })
            .unwrap_or_default();
        Self { block_at }
    }

    fn holds(&self, n: &Value) -> bool {
        let at = (
            n.get("x").and_then(num).unwrap_or(f64::NAN),
            n.get("y").and_then(num).unwrap_or(f64::NAN),
        );
        is_wall_or_hook(n)
            || self
                .block_at
                .iter()
                .any(|b| (b.0 - at.0).abs() <= 0.051 && (b.1 - at.1).abs() <= 0.051)
    }
}

/// Whether a node of the normal form belongs to the session tree, which the approved design redraws (R-001 a normal tree
/// in layers with box cards and full names, R-009 no rails and wrapped rows, R-092 the five words): `s:` cards and
/// pills, `op:` the opened session's operations, `tm:` its times, `aw:` the waits, `band:` and `bandt:` History's
/// bands, and `you`. Retired from parity (tests/RETIRED.md) and judged by [`TreeLine`].
fn is_tree(n: &Value) -> bool {
    let k = key_of(n);
    k == "you"
        || ["s:", "op:", "tm:", "aw:", "band:", "bandt:"]
            .iter()
            .any(|p| k.starts_with(p))
        || is_relation(n)
}

/// Whether a node is the sentence on how sessions opened together relate (`lab:rel`, and `header.rel` beside it). It
/// says who started whom, which draw.js read from the retired `parent` field (R-031 as changed, fp1-0011) and the page
/// now reads only from each starter with how it is known (R-090, BUILD-AUDIT.md B1): retired from parity with draw.js,
/// judged by [`TreeLine::Relation`].
fn is_relation(n: &Value) -> bool {
    key_of(n) == "lab:rel"
}

/// Whether a node is part of the group block under that sentence (its helpers' heading and rows, its parts' heading
/// and parts). The block moves as a whole when the sentence above it takes another number of lines, as a part below the
/// tree moves as a whole when the tree changes height ([`Shift`]): one move for the block, one for the rest.
fn is_group_block(n: &Value) -> bool {
    let k = key_of(n);
    k == "lab:helpers" || k == "lab:parts" || k.starts_with("hg:") || k.starts_with("p:")
}

/// How far a part the approved design does not redraw (the wall, helpers, files, tracks, a group) moved as a whole: the
/// approved tree above or beside it has another height, so its place moves with the tree. Parity is kept up to this one
/// move per layout (tests/RETIRED.md, "Absolute places"); the move is read off the nodes both sides draw by the same key.
#[derive(Debug, Clone, Copy, Default)]
struct Shift {
    dx: f64,
    dy: f64,
}

impl Shift {
    /// The move most nodes outside the tree share, by key, from draw.js's `want` to the Rust `got`.
    fn of(want: &[Value], got: &[Value]) -> Self {
        let mut seen: Vec<(Self, usize)> = Vec::new();
        for w in want.iter().filter(|n| !is_tree(n)) {
            let Some(g) = got.iter().find(|g| key_of(g) == key_of(w)) else {
                continue;
            };
            let d = |k: &str| Some(num(g.get(k)?)? - num(w.get(k)?)?);
            let (Some(dx), Some(dy)) = (d("x"), d("y")) else {
                continue;
            };
            let near = |s: &Self| (s.dx - dx).abs() < 0.05 && (s.dy - dy).abs() < 0.05;
            match seen.iter_mut().find(|(s, _)| near(s)) {
                Some((_, n)) => *n = n.saturating_add(1),
                None => seen.push((Self { dx, dy }, 1)),
            }
        }
        seen.iter()
            .fold(None, |best: Option<&(Self, usize)>, s| match best {
                Some(b) if b.1 >= s.1 => Some(b),
                _ => Some(s),
            })
            .map(|b| b.0)
            .unwrap_or_default()
    }

    fn by(self, key: &str) -> Option<f64> {
        match key {
            "x" | "x0" | "x1" | "gx" | "cx" | "x2" => Some(self.dx),
            "y" | "y0" | "y1" | "ya" | "top" | "cy" | "y2" => Some(self.dy),
            _ => None,
        }
    }

    /// A node of draw.js moved: its own place only (its elements are drawn relative to it).
    fn node(self, n: &Value) -> Value {
        let mut n = n.clone();
        if let Some(o) = n.as_object_mut() {
            for k in ["x", "y"] {
                let moved = o.get(k).and_then(num).zip(self.by(k)).map(|(v, d)| v + d);
                if let Some(v) = moved {
                    o.insert(k.into(), json!(v));
                }
            }
        }
        n
    }

    /// A path's `d` moved (absolute commands only).
    fn path(self, d: &Value) -> Value {
        let Some(segs) = d.as_array() else {
            return d.clone();
        };
        Value::Array(
            segs.iter()
                .map(|seg| {
                    let Some(s) = seg.as_array() else {
                        return seg.clone();
                    };
                    let cmd = s.first().and_then(Value::as_str).unwrap_or_default();
                    let moved = s.iter().enumerate().map(|(i, v)| {
                        let d = match (cmd, i) {
                            (_, 0) => None,
                            ("H", _) => Some(self.dx),
                            ("V", _) => Some(self.dy),
                            ("A", 6) => Some(self.dx),
                            ("A", 7) => Some(self.dy),
                            ("A", _) => None,
                            (c, _) if c.chars().all(|ch| ch.is_ascii_uppercase()) => {
                                Some(if i % 2 == 1 { self.dx } else { self.dy })
                            }
                            _ => None,
                        };
                        match (d, num(v)) {
                            (Some(d), Some(n)) => json!(n + d),
                            _ => v.clone(),
                        }
                    });
                    Value::Array(moved.collect())
                })
                .collect(),
        )
    }

    /// An absolute value moved (fields, the over layer): every place key and every path, at any depth.
    fn abs(self, v: &Value) -> Value {
        match v {
            Value::Array(items) => Value::Array(items.iter().map(|x| self.abs(x)).collect()),
            Value::Object(o) => Value::Object(
                o.iter()
                    .map(|(k, x)| {
                        let moved = match (k.as_str(), self.by(k), num(x)) {
                            ("d", _, _) => self.path(x),
                            (_, Some(d), Some(n)) if !x.is_object() => json!(n + d),
                            _ => self.abs(x),
                        };
                        (k.clone(), moved)
                    })
                    .collect(),
            ),
            other => other.clone(),
        }
    }
}

/// A compared field without what the approved design redraws (tests/RETIRED.md): the extent (`bb`), the session
/// anchors and boxes, `header.rails` and `header.tags` (judged by [`TreeLine`]); on the first page also the hooks part
/// (judged by [`BlockLine`]); on fp-B3's cases (`remade`) the waiting tags, which R-027 as changed takes from the
/// first-page oracle's statuses (judged by [`TreeLine::Waits`]). `None` when nothing of it is left.
fn kept_field(path: &str, v: &Value, level0: bool, remade: bool) -> Option<Value> {
    let drop_keys = |v: &Value, keys: &[&str]| match v {
        Value::Object(m) => {
            let mut m = m.clone();
            for k in keys {
                m.remove(*k);
            }
            Value::Object(m)
        }
        other => other.clone(),
    };
    let not_kind = |v: &Value, kinds: &[&str]| match v {
        Value::Array(items) => Value::Array(
            items
                .iter()
                .filter(|b| {
                    !kinds
                        .iter()
                        .any(|k| b.get("k").and_then(Value::as_str) == Some(*k))
                })
                .cloned()
                .collect(),
        ),
        other => other.clone(),
    };
    match (path, level0) {
        (
            "bb" | "header.rails" | "header.tags" | "header.rel" | "boxes|k=s" | "anchors.sess",
            _,
        )
        | ("keep" | "anchors.hook" | "boxes|k=h", true) => None,
        ("anchors", false) => Some(drop_keys(v, &["sess"])),
        ("anchors", true) => Some(drop_keys(v, &["sess", "hook"])),
        ("boxes", false) => Some(not_kind(v, &["s"])),
        ("boxes", true) => Some(not_kind(v, &["s", "h"])),
        ("header", _) if remade => Some(drop_keys(v, &["rails", "tags", "rel", "waitingTags"])),
        ("header", _) => Some(drop_keys(v, &["rails", "tags", "rel"])),
        ("header.waitingTags", _) if remade => None,
        _ => Some(v.clone()),
    }
}

fn nodes_of(v: &Value) -> Vec<Value> {
    v.get("nodes")
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default()
}

/// Compares one expected entry with the Rust result `g`, for every element the approved design does not redraw, up to
/// the one move of [`Shift`]. The tree's nodes and the lines layer are judged by [`TreeLine`]; on the first page
/// (`level0`) the hooks by [`BlockLine`].
fn judge_entry(
    e: &Value,
    g: &Value,
    at: &str,
    (level0, remade): (bool, bool),
    bad: &mut Vec<String>,
) {
    same(
        &e.get("missing").cloned().unwrap_or(Value::Null),
        &g.get("missing").cloned().unwrap_or(Value::Null),
        &format!("{at} missing"),
        bad,
    );
    let got_nodes = nodes_of(g);
    let hooks = level0.then(|| HooksPart::of(g));
    let mut shift = Shift::default();
    if let Some(n) = e.get("nodes") {
        let prefixes = n
            .get("prefixes")
            .and_then(Value::as_array)
            .cloned()
            .unwrap_or_default();
        let want: Vec<Value> = n
            .get("items")
            .and_then(Value::as_array)
            .map(|ns| {
                ns.iter()
                    .filter(|x| !is_tree(x) && !(level0 && is_wall_or_hook(x)))
                    .cloned()
                    .collect()
            })
            .unwrap_or_default();
        let mine: Vec<Value> = got_nodes
            .iter()
            .filter(|x| matches_prefix(key_of(x), &prefixes) && !is_tree(x))
            .filter(|x| hooks.as_ref().is_none_or(|h| !h.holds(x)))
            .cloned()
            .collect();
        let grouped = g
            .get("header")
            .and_then(|h| h.get("group"))
            .is_some_and(|x| !x.is_null());
        let in_block = |n: &Value| grouped && is_group_block(n);
        let split = |ns: &[Value], block: bool| -> Vec<Value> {
            ns.iter()
                .filter(|n| in_block(n) == block)
                .cloned()
                .collect()
        };
        shift = Shift::of(&split(&want, false), &split(&mine, false));
        let block = Shift::of(&split(&want, true), &split(&mine, true));
        let want: Vec<Value> = want
            .iter()
            .map(|w| {
                if in_block(w) {
                    block.node(w)
                } else {
                    shift.node(w)
                }
            })
            .collect();
        same(
            &Value::Array(want),
            &Value::Array(mine),
            &format!("{at} nodes"),
            bad,
        );
    }
    if let Some(Value::Object(fields)) = e.get("fields") {
        for (path, want) in fields {
            let (Some(want), Some(got)) = (
                kept_field(path, want, level0, remade),
                kept_field(path, &at_path(g, path), level0, remade),
            ) else {
                continue;
            };
            same(&shift.abs(&want), &got, &format!("{at} {path}"), bad);
        }
    }
    if let Some(o) = e.get("over") {
        same(
            &shift.abs(o.get("items").unwrap_or(&Value::Null)),
            g.get("over").unwrap_or(&Value::Null),
            &format!("{at} over"),
            bad,
        );
    }
}

/// The entries of an expected file, each with its layout index.
fn entries(expected: &Value) -> Result<Vec<(usize, &Value)>, String> {
    expected
        .get("layouts")
        .and_then(Value::as_array)
        .ok_or("no layouts in the expected file")?
        .iter()
        .map(|e| {
            e.get("i")
                .and_then(Value::as_u64)
                .and_then(|i| usize::try_from(i).ok())
                .map(|i| (i, e))
                .ok_or_else(|| "an entry without i".to_string())
        })
        .collect()
}

/// Judges every entry of `expected`; gives how many were judged.
fn judge_file(
    (day, files, layouts): (&Day, &FileFacts, &[LayoutIn]),
    expected: &Value,
    (name, bad): (&str, &mut Vec<String>),
) -> Result<usize, String> {
    let mut judged = 0_usize;
    for (i, e) in entries(expected)? {
        let l = layouts
            .get(i)
            .ok_or_else(|| format!("layout {i} is not in {name}"))?;
        // the Hooks and Session levels draw the hook boxes, which draw.js fixes at ten (retired, RETIRED.md, tt2-0001)
        if matches!(l.cfg.level, Level::Hooks | Level::Session) {
            continue;
        }
        let g = picture_json(&lay(day, files, l)?)?;
        let at = format!("{name} layout {i} level {:?}", l.cfg.level);
        judge_entry(
            e,
            &g,
            &at,
            (l.cfg.level == Level::All, name == "fp-input.json"),
            bad,
        );
        judged = judged.saturating_add(1);
    }
    Ok(judged)
}

/// The [`TreeLine`]s that replace a unit's retired parity cases (tests/RETIRED.md); `whole` holds them all.
fn tree_lines_of(group: &str) -> &'static [TreeLine] {
    match group {
        "tree" => &[
            TreeLine::ParentAbove,
            TreeLine::NoOverlap,
            TreeLine::NoRails,
        ],
        "cards" => &[
            TreeLine::NameWhole,
            TreeLine::FiveWords,
            TreeLine::OneNodePerBox,
            TreeLine::Waits,
        ],
        "lines" => &[TreeLine::StarterLines, TreeLine::FewerLines],
        "group" => &[TreeLine::Relation],
        "whole" => &TREE_LINES,
        _ => &[],
    }
}

/// Compares one unit's part of every layout with draw.js's, for what the approved design does not redraw: the round8
/// cases on `input.json`, and for the units fp-B3 remade beyond the tree (`whole`, `group`) its cases on
/// `fp-input.json`. Then the unit's [`TreeLine`]s (`tree_lines_of`); `whole` also runs every [`BlockLine`]. `Err` lists the first differences.
pub fn check_group(group: &str) -> Result<(), String> {
    let inputs: Inputs = read_json("input.json")?;
    let expected: Value = read_json(&format!("{group}.json"))?;
    let mut bad = Vec::new();
    let mut judged = judge_file(
        (&inputs.day, &inputs.files, &inputs.layouts),
        &expected,
        ("input.json", &mut bad),
    )?;
    if matches!(group, "whole" | "group") {
        let fp = first_page_inputs(FpState::Drawn)?;
        let remade: Value = read_json(&format!("fp-{group}.json"))?;
        judged = judged.saturating_add(judge_file(
            (&fp.day, &fp.files, &fp.layouts),
            &remade,
            ("fp-input.json", &mut bad),
        )?);
    }
    if group == "whole" {
        bad.extend(BLOCK_LINES.into_iter().filter_map(|l| hooks_block(l).err()));
    }
    bad.extend(
        tree_lines_of(group)
            .iter()
            .filter_map(|l| tree_line(*l).err()),
    );
    if judged == 0 {
        return Err(format!("{group}: no layout judged"));
    }
    if bad.is_empty() {
        return Ok(());
    }
    let mut whereabouts: Vec<(String, usize)> = Vec::new();
    for b in &bad {
        let w: Vec<&str> = b.split_whitespace().take(5).collect();
        let place = match w.as_slice() {
            [file, "layout", _, "level", level] => format!("{file} {level}"),
            _ => "property lines".to_string(),
        };
        match whereabouts.iter_mut().find(|(p, _)| *p == place) {
            Some((_, n)) => *n = n.saturating_add(1),
            None => whereabouts.push((place, 1)),
        }
    }
    let more = bad.len().saturating_sub(12);
    bad.truncate(12);
    Err(format!(
        "{group}: {} differences from draw.js or the SRS ({whereabouts:?}; first shown, {more} more):\n{}",
        bad.len().saturating_add(more),
        bad.join("\n")
    ))
}

/// One SRS line the session tree is judged by, now that the approved design redraws it and no JavaScript draws the new
/// rules: a property check (the method of property-based testing when there is no reference implementation), its
/// expected values taken from the input facts (each session's starter and status, its name, the day), never from the
/// Rust output. Run on every layout of `input.json` and of `fp-input.json` (whose sessions carry the first-page
/// oracle's starters and statuses).
#[derive(Debug, Clone, Copy)]
pub enum TreeLine {
    /// R-001 "a tree read top to bottom": a box whose starter is known and drawn sits below its starter's box.
    ParentAbove,
    /// R-006, R-009: no two session boxes overlap, nor a session box and a hook box (siblings side by side or wrapped).
    NoOverlap,
    /// R-009 "keeping the tree's shape with no rails".
    NoRails,
    /// R-001 box cards, N10 and N21 (FIRST-PAGE-ORCH.md (a)): a box grows with its name; a name is never cut.
    NameWhole,
    /// R-092, R-090: a card says one of the five words or "not known", the word of a session in its box, never
    /// today's "ended" or "waiting".
    FiveWords,
    /// R-001 layers and R-008: on the first page a session started by a drawn session is inside that box (one node),
    /// and every session today's draw.js draws there is drawn or inside a drawn box (R-008's floor, "⊇ today's set").
    OneNodePerBox,
    /// R-001, R-007, R-090: an arrow into a box only from a starter on show: solid when recorded, dashed when worked
    /// out, none when not known or not on show.
    StarterLines,
    /// R-007 (a): lines on the picture ≤ today's count at the same moment and view.
    FewerLines,
    /// R-027 as changed: the sessions that wait for him are those whose status says so (the first-page oracle's set).
    Waits,
    /// R-090, R-001 (BUILD-AUDIT.md B1): the sentence on sessions opened together says "started by you" of them only
    /// where every one's starter is recorded as him, and says "not known" where a starter is not known.
    Relation,
}

impl TreeLine {
    /// The states of `fp-input.json` the line runs on, like with like: draw.js's state for a line whose expected values
    /// are draw.js's output, the full facts for a line whose expected values come from the facts. `OneNodePerBox` runs on
    /// both: its floor is draw.js's drawn set, its one-node clause comes from the facts.
    fn forms(self) -> &'static [FpState] {
        match self {
            TreeLine::FewerLines => &[FpState::Drawn],
            TreeLine::OneNodePerBox | TreeLine::Relation => &[FpState::Drawn, FpState::Facts],
            TreeLine::ParentAbove
            | TreeLine::NoOverlap
            | TreeLine::NoRails
            | TreeLine::NameWhole
            | TreeLine::FiveWords
            | TreeLine::StarterLines
            | TreeLine::Waits => &[FpState::Facts],
        }
    }
}

/// Every line of [`TreeLine`].
pub const TREE_LINES: [TreeLine; 10] = [
    TreeLine::ParentAbove,
    TreeLine::NoOverlap,
    TreeLine::NoRails,
    TreeLine::NameWhole,
    TreeLine::FiveWords,
    TreeLine::OneNodePerBox,
    TreeLine::StarterLines,
    TreeLine::FewerLines,
    TreeLine::Waits,
    TreeLine::Relation,
];

/// One layout as the tree's lines need it.
struct TreeCase<'a> {
    at: String,
    day: &'a Day,
    layout: &'a LayoutIn,
    picture: Picture,
    got: Value,
    /// draw.js's whole result at this layout (`whole.json` or `fp-whole.json`).
    drawn: &'a Value,
    /// Whether the layout's sessions carry the first-page oracle's facts.
    facts: bool,
}

/// The session that started `x`, when its starter is known (`"you"` for him), and whether that was worked out.
fn known_starter(k: &Known<Starter>) -> Option<(&str, bool)> {
    match k {
        Known::Recorded { value, .. } => Some((starter_id(value), false)),
        Known::WorkedOut { value, .. } => Some((starter_id(value), true)),
        Known::NotKnown { .. } => None,
    }
}

fn starter_id(s: &Starter) -> &str {
    match s {
        Starter::You => "you",
        Starter::Session { id } => id,
    }
}

/// The session boxes the Rust picture draws: id and bounds.
fn session_boxes(p: &Picture) -> Vec<(&str, Bounds)> {
    p.boxes
        .iter()
        .filter(|b| b.kind == BoxKind::Session)
        .map(|b| (b.id.as_str(), b.at))
        .collect()
}

fn state_of<'a>(l: &'a LayoutIn, id: &str) -> Option<&'a SessionState> {
    l.state.sessions.iter().find(|x| x.id == id)
}

/// A session's starter and status as the page is given them: the layout's state, into which the loader put the
/// first-page oracle's facts. A session the state has no entry for has none (the page draws it as not known).
fn facts_of<'a>(c: &'a TreeCase<'_>, id: &str) -> Option<(&'a Known<Starter>, &'a Known<Status>)> {
    state_of(c.layout, id).map(|x| (&x.starter, &x.status))
}

/// The session a session came of: its known starter (not him) where the layout carries the oracle's facts. Where the
/// data sent no starter, none: the page reads who started whom only from a starter with how it is known (R-001, R-090),
/// never from a `parent` field, so such a session is a box of its own.
fn parent_of<'a>(c: &'a TreeCase<'_>, id: &str) -> Option<&'a str> {
    c.facts
        .then(|| facts_of(c, id))
        .flatten()
        .and_then(|(s, _)| known_starter(s))
        .map(|(p, _)| p)
        .filter(|p| *p != "you")
}

/// The last point of a path's `d`.
fn path_end(d: &Value) -> Option<(f64, f64)> {
    let mut at = (0.0, 0.0);
    for seg in d.as_array()? {
        let s = seg.as_array()?;
        // the command letter comes first; the numbers after it
        let args: Vec<f64> = s
            .get(1..)
            .unwrap_or_default()
            .iter()
            .filter_map(num)
            .collect();
        let n = args.len();
        match s.first()?.as_str()? {
            "H" => at.0 = *args.last()?,
            "V" => at.1 = *args.last()?,
            _ => {
                if let (Some(x), Some(y)) =
                    (args.get(n.wrapping_sub(2)), args.get(n.wrapping_sub(1)))
                {
                    at = (*x, *y);
                }
            }
        }
    }
    Some(at)
}

/// The `path` elements of a lines layer in the normal form.
fn paths(lines: Option<&Value>) -> Vec<&Value> {
    lines
        .and_then(Value::as_array)
        .map(|ls| {
            ls.iter()
                .filter(|l| l.get("t").and_then(Value::as_str) == Some("path"))
                .collect()
        })
        .unwrap_or_default()
}

/// The arrows that end just above box `b` (the tree draws a line into a box down to 2 px above its top), each with
/// whether it is dashed.
fn arrows_into(got: &Value, b: &Bounds) -> Vec<bool> {
    paths(got.get("lines"))
        .into_iter()
        .filter_map(|l| {
            let a = l.get("a")?;
            let (x, y) = path_end(a.get("d")?)?;
            let into = x >= b.x0 - 0.5 && x <= b.x1 + 0.5 && (y - (b.y0 - 2.0)).abs() <= 3.0;
            into.then(|| a.get("stroke-dasharray").is_some())
        })
        .collect()
}

fn overlap(a: &Bounds, b: &Bounds) -> bool {
    const E: f64 = 0.5;
    a.x0 < b.x1 - E && b.x0 < a.x1 - E && a.y0 < b.y1 - E && b.y0 < a.y1 - E
}

fn collapsed(s: &str) -> String {
    s.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// The five words and "not known".
fn status_words() -> Vec<&'static str> {
    let mut w: Vec<&'static str> = [
        Status::Working,
        Status::WaitsForYou,
        Status::Quiet,
        Status::Finished,
        Status::Abandoned,
    ]
    .iter()
    .map(|s| s.word())
    .collect();
    w.push(Basis::NotKnown.word());
    w
}

fn starts_with_word(t: &str, w: &str) -> bool {
    t == w || t.strip_prefix(w).is_some_and(|rest| rest.starts_with(' '))
}

/// The ids of `id` and of every session whose known starters lead to it.
fn in_box_of<'a>(c: &'a TreeCase<'_>, id: &'a str) -> Vec<&'a str> {
    let mut out = vec![id];
    let mut i = 0_usize;
    while let Some(&cur) = out.get(i) {
        for s in &c.day.sessions {
            if parent_of(c, &s.id) == Some(cur) && !out.contains(&s.id.as_str()) {
                out.push(s.id.as_str());
            }
        }
        i = i.saturating_add(1);
    }
    out
}

/// The word a session's status gives, or "not known".
fn word_of(k: &Known<Status>) -> &'static str {
    match k {
        Known::Recorded { value, .. } | Known::WorkedOut { value, .. } => value.word(),
        Known::NotKnown { .. } => Basis::NotKnown.word(),
    }
}

fn judge_tree(line: TreeLine, c: &TreeCase<'_>, bad: &mut Vec<String>) {
    let at = format!("{} {line:?}", c.at);
    let drawn = session_boxes(&c.picture);
    let box_of = |id: &str| drawn.iter().find(|(d, _)| *d == id).map(|(_, b)| *b);
    let level = c.layout.cfg.level;
    let plain = matches!(level, Level::All | Level::Hooks);
    match line {
        TreeLine::ParentAbove if plain => {
            for (id, b) in &drawn {
                let Some(p) = parent_of(c, id) else {
                    continue;
                };
                if let Some(pb) = box_of(p).filter(|pb| p != *id && b.y0 < pb.y1 - 0.5) {
                    bad.push(format!(
                        "{at}: {id} (top {}) is not below its starter {p} (bottom {})",
                        b.y0, pb.y1
                    ));
                }
            }
        }
        TreeLine::NoOverlap => {
            let hooks: Vec<Bounds> = c
                .picture
                .boxes
                .iter()
                .filter(|b| b.kind == BoxKind::Hook)
                .map(|b| b.at)
                .collect();
            for (i, (a, ab)) in drawn.iter().enumerate() {
                let later = drawn.get(i.saturating_add(1)..).unwrap_or_default();
                for (b, bb) in later {
                    if overlap(ab, bb) {
                        bad.push(format!("{at}: the boxes of {a} and {b} overlap"));
                    }
                }
                if hooks.iter().any(|h| overlap(ab, h)) {
                    bad.push(format!("{at}: the box of {a} overlaps a hook box"));
                }
            }
        }
        TreeLine::NoRails => {
            if c.picture.header.rails {
                bad.push(format!("{at}: the tree is drawn on rails"));
            }
        }
        TreeLine::NameWhole => {
            for n in nodes_of(&c.got)
                .iter()
                .filter(|n| key_of(n).starts_with("s:"))
            {
                let id = key_of(n).trim_start_matches("s:");
                let Some(s) = c.day.sessions.iter().find(|s| s.id == id) else {
                    bad.push(format!("{at}: a box for {id}, which the day does not hold"));
                    continue;
                };
                let mut said = Vec::new();
                texts(n, &mut said);
                let all = collapsed(&said.join(" "));
                if !all.contains(&collapsed(&s.name)) {
                    bad.push(format!(
                        "{at}: the box of {id} does not show its name {:?} whole: {said:?}",
                        s.name
                    ));
                }
            }
        }
        TreeLine::FiveWords if c.facts => {
            let words = status_words();
            for n in nodes_of(&c.got)
                .iter()
                .filter(|n| key_of(n).starts_with("s:"))
            {
                let id = key_of(n).trim_start_matches("s:");
                let mut said = Vec::new();
                texts(n, &mut said);
                let shown: Vec<&str> = said
                    .iter()
                    .filter_map(|t| words.iter().find(|w| starts_with_word(t, w)).copied())
                    .collect();
                let allowed: Vec<&str> = in_box_of(c, id)
                    .iter()
                    .filter_map(|s| facts_of(c, s))
                    .map(|(_, w)| word_of(w))
                    .collect();
                if shown.is_empty() || shown.iter().any(|w| !allowed.contains(w)) {
                    bad.push(format!("{at}: the box of {id} says {shown:?} in {said:?}; its sessions are {allowed:?}"));
                }
                if let Some(old) = said
                    .iter()
                    .find(|t| starts_with_word(t, "ended") || starts_with_word(t, "waiting"))
                {
                    bad.push(format!("{at}: the box of {id} says today's word {old:?}"));
                }
            }
        }
        TreeLine::OneNodePerBox if level == Level::All => {
            let drawn_today = nodes_of(c.drawn);
            let today: Vec<&str> = drawn_today
                .iter()
                .filter_map(|n| key_of(n).strip_prefix("s:"))
                .collect();
            for id in today {
                let chain = {
                    let mut chain = vec![id];
                    while let Some(up) = chain
                        .last()
                        .and_then(|cur| parent_of(c, cur))
                        .filter(|p| !chain.contains(p))
                    {
                        chain.push(up);
                    }
                    chain
                };
                if !chain.iter().any(|id| box_of(id).is_some()) {
                    bad.push(format!(
                        "{at}: {id}, drawn today, is neither drawn nor inside a drawn box"
                    ));
                }
                let started_by_drawn = facts_of(c, id)
                    .and_then(|(k, _)| match k {
                        Known::Recorded {
                            value: Starter::Session { id },
                            ..
                        } => Some(id.as_str()),
                        _ => None,
                    })
                    .is_some_and(|p| box_of(p).is_some());
                if started_by_drawn && box_of(id).is_some() {
                    bad.push(format!(
                        "{at}: {id} is drawn beside the box of the session that started it"
                    ));
                }
            }
        }
        TreeLine::StarterLines if plain => {
            for (id, b) in &drawn {
                let into = arrows_into(&c.got, b);
                let want = facts_of(c, id)
                    .and_then(|(k, _)| known_starter(k))
                    .filter(|(p, _)| *p == "you" || box_of(p).is_some() && p != id)
                    .map(|(_, worked_out)| worked_out);
                let ok = match want {
                    Some(dashed) => into == [dashed],
                    None => into.is_empty(),
                };
                if !ok {
                    bad.push(format!("{at}: arrows into {id} {into:?} (true = dashed); its starter wants {want:?}"));
                }
            }
        }
        TreeLine::FewerLines => {
            let today = paths(c.drawn.get("lines").and_then(|l| l.get("items"))).len();
            let now = paths(c.got.get("lines")).len();
            if now > today {
                bad.push(format!("{at}: {now} lines, today's draw.js draws {today}"));
            }
        }
        TreeLine::Waits if c.facts => {
            let want: Vec<&str> = c
                .layout
                .state
                .sessions
                .iter()
                .filter(|x| {
                    facts_of(c, &x.id)
                        .is_some_and(|(_, k)| word_of(k) == Status::WaitsForYou.word())
                })
                .map(|x| x.tag.as_str())
                .collect();
            if c.picture.header.waiting_tags != want {
                bad.push(format!(
                    "{at}: waits for {:?}, the statuses say {want:?}",
                    c.picture.header.waiting_tags
                ));
            }
        }
        TreeLine::Relation if level == Level::Session => {
            judge_relation(c, &at, bad);
        }
        _ => {}
    }
}

/// [`TreeLine::Relation`] on one layout of sessions opened together: the expected words come from each one's starter in
/// the layout's state (not known when the state carries none), never from the Rust output.
fn judge_relation(c: &TreeCase<'_>, at: &str, bad: &mut Vec<String>) {
    let Some(group) = c.picture.header.group.as_ref().filter(|g| g.len() > 1) else {
        return;
    };
    let rel = &c.picture.header.rel;
    let starter = |tag: &str| {
        c.layout
            .state
            .sessions
            .iter()
            .find(|x| x.tag == tag)
            .map(|x| &x.starter)
    };
    let him = |tag: &&String| {
        matches!(
            starter(tag),
            Some(Known::Recorded {
                value: Starter::You,
                ..
            })
        )
    };
    let says_all_by_you = rel.contains("both started by you") || rel.contains("all started by you");
    if says_all_by_you && !group.iter().all(|t| him(&t)) {
        bad.push(format!(
            "{at}: {rel:?} says he started {group:?}; their records do not"
        ));
    }
    let says_all_by = rel.contains("both started by") || rel.contains("all started by");
    for tag in group {
        if starter(tag).is_some_and(Known::is_known) {
            continue;
        }
        let claimed = says_all_by
            || rel.contains(&format!("started {tag}"))
            || rel.contains(&format!("{tag} started by"));
        if claimed {
            bad.push(format!(
                "{at}: {rel:?} names a starter of {tag}, whose starter is not known"
            ));
        }
    }
}

/// Judges the session tree by one SRS line on every layout of `input.json` and of `fp-input.json` in each state the
/// line runs on (`TreeLine::forms`).
pub fn tree_line(line: TreeLine) -> Result<(), String> {
    let inputs: Inputs = read_json("input.json")?;
    let whole: Value = read_json("whole.json")?;
    let fps = line
        .forms()
        .iter()
        .map(|f| Ok((*f, first_page_inputs(*f)?)))
        .collect::<Result<Vec<_>, String>>()?;
    let fp_whole: Value = read_json("fp-whole.json")?;
    let mut sets = vec![(
        "input.json",
        &inputs.day,
        &inputs.files,
        &inputs.layouts,
        &whole,
        false,
    )];
    for (form, fp) in &fps {
        let name = match form {
            FpState::Drawn => "fp-input.json(draw.js's-state)",
            FpState::Facts => "fp-input.json(full-facts)",
        };
        sets.push((name, &fp.day, &fp.files, &fp.layouts, &fp_whole, true));
    }
    let mut bad = Vec::new();
    let mut judged = 0_usize;
    for (name, day, files, layouts, expected, facts) in sets {
        for (i, drawn) in entries(expected)? {
            let layout = layouts
                .get(i)
                .ok_or_else(|| format!("layout {i} is not in {name}"))?;
            let picture = lay(day, files, layout)?;
            let got = picture_json(&picture)?;
            let c = TreeCase {
                at: format!("{name} layout {i} level {:?}", layout.cfg.level),
                day,
                layout,
                picture,
                got,
                drawn,
                facts,
            };
            judge_tree(line, &c, &mut bad);
            judged = judged.saturating_add(1);
        }
    }
    if judged == 0 {
        return Err(format!("{line:?}: no layout judged"));
    }
    if bad.is_empty() {
        return Ok(());
    }
    let more = bad.len().saturating_sub(12);
    bad.truncate(12);
    Err(format!("tree, {line:?} ({more} more):\n{}", bad.join("\n")))
}

/// One SRS line the first page's hooks block is judged by. No JavaScript draws the block (fp-B3 made no hooks file), so
/// each line is a check written from the requirement, its expected values taken from the input data and from draw.js's
/// level-0 cases (`fp-whole.json`), never from the Rust output.
#[derive(Debug, Clone, Copy)]
pub enum BlockLine {
    /// R-001 "The hooks are one block on the first page": no wall, no hook of its own, one hook box, one node there.
    OneBlock,
    /// R-001 "and have their own view (Hooks)": a click on the block opens the Hooks view (FIRST-PAGE-ORCH.md (a)).
    OpensHooks,
    /// R-004 at the first page (the arrows go to the block) and R-008: every hook today's draw.js anchors at that layout
    /// has an anchor, and every hook anchor lies on the block.
    ArrowsLand,
    /// R-008 "either on the picture or one opening away": the Hooks view of the same data draws each of those hooks.
    OneOpeningAway,
    /// R-022 and R-008 ("folded into a count"): the block counts the failed and the refused marks of the minute, the
    /// failed count equals draw.js's `fails`, and every session a hook failed on is named by the block's box.
    ResultsCounted,
    /// R-090: each count carries the facts under it, takes the weakest of their marks and is drawn with that mark.
    CountsMarked,
    /// R-090: a read time nobody gave the page (no reading of the hooks) is said as not known, never as fact.
    ReadTimeNotKnown,
}

impl BlockLine {
    /// The state of `fp-input.json` the line runs on, like with like: draw.js's state for a line that reads draw.js's
    /// case (its anchors, its `fails`), the full facts for a line whose expected values come from the input.
    fn form(self) -> FpState {
        match self {
            BlockLine::ArrowsLand | BlockLine::OneOpeningAway | BlockLine::ResultsCounted => {
                FpState::Drawn
            }
            BlockLine::OneBlock
            | BlockLine::OpensHooks
            | BlockLine::CountsMarked
            | BlockLine::ReadTimeNotKnown => FpState::Facts,
        }
    }
}

/// Every line of [`BlockLine`].
pub const BLOCK_LINES: [BlockLine; 7] = [
    BlockLine::OneBlock,
    BlockLine::OpensHooks,
    BlockLine::ArrowsLand,
    BlockLine::OneOpeningAway,
    BlockLine::ResultsCounted,
    BlockLine::CountsMarked,
    BlockLine::ReadTimeNotKnown,
];

/// One first-page layout as the block's lines need it.
struct FirstPageCase<'a> {
    i: usize,
    layout: &'a LayoutIn,
    picture: Picture,
    got: Value,
    /// draw.js's level-0 case of `fp-whole.json`.
    drawn: &'a Value,
}

/// The hooks block of a first-page picture: the one hook box and the node at it.
struct Block {
    at: Bounds,
    tags: Vec<String>,
    node: Value,
}

fn the_block(c: &FirstPageCase<'_>) -> Result<Block, String> {
    let at = format!("fp-input.json layout {}", c.i);
    let hooks: Vec<_> = c
        .picture
        .boxes
        .iter()
        .filter(|b| b.kind == BoxKind::Hook)
        .collect();
    let [one] = hooks.as_slice() else {
        return Err(format!(
            "{at}: {} hook boxes on the first page, R-001 wants the hooks as one block",
            hooks.len()
        ));
    };
    let part = HooksPart {
        block_at: vec![(one.at.x0, one.at.y0)],
    };
    let nodes: Vec<&Value> = c
        .got
        .get("nodes")
        .and_then(Value::as_array)
        .map(|ns| {
            ns.iter()
                .filter(|n| !is_wall_or_hook(n) && part.holds(n))
                .collect()
        })
        .unwrap_or_default();
    let [node] = nodes.as_slice() else {
        return Err(format!(
            "{at}: {} nodes at the hook box, R-001 wants one block",
            nodes.len()
        ));
    };
    Ok(Block {
        at: one.at,
        tags: one.tags.clone(),
        node: (*node).clone(),
    })
}

/// The texts drawn in a node, in order (`<text>` elements; a `<title>` says how a text is known and is not drawn).
fn texts(v: &Value, out: &mut Vec<String>) {
    let tag = v.get("t").and_then(Value::as_str);
    if let (Some("text"), Some(s)) = (tag, v.get("s").and_then(Value::as_str)) {
        out.push(s.to_string());
    }
    for k in ["el", "c"] {
        for c in v.get(k).and_then(Value::as_array).into_iter().flatten() {
            texts(c, out);
        }
    }
}

/// The `class` of the `<text>` in `v` that draws `s`.
fn class_of_text(v: &Value, s: &str) -> Option<String> {
    let tag = v.get("t").and_then(Value::as_str);
    if tag == Some("text") && v.get("s").and_then(Value::as_str) == Some(s) {
        return Some(
            v.get("a")
                .and_then(|a| a.get("class"))
                .and_then(Value::as_str)
                .unwrap_or_default()
                .to_string(),
        );
    }
    ["el", "c"]
        .iter()
        .flat_map(|k| v.get(*k).and_then(Value::as_array).into_iter().flatten())
        .find_map(|c| class_of_text(c, s))
}

/// The statement the page made for a drawn text.
fn statement<'a>(p: &'a Picture, text: &str) -> Option<&'a Statement> {
    p.list.statements().iter().find(|s| s.text == text)
}

/// Whether `text` holds `word` and the number `n` as words of their own.
fn says_count(text: &str, n: usize, word: &str) -> bool {
    let words: Vec<&str> = text
        .split(|c: char| c.is_whitespace() || c == ',' || c == '\u{b7}')
        .collect();
    words.contains(&word) && words.contains(&n.to_string().as_str())
}

/// The ids of a list of `[id, {...}]` pairs.
fn pair_ids(v: Option<&Value>) -> Vec<String> {
    v.and_then(Value::as_array)
        .map(|ps| {
            ps.iter()
                .filter_map(|p| p.get(0).and_then(Value::as_str).map(str::to_string))
                .collect()
        })
        .unwrap_or_default()
}

fn inside(b: &Bounds, x: f64, y: f64) -> bool {
    const E: f64 = 0.051;
    x >= b.x0 - E && x <= b.x1 + E && y >= b.y0 - E && y <= b.y1 + E
}

fn judge_line(
    line: BlockLine,
    c: &FirstPageCase<'_>,
    fp: &FirstPageInputs,
    bad: &mut Vec<String>,
) -> Result<(), String> {
    let at = format!("fp-input.json layout {} {line:?}", c.i);
    let walled: Vec<String> = c
        .got
        .get("nodes")
        .and_then(Value::as_array)
        .map(|ns| {
            ns.iter()
                .filter(|n| is_wall_or_hook(n))
                .map(|n| key_of(n).to_string())
                .collect()
        })
        .unwrap_or_default();
    match line {
        BlockLine::OneBlock => {
            if !walled.is_empty() {
                bad.push(format!(
                    "{at}: the first page draws the wall or hooks of their own: {walled:?}"
                ));
            }
            the_block(c)?;
        }
        BlockLine::OpensHooks => {
            let b = the_block(c)?;
            let act = b
                .node
                .get("act")
                .and_then(Value::as_str)
                .unwrap_or_default();
            let mut view = View::default();
            let effects = view.click(act, false, &fp.day.sessions, c.layout.cfg.now);
            if view.level != Level::Hooks {
                bad.push(format!(
                    "{at}: a click on the block (action {act:?}) gives view {:?} ({effects:?}), not Hooks",
                    view.level
                ));
            }
        }
        BlockLine::ArrowsLand => {
            let b = the_block(c)?;
            let want = pair_ids(
                c.drawn
                    .get("fields")
                    .and_then(|f| f.get("anchors"))
                    .and_then(|a| a.get("hook")),
            );
            if want.is_empty() {
                return Err(format!("{at}: draw.js anchors no hook at this layout"));
            }
            let got = &c.picture.anchors.hook;
            for id in &want {
                if !got.iter().any(|(g, _)| g == id) {
                    bad.push(format!(
                        "{at}: hook {id} has no anchor, so its arrows land nowhere"
                    ));
                }
            }
            for (id, a) in got {
                if !inside(&b.at, a.x, a.y) {
                    bad.push(format!(
                        "{at}: the anchor of {id} at ({}, {}) is off the block {:?}",
                        a.x, a.y, b.at
                    ));
                }
            }
        }
        BlockLine::OneOpeningAway => {
            let want = pair_ids(
                c.drawn
                    .get("fields")
                    .and_then(|f| f.get("anchors"))
                    .and_then(|a| a.get("hook")),
            );
            let cfg = &c.layout.cfg;
            let hooks_view = fp
                .layouts
                .iter()
                .find(|l| {
                    l.cfg.level == Level::Hooks
                        && l.cfg.history == cfg.history
                        && l.cfg.max_w == cfg.max_w
                        && l.cfg.group.is_none()
                })
                .ok_or_else(|| {
                    format!("{at}: fp-input.json has no Hooks view beside this layout")
                })?;
            let g = picture_json(&lay(&fp.day, &fp.files, hooks_view)?)?;
            let drawn: Vec<&str> = g
                .get("nodes")
                .and_then(Value::as_array)
                .map(|ns| ns.iter().map(key_of).collect())
                .unwrap_or_default();
            for id in &want {
                if !drawn.contains(&format!("h:{id}").as_str()) {
                    bad.push(format!(
                        "{at}: hook {id} is not drawn in the Hooks view one opening away"
                    ));
                }
            }
        }
        BlockLine::ResultsCounted => {
            let b = the_block(c)?;
            let mut said = Vec::new();
            texts(&b.node, &mut said);
            let marks = &c.layout.state.marks;
            for word in ["refused", "failed"] {
                let n = marks.iter().filter(|k| k.result == word).count();
                if !said.iter().any(|t| says_count(t, n, word)) {
                    bad.push(format!(
                        "{at}: the block does not say {n} {word}; it says {said:?}"
                    ));
                }
            }
            let fails = c
                .drawn
                .get("fields")
                .and_then(|f| f.get("header"))
                .and_then(|h| h.get("fails"))
                .and_then(Value::as_array)
                .map_or(0, Vec::len);
            let failed = marks.iter().filter(|k| k.result == "failed").count();
            if fails != failed {
                bad.push(format!(
                    "{at}: draw.js shows {fails} failures, the state has {failed} failed marks"
                ));
            }
            for k in marks.iter().filter(|k| k.result == "failed") {
                if !b.tags.contains(&k.tag) {
                    bad.push(format!(
                        "{at}: {} failed on {}, and the block's box does not name it",
                        k.tag, k.part
                    ));
                }
            }
        }
        BlockLine::CountsMarked => {
            let b = the_block(c)?;
            let mut said = Vec::new();
            texts(&b.node, &mut said);
            let counts: Vec<&String> = said
                .iter()
                .filter(|t| t.contains("refused") || t.contains("failed"))
                .collect();
            if counts.is_empty() {
                bad.push(format!("{at}: the block draws no count"));
            }
            for t in counts {
                let Some(s) = statement(&c.picture, t) else {
                    bad.push(format!("{at}: {t:?} is drawn with no statement"));
                    continue;
                };
                if s.under.is_empty() {
                    bad.push(format!("{at}: {t:?} rests on no fact"));
                }
                if s.mark != truth::weakest(&s.under) {
                    bad.push(format!(
                        "{at}: {t:?} is marked {:?}, the weakest fact under it is not",
                        s.mark
                    ));
                }
                let class = class_of_text(&b.node, t).unwrap_or_default();
                let wanted = mark_class(s.mark);
                if wanted.is_some_and(|w| !class.split(' ').any(|x| x == w)) {
                    bad.push(format!(
                        "{at}: {t:?} is {:?} and drawn with class {class:?}",
                        s.mark
                    ));
                }
            }
        }
        BlockLine::ReadTimeNotKnown => {
            let b = the_block(c)?;
            let mut said = Vec::new();
            texts(&b.node, &mut said);
            let read: Vec<&String> = said.iter().filter(|t| t.contains("read")).collect();
            if read.is_empty() {
                bad.push(format!(
                    "{at}: the block does not say when the hooks were read; it says {said:?}"
                ));
            }
            for t in read {
                let mark = statement(&c.picture, t).map(|s| s.mark);
                if mark != Some(Basis::NotKnown) || !t.contains("not known") {
                    bad.push(format!(
                        "{at}: no reading was given, and {t:?} is said as {mark:?}"
                    ));
                }
            }
        }
    }
    Ok(())
}

/// Judges the first page's hooks block by one SRS line on every level-0 layout of `fp-input.json`.
pub fn hooks_block(line: BlockLine) -> Result<(), String> {
    let fp = first_page_inputs(line.form())?;
    let whole: Value = read_json("fp-whole.json")?;
    let drawn = entries(&whole)?;
    let mut bad = Vec::new();
    let mut judged = 0_usize;
    for (i, l) in fp.layouts.iter().enumerate() {
        if l.cfg.level != Level::All {
            continue;
        }
        let (_, d) = drawn
            .iter()
            .find(|(j, _)| *j == i)
            .ok_or_else(|| format!("fp-whole.json has no case for layout {i}"))?;
        let picture = lay(&fp.day, &fp.files, l)?;
        let got = picture_json(&picture)?;
        let c = FirstPageCase {
            i,
            layout: l,
            picture,
            got,
            drawn: d,
        };
        if let Err(e) = judge_line(line, &c, &fp, &mut bad) {
            bad.push(e);
        }
        judged = judged.saturating_add(1);
    }
    if judged == 0 {
        return Err(format!("{line:?}: fp-input.json has no first-page layout"));
    }
    if bad.is_empty() {
        Ok(())
    } else {
        Err(format!("hooks block, {line:?}:\n{}", bad.join("\n")))
    }
}
