//! The inputs the JavaScript reads from its own folders, embedded from their repository paths (no copies):
//! the replay copy's parts and tags, and the parts list with the rules that place a call (harness-parts.json).

use crate::error::ReadError;
use crate::js::{self, Matcher};
use regex::Regex;
use serde_json::Value;
use std::collections::{BTreeMap, HashMap};

const DATA_JS: &str = include_str!("../../../../../round8/clickable/shared/data.js");
const PARTS_JSON: &str = include_str!("../../../../../build/round3/harness-parts.json");

/// The replay copy: its parts list (passed through) and the tag it already gives each session.
pub struct Replay {
    pub parts: Vec<Value>,
    pub tags: BTreeMap<String, String>,
}

/// Reads the replay copy.
///
/// # Errors
/// `ReadError::Json` when the embedded text is not the expected object.
pub fn replay() -> Result<Replay, ReadError> {
    let marker = "window.TOOL_DATA = ";
    let body = DATA_JS
        .find(marker)
        .and_then(|at| DATA_JS.get(at.saturating_add(marker.len())..))
        .unwrap_or("");
    let data = serde_json::Deserializer::from_str(body)
        .into_iter::<Value>()
        .next()
        .ok_or_else(|| ReadError::Args("the replay data holds no object".to_string()))?
        .map_err(|source| ReadError::Json {
            what: "the replay data".to_string(),
            source,
        })?;
    let parts = js::get(&data, "parts")
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default();
    let mut tags = BTreeMap::new();
    for s in js::get(&data, "sessions")
        .and_then(Value::as_array)
        .map_or(&[][..], Vec::as_slice)
    {
        if let (Some(id), Some(tag)) = (js::text(js::get(s, "id")), js::text(js::get(s, "tag"))) {
            tags.insert(id.to_string(), tag.to_string());
        }
    }
    Ok(Replay { parts, tags })
}

/// The compiled patterns of the read step.
pub struct Rx {
    /// A hook file named in a text.
    pub hook: Regex,
    /// A redirection target of a shell command.
    pub redir: Regex,
    pub land: Regex,
    pub learn: Regex,
    pub test: Regex,
}

/// One part and the rules that recognise it.
pub struct PartMatcher {
    pub id: String,
    /// The place (step) of the map it belongs to.
    pub step: Option<String>,
    paths: Vec<Matcher>,
    tools: Vec<Regex>,
    agents: Vec<Regex>,
    commands: Vec<Regex>,
}

/// The parts list compiled: places, place index, per-part matchers.
pub struct PartsIndex {
    pub parts: Vec<PartMatcher>,
    /// `<pipeline>.<step index>` to its place number.
    pub place_index: HashMap<String, usize>,
    pub rx: Rx,
}

fn strings_of(v: Option<&Value>) -> Vec<String> {
    v.and_then(Value::as_array)
        .map(|a| {
            a.iter()
                .filter_map(|x| x.as_str().map(str::to_string))
                .collect()
        })
        .unwrap_or_default()
}

