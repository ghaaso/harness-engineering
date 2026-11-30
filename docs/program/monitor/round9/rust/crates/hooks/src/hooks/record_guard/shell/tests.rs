//! The shell reading against its JavaScript (FM-01): `oracle.json` holds what lines 356 to 800 of
//! `.claude/hooks/record-guard.mjs` give on each case, made by `oracle.mjs` with the fake world below built the same
//! way on both sides. No expected value here comes from the Rust.

use super::super::calls::Lang;
use super::super::protect::{Mode, Word};
use super::super::{Call, Refusal};
use super::judge::{Halt, Judge, World};
use super::lexer::{Shell, lex};
use super::text::{Environ, PATHS, PsParams};
use serde_json::{Value, json};
use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};

const ORACLE: &str = include_str!("oracle.json");

fn oracle() -> Value {
    let parsed = serde_json::from_str::<Value>(ORACLE);
    assert!(parsed.is_ok(), "oracle.json does not parse: {parsed:?}");
    parsed.unwrap_or_default()
}

fn cases<'a>(o: &'a Value, key: &str) -> &'a [Value] {
    o.get(key)
        .and_then(Value::as_array)
        .map_or(&[], Vec::as_slice)
}

fn text<'a>(v: &'a Value, key: &str) -> &'a str {
    v.get(key).and_then(Value::as_str).unwrap_or_default()
}

fn shell_of(mode: &str) -> Shell {
    match mode {
        "ps" => Shell::Ps,
        "cmd" => Shell::Cmd,
        _ => Shell::Sh,
    }
}

/// The fake world of `oracle.mjs`: its files, folders, listings and environment, and the calls it records.
struct Fake {
    events: Vec<Vec<String>>,
    files: HashMap<&'static str, &'static str>,
    dirs: HashSet<&'static str>,
    listing: HashMap<&'static str, Vec<&'static str>>,
    env: HashMap<&'static str, &'static str>,
}

impl Fake {
    fn new() -> Self {
        Self {
            events: Vec::new(),
            files: HashMap::from([
                (
                    r"C:\repo\s.sh",
                    "rm C:\\repo\\DENY-in-script\ntouch C:\\repo\\t2",
                ),
                (r"C:\repo\ok.sh", r"rm C:\repo\from-script"),
                (r"C:\repo\c.js", "script code"),
                (r"C:\repo\tools\journal.mjs", "the journal tool"),
                (r"C:\repo\p.ps1", r"Remove-Item C:\repo\ps-target"),
                (r"C:\repo\f1.txt", ""),
                (r"C:\repo\f2.log", ""),
                (r"C:\repo\src\a.txt", ""),
            ]),
            dirs: HashSet::from([r"C:\repo", r"C:\repo\d", r"C:\repo\src", "C:\\repo\\d\\"]),
            listing: HashMap::from([
                (
                    r"C:\repo\.",
                    vec![
                        "a.txt", "B.TXT", "c.log", "d", "x.y.txt", "aa", "a{2}", "[x]", "ab.txt",
                    ],
                ),
                (
                    "C:\\repo\\src\\",
                    vec!["a.txt", "b.md", "Ä.txt", "ä.txt", "\u{1F600}.txt"],
                ),
            ]),
            env: HashMap::from([
                ("HOME", r"C:\Users\u"),
                ("FOO", "envfoo"),
                ("DIRV", r"C:\repo\d"),
            ]),
        }
    }

    fn deny(what: &str, why: String) -> Refusal {
        Refusal {
            what: what.to_owned(),
            why,
        }
    }
}

fn mode_name(mode: Mode) -> &'static str {
    match mode {
        Mode::Overwrite => "overwrite",
        Mode::Append => "append",
        Mode::Delete => "delete",
        Mode::Restore => "restore",
    }
}

fn record_hit(
    f: &mut Fake,
    call: &Call,
    w: &Word,
    mode: &str,
    cwd: &Path,
    verb: &str,
) -> Option<Refusal> {
    f.events.push(vec![
        "hit".to_owned(),
        w.v.clone(),
        w.dynamic.to_string(),
        w.glob.to_string(),
        w.quoted.to_string(),
        mode.to_owned(),
        cwd.to_string_lossy().into_owned(),
        verb.to_owned(),
        call.names_journal.to_string(),
    ]);
    w.v.contains("DENY")
        .then(|| Fake::deny(&w.v, format!("deny {verb}")))
}

