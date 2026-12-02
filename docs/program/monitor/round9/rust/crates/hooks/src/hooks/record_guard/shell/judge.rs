//! The JavaScript's `judgeShell` and `command` with `inPlace`, `dest` and `findCmd`: which files a command line would
//! write, each handed to the [`World`] in the order the JavaScript judges them; the first refusal ends the reading.

use super::super::calls::Lang;
use super::super::protect::{Mode, Word};
use super::super::{Call, Refusal};
use super::glob::Pattern;
use super::lexer::{Cmd, MARK, Shell, lex};
use super::text::{
    Environ, PATHS, PsParams, Vars, base, basename, cut_utf16, decode_utf16_base64, dirname,
    expand, join, letters_hold, operands, options_of, perl_in_place, sed_in_place,
};
use std::path::{Path, PathBuf};

/// What the shell reading asks of the rest of the guard and of the machine.
pub trait World: Environ {
    /// `protect::hit`: the refusal for writing `target` in `mode`, or `None`.
    fn hit(
        &mut self,
        call: &mut Call,
        target: &Word,
        mode: Mode,
        cwd: &Path,
        verb: &str,
    ) -> Option<Refusal>;
    /// `protect::canonical`; an empty path stands for the JavaScript's `null`.
    ///
    /// # Errors
    /// The refusal for a path whose place cannot be told.
    fn canonical(&mut self, p: &str, cwd: &Path) -> Result<PathBuf, Refusal>;
    /// Whether `abs` is `tools/journal.mjs` of a checkout of this repository (the journal's one writer).
    fn is_journal_tool(&mut self, abs: &Path) -> bool;
    /// The JavaScript's `readScript(abs)`: the text of a file under 2,000,000 bytes, or `None`.
    fn read_script(&mut self, abs: &Path) -> Option<String>;
    /// `statSync(p).isDirectory()`, or `None` when `statSync` throws.
    fn stat_dir(&mut self, p: &Path) -> Option<bool>;
    /// `readdirSync(dir)`, or `None` when it throws.
    fn list(&mut self, dir: &Path) -> Option<Vec<String>>;
    /// `calls::git_cmd`.
    fn git(&mut self, call: &mut Call, args: &[Word], cwd: &Path) -> Option<Refusal>;
    /// `calls::ps_command`.
    fn ps(&mut self, call: &mut Call, name: &str, args: &[Word], cwd: &Path) -> Option<Refusal>;
    /// `calls::check_code`.
    fn code(&mut self, call: &mut Call, code: &str, cwd: &Path, lang: Lang) -> Option<Refusal>;
    /// A `gh` command (the owner guard's `ghCmd`); the record guard judges none.
    fn gh(&mut self, _call: &mut Call, _args: &[Word], _cwd: &Path) -> Option<Refusal> {
        None
    }
}

/// Why the reading stopped: a refusal, or an error the JavaScript throws that is no refusal (its hook then lets the
/// whole call through and logs a guard error).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Halt {
    /// The command line writes what may not be written.
    Refuse(Refusal),
    /// The JavaScript would throw a `TypeError` or `SyntaxError` here.
    Fault,
}

/// One step of the reading.
pub type Step<T> = Result<T, Halt>;

fn check(r: Option<Refusal>) -> Step<()> {
    r.map_or(Ok(()), |r| Err(Halt::Refuse(r)))
}

/// A word with no expansion, glob or quotes (the JavaScript's `word(v)`).
fn word(v: String) -> Word {
    Word {
        v,
        ..Word::default()
    }
}

/// The JavaScript's `dynRefusal(what)`: a write the guard cannot place, in a command that names the journal.
pub fn dyn_refusal(what: &str) -> Refusal {
    let mut shown = String::with_capacity(what.len());
    let mut rest = what;
    while let Some(start) = rest.find(MARK) {
        let after = rest.get(start.saturating_add(1)..).unwrap_or_default();
        let Some(end) = after.find(MARK) else { break };
        shown.push_str(rest.get(..start).unwrap_or_default());
        shown.push('$');
        shown.push_str(after.get(..end).unwrap_or_default());
        rest = after.get(end.saturating_add(1)..).unwrap_or_default();
    }
    shown.push_str(rest);
    Refusal {
        what: cut_utf16(what, 120),
        why: format!(
            "record guard (library/README.md rule 1, r57-0056): this command names the journal and writes to {}, \
             a path the guard cannot read, so whether it writes under library/journal/ cannot be told. Records are \
             added only through node tools/journal.mjs; write anything else to a literal path.",
            cut_utf16(&shown, 120)
        ),
    }
}