/// Compiles the parts list.
///
/// # Errors
/// `ReadError::Json` or `ReadError::Regex` when the list or one of its patterns is bad.
pub fn parts_index() -> Result<PartsIndex, ReadError> {
    let file: Value = serde_json::from_str(PARTS_JSON).map_err(|source| ReadError::Json {
        what: "harness-parts".to_string(),
        source,
    })?;
    let mut place_index = HashMap::new();
    let mut n = 0usize;
    for p in js::get(&file, "pipelines")
        .and_then(Value::as_array)
        .map_or(&[][..], Vec::as_slice)
    {
        let id = js::text(js::get(p, "id")).unwrap_or("");
        let steps = js::get(p, "steps")
            .and_then(Value::as_array)
            .map_or(0, Vec::len);
        for i in 0..steps {
            place_index.insert(format!("{id}.{i}"), n);
            n = n.saturating_add(1);
        }
    }
    let mut parts = Vec::new();
    for p in js::get(&file, "parts")
        .and_then(Value::as_array)
        .map_or(&[][..], Vec::as_slice)
    {
        let m = js::get(p, "match");
        let field = |k: &str| strings_of(m.and_then(|m| js::get(m, k)));
        let mut paths = Vec::new();
        for x in field("paths") {
            paths.push(Matcher::new(&x, "im")?);
        }
        let mut tools = Vec::new();
        for x in field("tools") {
            tools.push(js::regex(&x, "")?);
        }
        let mut agents = Vec::new();
        for x in field("agents") {
            agents.push(js::regex(&format!("^{x}$"), "")?);
        }
        let mut commands = Vec::new();
        for x in field("commands") {
            commands.push(js::regex(&x, "")?);
        }
        parts.push(PartMatcher {
            id: js::text(js::get(p, "id")).unwrap_or("").to_string(),
            step: js::text(js::get(p, "step"))
                .filter(|s| !s.is_empty())
                .map(str::to_string),
            paths,
            tools,
            agents,
            commands,
        });
    }
    let rx = Rx {
        hook: js::regex(concat!(r"hooks/([a-z-]+)\.m", "js"), "")?,
        redir: js::regex(
            r#"(?:>>?|\btee(?:\s+-a)?|Add-Content|Set-Content|Out-File)\s+(?:-\w+\s+)*["']?([^\s"'|;&<>]+)"#,
            "",
        )?,
        land: js::regex(
            r"(^|[;&|(]\s*|\s)git(\s+-[cC]\s+\S+)*\s+(commit|merge|push|rebase|cherry-pick)(\s|$)|\bgh\s+pr\s+(create|merge)\b",
            "",
        )?,
        learn: js::regex(
            concat!(
                r#"tools\/journal\.m"#,
                r#"js[^|;&\n]*--append|(>>|tee -a|Add-Content)\s*["']?[^\s"'|]*library[\\/]+journal[\\/]"#
            ),
            "",
        )?,
        test: js::regex(
            r"node\s+(--test\b|\S*\.test\.(mjs|js|ts)\b|\S*(check-commit|selftest|model-check)\S*)|\bnpm\s+(run\s+)?test\b|\bnpx\s+(vitest|jest)\b|\bpytest\b|\btlc\b",
            "",
        )?,
    };
    Ok(PartsIndex {
        parts,
        place_index,
        rx,
    })
}

impl PartMatcher {
    /// Whether one of its path rules matches the text.
    #[must_use]
    pub fn on_path(&self, text: &str) -> bool {
        self.paths.iter().any(|m| m.is_match(text))
    }

    /// Whether one of its tool-name rules matches.
    #[must_use]
    pub fn on_tool(&self, name: &str) -> bool {
        self.tools.iter().any(|r| r.is_match(name))
    }

    /// Whether one of its helper-type rules matches.
    #[must_use]
    pub fn on_agent(&self, kind: &str) -> bool {
        self.agents.iter().any(|r| r.is_match(kind))
    }

    /// Whether one of its command rules matches.
    #[must_use]
    pub fn on_command(&self, cmd: &str) -> bool {
        self.commands.iter().any(|r| r.is_match(cmd))
    }
}

impl PartsIndex {
    /// The parts whose path rules match the text, in list order.
    #[must_use]
    pub fn by_path(&self, text: &str) -> Vec<&PartMatcher> {
        self.parts.iter().filter(|p| p.on_path(text)).collect()
    }

    /// The map places of the parts the text names (`partsIn`).
    #[must_use]
    pub fn steps_in(&self, text: &str) -> Vec<String> {
        self.by_path(text)
            .iter()
            .filter_map(|p| p.step.clone())
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_replay_copy_is_read() {
        let r = replay();
        assert!(
            r.as_ref()
                .is_ok_and(|r| !r.parts.is_empty() && !r.tags.is_empty())
        );
    }

    #[test]
    fn the_parts_list_compiles() {
        let p = parts_index();
        assert!(
            p.as_ref()
                .is_ok_and(|p| !p.parts.is_empty() && !p.place_index.is_empty())
        );
    }

    #[test]
    fn a_hook_file_names_its_part() {
        let p = parts_index();
        let hit = p
            .as_ref()
            .map(|p| p.by_path("x/.claude/hooks/record-guard.m\u{6a}s\n").len());
        assert!(matches!(hit, Ok(n) if n > 0));
    }
}
