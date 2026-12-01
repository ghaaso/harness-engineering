//! Shared by the oracle tests of the layout units. Runs the Rust layout on the layouts of the oracle's input files, puts
//! its result in the normal form of `oracle/common.mjs` (nodes with their elements, lines, over, places, header), and
//! compares the part a unit owns with what draw.js returned. Numbers agree to 1e-6 (relative above 1); strings exactly;
//! a number written as a string on one side is read as a number.
//!
//! Two sets of cases (fp-B7, PLAN.md step 7.9):
//! - The first page (level 0) of the units whose cases fp-B3 remade (tree, cards, lines, whole, group): draw.js run on
//!   the first-page oracle's data with its starters and statuses, `expected/fp-input.json` and `fp-<group>.json`
//!   (`oracle/fp.mjs`). The Rust layout is given the same day and state, and each session's starter and status as the
//!   oracle's facts (`fp-input.json` `facts`), which is what the reader hands the page. The hooks are one block there,
//!   which no JavaScript draws (fp-B3 made no hooks file): the block is judged by the SRS lines he approved for it
//!   ([`BlockLine`]), never by the program's own output.
//! - Every other layout: the round8 cases, `input.json` and `<group>.json`, as before. The units with no remade cases
//!   (core, files, helpers, tracks) are judged on every layout of `input.json`, the first page included, as before.
//!
//! Run the unit's oracle first: `node crates/picture/oracle/<group>.mjs` (and `node crates/picture/oracle/fp.mjs`).