const DELETE: [&str; 5] = ["rm", "unlink", "rmdir", "shred", "srm"];
const PS_DELETE: [&str; 7] = ["remove-item", "ri", "rm", "rmdir", "del", "erase", "rd"];
const CMD_DELETE: [&str; 4] = ["del", "erase", "rd", "rmdir"];
const INTERP: [&str; 8] = [
    "node", "nodejs", "python", "python3", "py", "pythonw", "perl", "ruby",
];
const WRAPPERS: [&str; 17] = [
    "sudo", "nohup", "time", "command", "builtin", "exec", "then", "do", "else", "elif", "if",
    "while", "until", "!", "nice", "stdbuf", "ionice",
];

/// Whether `v` is `NAME=...` of sh (`/^[A-Za-z_]\w*=/`); the index of its `=`.
fn assignment(v: &str) -> Option<usize> {
    let mut chars = v.char_indices();
    let (_, first) = chars.next()?;
    if !(first.is_ascii_alphabetic() || first == '_') {
        return None;
    }
    for (i, c) in chars {
        if c == '=' {
            return Some(i);
        }
        if !super::lexer::is_word_char(c) {
            return None;
        }
    }
    None
}

/// `/^\$\w+$/`.
fn ps_variable_alone(v: &str) -> Option<&str> {
    let name = v.strip_prefix('$')?;
    (!name.is_empty() && name.chars().all(super::lexer::is_word_char)).then_some(name)
}

/// `/^\$(\w+)=(.*)$/`: the name and the value.
fn ps_assignment(v: &str) -> Option<(&str, &str)> {
    let rest = v.strip_prefix('$')?;
    let len = rest
        .chars()
        .take_while(|&c| super::lexer::is_word_char(c))
        .count();
    // the name is ASCII, so its length in chars is its length in bytes
    let name = rest.get(..len)?;
    let value = rest.get(len..)?.strip_prefix('=')?;
    let one_line = !value.contains(['\n', '\r', '\u{2028}', '\u{2029}']);
    (len > 0 && one_line).then_some((name, value))
}

/// The words of `args` joined by spaces (`args.map((a) => a.v).join(' ')`).
fn joined(args: &[Word]) -> String {
    args.iter()
        .map(|a| a.v.as_str())
        .collect::<Vec<_>>()
        .join(" ")
}

/// `s.lastIndexOf(c, from)` on `char`s.
fn last_index_of(s: &[char], c: char, from: usize) -> Option<usize> {
    let end = from.saturating_add(1).min(s.len());
    s.get(..end).and_then(|t| t.iter().rposition(|&x| x == c))
}

/// The language `checkCode` reads a script in.
fn lang_of(name: &str) -> Lang {
    match name {
        "python" | "python3" | "py" | "pythonw" => Lang::Python,
        "perl" => Lang::Perl,
        "ruby" => Lang::Ruby,
        _ => Lang::Node,
    }
}

/// The per-line state of the JavaScript's `ctx`: the shell, the variables set so far and the nesting depth.
struct Ctx {
    shell: Shell,
    vars: Vars,
    depth: u32,
}

/// The reading of one tool call's command lines.
pub struct Judge<'a, W: World> {
    /// The machine and the rest of the guard.
    pub world: &'a mut W,
    /// The call's state across the families.
    pub call: &'a mut Call,
}

