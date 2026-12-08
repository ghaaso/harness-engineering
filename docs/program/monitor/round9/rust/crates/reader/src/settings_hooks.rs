//! Which hooks a session's project sets up, read where Claude Code itself reads them for any user (his finding tt2-0001):
//! the user's settings (`<config>/settings.json`, the config folder being `CLAUDE_CONFIG_DIR` when set, else
//! `<home>/.claude`), the project's `.claude/settings.json`, its `.claude/settings.local.json`, and the hooks file of each
//! installed plugin that is on for the project, where that file has the settings' shape. Each hook is recorded in the file
//! it was read from. No table of one repository's hook names decides what exists: a hook is named from its own command.

use crate::paths::path_key;
use serde::Serialize;
use serde_json::Value;
use std::ffi::OsStr;
use std::path::{Path, PathBuf};

/// Where a hook is set up.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Source {
    /// The user's settings: every project of the user has it.
    User,
    /// The project's `.claude/settings.json`.
    Project,
    /// The project's `.claude/settings.local.json`.
    Local,
    /// An installed plugin's hooks file.
    Plugin,
}

/// One hook set up for a project, recorded in `file`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct HookSet {
    /// `hook:<name>`, the id the page knows it by.
    pub part: String,
    /// Its name, from its command ([`hook_name`]).
    pub name: String,
    /// Claude Code's event it runs on (`PreToolUse`, `Stop`, ...), as the file names it.
    pub event: String,
    /// The tools it runs for; empty when the entry names none.
    pub matcher: String,
    /// Its command line (or, for a hook of another type, that type's text).
    pub command: String,
    pub source: Source,
    /// The file it was read from.
    pub file: String,
}

/// One settings file looked at, and whether it was there.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct SettingsRead {
    pub file: String,
    pub source: Source,
    pub found: bool,
}

/// The hooks a project sets up, and the files that say so.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
pub struct ProjectHooks {
    pub set: Vec<HookSet>,
    pub read: Vec<SettingsRead>,
}

impl ProjectHooks {
    /// The names of the hooks set up, each once.
    #[must_use]
    pub fn names(&self) -> Vec<String> {
        let mut out: Vec<String> = Vec::new();
        for h in &self.set {
            if !out.contains(&h.name) {
                out.push(h.name.clone());
            }
        }
        out
    }
}

/// Claude Code's config folder for the user whose home is `home`: `CLAUDE_CONFIG_DIR` when it is set (`from_env`),
/// else `<home>/.claude`. The sessions store is its `projects` folder.
#[must_use]
pub fn config_dir(home: &Path, from_env: Option<&OsStr>) -> PathBuf {
    match from_env.filter(|v| !v.is_empty()) {
        Some(dir) => PathBuf::from(dir),
        None => home.join(".claude"),
    }
}

/// [`config_dir`] with this process's `CLAUDE_CONFIG_DIR`.
#[must_use]
pub fn config_dir_of(home: &Path) -> PathBuf {
    config_dir(home, std::env::var_os("CLAUDE_CONFIG_DIR").as_deref())
}

/// A command's words, as a shell splits them: quotes kept together and taken off.
fn words(command: &str) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    let mut cur = String::new();
    let mut quote: Option<char> = None;
    let mut any = false;
    for c in command.chars() {
        match quote {
            Some(q) if c == q => quote = None,
            Some(_) => cur.push(c),
            None if c == '"' || c == '\'' => {
                quote = Some(c);
                any = true;
            }
            None if c.is_whitespace() => {
                if any || !cur.is_empty() {
                    out.push(std::mem::take(&mut cur));
                }
                any = false;
            }
            None => cur.push(c),
        }
    }
    if any || !cur.is_empty() {
        out.push(cur);
    }
    out
}

/// The programs that run a script, not a hook of their own.
const RUNNERS: [&str; 20] = [
    "node",
    "bun",
    "deno",
    "python",
    "python3",
    "py",
    "bash",
    "sh",
    "zsh",
    "pwsh",
    "powershell",
    "cmd",
    "npx",
    "uv",
    "uvx",
    "ruby",
    "perl",
    "env",
    "exec",
    "call",
];

/// The last part of a word, without its folders and extension.
fn stem(word: &str) -> String {
    let last = word.rsplit(['/', '\\']).next().unwrap_or(word);
    match last.rsplit_once('.') {
        Some((s, ext)) if !s.is_empty() && !ext.is_empty() && ext.len() <= 4 => s.to_string(),
        _ => last.to_string(),
    }
}

