//! `__tool.statements()` (R-090, C-090): every statement the page makes on the last frame, with its mark (the weakest
//! basis under it) and the records under it, so the check can list each with its record and fail one without.
//! JSON: `[{"text", "how" and "mark": "recorded" | "worked out" | "not known", "record"?, "under": [{"how", "value",
//! "place" | "rule" | "why"}], "about"?: {"session", "fact": "starter" | "status", "value"?}}]`: the serde form of
//! `truth::Statement`, plus `how` (the mark under the name `checks/truth.mjs` reads) and `record` (the records under it
//! in words, `text::record_words`). A statement with nothing under it has no `record` and an empty `under`: it is
//! listed, and C-090 fails it. `about` is there when the statement says a session's starter (a line) or status (a word
//! or a mark); its `value` only when that fact is known, so C-090 judges the planted cases on the page.

use picture::layout::text::record_words;
use serde_json::{Map, Value};
use truth::Statement;
use wasm_bindgen::prelude::*;

/// One statement as a JSON object.
fn statement_value(st: &Statement) -> Value {
    let mut o = match serde_json::to_value(st) {
        Ok(Value::Object(o)) => o,
        Ok(_) | Err(_) => {
            // Its records could not be written: list the text and its mark with no record, so C-090 fails it.
            let mut o = Map::new();
            o.insert("text".to_string(), Value::String(st.text.clone()));
            o.insert(
                "mark".to_string(),
                Value::String(st.mark.word().to_string()),
            );
            o.insert("under".to_string(), Value::Array(Vec::new()));
            return with_how(o, None);
        }
    };
    o.insert(
        "mark".to_string(),
        Value::String(st.mark.word().to_string()),
    );
    with_how(o, record_words(&st.under))
}

/// Adds `how` (the mark) and, when there is one, `record`.
fn with_how(mut o: Map<String, Value>, record: Option<String>) -> Value {
    let how = o.get("mark").cloned().unwrap_or(Value::Null);
    o.insert("how".to_string(), how);
    if let Some(r) = record {
        o.insert("record".to_string(), Value::String(r));
    }
    Value::Object(o)
}

/// The statements as a JSON list.
#[must_use]
pub fn statements_value<'a>(list: impl IntoIterator<Item = &'a Statement>) -> Value {
    Value::Array(list.into_iter().map(statement_value).collect())
}

/// The statements as JSON text.
#[must_use]
pub fn statements_json<'a>(list: impl IntoIterator<Item = &'a Statement>) -> String {
    statements_value(list).to_string()
}

/// A screen's statements as a JSON list (`screen(name, args)`, R-090): each as [`statements_value`] writes it, plus
/// `says` (its text, the name the screens oracle reads) and `quote` (true when it is a session's own words,
/// `picture::screens::is_quote`).
#[must_use]
pub fn screen_value<'a>(list: impl IntoIterator<Item = &'a Statement>) -> Value {
    Value::Array(
        list.into_iter()
            .map(|st| {
                let mut v = statement_value(st);
                if let Some(o) = v.as_object_mut() {
                    o.insert("says".to_string(), Value::String(st.text.clone()));
                    o.insert(
                        "quote".to_string(),
                        Value::Bool(picture::screens::is_quote(st)),
                    );
                }
                v
            })
            .collect(),
    )
}

