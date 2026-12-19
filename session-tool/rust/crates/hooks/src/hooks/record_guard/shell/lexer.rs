//! The JavaScript's `lex(src, mode)`: a command line cut into simple commands with their words, redirections,
//! heredoc bodies and command substitutions. Variables become `\u{1}NAME\u{1}` in a word, filled in by
//! [`super::text::expand`]. The text is read as `char`s: every character the lexer acts on is ASCII, so an index
//! into `char`s finds what the JavaScript's index into UTF-16 units finds.

use super::super::protect::Word;
use crate::shared::js;

/// The JavaScript's `mode`: Bash (`sh`), PowerShell (`ps`) or cmd.exe (`cmd`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Shell {
    /// Bash.
    Sh,
    /// PowerShell.
    Ps,
    /// cmd.exe.
    Cmd,
}

/// A redirection that writes: `>` (and `>|`, `&>`, `>&file`) or `>>` (and `&>>`).
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Redir {
    /// `>>` rather than `>`.
    pub append: bool,
    /// The target word.
    pub target: Word,
}

/// One simple command: the JavaScript's `{ words, redirs, body, subs, sep }`.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Cmd {
    /// Its words, the command's name first.
    pub words: Vec<Word>,
    /// Its redirections that write.
    pub redirs: Vec<Redir>,
    /// The bodies of its heredocs, one after the other.
    pub body: String,
    /// The command lines of its command and process substitutions.
    pub subs: Vec<String>,
    /// What ended it: `;`, `|`, `||`, `&&`, `&`, a newline, `(`, `)`, `{`, `}` or nothing.
    pub sep: String,
}

/// The redirection operator waiting for its target word.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Op {
    Out,
    Append,
    Heredoc,
    HeredocStrip,
    DupOut,
    In,
    InDup,
    HereString,
}

/// A heredoc whose body follows the next newline: the index its command will have in `cmds`.
#[derive(Debug)]
struct Doc {
    cmd: usize,
    delim: String,
    strip: bool,
}

/// The marker around a variable's name inside a word.
pub const MARK: char = '\u{1}';

struct Lexer<'a> {
    s: &'a [char],
    n: usize,
    sh: bool,
    ps: bool,
    cm: bool,
    cmds: Vec<Cmd>,
    cur: Cmd,
    wd: Option<Word>,
    redir: Option<Op>,
    docs: Vec<Doc>,
}

/// `k + d`, never overflowing (an index past the end reads as nothing).
const fn at_off(k: usize, d: usize) -> usize {
    k.saturating_add(d)
}

/// `\w` of a JavaScript regular expression: ASCII letters, digits and `_`.
pub const fn is_word_char(c: char) -> bool {
    c.is_ascii_alphanumeric() || c == '_'
}