/// A word that names a file: it holds a folder or has an extension.
fn names_a_file(word: &str) -> bool {
    word.contains('/')
        || word.contains('\\')
        || stem(word) != word.rsplit(['/', '\\']).next().unwrap_or(word)
}

/// A hook's name from its command: the script it runs (`node "x/hooks/plan-gate.mjs"` is `plan-gate`, `lint.sh` is
/// `lint`), else the first word that is not a program that runs scripts (`notify-send done` is `notify-send`).
#[must_use]
pub fn hook_name(command: &str) -> String {
    let w = words(command);
    let runner = |x: &str| RUNNERS.contains(&stem(x).to_lowercase().as_str());
    let pick = w
        .iter()
        .find(|x| !x.starts_with('-') && names_a_file(x) && !runner(x))
        .or_else(|| w.iter().find(|x| !x.starts_with('-') && !runner(x)))
        .or_else(|| w.first());
    pick.map(|x| stem(x))
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| "hook".to_string())
}

/// The file a command runs, as the command gives it; empty when it names none.
#[must_use]
pub fn script_of(command: &str) -> String {
    let runner = |x: &str| RUNNERS.contains(&stem(x).to_lowercase().as_str());
    words(command)
        .into_iter()
        .find(|x| !x.starts_with('-') && names_a_file(x) && !runner(x))
        .unwrap_or_default()
}

/// The page's id of a hook named `name`.
#[must_use]
pub fn part_of(name: &str) -> String {
    let id: String = name
        .chars()
        .map(|c| {
            if c.is_alphanumeric() || matches!(c, '-' | '_' | '.') {
                c.to_ascii_lowercase()
            } else {
                '-'
            }
        })
        .collect();
    format!("hook:{id}")
}

/// The hooks of one settings object (`{"hooks": {"<Event>": [{"matcher": .., "hooks": [{"type": .., "command": ..}]}]}}`).
fn entries(v: &Value, source: Source, file: &str) -> Vec<HookSet> {
    let mut out = Vec::new();
    let Some(events) = v.get("hooks").and_then(Value::as_object) else {
        return out;
    };
    for (event, groups) in events {
        for g in groups.as_array().into_iter().flatten() {
            let matcher = g.get("matcher").and_then(Value::as_str).unwrap_or("");
            for h in g
                .get("hooks")
                .and_then(Value::as_array)
                .into_iter()
                .flatten()
            {
                let kind = h.get("type").and_then(Value::as_str).unwrap_or("command");
                let (command, name) = match h.get("command").and_then(Value::as_str) {
                    Some(c) => (c.to_string(), hook_name(c)),
                    None => (
                        h.get("prompt")
                            .and_then(Value::as_str)
                            .unwrap_or("")
                            .to_string(),
                        format!("{kind} hook"),
                    ),
                };
                out.push(HookSet {
                    part: part_of(&name),
                    name,
                    event: event.clone(),
                    matcher: matcher.to_string(),
                    command,
                    source,
                    file: file.to_string(),
                });
            }
        }
    }
    out
}

/// A path as the page shows it: forward slashes.
fn shown(p: &Path) -> String {
    p.display().to_string().replace('\\', "/")
}

/// Reads one settings file into `into`; says whether it was there.
fn read_file(path: &Path, source: Source, into: &mut ProjectHooks) {
    let text = std::fs::read(path).ok();
    let file = shown(path);
    into.read.push(SettingsRead {
        file: file.clone(),
        source,
        found: text.is_some(),
    });
    if let Some(v) = text.and_then(|t| serde_json::from_slice::<Value>(&t).ok()) {
        into.set.extend(entries(&v, source, &file));
    }
}

/// The installed plugins that are on for `project`: each one's install folder.
fn plugin_folders(config: &Path, project: &Path) -> Vec<PathBuf> {
    let Some(v) = std::fs::read(config.join("plugins").join("installed_plugins.json"))
        .ok()
        .and_then(|t| serde_json::from_slice::<Value>(&t).ok())
    else {
        return Vec::new();
    };
    let here = path_key(&project.to_string_lossy());
    let mut out = Vec::new();
    for list in v
        .get("plugins")
        .and_then(Value::as_object)
        .into_iter()
        .flat_map(|o| o.values())
    {
        for p in list.as_array().into_iter().flatten() {
            let scope = p.get("scope").and_then(Value::as_str).unwrap_or("");
            let for_here = p
                .get("projectPath")
                .and_then(Value::as_str)
                .is_some_and(|pp| path_key(pp) == here);
            if (scope == "user" || for_here)
                && let Some(dir) = p.get("installPath").and_then(Value::as_str)
            {
                out.push(PathBuf::from(dir));
            }
        }
    }
    out
}