/// `__tool.statements()`: the statements of the last layout drawn: the picture's, the header's counts and the asks
/// the answer sheet quotes (`Glue::statements`), each with its mark and records.
///
/// # Errors
/// A JavaScript error value when the statements cannot be written.
#[wasm_bindgen]
pub fn statements() -> Result<String, JsError> {
    super::GLUE.with(|g| {
        g.try_borrow()
            .map(|g| statements_json(g.statements()))
            .map_err(|e| JsError::new(&format!("statements: the page is busy ({e})")))
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use truth::{Known, Place, Rule, Starter, Status, Why};

    fn parse(list: &[Statement]) -> Result<Vec<Value>, String> {
        match serde_json::from_str::<Value>(&statements_json(list)).map_err(|e| e.to_string())? {
            Value::Array(a) => Ok(a),
            other => Err(format!("not a list: {other}")),
        }
    }

    fn field<'a>(v: &'a Value, k: &str) -> Option<&'a str> {
        v.get(k).and_then(Value::as_str)
    }

    #[test]
    fn every_statement_is_listed_with_its_records() -> Result<(), String> {
        let line = Place::SessionLine {
            file: "a.jsonl".to_string(),
            line: 4,
        };
        let list = vec![
            Statement::new("Kit build", vec![Known::recorded((), line)]),
            Statement::new("waits for you", vec![Known::worked_out((), Rule::AskedYou)]),
            Statement::new("not known", vec![Known::not_known(Why::NoStarterRecord)]),
        ];
        let got = parse(&list)?;
        assert_eq!(got.len(), 3);
        let words: Vec<_> = got
            .iter()
            .map(|v| (field(v, "text"), field(v, "how"), field(v, "mark")))
            .collect();
        assert_eq!(
            words,
            vec![
                (Some("Kit build"), Some("recorded"), Some("recorded")),
                (
                    Some("waits for you"),
                    Some("worked out"),
                    Some("worked out")
                ),
                (Some("not known"), Some("not known"), Some("not known")),
            ]
        );
        let first = got.first().ok_or("empty")?;
        assert_eq!(field(first, "record"), Some("recorded in a.jsonl, line 4"));
        let under = first
            .get("under")
            .and_then(Value::as_array)
            .ok_or("no under")?;
        assert_eq!(
            under.first().and_then(|u| field(u, "how")),
            Some("recorded")
        );
        assert!(under.first().and_then(|u| u.get("place")).is_some());
        let second = got.get(1).ok_or("short")?;
        assert_eq!(
            field(second, "record"),
            Some("worked out by the rule \"asked you\"")
        );
        let third = got.get(2).ok_or("short")?;
        assert!(
            field(third, "record").is_some_and(|r| r.starts_with("not known: no launch record"))
        );
        Ok(())
    }

    #[test]
    fn a_text_with_nothing_under_it_is_listed_with_no_record() -> Result<(), String> {
        let got = parse(&[Statement::new("20:02 (not known)", Vec::new())])?;
        let only = got.first().ok_or("empty")?;
        assert_eq!(field(only, "text"), Some("20:02 (not known)"));
        assert_eq!(field(only, "how"), Some("not known"));
        assert!(only.get("record").is_none() && only.get("why").is_none());
        assert_eq!(
            only.get("under").and_then(Value::as_array).map(Vec::len),
            Some(0)
        );
        Ok(())
    }

    #[test]
    fn a_statement_about_a_starter_or_status_writes_its_about() -> Result<(), String> {
        let place = Place::SessionLine {
            file: "y1.jsonl".to_string(),
            line: 1,
        };
        let list = vec![
            Statement::new("Y1 started by you", Vec::new())
                .about("y1", &Known::recorded(Starter::You, place)),
            Statement::new("K1", Vec::new()).about(
                "k1",
                &Known::<Starter>::not_known(Why::StarterHasNoFile {
                    id: "x".to_string(),
                }),
            ),
            Statement::new("not known", Vec::new())
                .about("h4", &Known::<Status>::not_known(Why::NoRecord)),
            Statement::new("Kit build", Vec::new()),
        ];
        let got = parse(&list)?;
        let about = |i: usize| got.get(i).and_then(|v| v.get("about")).cloned();
        assert_eq!(
            about(0),
            Some(serde_json::json!({"session": "y1", "fact": "starter", "value": "you"}))
        );
        assert_eq!(
            about(1),
            Some(serde_json::json!({"session": "k1", "fact": "starter"})),
            "a starter not known has no value"
        );
        assert_eq!(
            about(2),
            Some(serde_json::json!({"session": "h4", "fact": "status"})),
            "a status not known has no value"
        );
        assert_eq!(about(3), None, "a statement about no fact writes no about");
        let how: Vec<_> = got.iter().map(|v| field(v, "how")).collect();
        assert_eq!(
            how,
            vec![
                Some("recorded"),
                Some("not known"),
                Some("not known"),
                Some("not known")
            ]
        );
        Ok(())
    }

    #[test]
    fn a_screens_statement_says_its_text_its_mark_and_whether_it_is_quoted() -> Result<(), String> {
        let line = Place::SessionLine {
            file: "a.jsonl".to_string(),
            line: 9,
        };
        let list = vec![
            Statement::new(
                "\u{201c}Tests pass\u{201d}",
                vec![Known::recorded((), line.clone())],
            ),
            Statement::new("3 of 6 steps", vec![Known::recorded((), line)]),
            Statement::new("Tokens: not known", vec![Known::not_known(Why::NotSent)]),
        ];
        let got = match screen_value(&list) {
            Value::Array(a) => a,
            other => return Err(format!("not a list: {other}")),
        };
        let row = |v: &Value| {
            (
                field(v, "says").map(str::to_owned),
                field(v, "how").map(str::to_owned),
                v.get("quote").and_then(Value::as_bool),
                v.get("record").is_some(),
            )
        };
        let rows: Vec<_> = got.iter().map(row).collect();
        let s = |t: &str| Some(t.to_owned());
        assert_eq!(
            rows,
            vec![
                (
                    s("\u{201c}Tests pass\u{201d}"),
                    s("recorded"),
                    Some(true),
                    true
                ),
                (s("3 of 6 steps"), s("recorded"), Some(false), true),
                (s("Tokens: not known"), s("not known"), Some(false), true),
            ]
        );
        Ok(())
    }

    #[test]
    fn no_statements_is_an_empty_list() -> Result<(), String> {
        assert!(parse(&[])?.is_empty());
        Ok(())
    }
}
