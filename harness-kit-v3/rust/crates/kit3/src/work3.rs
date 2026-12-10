//! The worker's fixed form and its answers (D111: "returns a change, or the words 'cannot from this: I need X'", or
//! "the template is wrong or silent here").
//!
//! The form uses plain markers, not json: Go code inside a json string came back with raw tabs and broke the form in
//! kit2's runs (step 2's r01; `3-answer-form`).

/// What every worker is told about its answer (the root of the prefix, D112).
pub(crate) const WORKER_FORM: &str = "You write one place of a Go codebase: one function, method, type, constant or variable. \
You are given the request, the template (everything several places must agree on), the signatures around your place, and your \
place's current text last. You have no tools and see nothing else.

Answer in exactly one of these three forms, and nothing else.

1. The place written:
ANSWER: change
<<<TEXT
the new full text of the place: the whole Go item from its first keyword (func, type, const, var) to its end; no doc comment, no package line, no imports
TEXT>>>

2. Text you were not given and must read to write the place:
ANSWER: need
WHAT:
one exact Go name per line (a function, method as Type.Method, type, constant or variable)

3. The template is wrong, or silent about something this place must decide with other places:
ANSWER: template
WHAT:
what is missing or wrong, in one or two sentences

Rules. Write only this place. Change no name, signature or exported shape unless the template lists that change. A program \
fixes the imports. Do not guess a name you were not shown: ask for it with form 2. If the place needs no change, give form 1 \
with its text unchanged. To delete the place, give form 1 with nothing between the markers.";

/// A worker's answer.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum Answer {
    /// The place's new text (empty: delete it).
    Change(String),
    /// Names it needs.
    Need(Vec<String>),
    /// What the template lacks.
    Template(String),
    /// Not in the form.
    Bad(String),
}

impl Answer {
    /// The kind, for the kept facts.
    pub(crate) const fn kind(&self) -> &'static str {
        match self {
            Self::Change(_) => "change",
            Self::Need(_) => "need",
            Self::Template(_) => "template",
            Self::Bad(_) => "bad form",
        }
    }
}

/// Reads an answer.
pub(crate) fn parse(text: &str) -> Answer {
    let Some(pos) = text.rfind("ANSWER:") else { return Answer::Bad("no `ANSWER:` line".to_owned()) };
    let rest = text.get(pos..).unwrap_or_default();
    let kind = rest.lines().next().unwrap_or_default().trim_start_matches("ANSWER:").trim().to_lowercase();
    let what = || -> String {
        rest.split_once("WHAT:").map(|(_, w)| w.trim().to_owned()).unwrap_or_default()
    };
    match kind.as_str() {
        "change" => {
            let Some((_, after)) = rest.split_once("<<<TEXT") else { return Answer::Bad("no `<<<TEXT` marker".to_owned()) };
            let Some((body, _)) = after.rsplit_once("TEXT>>>") else { return Answer::Bad("no `TEXT>>>` marker".to_owned()) };
            let mut b = body.trim_matches('\n').to_owned();
            // A fence the model put inside the markers.
            if b.trim_start().starts_with("```") {
                let lines: Vec<&str> = b.lines().collect();
                let inner: Vec<&str> = lines.iter().skip(1).take_while(|l| !l.trim_start().starts_with("```")).copied().collect();
                b = inner.join("\n");
            }
            Answer::Change(b)
        }
        "need" => {
            let names: Vec<String> = what()
                .lines()
                .map(|l| l.trim().trim_start_matches(['-', '*', ' ']).trim_matches('`').trim().to_owned())
                .filter(|l| !l.is_empty())
                .collect();
            if names.is_empty() { Answer::Bad("a need with no names".to_owned()) } else { Answer::Need(names) }
        }
        "template" => Answer::Template(what()),
        other => Answer::Bad(format!("unknown answer `{other}`")),
    }
}

/// The message to a worker: its place last (D112), after any tail (needs answered, a failing output).
/// `item` names the place (`func Service.Price`); a new place has no text to show it (NOTES.md item 44).
pub(crate) fn place_message(file: &str, line: usize, item: &str, current: &str, around: &str, tail: &str) -> String {
    if current.is_empty() {
        let mut s = String::new();
        if !around.is_empty() {
            s.push_str(&format!("The signatures around your place (exact, made by a program):\n{around}\n"));
        }
        if !tail.is_empty() {
            s.push_str(&format!("{tail}\n\n"));
        }
        s.push_str(&format!("Your place: the new `{item}` in `{file}`. It does not exist yet: write it whole, from its entry in the template.\n\nAnswer in the form."));
        return s;
    }
    let now = format!("```go\n{current}\n```");
    let mut s = String::new();
    if !around.is_empty() {
        s.push_str(&format!("The signatures around your place (exact, made by a program):\n{around}\n"));
    }
    if !tail.is_empty() {
        s.push_str(&format!("{tail}\n\n"));
    }
    s.push_str(&format!("Your place: `{file}` line {line}. Its current text:\n{now}\n\nAnswer in the form."));
    s
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn answers_are_read() {
        let a = parse("ok\nANSWER: change\n<<<TEXT\nfunc A() int {\n\treturn 2\n}\nTEXT>>>\n");
        assert_eq!(a, Answer::Change("func A() int {\n\treturn 2\n}".to_owned()));
        let f = parse("ANSWER: change\n<<<TEXT\n```go\nfunc A() {}\n```\nTEXT>>>");
        assert_eq!(f, Answer::Change("func A() {}".to_owned()));
        assert_eq!(parse("ANSWER: need\nWHAT:\n- `prices.Engine`\nQuote\n"), Answer::Need(vec!["prices.Engine".to_owned(), "Quote".to_owned()]));
        assert_eq!(parse("ANSWER: template\nWHAT:\nno name for the new field"), Answer::Template("no name for the new field".to_owned()));
        assert!(matches!(parse("hello"), Answer::Bad(_)));
        assert_eq!(parse("ANSWER: change\n<<<TEXT\nTEXT>>>"), Answer::Change(String::new()));
        // A new place is named, since it has no text yet (NOTES.md item 44); an existing one reads as before.
        let m = place_message("brain/registry.go", 0, "func priceModel", "", "", "");
        assert!(m.contains("the new `func priceModel` in `brain/registry.go`") && !m.contains("line 0"), "{m}");
        assert_eq!(place_message("a.go", 3, "func A", "func A() {}", "", ""), "Your place: `a.go` line 3. Its current text:\n```go\nfunc A() {}\n```\n\nAnswer in the form.");
    }
}
