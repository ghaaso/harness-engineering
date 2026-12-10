//! Planted faults (D116: "A look counts only with a measured miss share: faults of its kinds are planted at two to five
//! times the rate of real ones, and a look that has caught none in this job counts as absent").
//!
//! A program plants one fault in a passing change's text, each of a kind a reviewer of behaviour should see and that a
//! build does not reject: a comparison turned round, a number moved by one, a boolean flipped, an error check dropped,
//! an arithmetic sign turned. Which kind and where come from a seeded draw (`util::Rng`), so a run can be repeated.

use crate::util::Rng;
use regex::Regex;

/// The kinds, in the order tried.
pub(crate) const KINDS: [&str; 5] = ["comparison", "number", "boolean", "error check", "sign"];

/// A planted fault: its kind, the line it changed (1-based in the text), and the new text.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Planted {
    pub(crate) kind: String,
    pub(crate) line: usize,
    pub(crate) text: String,
}

/// The places in `text` where `kind` can be planted: (byte start, byte end, replacement).
fn sites(text: &str, kind: &str) -> Vec<(usize, usize, String)> {
    let mut out = Vec::new();
    let body_from = text.find('{').unwrap_or(0);
    let pat = match kind {
        "comparison" => r"(==|!=|<=|>=| < | > )",
        "number" => r"\b([0-9]+)\b",
        "boolean" => r"\b(true|false)\b",
        "sign" => r"[A-Za-z0-9_)\]] (\+|-) [A-Za-z0-9_(]",
        _ => "",
    };
    if kind == "error check" {
        let Ok(re) = Regex::new(r"(?m)^[ \t]*if err != nil \{\n[^\n]*return[^\n]*\n[ \t]*\}\n") else { return out };
        for m in re.find_iter(text) {
            if m.start() > body_from {
                out.push((m.start(), m.end(), String::new()));
            }
        }
        return out;
    }
    let Ok(re) = Regex::new(pat) else { return out };
    for c in re.captures_iter(text) {
        let Some(g) = c.get(1) else { continue };
        if g.start() <= body_from || in_string_or_comment(text, g.start()) {
            continue;
        }
        let s = g.as_str();
        let rep = match kind {
            "comparison" => match s {
                "==" => "!=".to_owned(),
                "!=" => "==".to_owned(),
                "<=" => ">".to_owned(),
                ">=" => "<".to_owned(),
                " < " => " >= ".to_owned(),
                _ => " <= ".to_owned(),
            },
            "number" => s.parse::<u64>().map(|n| n.saturating_add(1).to_string()).unwrap_or_default(),
            "boolean" => if s == "true" { "false".to_owned() } else { "true".to_owned() },
            _ => if s == "+" { "-".to_owned() } else { "+".to_owned() },
        };
        if !rep.is_empty() {
            out.push((g.start(), g.end(), rep));
        }
    }
    out
}

/// Whether byte `at` sits in a string literal or a comment on its line (a rough cut: quotes and `//` before it).
fn in_string_or_comment(text: &str, at: usize) -> bool {
    let line_start = text.get(..at).and_then(|t| t.rfind('\n')).map_or(0, |p| p.saturating_add(1));
    let before = text.get(line_start..at).unwrap_or_default();
    before.contains("//") || before.matches('"').count() % 2 == 1 || before.matches('`').count() % 2 == 1
}

/// Plants one fault in `text`, of a kind drawn from those that apply; nothing when none applies.
pub(crate) fn plant(text: &str, rng: &mut Rng) -> Option<Planted> {
    let mut kinds: Vec<&str> = KINDS.to_vec();
    rng.shuffle(&mut kinds);
    for kind in kinds {
        let s = sites(text, kind);
        if s.is_empty() {
            continue;
        }
        let (a, b, rep) = s.get(rng.below(s.len()))?.clone();
        let mut t = String::with_capacity(text.len());
        t.push_str(text.get(..a)?);
        t.push_str(&rep);
        t.push_str(text.get(b..)?);
        let line = text.get(..a)?.matches('\n').count().saturating_add(1);
        return Some(Planted { kind: kind.to_owned(), line, text: t });
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_fault_is_planted_and_differs() {
        let f = "func Price(n int) (int, error) {\n\tv, err := base(n)\n\tif err != nil {\n\t\treturn 0, err\n\t}\n\tif n == 0 {\n\t\treturn 1, nil\n\t}\n\treturn v + 2, nil\n}";
        let mut rng = Rng::new(7);
        let mut kinds = std::collections::BTreeSet::new();
        for _ in 0..40 {
            let p = plant(f, &mut rng);
            assert!(p.is_some());
            if let Some(p) = p {
                assert_ne!(p.text, f);
                kinds.insert(p.kind);
            }
        }
        assert!(kinds.len() >= 4, "{kinds:?}");
        assert_eq!(plant("func A() {}", &mut rng), None);
        assert!(sites("func A() string {\n\treturn \"a == b\"\n}", "comparison").is_empty());
    }
}
