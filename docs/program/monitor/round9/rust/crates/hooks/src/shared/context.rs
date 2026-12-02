//! Where a hook program runs: its arguments, the clone of the harness repository, and kit mode, as
//! `.claude/hooks/kit-mode.mjs` works kit mode out.
//!
//! The program is wired as
//! `"<clone>/harness-kit/rust/target/release/kit-<hook>" --harness-kit "--clone=<clone>" "--project=<project>"
//! [--no-usage-tool]`. Without `--harness-kit` it behaves as its JavaScript hook does on the owner's PC.

use crate::shared::paths;
use std::path::{Path, PathBuf};

/// The argument that turns kit mode on.
pub const MARK: &str = "--harness-kit";

/// The file whose folder marks a clone when `--clone=` is not given: `<clone>/.claude/hooks/tier-routes.json`.
const CLONE_MARK: [&str; 3] = [".claude", "hooks", "tier-routes.json"];

/// The variable Claude Code sets for every hook it starts: the project folder, whose `.claude/hooks` holds the
/// JavaScript hooks the settings name (`$CLAUDE_PROJECT_DIR/.claude/hooks/<hook>.mjs`).
pub const PROJECT_DIR_VAR: &str = "CLAUDE_PROJECT_DIR";

/// What a hook program knows before it reads its input.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Context {
    /// The program's arguments after its name, as text, without the `--clone=` ones.
    pub args: Vec<String>,
    /// The clone: the last `--clone=<folder>` (resolved as Node's `path.resolve` does, not made real); without it
    /// `CLAUDE_PROJECT_DIR` when that folder holds the clone's mark (the folder whose `.claude/hooks` the JavaScript
    /// hook runs from, wherever the program itself lies); without that the nearest folder above the program that
    /// holds the mark; without that the program's own folder (files read from the clone are then missing, and the
    /// hook fails as its JavaScript one does when they are).
    pub clone: PathBuf,
    /// The current folder, against which relative paths are resolved.
    pub cwd: PathBuf,
    /// `Some` with `--harness-kit`.
    pub kit: Option<Kit>,
}

/// Kit mode's folders (CONTRACT.md section 2). Every path is absolute.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Kit {
    /// `--project=<folder>` or `--project <folder>` (the last one; trimmed; resolved), else the clone.
    pub project: PathBuf,
    /// `<project>/.harness`: state files, `WIDTHS.md`, `basis.json`, `kit.json`.
    pub state: PathBuf,
    /// `<project>/.harness/briefs`.
    pub briefs: PathBuf,
    /// `<project>/.claude/logs`.
    pub logs: PathBuf,
    /// `false` with `--no-usage-tool`.
    pub usage_tool: bool,
}

impl Context {
    /// The context of the running program: `std::env::args_os` (text that is not UTF-8 is replaced, never a
    /// panic), the program's own path, the current folder and `CLAUDE_PROJECT_DIR`.
    #[must_use]
    pub fn from_env() -> Self {
        let mut all = std::env::args_os().map(|a| a.to_string_lossy().into_owned());
        // The program's own name comes first.
        all.next();
        let args: Vec<String> = all.collect();
        Self::from_process(args)
    }

    /// The context for the given arguments (after the program's name, or after the hook's name), with the running
    /// program's own path, the current folder and `CLAUDE_PROJECT_DIR` read from the process.
    #[must_use]
    pub fn from_process(raw: Vec<String>) -> Self {
        let exe = std::env::current_exe().ok();
        let project_dir = std::env::var_os(PROJECT_DIR_VAR).map(PathBuf::from);
        Self::from_parts_in(raw, exe.as_deref(), &paths::cwd(), project_dir.as_deref())
    }

    /// The context for the given arguments (after the program's name), program path and current folder, with no
    /// project folder from the environment.
    #[must_use]
    pub fn from_parts(raw: Vec<String>, exe: Option<&Path>, cwd: &Path) -> Self {
        Self::from_parts_in(raw, exe, cwd, None)
    }