fn joined(args: &[Word]) -> String {
    args.iter()
        .map(|a| a.v.as_str())
        .collect::<Vec<_>>()
        .join("|")
}

impl Environ for Fake {
    fn var(&self, name: &str) -> Option<String> {
        self.env.get(name).map(|v| (*v).to_owned())
    }

    fn homedir(&self) -> String {
        r"C:\Users\home".to_owned()
    }
}

impl World for Fake {
    fn hit(
        &mut self,
        call: &mut Call,
        target: &Word,
        mode: Mode,
        cwd: &Path,
        verb: &str,
    ) -> Option<Refusal> {
        record_hit(self, call, target, mode_name(mode), cwd, verb)
    }

    fn touch(&mut self, call: &mut Call, target: &Word, cwd: &Path, verb: &str) -> Option<Refusal> {
        record_hit(self, call, target, "touch", cwd, verb)
    }

    fn canonical(&mut self, p: &str, cwd: &Path) -> Result<PathBuf, Refusal> {
        if p.contains("DEVICE") {
            return Err(Self::deny(p, format!("device {p}")));
        }
        let t = p.replace('/', "\\");
        let drive = t.chars().next().is_some_and(|c| c.is_ascii_alphabetic())
            && t.chars().nth(1) == Some(':');
        if drive || t.starts_with('\\') {
            return Ok(PathBuf::from(t));
        }
        Ok(PathBuf::from(
            [cwd.to_string_lossy().as_ref(), "\\", &t].concat(),
        ))
    }

