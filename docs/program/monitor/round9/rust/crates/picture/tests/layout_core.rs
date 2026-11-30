//! Oracle test of unit l2-layout-core: the header facts of every layout, and `partIsFile`, `partHasFile` and
//! `quietGaps` on the whole day (`oracle/core.mjs`). Run `node crates/picture/oracle/core.mjs` first.

mod common;

use picture::layout::parts::{part_has_file, part_is_file, quiet_gaps};
use serde_json::Value;

#[test]
fn core_matches_draw_js_on_every_layout() -> Result<(), String> {
    common::check_group("core")
}

fn ids(v: &Value, key: &str) -> Vec<String> {
    v.get(key)
        .and_then(Value::as_array)
        .map(|a| {
            a.iter()
                .filter_map(Value::as_str)
                .map(str::to_string)
                .collect()
        })
        .unwrap_or_default()
}

#[test]
fn part_helpers_match_draw_js_on_every_part() -> Result<(), String> {
    let inputs: common::Inputs = common::read_json("input.json")?;
    let want: Value = common::read_json("core-day.json")?;
    let (is_file, has_file) = (ids(&want, "isFile"), ids(&want, "hasFile"));
    let wrong: Vec<String> = ids(&want, "ids")
        .into_iter()
        .filter(|id| {
            let p = inputs.day.parts.get(id);
            part_is_file(p) != is_file.contains(id) || part_has_file(p) != has_file.contains(id)
        })
        .collect();
    if wrong.is_empty() {
        Ok(())
    } else {
        Err(format!(
            "partIsFile or partHasFile differ for {}",
            wrong.join(", ")
        ))
    }
}

#[test]
fn quiet_gaps_match_draw_js() -> Result<(), String> {
    let inputs: common::Inputs = common::read_json("input.json")?;
    let want: Value = common::read_json("core-day.json")?;
    let q = quiet_gaps(&inputs.day, 30.0);
    let got = serde_json::json!({
        "gaps": q.gaps.iter().map(|g| serde_json::json!({ "from": g.from, "to": g.to })).collect::<Vec<_>>(),
        "end": q.end,
    });
    let mut bad = Vec::new();
    common::same(
        want.get("quiet").unwrap_or(&Value::Null),
        &got,
        "quietGaps",
        &mut bad,
    );
    if bad.is_empty() {
        Ok(())
    } else {
        Err(bad.join(
            "
",
        ))
    }
}