    /// [`Context::from_parts`] with the project folder Claude Code names in `CLAUDE_PROJECT_DIR` (`None`, or empty,
    /// when it is not set). The environment is read only by the callers, so this stays pure for the tests.
    #[must_use]
    pub fn from_parts_in(
        raw: Vec<String>,
        exe: Option<&Path>,
        cwd: &Path,
        project_dir: Option<&Path>,
    ) -> Self {
        let mut clone_arg: Option<String> = None;
        let mut args = Vec::with_capacity(raw.len());
        for a in raw {
            match a.strip_prefix("--clone=") {
                Some(v) if !v.is_empty() => clone_arg = Some(v.to_owned()),
                Some(_) => {}
                None => args.push(a),
            }
        }
        let clone = match clone_arg {
            Some(c) => paths::resolve(cwd, &[&c]),
            None => project_clone(project_dir, cwd).unwrap_or_else(|| find_clone(exe, cwd)),
        };
        let kit = args
            .iter()
            .any(|a| a == MARK)
            .then(|| kit_of(&args, &clone, cwd));
        Self {
            args,
            clone,
            cwd: cwd.to_path_buf(),
            kit,
        }
    }

    /// True when `flag` is one of the arguments, exactly.
    #[must_use]
    pub fn has(&self, flag: &str) -> bool {
        self.args.iter().any(|a| a == flag)
    }

    /// `<clone>/.claude/hooks`: where the JavaScript hooks and the files that ship beside them (`tier-routes.json`)
    /// are.
    #[must_use]
    pub fn hooks_dir(&self) -> PathBuf {
        self.clone.join(".claude").join("hooks")
    }

    /// The logs folder: `<project>/.claude/logs` in kit mode, else `<clone>/.claude/logs` (beside the hooks, where a
    /// JavaScript hook in `.claude/hooks/` writes `../logs`).
    #[must_use]
    pub fn logs(&self) -> PathBuf {
        match &self.kit {
            Some(k) => k.logs.clone(),
            None => self.clone.join(".claude").join("logs"),
        }
    }
}

/// The nearest folder above the program holding `.claude/hooks/tier-routes.json`, else the program's folder.
fn find_clone(exe: Option<&Path>, cwd: &Path) -> PathBuf {
    let Some(dir) = exe.and_then(Path::parent) else {
        return cwd.to_path_buf();
    };
    let dir = paths::resolve(cwd, &[&dir.to_string_lossy()]);
    dir.ancestors()
        .find(|d| is_clone(d))
        .map_or_else(|| dir.clone(), Path::to_path_buf)
}

/// True when `dir` holds the clone's mark, `.claude/hooks/` and the routes file in it.
fn is_clone(dir: &Path) -> bool {
    CLONE_MARK
        .iter()
        .fold(dir.to_path_buf(), |p, n| p.join(n))
        .is_file()
}

/// The project folder Claude Code names (resolved against `cwd`) when it is given, not empty, and holds the clone's
/// mark.
fn project_clone(project_dir: Option<&Path>, cwd: &Path) -> Option<PathBuf> {
    let dir = project_dir.filter(|d| !d.as_os_str().is_empty())?;
    let dir = paths::resolve(cwd, &[&dir.to_string_lossy()]);
    is_clone(&dir).then_some(dir)
}