/// The hooks `project` sets up for a user whose config folder is `config`, each recorded in its file, with every file
/// looked at (found or not).
#[must_use]
pub fn project_hooks(project: &Path, config: &Path) -> ProjectHooks {
    let mut out = ProjectHooks::default();
    read_file(&config.join("settings.json"), Source::User, &mut out);
    let dot = project.join(".claude");
    read_file(&dot.join("settings.json"), Source::Project, &mut out);
    read_file(&dot.join("settings.local.json"), Source::Local, &mut out);
    for dir in plugin_folders(config, project) {
        read_file(
            &dir.join("hooks").join("hooks.json"),
            Source::Plugin,
            &mut out,
        );
    }
    out
}

/// Whether the folder `cwd` is in the project `root` (the same folder or under it).
#[must_use]
pub fn within(cwd: &str, root: &Path) -> bool {
    let (c, r) = (path_key(cwd), path_key(&root.to_string_lossy()));
    !c.is_empty() && (c == r || c.strip_prefix(&r).is_some_and(|rest| rest.starts_with('/')))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_hook_is_named_from_its_own_command() {
        for (command, name) in [
            ("node \"C:/x/y/hooks/plan-gate.mjs\"", "plan-gate"),
            ("lint.sh", "lint"),
            ("node guard.js --strict", "guard"),
            ("bash ./scripts/check.sh", "check"),
            ("notify-send done", "notify-send"),
            ("${CLAUDE_PLUGIN_ROOT}/hooks/format.py", "format"),
            ("python3 -m black .", "black"),
            ("C:/tools/node.exe run.js", "run"),
        ] {
            assert_eq!(hook_name(command), name, "{command}");
        }
    }

    #[test]
    fn the_config_folder_is_claude_config_dir_when_set_else_the_homes_dot_claude() {
        let home = Path::new("/home/sam");
        assert_eq!(config_dir(home, None), home.join(".claude"));
        assert_eq!(config_dir(home, Some(OsStr::new(""))), home.join(".claude"));
        assert_eq!(
            config_dir(home, Some(OsStr::new("/srv/claude-conf"))),
            PathBuf::from("/srv/claude-conf")
        );
    }

    #[test]
    fn a_users_hook_is_read_from_the_config_folder_claude_config_dir_names() -> Result<(), String> {
        let root = std::env::temp_dir().join(format!("ts-f3-config-{}", std::process::id()));
        std::fs::remove_dir_all(&root).ok();
        let conf = root.join("elsewhere");
        let project = root.join("shop");
        std::fs::create_dir_all(&conf).map_err(|e| e.to_string())?;
        std::fs::create_dir_all(&project).map_err(|e| e.to_string())?;
        std::fs::write(
            conf.join("settings.json"),
            r#"{"hooks":{"Stop":[{"hooks":[{"type":"command","command":"say done"}]}]}}"#,
        )
        .map_err(|e| e.to_string())?;
        let config = config_dir(&root.join("home"), Some(conf.as_os_str()));
        let h = project_hooks(&project, &config);
        std::fs::remove_dir_all(&root).ok();
        assert_eq!(h.names(), ["say"]);
        assert_eq!(h.set.first().map(|s| s.source), Some(Source::User));
        assert_eq!(h.read.len(), 3);
        Ok(())
    }

    #[test]
    fn a_plugin_hooks_file_of_another_shape_gives_no_hook() {
        let v: Value = serde_json::json!({"modules": ["./register.mjs"]});
        assert!(entries(&v, Source::Plugin, "x").is_empty());
    }

    #[test]
    fn a_folder_is_within_its_project_and_not_within_a_sibling() {
        let root = Path::new("C:/work/shop");
        assert!(within("C:\\work\\shop", root));
        assert!(within("c:/work/shop/src", root));
        assert!(!within("C:/work/shop2", root));
        assert!(!within("", root));
    }
}
