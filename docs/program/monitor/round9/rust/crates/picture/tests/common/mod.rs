//! Shared by the oracle tests of the layout units. Runs the Rust layout on every layout of `oracle/expected/input.json`,
//! puts its result in the normal form of `oracle/common.mjs` (nodes with their elements, lines, over, places, header),
//! and compares the part a unit owns with what draw.js returned (`oracle/expected/<group>.json`). Numbers agree to
//! 1e-6 (relative above 1); strings exactly; a number written as a string on one side is read as a number.
//!
//! Run the unit's oracle first: `node crates/picture/oracle/<group>.mjs`.

use picture::layout::draw::{Decoded, Element, Layer};
use picture::layout::hits::{Bounds, BoxKind};
use picture::layout::input::{Config, Day, FileFacts, Memory, State};
use picture::layout::text::ApproxMeasure;
use picture::layout::{Ctx, Picture, layout_picture};
use serde::Deserialize;
use serde::de::DeserializeOwned;
use serde_json::{Map, Value, json};
use std::path::Path;

/// `expected/input.json`.
#[derive(Deserialize)]
pub struct Inputs {
    pub day: Day,
    pub files: FileFacts,
    pub layouts: Vec<LayoutIn>,
}

/// One layout's configuration and state.
#[derive(Deserialize)]
pub struct LayoutIn {
    pub cfg: Config,
    pub state: State,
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

/// Compares one unit's part of every layout it covers; `Err` lists the first differences.
pub fn check_group(group: &str) -> Result<(), String> {
    let inputs: Inputs = read_json("input.json")?;
    let expected: Value = read_json(&format!("{group}.json"))?;
    let mut got = Vec::new();
    for l in &inputs.layouts {
        let ctx = Ctx {
            day: &inputs.day,
            state: &l.state,
            cfg: &l.cfg,
            files: &inputs.files,
            measure: &ApproxMeasure,
        };
        let mut mem = Memory::default();
        let p = layout_picture(&ctx, &mut mem).map_err(|e| e.to_string())?;
        got.push(picture_json(&p)?);
    }
    let mut bad = Vec::new();
    let entries = expected
        .get("layouts")
        .and_then(Value::as_array)
        .ok_or("no layouts in the expected file")?;
    for e in entries {
        let i = e
            .get("i")
            .and_then(Value::as_u64)
            .and_then(|i| usize::try_from(i).ok())
            .ok_or("an entry without i")?;
        let g = got
            .get(i)
            .ok_or_else(|| format!("layout {i} is not in input.json"))?;
        let at = format!("layout {i}");
        same(
            &e.get("missing").cloned().unwrap_or(Value::Null),
            &g.get("missing").cloned().unwrap_or(Value::Null),
            &format!("{at} missing"),
            &mut bad,
        );
        if let Some(n) = e.get("nodes") {
            let prefixes = n
                .get("prefixes")
                .and_then(Value::as_array)
                .cloned()
                .unwrap_or_default();
            let mine: Vec<Value> = g
                .get("nodes")
                .and_then(Value::as_array)
                .map(|ns| {
                    ns.iter()
                        .filter(|x| {
                            x.get("k")
                                .and_then(Value::as_str)
                                .is_some_and(|k| matches_prefix(k, &prefixes))
                        })
                        .cloned()
                        .collect()
                })
                .unwrap_or_default();
            same(
                n.get("items").unwrap_or(&Value::Null),
                &Value::Array(mine),
                &format!("{at} nodes"),
                &mut bad,
            );
        }
        if let Some(Value::Object(fields)) = e.get("fields") {
            for (path, want) in fields {
                same(want, &at_path(g, path), &format!("{at} {path}"), &mut bad);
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
                &mut bad,
            );
        }
        if let Some(o) = e.get("over") {
            same(
                o.get("items").unwrap_or(&Value::Null),
                g.get("over").unwrap_or(&Value::Null),
                &format!("{at} over"),
                &mut bad,
            );
        }
    }
    if bad.is_empty() {
        Ok(())
    } else {
        let more = bad.len().saturating_sub(12);
        bad.truncate(12);
        Err(format!(
            "{group}: {} differences from draw.js (first shown, {more} more):\n{}",
            bad.len().saturating_add(more),
            bad.join("\n")
        ))
    }
}