impl<W: World> Judge<'_, W> {
    fn hit(&mut self, t: &Word, mode: Mode, cwd: &Path, verb: &str) -> Step<()> {
        check(self.world.hit(self.call, t, mode, cwd, verb))
    }

    fn expand(&self, x: &Word, vars: &Vars, cwd: &Path) -> Word {
        expand(x, vars, &cwd.to_string_lossy(), &*self.world)
    }

    /// The JavaScript's `canonical(p, cwd)`: `None` for its `null`.
    fn canonical(&mut self, p: &str, cwd: &Path) -> Step<Option<PathBuf>> {
        if p.is_empty() || p.contains('\0') {
            return Ok(None);
        }
        match self.world.canonical(p, cwd) {
            Ok(x) if x.as_os_str().is_empty() => Ok(None),
            Ok(x) => Ok(Some(x)),
            Err(r) => Err(Halt::Refuse(r)),
        }
    }

    fn read_script(&mut self, abs: Option<&PathBuf>) -> Option<String> {
        abs.and_then(|a| self.world.read_script(a))
    }

    /// The JavaScript's `quiet(fn)`: `fn` run with `namesJournal` off.
    fn quiet<T>(&mut self, f: impl FnOnce(&mut Self) -> T) -> T {
        let n = self.call.names_journal;
        self.call.names_journal = false;
        let r = f(self);
        self.call.names_journal = n;
        r
    }

    /// The JavaScript's `judgeShell(src, mode, cwd, depth)`.
    ///
    /// # Errors
    /// The first refusal, or a fault where the JavaScript throws.
    pub fn judge_shell(&mut self, src: &str, shell: Shell, cwd: &Path, depth: u32) -> Step<()> {
        if src.is_empty() || depth > 4 {
            return Ok(());
        }
        let cmds = lex(src, shell);
        let mut ctx = Ctx {
            shell,
            vars: Vars::new(),
            depth,
        };
        let mut cwd = cwd.to_path_buf();
        let mut pipe_start = 0usize;
        for (k, c) in cmds.iter().enumerate() {
            let after_pipe = k
                .checked_sub(1)
                .and_then(|p| cmds.get(p))
                .is_some_and(|p| p.sep == "|");
            if k > 0 && !after_pipe {
                pipe_start = k;
            }
            for s in &c.subs {
                self.judge_shell(s, shell, &cwd, depth.saturating_add(1))?;
            }
            for r in &c.redirs {
                let t = self.expand(&r.target, &ctx.vars, &cwd);
                let (mode, verb) = if r.append {
                    (Mode::Append, "append to")
                } else {
                    (Mode::Overwrite, "overwrite")
                };
                self.hit(&t, mode, &cwd, verb)?;
            }
            let words: Vec<Word> = c
                .words
                .iter()
                .map(|x| self.expand(x, &ctx.vars, &cwd))
                .collect();
            let prev = cmds.get(pipe_start..k).unwrap_or_default();
            cwd = self.command(&words, c, prev, &mut ctx, &cwd)?;
        }
        Ok(())
    }

    /// The public `command` of one simple command, read as Bash with no variables set.
    pub fn simple(&mut self, words: &[Word], cwd: &Path) -> Step<PathBuf> {
        let mut ctx = Ctx {
            shell: Shell::Sh,
            vars: Vars::new(),
            depth: 0,
        };
        let expanded: Vec<Word> = words
            .iter()
            .map(|x| self.expand(x, &ctx.vars, cwd))
            .collect();
        self.command(&expanded, &Cmd::default(), &[], &mut ctx, cwd)
    }

    /// Takes the assignments and wrappers off the front of a command's words.
    fn strip_front<'w>(&self, words: &'w [Word], ctx: &mut Ctx) -> Option<&'w [Word]> {
        let mut w = words;
        let ps = ctx.shell == Shell::Ps;
        if ps
            && let (Some(a), Some(b), Some(c)) = (w.first(), w.get(1), w.get(2))
            && let Some(name) = ps_variable_alone(&a.v).filter(|_| b.v == "=")
        {
            let value = (!c.dynamic && w.len() == 3).then(|| c.v.clone());
            ctx.vars.insert(name.to_owned(), value);
            return None;
        }
        if ps
            && let Some(first) = w.first()
            && let Some((name, value)) = ps_assignment(&first.v)
        {
            if !first.dynamic {
                ctx.vars.insert(name.to_owned(), Some(value.to_owned()));
            }
            w = w.get(1..).unwrap_or_default();
        }
        while ctx.shell == Shell::Sh {
            let Some(first) = w.first() else { break };
            let Some(e) = assignment(&first.v) else { break };
            let name = first.v.get(..e).unwrap_or_default().to_owned();
            let value = (!first.dynamic).then(|| {
                first
                    .v
                    .get(e.saturating_add(1)..)
                    .unwrap_or_default()
                    .to_owned()
            });
            ctx.vars.insert(name, value);
            w = w.get(1..).unwrap_or_default();
        }
        let shift = |w: &mut &'w [Word]| *w = w.get(1..).unwrap_or_default();
        let dashed = |w: &[Word]| w.first().is_some_and(|x| x.v.starts_with('-'));
        for _ in 0..20 {
            let Some(first) = w.first() else { break };
            let b = base(&first.v);
            if WRAPPERS.contains(&b.as_str()) {
                shift(&mut w);
                while dashed(w) {
                    shift(&mut w);
                }
                continue;
            }
            if b == "env" {
                shift(&mut w);
                while w
                    .first()
                    .is_some_and(|x| x.v.starts_with('-') || assignment(&x.v).is_some())
                {
                    shift(&mut w);
                }
                continue;
            }
            if b == "timeout" {
                shift(&mut w);
                while dashed(w) {
                    shift(&mut w);
                }
                shift(&mut w);
                continue;
            }
            break;
        }
        Some(w)
    }

    /// The JavaScript's `command(words, c, prev, ctx, cwd)`: judges one simple command and gives the working folder
    /// after it.
    fn command(
        &mut self,
        words: &[Word],
        c: &Cmd,
        prev: &[Cmd],
        ctx: &mut Ctx,
        cwd: &Path,
    ) -> Step<PathBuf> {
        let same = || Ok(cwd.to_path_buf());
        let Some(w) = self.strip_front(words, ctx) else {
            return same();
        };
        let Some((first, args)) = w.split_first() else {
            return same();
        };
        let name = base(&first.v);
        let n = name.as_str();
        let (sh, ps, cm) = (
            ctx.shell == Shell::Sh,
            ctx.shell == Shell::Ps,
            ctx.shell == Shell::Cmd,
        );
        if sh && ["export", "declare", "local", "readonly", "typeset"].contains(&n) {
            for a in args {
                if let Some(e) = a.v.find('=').filter(|&e| e > 0 && !a.dynamic) {
                    let value =
                        a.v.get(e.saturating_add(1)..)
                            .unwrap_or_default()
                            .to_owned();
                    ctx.vars
                        .insert(a.v.get(..e).unwrap_or_default().to_owned(), Some(value));
                }
            }
            return same();
        }
        if [
            "cd",
            "pushd",
            "chdir",
            "set-location",
            "sl",
            "push-location",
        ]
        .contains(&n)
        {
            return self.change_folder(args, ctx.shell, cwd);
        }
        if ["bash", "sh", "zsh", "dash", "ksh"].contains(&n) {
            self.nested_bash(args, c, prev, cwd, ctx.depth)?;
            return same();
        }
        let next = ctx.depth.saturating_add(1);
        if n == "eval" {
            self.judge_shell(&joined(args), Shell::Sh, cwd, next)?;
            return same();
        }
        if n == "invoke-expression" || n == "iex" {
            self.judge_shell(&joined(args), Shell::Ps, cwd, next)?;
            return same();
        }
        if n == "cmd" {
            let k = args.iter().position(|a| {
                let v = a.v.to_ascii_lowercase();
                ["/c", "/k", "//c", "//k"].contains(&v.as_str())
            });
            if let Some(k) = k {
                self.judge_shell(
                    &joined(args.get(k.saturating_add(1)..).unwrap_or_default()),
                    Shell::Cmd,
                    cwd,
                    next,
                )?;
            }
            return same();
        }
        if n == "powershell" || n == "pwsh" {
            self.nested_powershell(args, cwd, next)?;
            return same();
        }
        if INTERP.contains(&n) {
            return self.interpreter(n, args, c, prev, ctx, cwd);
        }
        if n == "xargs" {
            self.xargs(args, c, prev, ctx, cwd)?;
            return same();
        }
        if n == "gh" {
            check(self.world.gh(self.call, args, cwd))?;
            return same();
        }
        if ps {
            return self.powershell_command(n, args, prev, ctx, cwd);
        }
        if cm {
            self.cmd_command(n, args, cwd)?;
            return same();
        }
        self.sh_command(n, args, cwd)?;
        same()
    }

    fn change_folder(&mut self, args: &[Word], shell: Shell, cwd: &Path) -> Step<PathBuf> {
        let t = if shell == Shell::Ps {
            let names = ["path", "literalpath", "lp"];
            let p = PsParams::read(args, &names, &["stackname"]);
            p.pick(&names)
                .into_iter()
                .next()
                .or_else(|| p.pos.into_iter().next())
        } else {
            operands(args, &[], shell == Shell::Cmd).into_iter().next()
        };
        let Some(t) = t else {
            if shell != Shell::Sh {
                return Ok(cwd.to_path_buf());
            }
            let home = self
                .world
                .var("HOME")
                .filter(|h| !h.is_empty())
                .unwrap_or_else(|| self.world.homedir());
            return Ok(self
                .canonical(&home, cwd)?
                .unwrap_or_else(|| cwd.to_path_buf()));
        };
        if t.dynamic || t.v == "-" {
            return Ok(cwd.to_path_buf());
        }
        Ok(self
            .canonical(&t.v, cwd)?
            .unwrap_or_else(|| cwd.to_path_buf()))
    }

    fn nested_bash(
        &mut self,
        args: &[Word],
        c: &Cmd,
        prev: &[Cmd],
        cwd: &Path,
        depth: u32,
    ) -> Step<()> {
        let next = depth.saturating_add(1);
        let dash_c = |v: &str| {
            v.strip_prefix('-').is_some_and(|r| {
                !r.is_empty() && r.chars().all(|x| x.is_ascii_alphabetic()) && r.contains('c')
            })
        };
        let k = args.iter().position(|a| dash_c(&a.v));
        if let Some(text) = k.and_then(|k| args.get(k.saturating_add(1))) {
            return self.judge_shell(&text.v, Shell::Sh, cwd, next);
        }
        let ops = operands(args, &[], false);
        let Some(o) = ops.first() else {
            let body = if c.body.is_empty() {
                prev.last().map(|p| p.body.clone()).unwrap_or_default()
            } else {
                c.body.clone()
            };
            return self.judge_shell(&body, Shell::Sh, cwd, next);
        };
        if o.dynamic {
            return Ok(());
        }
        let abs = self.canonical(&o.v, cwd)?;
        if let Some(t) = self.read_script(abs.as_ref()) {
            self.quiet(|j| j.judge_shell(&t, Shell::Sh, cwd, next))?;
        }
        Ok(())
    }

    fn nested_powershell(&mut self, args: &[Word], cwd: &Path, next: u32) -> Step<()> {
        const COMMAND: [&str; 7] = [
            "-c", "-co", "-com", "-comm", "-comma", "-comman", "-command",
        ];
        const ENCODED: [&str; 10] = [
            "-e",
            "-ec",
            "-en",
            "-enc",
            "-enco",
            "-encod",
            "-encode",
            "-encoded",
            "-encodedc",
            "-encodedcommand",
        ];
        const FILE: [&str; 4] = ["-f", "-fi", "-fil", "-file"];
        const VALUED: [&str; 15] = [
            "-executionpolicy",
            "-ex",
            "-ep",
            "-windowstyle",
            "-w",
            "-outputformat",
            "-of",
            "-inputformat",
            "-if",
            "-configurationname",
            "-psconsolefile",
            "-version",
            "-v",
            "-workingdirectory",
            "-wd",
        ];
        let mut k = 0usize;
        while let Some(arg) = args.get(k) {
            let a = arg.v.to_lowercase();
            let after = args.get(k.saturating_add(1));
            if COMMAND.contains(&a.as_str()) {
                return self.judge_shell(
                    &joined(args.get(k.saturating_add(1)..).unwrap_or_default()),
                    Shell::Ps,
                    cwd,
                    next,
                );
            }
            if ENCODED.contains(&a.as_str())
                && let Some(b64) = after
            {
                // the JavaScript reads it inside try { } catch { }: a refusal in an encoded command is dropped
                self.judge_shell(&decode_utf16_base64(&b64.v), Shell::Ps, cwd, next)
                    .unwrap_or(());
                return Ok(());
            }
            if FILE.contains(&a.as_str()) {
                if let Some(o) = after.filter(|o| !o.dynamic) {
                    let abs = self.canonical(&o.v, cwd)?;
                    if let Some(t) = self.read_script(abs.as_ref()) {
                        self.quiet(|j| j.judge_shell(&t, Shell::Ps, cwd, next))?;
                    }
                }
                return Ok(());
            }
            if !a.starts_with('-') {
                return self.judge_shell(
                    &joined(args.get(k..).unwrap_or_default()),
                    Shell::Ps,
                    cwd,
                    next,
                );
            }
            k = k.saturating_add(if VALUED.contains(&a.as_str()) { 2 } else { 1 });
        }
        Ok(())
    }

    fn interpreter(
        &mut self,
        n: &str,
        args: &[Word],
        c: &Cmd,
        prev: &[Cmd],
        ctx: &mut Ctx,
        cwd: &Path,
    ) -> Step<PathBuf> {
        let same = || Ok(cwd.to_path_buf());
        let lang = lang_of(n);
        let mut codes: Vec<String> = Vec::new();
        let mut script: Option<&Word> = None;
        let mut k = 0usize;
        while let Some(a) = args.get(k) {
            let v = a.v.as_str();
            let after = k.saturating_add(1);
            if ["-e", "--eval", "-p", "--print", "-c", "-E"].contains(&v) {
                if let Some(code) = args.get(after) {
                    codes.push(code.v.clone());
                }
                k = k.saturating_add(2);
                continue;
            }
            if v.starts_with("--eval=") || v.starts_with("--print=") {
                codes.push(
                    v.split_once('=')
                        .map(|(_, x)| x.to_owned())
                        .unwrap_or_default(),
                );
                k = after;
                continue;
            }
            if n == "perl" && perl_in_place(v) {
                self.in_place(args.get(after..).unwrap_or_default(), cwd, "perl")?;
            }
            let valued = [
                "-r",
                "--require",
                "--import",
                "--loader",
                "-m",
                "-M",
                "-I",
                "-x",
            ];
            if valued.contains(&v) && n != "perl" {
                k = k.saturating_add(2);
                continue;
            }
            if v.starts_with('-') && v != "-" {
                k = after;
                continue;
            }
            script = Some(a);
            break;
        }
        if let Some(sw) = script {
            if sw.v != "-" && !sw.dynamic {
                let abs = self.canonical(&sw.v, cwd)?;
                if abs.as_ref().is_some_and(|a| self.world.is_journal_tool(a)) {
                    return same(); // the one writer of the journal
                }
                if let Some(text) = self.read_script(abs.as_ref()) {
                    self.quiet(|j| check(j.world.code(j.call, &text, cwd, lang)))?;
                }
            } else if sw.dynamic && self.call.names_journal {
                let what = if sw.v.is_empty() {
                    "a computed script"
                } else {
                    sw.v.as_str()
                };
                return Err(Halt::Refuse(dyn_refusal(what)));
            }
        }
        let script_text = script.map(|s| s.v.as_str()).unwrap_or_default();
        if is_lane(script_text) {
            if let Some(e) = args.iter().position(|a| a.v == "--") {
                let rest = args.get(e.saturating_add(1)..).unwrap_or_default();
                self.command(rest, &Cmd::default(), &[], ctx, cwd)?;
            }
            return same();
        }
        if (script_text.is_empty() || script_text == "-") && codes.is_empty() {
            let body = if c.body.is_empty() {
                prev.last().map(|p| p.body.clone()).unwrap_or_default()
            } else {
                c.body.clone()
            };
            codes.push(body);
        }
        for code in &codes {
            check(self.world.code(self.call, code, cwd, lang))?;
        }
        same()
    }

    fn xargs(
        &mut self,
        args: &[Word],
        c: &Cmd,
        prev: &[Cmd],
        ctx: &mut Ctx,
        cwd: &Path,
    ) -> Step<()> {
        const VALUED: [&str; 15] = [
            "-a",
            "--arg-file",
            "-d",
            "--delimiter",
            "-E",
            "-I",
            "-L",
            "-l",
            "-n",
            "--max-args",
            "-P",
            "--max-procs",
            "-s",
            "--max-chars",
            "--process-slot-var",
        ];
        let mut k = 0usize;
        while let Some(a) = args.get(k).filter(|a| a.v.starts_with('-')) {
            k = k.saturating_add(if VALUED.contains(&a.v.as_str()) { 2 } else { 1 });
        }
        let inner = args.get(k..).unwrap_or_default();
        let Some((first, rest)) = inner.split_first() else {
            return Ok(());
        };
        let ib = base(&first.v);
        let io = options_of(rest);
        let mode = if DELETE.contains(&ib.as_str()) || ib == "mv" {
            Some(Mode::Delete)
        } else if ib == "truncate"
            || ib == "tee"
            || (ib == "sed" && io.iter().any(|o| sed_in_place(o)))
            || (ib == "perl" && io.iter().any(|o| perl_in_place(o)))
        {
            Some(Mode::Overwrite)
        } else if ib == "git" && rest.iter().any(|a| a.v == "rm" || a.v == "mv") {
            Some(Mode::Delete)
        } else {
            None
        };
        if let Some(mode) = mode {
            let verb = format!("{ib} (through xargs)");
            for p in prev {
                for y in p.words.get(1..).unwrap_or_default() {
                    let x = self.expand(y, &ctx.vars, cwd);
                    if !x.v.starts_with('-') {
                        self.hit(&x, mode, cwd, &verb)?;
                    }
                }
            }
        }
        self.command(inner, c, prev, ctx, cwd)?;
        Ok(())
    }

    fn powershell_command(
        &mut self,
        n: &str,
        args: &[Word],
        prev: &[Cmd],
        ctx: &Ctx,
        cwd: &Path,
    ) -> Step<PathBuf> {
        // Get-ChildItem x | Remove-Item: the items come down the pipeline from the commands before. `psCommand`
        // takes them from `prev`; `calls::ps_command` has no `prev`, so they are given to it as positional words.
        let mut given: Vec<Word> = Vec::new();
        if PS_DELETE.contains(&n) {
            let p = PsParams::read(
                args,
                &PATHS,
                &["filter", "include", "exclude", "credential", "stream"],
            );
            if !p.has("whatif") && p.pick(&PATHS).is_empty() && p.pos.is_empty() {
                for c in prev {
                    for y in c.words.get(1..).unwrap_or_default() {
                        let x = self.expand(y, &ctx.vars, cwd);
                        if !x.v.starts_with('-') {
                            given.push(x);
                        }
                    }
                }
            }
        }
        given.extend_from_slice(args);
        check(self.world.ps(self.call, n, &given, cwd))?;
        Ok(cwd.to_path_buf())
    }

    fn cmd_command(&mut self, n: &str, args: &[Word], cwd: &Path) -> Step<()> {
        let o = operands(args, &[], true);
        if CMD_DELETE.contains(&n) {
            for t in &o {
                self.hit(t, Mode::Delete, cwd, n)?;
            }
        } else if n == "copy" || n == "xcopy" {
            if let Some((last, srcs)) = o.split_last().filter(|_| o.len() >= 2) {
                self.dest(srcs, last, cwd, n)?;
            }
        } else if n == "move" {
            if let Some((last, srcs)) = o.split_last().filter(|_| o.len() >= 2) {
                for s in srcs {
                    self.hit(s, Mode::Delete, cwd, n)?;
                }
                self.dest(srcs, last, cwd, n)?;
            }
        } else if (n == "ren" || n == "rename")
            && let Some(o0) = o.first()
        {
            self.hit(o0, Mode::Delete, cwd, n)?;
            if let Some(o1) = o.get(1).filter(|_| !o0.dynamic) {
                // join(dirname(canonical(...))): a null path makes the JavaScript throw a TypeError
                let abs = self.canonical(&o0.v, cwd)?.ok_or(Halt::Fault)?;
                let target = join(&dirname(&abs.to_string_lossy()), &o1.v);
                self.hit(&word(target), Mode::Overwrite, cwd, n)?;
            }
        }
        Ok(())
    }

    fn sh_command(&mut self, n: &str, args: &[Word], cwd: &Path) -> Step<()> {
        if DELETE.contains(&n) {
            let valued: &[&str] = if n == "shred" {
                &["-n", "-s", "--iterations", "--size"]
            } else {
                &[]
            };
            for t in operands(args, valued, false) {
                self.hit(&t, Mode::Delete, cwd, n)?;
            }
            return Ok(());
        }
        match n {
            "truncate" => {
                for t in operands(args, &["-s", "--size", "-r", "--reference"], false) {
                    self.hit(&t, Mode::Overwrite, cwd, n)?;
                }
            }
            "tee" => {
                let app = options_of(args)
                    .iter()
                    .any(|o| o == "--append" || letters_hold(o, 'a'));
                let (mode, verb) = if app {
                    (Mode::Append, "append to")
                } else {
                    (Mode::Overwrite, "overwrite")
                };
                for t in operands(args, &[], false) {
                    self.hit(&t, mode, cwd, verb)?;
                }
            }
            "cp" | "install" | "ln" | "rsync" | "mv" => self.copy(n, args, cwd)?,
            "rename" => {
                for t in operands(args, &[], false) {
                    self.hit(&t, Mode::Delete, cwd, n)?;
                }
            }
            "touch" => {
                for t in operands(args, &["-r", "--reference", "-d", "--date", "-t"], false) {
                    self.hit(&t, Mode::Touch, cwd, n)?;
                }
            }
            "sed" => self.in_place(args, cwd, "sed")?,
            "dd" => {
                for a in args {
                    if let Some(of) = a.v.strip_prefix("of=") {
                        let t = Word {
                            v: of.to_owned(),
                            ..a.clone()
                        };
                        self.hit(&t, Mode::Overwrite, cwd, "overwrite (dd)")?;
                    }
                }
            }
            "find" => self.find(args, cwd)?,
            "git" => check(self.world.git(self.call, args, cwd))?,
            _ => {}
        }
        Ok(())
    }

    fn copy(&mut self, n: &str, args: &[Word], cwd: &Path) -> Step<()> {
        let valued = [
            "-t",
            "--target-directory",
            "-S",
            "--suffix",
            "-m",
            "--mode",
            "-o",
            "--owner",
            "-g",
            "--group",
            "-e",
            "--rsh",
        ];
        let o = operands(args, &valued, false);
        let mut t: Option<Word> = None;
        for (k, a) in args.iter().enumerate() {
            if a.v == "-t" || a.v == "--target-directory" {
                t = args.get(k.saturating_add(1)).cloned();
            } else if let Some(rest) = a.v.strip_prefix("--target-directory=") {
                t = Some(Word {
                    v: rest.to_owned(),
                    ..a.clone()
                });
            }
        }
        let (srcs, d): (&[Word], Option<&Word>) = match &t {
            Some(t) => (&o, Some(t)),
            None => match o.split_last() {
                Some((last, rest)) => (rest, (o.len() >= 2).then_some(last)),
                None => (&[], None),
            },
        };
        let moving = n == "mv";
        if moving {
            for s in srcs {
                self.hit(s, Mode::Delete, cwd, "move")?;
            }
        }
        if let Some(d) = d.filter(|_| !srcs.is_empty()) {
            self.dest(srcs, d, cwd, if moving { "move onto" } else { "overwrite" })?;
        }
        Ok(())
    }

    /// The JavaScript's `inPlace(args, cwd, tool)`.
    fn in_place(&mut self, args: &[Word], cwd: &Path, tool: &str) -> Step<()> {
        let opts = options_of(args);
        let on = tool == "perl" || opts.iter().any(|o| sed_in_place(o));
        if !on {
            return Ok(());
        }
        let has_script = opts.iter().any(|o| {
            ["-e", "--expression", "-f", "--file", "-E"].contains(&o.as_str())
                || o.starts_with("--expression=")
                || o.starts_with("--file=")
        });
        let valued = [
            "-e",
            "--expression",
            "-f",
            "--file",
            "-l",
            "--line-length",
            "-E",
            "-M",
            "-I",
        ];
        let o = operands(args, &valued, false);
        let targets = if has_script {
            o.as_slice()
        } else {
            o.get(1..).unwrap_or_default()
        };
        let verb = format!("edit in place ({tool} -i)");
        for t in targets {
            self.hit(t, Mode::Overwrite, cwd, &verb)?;
        }
        Ok(())
    }

    /// The JavaScript's `dest(srcs, d, cwd, verb)`: cp, mv and ln destinations; into a folder each source keeps its
    /// name.
    ///
    /// # Errors
    /// The first refusal, or a fault where the JavaScript throws.
    pub fn dest(&mut self, srcs: &[Word], d: &Word, cwd: &Path, verb: &str) -> Step<()> {
        if d.dynamic {
            return Ok(());
        }
        let Some(d_abs) = self.canonical(&d.v, cwd)? else {
            return Ok(());
        };
        let is_dir = self.world.stat_dir(&d_abs).unwrap_or(false);
        if !is_dir && !d.v.ends_with(['/', '\\']) {
            return self.hit(d, Mode::Overwrite, cwd, verb);
        }
        // a folder named with a trailing slash that does not exist yet (mkdir -p x && cp f x/) is judged as the
        // folder it will be
        let d_str = d_abs.to_string_lossy().into_owned();
        for s in srcs {
            if s.dynamic {
                continue;
            }
            if s.glob {
                self.dest_glob(s, &d_str, cwd, verb)?;
                continue;
            }
            let Some(s_abs) = self.canonical(&s.v, cwd)? else {
                continue;
            };
            let target = join(&d_str, &basename(&s_abs.to_string_lossy()));
            self.hit(&word(target), Mode::Overwrite, cwd, verb)?;
        }
        Ok(())
    }

    /// A source with a pattern: each name in its folder the pattern matches (at most 500).
    fn dest_glob(&mut self, s: &Word, d_str: &str, cwd: &Path, verb: &str) -> Step<()> {
        let chars: Vec<char> = s.v.chars().collect();
        let k = chars
            .iter()
            .position(|c| matches!(c, '*' | '?' | '[' | '{'))
            .unwrap_or(0);
        let cut = last_index_of(&chars, '/', k).max(last_index_of(&chars, '\\', k));
        let (dir_part, pat): (String, String) = match cut {
            Some(c) => (
                chars
                    .get(..=c)
                    .map(|x| x.iter().collect())
                    .unwrap_or_default(),
                chars
                    .get(c.saturating_add(1)..)
                    .map(|x| x.iter().collect())
                    .unwrap_or_default(),
            ),
            None => (".".to_owned(), s.v.clone()),
        };
        let dir = self.canonical(&dir_part, cwd)?;
        if pat.contains(['/', '\\']) {
            return Ok(());
        }
        let re = Pattern::new(&pat).map_err(|_| Halt::Fault)?;
        let names = dir.and_then(|d| self.world.list(&d)).unwrap_or_default();
        for x in names.iter().filter(|x| re.matches(x)).take(500) {
            self.hit(&word(join(d_str, x)), Mode::Overwrite, cwd, verb)?;
        }
        Ok(())
    }

    /// The JavaScript's `findCmd(args, cwd)`.
    fn find(&mut self, args: &[Word], cwd: &Path) -> Step<()> {
        let mut k = 0usize;
        while args
            .get(k)
            .is_some_and(|a| ["-H", "-L", "-P"].contains(&a.v.as_str()))
        {
            k = k.saturating_add(1);
        }
        let mut starts: Vec<Word> = Vec::new();
        while let Some(a) = args
            .get(k)
            .filter(|a| !a.v.starts_with(['-', '(', '!', ')']))
        {
            starts.push(a.clone());
            k = k.saturating_add(1);
        }
        let rest: Vec<&str> = args
            .get(k..)
            .unwrap_or_default()
            .iter()
            .map(|a| a.v.as_str())
            .collect();
        let mut harmful = rest.contains(&"-delete");
        for (e, x) in rest.iter().enumerate() {
            if !["-exec", "-execdir", "-ok", "-okdir"].contains(x) {
                continue;
            }
            let b = base(rest.get(e.saturating_add(1)).copied().unwrap_or_default());
            let end = rest
                .iter()
                .enumerate()
                .position(|(y, x)| y > e && (*x == ";" || *x == "+"))
                .unwrap_or_else(|| rest.len().saturating_sub(1));
            let tail = rest.get(e.saturating_add(2)..end).unwrap_or_default();
            if DELETE.contains(&b.as_str())
                || ["mv", "truncate", "tee"].contains(&b.as_str())
                || (b == "sed" && tail.iter().any(|o| sed_in_place(o)))
                || (b == "perl" && tail.iter().any(|o| perl_in_place(o)))
            {
                harmful = true;
            }
        }
        if harmful {
            if starts.is_empty() {
                starts.push(word(".".to_owned()));
            }
            for s in &starts {
                self.hit(s, Mode::Delete, cwd, "change files under (find)")?;
            }
        }
        Ok(())
    }
}

/// `/(^|[\\/])lane\.mjs$/i`.
fn is_lane(script: &str) -> bool {
    let low = script.to_ascii_lowercase();
    low.strip_suffix("lane.mjs")
        .is_some_and(|head| head.is_empty() || head.ends_with(['/', '\\']))
}