use picture::layout::draw::{Decoded, Element, Layer, mark_class};
use picture::layout::hits::{Bounds, BoxKind};
use picture::layout::input::{Config, Day, FileFacts, Level, Memory, State};
use picture::layout::text::ApproxMeasure;
use picture::layout::{Ctx, Picture, layout_picture};
use picture::logic::views::View;
use serde::de::{DeserializeOwned, Error as _};
use serde::{Deserialize, Deserializer};
use serde_json::{Map, Value, json};
use std::path::Path;
use truth::{Basis, Known, Starter, Status, Statement};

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
    if let Some(rw) = v.get_mut("rw").filter(|rw| rw.as_array().is_some_and(Vec::is_empty)) {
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
            let len = pairs.iter().map(|(i, _)| i.saturating_add(1)).max().unwrap_or(0);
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

/// `fp-input.json`, each layout's sessions given their starter and status from the oracle's facts.
pub fn first_page_inputs() -> Result<FirstPageInputs, String> {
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

    /// `v` without the hooks part, for the fields `whole` compares.
    fn strip(path: &str, v: &Value) -> Value {
        match (path, v) {
            ("anchors", Value::Object(m)) => {
                let mut m = m.clone();
                m.remove("hook");
                Value::Object(m)
            }
            ("boxes", Value::Array(items)) => Value::Array(
                items
                    .iter()
                    .filter(|b| b.get("k").and_then(Value::as_str) != Some("h"))
                    .cloned()
                    .collect(),
            ),
            ("keep", _) => Value::Null,
            _ => v.clone(),
        }
    }
}

/// Compares one expected entry with the Rust result `g`; `hooks` leaves the hooks part out (the first page's whole).
fn judge_entry(e: &Value, g: &Value, at: &str, hooks: Option<&HooksPart>, bad: &mut Vec<String>) {
    same(
        &e.get("missing").cloned().unwrap_or(Value::Null),
        &g.get("missing").cloned().unwrap_or(Value::Null),
        &format!("{at} missing"),
        bad,
    );
    if let Some(n) = e.get("nodes") {
        let prefixes = n
            .get("prefixes")
            .and_then(Value::as_array)
            .cloned()
            .unwrap_or_default();
        let outside = |x: &&Value| hooks.is_none_or(|h| !h.holds(x));
        let want: Vec<Value> = n
            .get("items")
            .and_then(Value::as_array)
            .map(|ns| {
                ns.iter()
                    .filter(|x| hooks.is_none() || !is_wall_or_hook(x))
                    .cloned()
                    .collect()
            })
            .unwrap_or_default();
        let mine: Vec<Value> = g
            .get("nodes")
            .and_then(Value::as_array)
            .map(|ns| {
                ns.iter()
                    .filter(|x| matches_prefix(key_of(x), &prefixes))
                    .filter(outside)
                    .cloned()
                    .collect()
            })
            .unwrap_or_default();
        same(
            &Value::Array(want),
            &Value::Array(mine),
            &format!("{at} nodes"),
            bad,
        );
    }
    if let Some(Value::Object(fields)) = e.get("fields") {
        for (path, want) in fields {
            let got = at_path(g, path);
            let (want, got) = match hooks {
                Some(_) => (HooksPart::strip(path, want), HooksPart::strip(path, &got)),
                None => (want.clone(), got),
            };
            same(&want, &got, &format!("{at} {path}"), bad);
        }
    }
    if let Some(l) = e.get("lines") {
        let want = l
            .get("items")
            .and_then(Value::as_array)
            .cloned()
            .unwrap_or_default();
        let mine = g
            .get("lines")
            .and_then(Value::as_array)
            .cloned()
            .unwrap_or_default();
        let full = l.get("mode").and_then(Value::as_str) != Some("prefix");
        let head: Vec<Value> = if full {
            want
        } else {
            want.into_iter().take(mine.len()).collect()
        };
        same(
            &Value::Array(head),
            &Value::Array(mine),
            &format!("{at} lines"),
            bad,
        );
    }
    if let Some(o) = e.get("over") {
        same(
            o.get("items").unwrap_or(&Value::Null),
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

/// Judges the entries of `expected` whose layout `pick` takes; gives how many were judged.
fn judge_file(
    (day, files, layouts): (&Day, &FileFacts, &[LayoutIn]),
    expected: &Value,
    pick: impl Fn(&Config) -> bool,
    first_page_whole: bool,
    (name, bad): (&str, &mut Vec<String>),
) -> Result<usize, String> {
    let mut judged = 0_usize;
    for (i, e) in entries(expected)? {
        let l = layouts
            .get(i)
            .ok_or_else(|| format!("layout {i} is not in {name}"))?;
        if !pick(&l.cfg) {
            continue;
        }
        let g = picture_json(&lay(day, files, l)?)?;
        let hooks = first_page_whole.then(|| HooksPart::of(&g));
        judge_entry(e, &g, &format!("{name} layout {i}"), hooks.as_ref(), bad);
        judged = judged.saturating_add(1);
    }
    Ok(judged)
}

/// What judges a unit's first-page (level-0) layouts.
enum FirstPage {
    /// fp-B3's remade cases: `fp-<group>.json` on `fp-input.json`.
    Remade,
    /// The hooks, which fp-B3 could not remake: the block's SRS lines ([`BlockLine`]).
    HooksBlock,
    /// No first-page case was remade for the unit: the round8 cases judge level 0 as every other level.
    Round8,
}

/// The units whose cases `oracle/fp.mjs` remade (its `PICK`), and the hooks.
fn first_page_of(group: &str) -> FirstPage {
    match group {
        "tree" | "cards" | "lines" | "whole" | "group" => FirstPage::Remade,
        "hooks" => FirstPage::HooksBlock,
        _ => FirstPage::Round8,
    }
}

/// Compares one unit's part of every layout it covers; `Err` lists the first differences. The first page is judged by
/// fp-B3's remade cases or by the hooks block's SRS lines where the unit has them, every other layout by the round8 cases.
pub fn check_group(group: &str) -> Result<(), String> {
    let first = first_page_of(group);
    let inputs: Inputs = read_json("input.json")?;
    let expected: Value = read_json(&format!("{group}.json"))?;
    let mut bad = Vec::new();
    let round8 = |cfg: &Config| matches!(first, FirstPage::Round8) || cfg.level != Level::All;
    let mut judged = judge_file(
        (&inputs.day, &inputs.files, &inputs.layouts),
        &expected,
        round8,
        false,
        ("input.json", &mut bad),
    )?;
    if matches!(first, FirstPage::Remade) {
        let fp = first_page_inputs()?;
        let remade: Value = read_json(&format!("fp-{group}.json"))?;
        judged = judged.saturating_add(judge_file(
            (&fp.day, &fp.files, &fp.layouts),
            &remade,
            |cfg| cfg.level == Level::All,
            group == "whole",
            ("fp-input.json", &mut bad),
        )?);
    }
    if matches!(first, FirstPage::HooksBlock) || group == "whole" {
        for line in BLOCK_LINES {
            if let Err(e) = hooks_block(line) {
                bad.push(e);
            }
        }
    }
    if judged == 0 {
        return Err(format!("{group}: no layout judged"));
    }
    if bad.is_empty() {
        return Ok(());
    }
    // where the differences are: per input file and level of the layout
    let mut whereabouts: Vec<(String, usize)> = Vec::new();
    for b in &bad {
        let mut words = b.split_whitespace();
        let place = match (words.next(), words.next(), words.next()) {
            (Some(file), Some("layout"), Some(i)) => {
                let layouts = if file == "input.json" { &inputs.layouts } else { &[][..] };
                let level = i
                    .parse::<usize>()
                    .ok()
                    .and_then(|i| layouts.get(i))
                    .map_or_else(String::new, |l| format!(" level {:?}", l.cfg.level));
                format!("{file}{level}")
            }
            _ => "hooks block".to_string(),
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
        .map(|ns| ns.iter().filter(|n| !is_wall_or_hook(n) && part.holds(n)).collect())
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
            let act = b.node.get("act").and_then(Value::as_str).unwrap_or_default();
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
            let want = pair_ids(c.drawn.get("fields").and_then(|f| f.get("anchors")).and_then(|a| a.get("hook")));
            if want.is_empty() {
                return Err(format!("{at}: draw.js anchors no hook at this layout"));
            }
            let got = &c.picture.anchors.hook;
            for id in &want {
                if !got.iter().any(|(g, _)| g == id) {
                    bad.push(format!("{at}: hook {id} has no anchor, so its arrows land nowhere"));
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
            let want = pair_ids(c.drawn.get("fields").and_then(|f| f.get("anchors")).and_then(|a| a.get("hook")));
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
                .ok_or_else(|| format!("{at}: fp-input.json has no Hooks view beside this layout"))?;
            let g = picture_json(&lay(&fp.day, &fp.files, hooks_view)?)?;
            let drawn: Vec<&str> = g
                .get("nodes")
                .and_then(Value::as_array)
                .map(|ns| ns.iter().map(key_of).collect())
                .unwrap_or_default();
            for id in &want {
                if !drawn.contains(&format!("h:{id}").as_str()) {
                    bad.push(format!("{at}: hook {id} is not drawn in the Hooks view one opening away"));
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
                    bad.push(format!("{at}: the block does not say {n} {word}; it says {said:?}"));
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
                    bad.push(format!("{at}: {t:?} is marked {:?}, the weakest fact under it is not", s.mark));
                }
                let class = class_of_text(&b.node, t).unwrap_or_default();
                let wanted = mark_class(s.mark);
                if wanted.is_some_and(|w| !class.split(' ').any(|x| x == w)) {
                    bad.push(format!("{at}: {t:?} is {:?} and drawn with class {class:?}", s.mark));
                }
            }
        }
        BlockLine::ReadTimeNotKnown => {
            let b = the_block(c)?;
            let mut said = Vec::new();
            texts(&b.node, &mut said);
            let read: Vec<&String> = said.iter().filter(|t| t.contains("read")).collect();
            if read.is_empty() {
                bad.push(format!("{at}: the block does not say when the hooks were read; it says {said:?}"));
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
    let fp = first_page_inputs()?;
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