    fn is_journal_tool(&mut self, abs: &Path) -> bool {
        let s = abs.to_string_lossy();
        let rel = s
            .get(..8)
            .filter(|h| h.eq_ignore_ascii_case(r"C:\repo\"))
            .and_then(|_| s.get(8..));
        rel.is_some_and(|r| r.replace('\\', "/").to_lowercase() == "tools/journal.mjs")
    }

    fn read_script(&mut self, abs: &Path) -> Option<String> {
        let s = abs.to_string_lossy();
        self.files
            .get(s.as_ref())
            .filter(|t| !t.is_empty())
            .map(|t| (*t).to_owned())
    }

    fn stat_dir(&mut self, p: &Path) -> Option<bool> {
        let s = p.to_string_lossy();
        if self.dirs.contains(s.as_ref()) {
            return Some(true);
        }
        self.files.contains_key(s.as_ref()).then_some(false)
    }

    fn list(&mut self, dir: &Path) -> Option<Vec<String>> {
        let s = dir.to_string_lossy();
        self.listing
            .get(s.as_ref())
            .map(|v| v.iter().map(|x| (*x).to_owned()).collect())
    }

    fn git(&mut self, _call: &mut Call, args: &[Word], cwd: &Path) -> Option<Refusal> {
        self.events.push(vec![
            "git".to_owned(),
            joined(args),
            cwd.to_string_lossy().into_owned(),
        ]);
        args.iter()
            .any(|a| a.v.contains("DENY"))
            .then(|| Self::deny("git", "deny git".to_owned()))
    }

    /// `psCommand` as `oracle.mjs` has it: the delete branch of the hook, the rest recorded.
    fn ps(&mut self, call: &mut Call, name: &str, args: &[Word], cwd: &Path) -> Option<Refusal> {
        if ["remove-item", "ri", "rm", "rmdir", "del", "erase", "rd"].contains(&name) {
            let p = PsParams::read(
                args,
                &PATHS,
                &["filter", "include", "exclude", "credential", "stream"],
            );
            if p.has("whatif") {
                return None;
            }
            let mut ts = p.pick(&PATHS);
            ts.extend(p.pos.iter().cloned());
            return ts
                .iter()
                .find_map(|t| record_hit(self, call, t, "delete", cwd, name));
        }
        self.events.push(vec![
            "ps".to_owned(),
            name.to_owned(),
            joined(args),
            cwd.to_string_lossy().into_owned(),
        ]);
        args.iter()
            .any(|a| a.v.contains("DENY"))
            .then(|| Self::deny("ps", "deny ps".to_owned()))
    }

    fn code(&mut self, call: &mut Call, code: &str, cwd: &Path, _lang: Lang) -> Option<Refusal> {
        self.events.push(vec![
            "code".to_owned(),
            code.to_owned(),
            cwd.to_string_lossy().into_owned(),
            call.names_journal.to_string(),
        ]);
        code.contains("DENY")
            .then(|| Self::deny("code", "deny code".to_owned()))
    }
}

fn word_json(w: &Word) -> Value {
    json!({ "v": w.v, "dyn": w.dynamic, "glob": w.glob, "q": w.quoted })
}

#[test]
fn lexer_gives_what_the_javascript_lexer_gives() {
    let o = oracle();
    let mut wrong: Vec<String> = Vec::new();
    for case in cases(&o, "lex") {
        let src = text(case, "src");
        let got: Vec<Value> = lex(src, shell_of(text(case, "mode")))
            .iter()
            .map(|c| {
                json!({
                    "words": c.words.iter().map(word_json).collect::<Vec<_>>(),
                    "redirs": c.redirs.iter().map(|r| json!({ "op": if r.append { ">>" } else { ">" }, "target": word_json(&r.target) })).collect::<Vec<_>>(),
                    "body": c.body,
                    "subs": c.subs,
                    "sep": c.sep,
                })
            })
            .collect();
        let want = case.get("cmds").cloned().unwrap_or_default();
        if Value::Array(got.clone()) != want {
            wrong.push(format!(
                "{src:?}\n  js:   {want}\n  rust: {}",
                Value::Array(got)
            ));
        }
    }
    assert!(!cases(&o, "lex").is_empty(), "no lexer cases");
    assert!(
        wrong.is_empty(),
        "{} lexer cases differ:\n{}",
        wrong.len(),
        wrong.join("\n")
    );
}

#[test]
fn judging_records_the_calls_and_the_outcome_the_javascript_does() {
    let o = oracle();
    let mut wrong: Vec<String> = Vec::new();
    for case in cases(&o, "judge") {
        let src = text(case, "src");
        let mut fake = Fake::new();
        let mut call = Call {
            names_journal: case
                .get("namesJournal")
                .and_then(Value::as_bool)
                .unwrap_or(false),
            ..Call::default()
        };
        let outcome = Judge {
            world: &mut fake,
            call: &mut call,
        }
        .judge_shell(src, shell_of(text(case, "mode")), Path::new(r"C:\repo"), 0);
        let (refusal, fault) = match outcome {
            Ok(()) => (Value::Null, false),
            Err(Halt::Refuse(r)) => (json!({ "what": r.what, "why": r.why }), false),
            Err(Halt::Fault) => (Value::Null, true),
        };
        let got = json!({ "events": fake.events, "refusal": refusal, "fault": fault });
        let want = json!({
            "events": case.get("events").cloned().unwrap_or_default(),
            "refusal": case.get("refusal").cloned().unwrap_or_default(),
            "fault": case.get("fault").cloned().unwrap_or_default(),
        });
        if got != want {
            wrong.push(format!("{src:?}\n  js:   {want}\n  rust: {got}"));
        }
    }
    assert!(!cases(&o, "judge").is_empty(), "no judging cases");
    assert!(
        wrong.is_empty(),
        "{} judging cases differ:\n{}",
        wrong.len(),
        wrong.join("\n")
    );
}

#[test]
fn short_has_answers_as_the_javascript_short_has() {
    let o = oracle();
    let wrong: Vec<String> = cases(&o, "short")
        .iter()
        .filter(|c| {
            let ch = text(c, "ch").chars().next().unwrap_or_default();
            let want = c.get("has").and_then(Value::as_bool).unwrap_or_default();
            super::short_has(text(c, "o"), ch, text(c, "valued")) != want
        })
        .map(|c| c.to_string())
        .collect();
    assert!(wrong.is_empty(), "shortHas differs on {wrong:?}");
}
