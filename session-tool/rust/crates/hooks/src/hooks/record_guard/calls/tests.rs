//! The hand matchers against what the JavaScript's regular expressions give on the same text. The decisions
//! themselves are the oracle's (`selftest.mjs` run against this program).

use super::code::{
    Consts, Exec, FileCall, Spec, assignments, eval_arg, exec_matches, file_calls, split_args,
};
use super::ps::PsParams;
use super::{Word, bad_question, check_questions};
use serde_json::json;

fn chars(s: &str) -> Vec<char> {
    s.chars().collect()
}

fn w(v: &str) -> Word {
    Word {
        v: v.to_owned(),
        ..Word::default()
    }
}

fn eval(t: &str) -> Option<String> {
    let mut consts = Consts::new();
    consts.insert("J".to_owned(), "library/journal/x.jsonl".to_owned());
    eval_arg(Some(t), &consts, false, 0)
}

#[test]
fn split_args_stops_at_the_matching_paren_and_skips_quotes() {
    let code = chars("'a,b', f(1, 2), [3, 4]) + rest");
    assert_eq!(split_args(&code, 0), vec!["'a,b'", " f(1, 2)", " [3, 4]"]);
    assert_eq!(split_args(&chars("'x'"), 0), vec!["'x'"]);
    assert_eq!(split_args(&chars("')'"), 0), vec!["')'"]);
}

#[test]
fn eval_arg_reads_literals_names_and_joins() {
    assert_eq!(eval("'recovered/a.js'").as_deref(), Some("recovered/a.js"));
    assert_eq!(eval(" r'a\\b' ").as_deref(), Some("a\\b"));
    assert_eq!(eval("'it\\'s'").as_deref(), Some("it's"));
    assert_eq!(eval("file='x'").as_deref(), Some("x"));
    assert_eq!(eval("a == 'x'"), None);
    assert_eq!(eval("`a${b}`"), None);
    assert_eq!(eval("J").as_deref(), Some("library/journal/x.jsonl"));
    assert_eq!(eval("K"), None);
    assert_eq!(eval("__dirname").as_deref(), Some("."));
    assert_eq!(eval("process.cwd()").as_deref(), Some("."));
    assert_eq!(
        eval("path.join(__dirname, 'library', \"journal\")").as_deref(),
        Some("./library/journal")
    );
    assert_eq!(
        eval("os.path.join('a', J)").as_deref(),
        Some("a/library/journal/x.jsonl")
    );
    assert_eq!(
        eval("[System.IO.Path]::Combine('a', 'b')").as_deref(),
        Some("a/b")
    );
    assert_eq!(eval("Path('a')").as_deref(), Some("a"));
    assert_eq!(eval("join()"), None);
    assert_eq!(eval("join('a', x)"), None);
    // PowerShell reads its literals raw
    assert_eq!(
        eval_arg(Some("'a\\'"), &Consts::new(), true, 0).as_deref(),
        Some("a\\")
    );
}

#[test]
fn exec_matches_follow_the_expression() {
    let code = chars("require('child_process').execSync('x'); re.exec(s); cp.spawn('a', ['b'])");
    let got: Vec<(&str, bool)> = exec_matches(&code)
        .iter()
        .map(|m| (m.name, m.prefixed))
        .collect();
    assert_eq!(
        got,
        vec![("execSync", true), ("exec", false), ("spawn", true)]
    );
    let first = exec_matches(&code).into_iter().next();
    assert_eq!(
        first.map(|Exec { start, .. }| start),
        Some(9) // at `child_process`, after the quote
    );
    assert!(exec_matches(&chars("myexec('x'); $system('y')")).is_empty());
    let py = exec_matches(&chars("subprocess.check_output (['git'])"));
    assert_eq!(py.first().map(|m| m.name), Some("subprocess.check_output"));
}

#[test]
fn file_calls_follow_the_expression() {
    let code = chars(
        "fs.WRITEFILESYNC('a', 'x'); os.removedirs('b'); [IO.File]::WriteAllText('c', 'x'); \
         Path('d').write_text('x'); xrm('e'); open('f', 'w')",
    );
    let got: Vec<String> = file_calls(&code)
        .into_iter()
        .map(|m| match m {
            FileCall::Named { key, spec, .. } => {
                format!("{key}:{}", if spec == Spec::Open { "open" } else { "args" })
            }
            FileCall::Path { inner, method, .. } => format!("Path({inner}).{method}"),
        })
        .collect();
    assert_eq!(
        got,
        vec![
            "WRITEFILESYNC:args",
            "os.removedirs:args",
            "::WriteAllText:args",
            "Path('d').write_text",
            "open:open"
        ]
    );
    // a long run of spaces is read in one pass
    let long = chars(&["Path(", &" ".repeat(20_000), "x"].concat());
    assert!(file_calls(&long).is_empty());
}

#[test]
fn assignments_follow_the_expression() {
    let code = chars("const a = 'x'; let b='y'\n$c = \"z\"; d == 1; {e = f(1),\nx =\n  y = 'w'");
    let names: Vec<(String, String)> = assignments(&code);
    assert_eq!(
        names,
        vec![
            ("a".to_owned(), "'x'".to_owned()),
            ("b".to_owned(), "'y'".to_owned()),
            ("c".to_owned(), "\"z\"".to_owned()),
            ("e".to_owned(), "f(1),".to_owned()),
            ("x".to_owned(), "y = 'w'".to_owned()),
        ]
    );
    // `\s*` gives back a space so that `[^;\n]+` takes one character
    assert_eq!(
        assignments(&chars("x = \t;")),
        vec![("x".to_owned(), "\t".to_owned())]
    );
    assert!(assignments(&chars(&"\n".repeat(50_000))).is_empty());
}

#[test]
fn ps_params_take_prefixes_switches_and_values() {
    let args = [
        w("-Pa"),
        w("a.txt"),
        w("-Recurse"),
        w("-wh"),
        w("-ea"),
        w("Stop"),
        w("b.txt"),
    ];
    let p = PsParams::read(&args, &["path", "literalpath", "lp", "pspath"], &["filter"]);
    assert_eq!(p.pick(&["path"]), vec![w("a.txt")]);
    assert_eq!(p.pos, vec![w("b.txt")]);
    assert!(p.has("whatif") && p.has("recurse") && !p.has("force"));
    let quoted = Word {
        quoted: true,
        ..w("-Path")
    };
    let q = PsParams::read(std::slice::from_ref(&quoted), &["path"], &[]);
    assert_eq!(q.pos, vec![quoted]);
}

#[test]
fn questions_need_a_kind() {
    let ask = |q: serde_json::Value| check_questions(&json!({ "questions": q }));
    assert!(ask(json!([{ "question": "Which batch size?" }])).is_some());
    assert!(
        ask(json!([{ "question": " Approve : run it?" }, { "question": "cap: 2 M?" }])).is_none()
    );
    assert!(ask(json!([{ "question": "fact: when?" }, { "question": "Should it?" }])).is_some());
    // the JavaScript throws on a null first bad question, and its hook lets the call through
    assert!(ask(json!([null])).is_none());
    assert_eq!(
        bad_question(&json!({ "questions": [7, { "question": "x" }] })).as_deref(),
        Some("")
    );
    assert!(check_questions(&json!({ "questions": "approve: x" })).is_none());
}
