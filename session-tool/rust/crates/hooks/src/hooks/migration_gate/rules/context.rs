//! The JavaScript's `contextBlock()`: the floors of SRS.md and the rules of FAILURE-MODES.md, read from the files at
//! each call, under two fixed lines.

use super::text::{add, after, chars, find, line_start, one_line, skip, squeeze, text};
use crate::shared::js;
use std::path::Path;

const MIG: &str = "docs/program/monitor/round9/migration";

/// The file's text, or empty (the JavaScript's `read(p)`).
pub(super) fn read(p: &Path) -> String {
    std::fs::read(p)
        .map(|b| String::from_utf8_lossy(&b).into_owned())
        .unwrap_or_default()
}

/// `\s*([\s\S]*?)(?=END)` from `from`: the group's bounds, with the white space taken greedily first.
fn field(c: &[char], from: usize, ends: &[&str]) -> Option<(usize, usize)> {
    let wend = skip(c, from, js::is_space);
    let mut split = wend;
    loop {
        if let Some(i) =
            (split..c.len()).find(|&i| ends.iter().any(|e| super::text::starts(c, i, e, false)))
        {
            return Some((split, i));
        }
        if split == from {
            return None;
        }
        split = split.saturating_sub(1);
    }
}

/// `[\s\S]*?LABEL` then [`field`]: the first label at or after `from` whose field ends.
fn labelled(c: &[char], from: usize, label: &str, ends: &[&str]) -> Option<(usize, usize)> {
    let mut at = from;
    while let Some(f) = find(c, at, label) {
        if let Some(r) = field(c, add(f, label.chars().count()), ends) {
            return Some(r);
        }
        at = add(f, 1);
    }
    None
}

/// One match of `\*\*(R-\d{3})\s+([^*]+?)\.?\*\*[\s\S]*?\n- Floor:\s*([\s\S]*?)(?=\n- |\n\n)` at `s`.
fn floor_at(c: &[char], s: usize) -> Option<(String, String, String, usize)> {
    let j = after(c, s, "**R-", false)?;
    let d = skip(c, j, |x| x.is_ascii_digit());
    if d.checked_sub(j) < Some(3) {
        return None;
    }
    let d = add(j, 3);
    let ws = skip(c, d, js::is_space);
    if ws == d {
        return None;
    }
    // `\s+` backs off one character at a time until the lazy name finds its closing `**`.
    let mut p = ws;
    while p > d {
        let mut q = add(p, 1);
        let mut found = None;
        if c.get(p).is_some_and(|&x| x != '*') {
            while q <= c.len() {
                if let Some(e) = after(c, q, ".**", false).or_else(|| after(c, q, "**", false)) {
                    found = Some((q, e));
                    break;
                }
                if c.get(q).is_none_or(|&x| x == '*') {
                    break;
                }
                q = add(q, 1);
            }
        }
        if let Some((q, e)) = found {
            let (g3s, g3e) = labelled(c, e, "\n- Floor:", &["\n- ", "\n\n"])?;
            return Some((
                text(c, s.saturating_add(2), d),
                text(c, p, q),
                text(c, g3s, g3e),
                g3e,
            ));
        }
        p = p.saturating_sub(1);
    }
    None
}

/// One match of `^\|\s*(R-0[67]\d)\s*\|\s*([^|]+)\|` (`m`) at the line start `s`.
fn never_at(c: &[char], s: usize) -> Option<(String, String, usize)> {
    let j = skip(c, after(c, s, "|", false)?, js::is_space);
    let k = after(c, j, "R-0", false)?;
    if !c.get(k).is_some_and(|&x| x == '6' || x == '7')
        || !c.get(add(k, 1)).is_some_and(char::is_ascii_digit)
    {
        return None;
    }
    let idend = add(k, 2);
    let bar = skip(c, idend, js::is_space);
    let w0 = after(c, bar, "|", false)?;
    let w = skip(c, w0, js::is_space);
    let close = (w..c.len()).find(|&i| c.get(i) == Some(&'|'))?;
    let start = if close > w {
        w
    } else if w > w0 {
        w.saturating_sub(1)
    } else {
        return None;
    };
    Some((text(c, j, idend), text(c, start, close), add(close, 1)))
}