/// kit-mode.mjs's `kitMode`: the project from `--project=<f>` or `--project <f>` (the second form only when the next
/// argument is not empty and does not start with `--`); the last one counts; blank means the clone.
fn kit_of(args: &[String], clone: &Path, cwd: &Path) -> Kit {
    let mut project: Option<&str> = None;
    for (i, a) in args.iter().enumerate() {
        if let Some(v) = a.strip_prefix("--project=") {
            project = Some(v);
        } else if a == "--project" {
            let next = i.checked_add(1).and_then(|n| args.get(n));
            if let Some(n) = next.filter(|n| !n.is_empty() && !n.starts_with("--")) {
                project = Some(n);
            }
        }
    }
    let project = match project
        .map(crate::shared::js::trim)
        .filter(|p| !p.is_empty())
    {
        Some(p) => paths::resolve(cwd, &[p]),
        None => clone.to_path_buf(),
    };
    let state = project.join(".harness");
    Kit {
        briefs: state.join("briefs"),
        logs: project.join(".claude").join("logs"),
        state,
        usage_tool: !args.iter().any(|a| a == "--no-usage-tool"),
        project,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ctx(args: &[&str]) -> Context {
        let cwd = paths::cwd();
        let mut all = vec![format!("--clone={}", cwd.join("clone").display())];
        all.extend(args.iter().map(|a| (*a).to_owned()));
        Context::from_parts(all, None, &cwd)
    }

    #[test]
    fn without_the_mark_there_is_no_kit_mode() {
        let c = ctx(&["--project=x"]);
        assert!(c.kit.is_none());
        assert_eq!(
            c.logs(),
            paths::cwd().join("clone").join(".claude").join("logs")
        );
    }

    #[test]
    fn kit_mode_puts_logs_and_state_under_the_project() {
        let c = ctx(&[MARK, "--project=her"]);
        let p = paths::cwd().join("her");
        assert_eq!(c.logs(), p.join(".claude").join("logs"));
        assert_eq!(c.kit.map(|k| k.state), Some(p.join(".harness")));
    }

    #[test]
    fn project_as_two_arguments_and_the_last_one_counts() {
        let c = ctx(&[MARK, "--project=a", "--project", "b"]);
        assert_eq!(c.kit.map(|k| k.project), Some(paths::cwd().join("b")));
    }

    #[test]
    fn project_followed_by_a_flag_is_not_taken() {
        let c = ctx(&[MARK, "--project", "--no-usage-tool"]);
        let k = c.kit;
        assert_eq!(
            k.as_ref().map(|k| k.project.clone()),
            Some(paths::cwd().join("clone"))
        );
        assert_eq!(k.map(|k| k.usage_tool), Some(false));
    }

    #[test]
    fn a_blank_project_means_the_clone() {
        let c = ctx(&[MARK, "--project=  "]);
        assert_eq!(c.kit.map(|k| k.project), Some(paths::cwd().join("clone")));
    }

    /// A fresh folder under the temporary folder; with `mark`, it holds the clone's mark.
    fn folder(name: &str, mark: bool) -> PathBuf {
        let dir = std::env::temp_dir().join(format!(
            "harness-hooks-context-{}-{name}",
            std::process::id()
        ));
        let hooks = dir.join(".claude").join("hooks");
        assert!(
            std::fs::create_dir_all(&hooks).is_ok(),
            "the test folder is made"
        );
        if mark {
            let file = CLONE_MARK.iter().fold(dir.clone(), |p, n| p.join(n));
            assert!(std::fs::write(file, "{}").is_ok(), "the mark is written");
        }
        dir
    }

    #[test]
    fn without_clone_the_project_folder_with_the_mark_is_the_clone() {
        let project = folder("project-marked", true);
        let exe = folder("program", false).join("harness-hooks.exe");
        let c = Context::from_parts_in(
            vec!["--x".to_owned()],
            Some(&exe),
            &paths::cwd(),
            Some(&project),
        );
        assert_eq!(c.clone, project);
        assert_eq!(c.logs(), project.join(".claude").join("logs"));
        assert_eq!(c.args, vec!["--x".to_owned()]);
    }

    #[test]
    fn a_project_folder_without_the_mark_falls_back_to_the_program() {
        let project = folder("project-bare", false);
        let program = folder("program-bare", false);
        let exe = program.join("harness-hooks.exe");
        let c = Context::from_parts_in(Vec::new(), Some(&exe), &paths::cwd(), Some(&project));
        assert_eq!(c.clone, program);
    }

    #[test]
    fn an_empty_project_folder_is_not_taken() {
        let program = folder("program-empty", false);
        let exe = program.join("harness-hooks.exe");
        let c = Context::from_parts_in(Vec::new(), Some(&exe), &paths::cwd(), Some(Path::new("")));
        assert_eq!(c.clone, program);
    }

    #[test]
    fn the_clone_argument_comes_before_the_project_folder() {
        let project = folder("project-second", true);
        let cwd = paths::cwd();
        let given = cwd.join("given");
        let c = Context::from_parts_in(
            vec![format!("--clone={}", given.display()), MARK.to_owned()],
            None,
            &cwd,
            Some(&project),
        );
        assert_eq!(c.clone, given);
        assert_eq!(c.kit.map(|k| k.project), Some(given));
    }

    #[test]
    fn from_parts_reads_no_project_folder() {
        let program = folder("program-pure", false);
        let exe = program.join("harness-hooks.exe");
        let c = Context::from_parts(Vec::new(), Some(&exe), &paths::cwd());
        assert_eq!(c.clone, program);
    }

    #[test]
    fn the_clone_argument_is_not_left_among_the_arguments() {
        let c = ctx(&[MARK]);
        assert_eq!(c.args, vec![MARK.to_owned()]);
        assert!(c.has(MARK));
    }
}