impl Lexer<'_> {
    fn ch(&self, k: usize) -> Option<char> {
        self.s.get(k).copied()
    }

    /// `src.slice(a, b)` with JavaScript's clamping.
    fn slice(&self, a: usize, b: usize) -> String {
        let b = b.min(self.n);
        let a = a.min(b);
        self.s
            .get(a..b)
            .map(|x| x.iter().collect())
            .unwrap_or_default()
    }

    /// `src.indexOf(c, from)`.
    fn index_of(&self, c: char, from: usize) -> Option<usize> {
        let from = from.min(self.n);
        self.s
            .get(from..)
            .and_then(|t| t.iter().position(|&x| x == c))
            .map(|p| at_off(from, p))
    }

    /// The JavaScript's `w()`: the word being read, made when first needed.
    fn w(&mut self) -> &mut Word {
        self.wd.get_or_insert_with(Word::default)
    }

    fn push_var(&mut self, name: &str) {
        let x = self.w();
        x.v.push(MARK);
        x.v.push_str(name);
        x.v.push(MARK);
    }

    fn end_word(&mut self) {
        let Some(x) = self.wd.take() else { return };
        if let Some(op) = self.redir.take() {
            match op {
                Op::Heredoc | Op::HeredocStrip => self.docs.push(Doc {
                    cmd: self.cmds.len(),
                    delim: x.v,
                    strip: op == Op::HeredocStrip,
                }),
                Op::DupOut => {
                    let fd =
                        (!x.v.is_empty() && x.v.chars().all(|c| c.is_ascii_digit())) || x.v == "-";
                    if !fd {
                        self.cur.redirs.push(Redir {
                            append: false,
                            target: x,
                        });
                    }
                }
                Op::Out => self.cur.redirs.push(Redir {
                    append: false,
                    target: x,
                }),
                Op::Append => self.cur.redirs.push(Redir {
                    append: true,
                    target: x,
                }),
                Op::In | Op::InDup | Op::HereString => {}
            }
            return;
        }
        self.cur.words.push(x);
    }

    fn end_cmd(&mut self, sep: &str) {
        self.end_word();
        self.redir = None;
        let index = self.cmds.len();
        let keep = !self.cur.words.is_empty()
            || !self.cur.redirs.is_empty()
            || !self.cur.subs.is_empty()
            || self.docs.iter().any(|d| d.cmd == index);
        let mut cur = std::mem::take(&mut self.cur);
        if keep {
            sep.clone_into(&mut cur.sep);
            self.cmds.push(cur);
        }
    }

    /// The JavaScript's `close(k)`: `k` is just after an opening `(`; the index just after its `)`.
    fn close(&self, mut k: usize) -> usize {
        let mut depth: u64 = 1;
        let mut q: Option<char> = None;
        while k < self.n && depth > 0 {
            let ch = self.ch(k);
            if let Some(qc) = q {
                if ch == Some(qc) {
                    q = None;
                } else if ch == Some('\\') && qc == '"' && self.sh {
                    k = at_off(k, 1);
                }
            } else if ch == Some('\'') || ch == Some('"') {
                q = ch;
            } else if ch == Some('(') {
                depth = depth.saturating_add(1);
            } else if ch == Some(')') {
                depth = depth.saturating_sub(1);
            }
            k = at_off(k, 1);
        }
        k
    }

    /// The JavaScript's `dollar(k)`: `src[k]` is `$` (or a backtick in sh, `%` in cmd); appends to the word and
    /// gives the next index.
    fn dollar(&mut self, k: usize) -> usize {
        self.w();
        if self.cm {
            if let Some(e) = self.index_of('%', at_off(k, 1)) {
                let name = self.slice(at_off(k, 1), e);
                if e > at_off(k, 1) && name.chars().all(is_word_char) {
                    self.push_var(&name);
                    return at_off(e, 1);
                }
            }
            self.w().v.push('%');
            return at_off(k, 1);
        }
        if self.sh && self.ch(k) == Some('`') {
            let mut e = at_off(k, 1);
            while e < self.n && self.ch(e) != Some('`') {
                e = at_off(e, if self.ch(e) == Some('\\') { 2 } else { 1 });
            }
            let inner = self.slice(at_off(k, 1), e);
            self.cur.subs.push(inner);
            self.w().dynamic = true;
            return at_off(e, 1);
        }
        let nx = self.ch(at_off(k, 1));
        if nx == Some('(') {
            if self.sh && self.ch(at_off(k, 2)) == Some('(') {
                let e = self.close(at_off(k, 2));
                self.w().dynamic = true;
                return e;
            }
            let e = self.close(at_off(k, 2));
            let inner = self.slice(at_off(k, 2), e.saturating_sub(1));
            let t = js::trim(&inner);
            if ["pwd", "get-location", "gl"]
                .iter()
                .any(|x| t.eq_ignore_ascii_case(x))
            {
                self.push_var("PWD");
            } else {
                self.cur.subs.push(inner);
                self.w().dynamic = true;
            }
            return e;
        }
        if nx == Some('{') {
            let Some(e) = self.index_of('}', at_off(k, 2)) else {
                self.w().dynamic = true;
                return self.n;
            };
            let raw = self.slice(at_off(k, 2), e);
            let nm = match raw.get(..4) {
                Some(p) if p.eq_ignore_ascii_case("env:") => {
                    raw.get(4..).unwrap_or_default().to_owned()
                }
                _ => raw,
            };
            if !nm.is_empty() && nm.chars().all(is_word_char) {
                self.push_var(&nm);
            } else {
                self.w().dynamic = true;
            }
            return at_off(e, 1);
        }
        if self.ps {
            if let Some((name, len)) = self.ps_variable(at_off(k, 1)) {
                self.push_var(&name);
                return at_off(at_off(k, 1), len);
            }
            if matches!(nx, Some('_' | '?' | '$')) {
                self.w().dynamic = true;
                return at_off(k, 2);
            }
            self.w().v.push('$');
            return at_off(k, 1);
        }
        let len = self.ident_len(at_off(k, 1));
        if len > 0 {
            let name = self.slice(at_off(k, 1), at_off(at_off(k, 1), len));
            self.push_var(&name);
            return at_off(at_off(k, 1), len);
        }
        if nx.is_some_and(|c| c.is_ascii_digit() || "@*#?$!-".contains(c)) {
            self.w().dynamic = true;
            return at_off(k, 2);
        }
        self.w().v.push('$');
        at_off(k, 1)
    }

    /// The length of `[A-Za-z_]\w*` at `k` (0: none).
    fn ident_len(&self, k: usize) -> usize {
        match self.ch(k) {
            Some(c) if c.is_ascii_alphabetic() || c == '_' => {}
            _ => return 0,
        }
        self.s
            .get(k..)
            .map_or(0, |t| t.iter().take_while(|&&c| is_word_char(c)).count())
    }

    /// `/^(?:env:|global:|script:|local:)?([A-Za-z_]\w*)/i` at `k`: the name and the length matched.
    fn ps_variable(&self, k: usize) -> Option<(String, usize)> {
        for p in ["env:", "global:", "script:", "local:"] {
            let plen = p.len();
            let head = self.slice(k, at_off(k, plen));
            if head.eq_ignore_ascii_case(p) {
                let len = self.ident_len(at_off(k, plen));
                if len > 0 {
                    let name = self.slice(at_off(k, plen), at_off(at_off(k, plen), len));
                    return Some((name, at_off(plen, len)));
                }
            }
        }
        let len = self.ident_len(k);
        (len > 0).then(|| (self.slice(k, at_off(k, len)), len))
    }

    /// The JavaScript's `dquote(k)`: `k` is just after the opening `"`; the index after the closing one.
    fn dquote(&mut self, mut k: usize) -> usize {
        self.w().quoted = true;
        while k < self.n {
            let Some(ch) = self.ch(k) else { break };
            if ch == '"' {
                if self.ps && self.ch(at_off(k, 1)) == Some('"') {
                    self.w().v.push('"');
                    k = at_off(k, 2);
                    continue;
                }
                return at_off(k, 1);
            }
            if self.sh && ch == '\\' {
                let nx = self.ch(at_off(k, 1));
                if nx == Some('\n') {
                    k = at_off(k, 2);
                    continue;
                }
                if let Some(c) = nx.filter(|c| "\"\\$`".contains(*c)) {
                    self.w().v.push(c);
                    k = at_off(k, 2);
                    continue;
                }
                self.w().v.push(ch);
                k = at_off(k, 1);
                continue;
            }
            if self.ps && ch == '`' {
                if let Some(c) = self.ch(at_off(k, 1)) {
                    self.w().v.push(c);
                }
                k = at_off(k, 2);
                continue;
            }
            if (ch == '$' && !self.cm) || (self.sh && ch == '`') || (self.cm && ch == '%') {
                k = self.dollar(k);
                continue;
            }
            self.w().v.push(ch);
            k = at_off(k, 1);
        }
        k
    }

    /// The heredoc bodies after a newline; `i` is just after it. Gives the index after the last body read.
    fn bodies(&mut self, mut i: usize) -> usize {
        let docs = std::mem::take(&mut self.docs);
        for d in docs {
            let mut body = String::new();
            while i < self.n {
                let e = self.index_of('\n', i).unwrap_or(self.n);
                let mut line = self.slice(i, e);
                i = at_off(e, 1);
                if line.ends_with('\r') {
                    line.pop();
                }
                let cmp = if d.strip {
                    line.trim_start_matches('\t')
                } else {
                    line.as_str()
                };
                if cmp == d.delim {
                    break;
                }
                body.push_str(&line);
                body.push('\n');
            }
            if let Some(c) = self.cmds.get_mut(d.cmd) {
                c.body.push_str(&body);
            }
        }
        i
    }

    /// One escape outside quotes: `src[i]` is the escape character; appends the next one (if any).
    fn escaped(&mut self, i: usize) -> usize {
        let next = self.ch(at_off(i, 1));
        let x = self.w();
        if let Some(c) = next {
            x.v.push(c);
        }
        at_off(i, 2)
    }

    fn single_quote(&mut self, i: usize) -> usize {
        self.w().quoted = true;
        let mut k = at_off(i, 1);
        loop {
            let Some(e) = self.index_of('\'', k) else {
                let rest = self.slice(k, self.n);
                self.w().v.push_str(&rest);
                return self.n;
            };
            let part = self.slice(k, e);
            self.w().v.push_str(&part);
            if self.ps && self.ch(at_off(e, 1)) == Some('\'') {
                self.w().v.push('\'');
                k = at_off(e, 2);
                continue;
            }
            return at_off(e, 1);
        }
    }

    /// `>` or `<` at `i`; gives the next index.
    fn angle(&mut self, ch: char, i: usize) -> usize {
        let fd = self.wd.as_ref().is_some_and(|w| {
            !w.quoted
                && (w.v == "*" || (!w.v.is_empty() && w.v.chars().all(|c| c.is_ascii_digit())))
        });
        if fd {
            self.wd = None;
        } else {
            self.end_word();
        }
        let at = |d: usize| self.ch(at_off(i, d));
        if self.sh && at(1) == Some('(') {
            let e = self.close(at_off(i, 2));
            let inner = self.slice(at_off(i, 2), e.saturating_sub(1));
            self.cur.subs.push(inner);
            return e;
        }
        if ch == '<' {
            if self.sh && at(1) == Some('<') && at(2) == Some('<') {
                self.redir = Some(Op::HereString);
                return at_off(i, 3);
            }
            if self.sh && at(1) == Some('<') && at(2) == Some('-') {
                self.redir = Some(Op::HeredocStrip);
                return at_off(i, 3);
            }
            if self.sh && at(1) == Some('<') {
                self.redir = Some(Op::Heredoc);
                return at_off(i, 2);
            }
            if at(1) == Some('&') {
                self.redir = Some(Op::InDup);
                return at_off(i, 2);
            }
            self.redir = Some(Op::In);
            return at_off(i, 1);
        }
        match at(1) {
            Some('>') => {
                self.redir = Some(Op::Append);
                at_off(i, 2)
            }
            Some('|') => {
                self.redir = Some(Op::Out);
                at_off(i, 2)
            }
            Some('&') => {
                self.redir = Some(Op::DupOut);
                at_off(i, 2)
            }
            _ => {
                self.redir = Some(Op::Out);
                at_off(i, 1)
            }
        }
    }

    /// `&` at `i`; gives the next index.
    fn ampersand(&mut self, i: usize) -> usize {
        let next = self.ch(at_off(i, 1));
        if next == Some('&') {
            self.end_cmd("&&");
            return at_off(i, 2);
        }
        if self.sh && next == Some('>') {
            self.end_word();
            let app = self.ch(at_off(i, 2)) == Some('>');
            self.redir = Some(if app { Op::Append } else { Op::Out });
            return at_off(i, if app { 3 } else { 2 });
        }
        if self.ps && self.wd.is_none() {
            return at_off(i, 1); // the call operator
        }
        self.end_cmd("&");
        at_off(i, 1)
    }

    /// One step of the main loop at `i` (not a newline); gives the next index.
    fn step(&mut self, ch: char, i: usize) -> usize {
        let next = self.ch(at_off(i, 1));
        let (sh, ps, cm) = (self.sh, self.ps, self.cm);
        match ch {
            ' ' | '\t' | '\r' => {
                self.end_word();
                at_off(i, 1)
            }
            '#' if self.wd.is_none() && !cm => self.index_of('\n', i).unwrap_or(self.n),
            '\\' if sh => {
                if next == Some('\n') {
                    at_off(i, 2)
                } else {
                    self.escaped(i)
                }
            }
            '`' if ps => {
                if next == Some('\n') {
                    at_off(i, 2)
                } else if next == Some('\r') && self.ch(at_off(i, 2)) == Some('\n') {
                    at_off(i, 3)
                } else {
                    self.escaped(i)
                }
            }
            '^' if cm => self.escaped(i),
            '\'' if !cm => self.single_quote(i),
            '"' => self.dquote(at_off(i, 1)),
            '$' if !cm => self.dollar(i),
            '`' if sh => self.dollar(i),
            '%' if cm => self.dollar(i),
            ';' => {
                self.end_cmd(";");
                at_off(i, 1)
            }
            '|' => {
                if next == Some('|') {
                    self.end_cmd("||");
                    at_off(i, 2)
                } else {
                    self.end_cmd("|");
                    at_off(i, if next == Some('&') { 2 } else { 1 })
                }
            }
            '&' => self.ampersand(i),
            '>' | '<' => self.angle(ch, i),
            '(' | ')' => {
                self.end_cmd(if ch == '(' { "(" } else { ")" });
                at_off(i, 1)
            }
            '{' | '}' if ps => {
                self.end_cmd(if ch == '{' { "{" } else { "}" });
                at_off(i, 1)
            }
            ',' if ps => {
                self.end_word();
                at_off(i, 1)
            }
            '@' if ps && self.wd.is_none() && matches!(next, Some('(' | '{')) => at_off(i, 1),
            '{' | '}'
                if sh && self.wd.is_none() && next.is_none_or(|c| js::is_space(c) || c == ';') =>
            {
                self.end_cmd(if ch == '{' { "{" } else { "}" });
                at_off(i, 1)
            }
            '*' | '?' | '[' if !cm => self.glob_char(ch, i),
            '{' if sh => self.glob_char(ch, i),
            '~' if self.wd.is_none() && sh && next.is_none_or(|c| js::is_space(c) || c == '/') => {
                self.push_var("HOME");
                at_off(i, 1)
            }
            _ => {
                self.w().v.push(ch);
                at_off(i, 1)
            }
        }
    }

    fn glob_char(&mut self, ch: char, i: usize) -> usize {
        let x = self.w();
        x.glob = true;
        x.v.push(ch);
        at_off(i, 1)
    }

    fn run(mut self) -> Vec<Cmd> {
        let mut i = 0;
        while i < self.n {
            let Some(ch) = self.ch(i) else { break };
            if ch == '\n' {
                self.end_cmd("\n");
                i = self.bodies(at_off(i, 1));
                continue;
            }
            i = self.step(ch, i);
        }
        self.end_cmd("");
        self.cmds
    }
}

/// The JavaScript's `lex(src, mode)`: the simple commands of `src`, in order.
pub fn lex(src: &str, shell: Shell) -> Vec<Cmd> {
    let s: Vec<char> = src.chars().collect();
    Lexer {
        n: s.len(),
        s: &s,
        sh: shell == Shell::Sh,
        ps: shell == Shell::Ps,
        cm: shell == Shell::Cmd,
        cmds: Vec::new(),
        cur: Cmd::default(),
        wd: None,
        redir: None,
        docs: Vec::new(),
    }
    .run()
}