/// One match of `^### (FM-\d{2}) ([^\n]+)[\s\S]*?\n- \*\*Rule:\*\*\s*([\s\S]*?)(?=\n- \*\*|\n#)` at the line start
/// `s`.
fn rule_at(c: &[char], s: usize) -> Option<(String, String, String, usize)> {
    let j = after(c, s, "### FM-", false)?;
    let two = c.get(j).is_some_and(char::is_ascii_digit)
        && c.get(add(j, 1)).is_some_and(char::is_ascii_digit);
    let k = after(c, add(j, 2), " ", false).filter(|_| two)?;
    let e = skip(c, k, |x| x != '\n');
    if e == k {
        return None;
    }
    let (g3s, g3e) = labelled(c, e, "\n- **Rule:**", &["\n- **", "\n#"])?;
    Some((
        text(c, add(s, 4), add(j, 2)),
        text(c, k, e),
        text(c, g3s, g3e),
        g3e,
    ))
}

/// The floor lines of SRS.md: `R-nnn name: floor`, then the "never again" line.
fn floors(srs: &str) -> Vec<String> {
    let c = chars(srs);
    let mut out = Vec::new();
    let mut i = 0;
    while i < c.len() {
        match floor_at(&c, i) {
            Some((id, name, floor, end)) => {
                let f = squeeze(&floor);
                let f = [" Today:", " Today,", " (today"]
                    .iter()
                    .filter_map(|m| f.find(m))
                    .min()
                    .and_then(|n| f.get(..n))
                    .unwrap_or(&f)
                    .to_owned();
                out.push(format!(
                    "{id} {}: {}",
                    one_line(&name, 50),
                    one_line(&f, 150)
                ));
                i = end;
            }
            None => i = add(i, 1),
        }
    }
    let mut never = Vec::new();
    let mut i = 0;
    while i < c.len() {
        match line_start(&c, i).then(|| never_at(&c, i)).flatten() {
            Some((id, name, end)) => {
                never.push(format!("{id} {}", one_line(&name, 70)));
                i = end;
            }
            None => i = add(i, 1),
        }
    }
    if !never.is_empty() {
        out.push(format!(
            "Never again (floor: none on the screen): {}",
            never.join("; ")
        ));
    }
    out
}

/// The rule lines of FAILURE-MODES.md: `FM-nn name: rule`.
fn rules(fm: &str) -> Vec<String> {
    let c = chars(fm);
    let mut out = Vec::new();
    let mut i = 0;
    while i < c.len() {
        match line_start(&c, i).then(|| rule_at(&c, i)).flatten() {
            Some((id, name, rule, end)) => {
                out.push(format!(
                    "{id} {}: {}",
                    one_line(&name, 60),
                    one_line(&rule, 200)
                ));
                i = end;
            }
            None => i = add(i, 1),
        }
    }
    out
}

/// The JavaScript's `contextBlock()` for the clone `root`.
pub(super) fn block(root: &Path) -> String {
    let srs = read(&root.join(MIG).join("SRS.md"));
    let fm = read(&root.join(MIG).join("FAILURE-MODES.md"));
    let floors = floors(&srs);
    let rules = rules(&fm);
    let mut lines = vec![
        format!(
            "MIGRATION-GATE-CONTEXT (the migration hook, .claude/hooks/migration-gate.mjs). You work on the session tool's move to Rust. \
             His words: the result must be the same thing as now, possibly better; no floor may fall, anything above passes. \
             Done means `node {MIG}/checks/run.mjs --level <n>` exits 0 as this hook runs it at commit, never a helper's word (U-11). \
             Before writing code read SRS.md, CHECKS.md, FAILURE-MODES.md, your step's row of PLAN.md and its skill files."
        ),
        super::data("REFUSES").concat(),
        format!(
            "Floors (SRS.md; the numbers are in SRS.md and CHECKS.md), {}:",
            floors.len()
        ),
    ];
    lines.extend(floors);
    lines.push(format!(
        "Failure-mode rules (FAILURE-MODES.md), {}:",
        rules.len()
    ));
    lines.extend(rules);
    lines.join("\n")
}
