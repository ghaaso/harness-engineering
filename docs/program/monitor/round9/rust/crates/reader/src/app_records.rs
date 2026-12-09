//! The desktop app's own records of its sessions (R-091, R-052): `<LOCALAPPDATA>/Claude-Data/<profile>/
//! claude-code-sessions/**/local_*.json`, read as `first-page-poc/measure.mjs` reads them (lines 3 and 22 to 34).
//! Read only, never written (C-035); opened with the default share mode, as the app keeps them open (FM-23).

use crate::error::Diag;
use crate::js::{display, get, num, truthy};
use serde_json::Value;
use std::collections::HashMap;
use std::path::{Path, PathBuf};

/// How many folder levels below a profile's `claude-code-sessions` are walked, as `measure.mjs` walks (`depth < 3`).
const WALK_DEPTH: usize = 3;

/// The app's summary of a session's last turn (`postTurnSummary`).
#[derive(Debug, Clone, Default, PartialEq)]
pub struct TurnSummary {
    /// `status_category`: `completed`, `blocked`, ...
    pub category: String,
    /// `status_detail`.
    pub detail: String,
    /// `needs_action`.
    pub needs_action: bool,
}

/// One app record. A key the record lacks reads as empty, as `measure.mjs` reads it; the facts made from these keys
/// carry the record's place (`truth::Place::AppRecord`).
#[derive(Debug, Clone, Default, PartialEq)]
pub struct AppRecord {
    /// The record's file, in the reader's display form (FM-22).
    pub file: String,
    /// `sessionId` (the app's own id, `local_...`).
    pub local: String,
    /// `cliSessionId`: the session file's id.
    pub cli: String,
    /// `lastAssistantCliSessionId`.
    pub last_cli: String,
    pub title: String,
    pub created_ms: f64,
    pub last_activity_ms: f64,
    pub last_turn_edge_ms: f64,
    /// `isArchived`.
    pub archived: bool,
    /// `archiveSetAtMs`.
    pub archived_ms: f64,
    /// `spawnedFrom.sessionId`: the app id of the session that started it; empty when the key is absent.
    pub spawned_from: String,
    /// `priorCliSessionIds`: the session files this session wrote before the app moved it onto its current file, in
    /// the order the record lists them; empty when the key is absent or holds no list (a missing field is no record).
    pub prior_cli: Vec<String>,
    pub summary: Option<TurnSummary>,
}

/// Look-ups into a list of records: by the session file's id (`cliSessionId`, then `lastAssistantCliSessionId` where
/// no record has it as `cliSessionId`), by the app's own id, and by an earlier file of a session (`priorCliSessionIds`).
#[derive(Debug, Clone, Default)]
pub struct AppIndex {
    pub by_cli: HashMap<String, usize>,
    pub by_local: HashMap<String, usize>,
    /// An earlier file of a session to its record: only where no record has that file as `cliSessionId` and exactly
    /// one record lists it in `priorCliSessionIds` (two records claiming one file name no session for it).
    pub by_prior: HashMap<String, usize>,
}

impl AppIndex {
    /// The index of `records`, filled in the order `measure.mjs` fills its maps: a later record with the same
    /// `cliSessionId` or app id replaces an earlier one; a `lastAssistantCliSessionId` is taken only where nothing
    /// holds that key yet. A record that lacks a key is not indexed under the empty text.
    pub fn new(records: &[AppRecord]) -> Self {
        let mut index = Self::default();
        for (at, record) in records.iter().enumerate() {
            if !record.cli.is_empty() {
                index.by_cli.insert(record.cli.clone(), at);
            }
            if !record.last_cli.is_empty() && !index.by_cli.contains_key(&record.last_cli) {
                index.by_cli.insert(record.last_cli.clone(), at);
            }
        }
        for (at, record) in records.iter().enumerate() {
            if !record.local.is_empty() {
                index.by_local.insert(record.local.clone(), at);
            }
        }
        let mut claimed: HashMap<&str, Option<usize>> = HashMap::new();
        for (at, record) in records.iter().enumerate() {
            for prior in record
                .prior_cli
                .iter()
                .filter(|p| !p.is_empty() && **p != record.cli)
            {
                claimed
                    .entry(prior.as_str())
                    .and_modify(|k| {
                        if *k != Some(at) {
                            *k = None;
                        }
                    })
                    .or_insert(Some(at));
            }
        }
        for (prior, at) in claimed {
            if let Some(at) = at
                && !records.iter().any(|r| r.cli == prior)
            {
                index.by_prior.insert(prior.to_string(), at);
            }
        }
        index
    }

    /// The record of the session a file belongs to: the record naming it as `cliSessionId` (or
    /// `lastAssistantCliSessionId`), else the one record listing it in `priorCliSessionIds`.
    #[must_use]
    pub fn session_record(&self, file: &str) -> Option<usize> {
        self.by_cli
            .get(file)
            .or_else(|| self.by_prior.get(file))
            .copied()
    }
}

/// One record per app session (R-091): records that carry the same app id (`sessionId`) are copies of one session, as
/// when an earlier profile folder still holds the record the app wrote before it moved the session onto a new file.
/// The copy written last (`lastActivityAt`; on a tie, the later in `records`) stands at its own place in the list; the
/// files the other copies name (`cliSessionId`, `lastAssistantCliSessionId`, `priorCliSessionIds`), where it does not
/// list them, are its earlier files, oldest copy first, before the ones it lists. A record with no app id stands as
/// read. A copy left as a record of its own would claim the session's earlier file as a session of its own and hide
/// that file from the session's `priorCliSessionIds` ([`AppIndex::new`]).
#[must_use]
pub fn one_per_session(records: &[AppRecord]) -> Vec<AppRecord> {
    let mut copies: HashMap<&str, Vec<usize>> = HashMap::new();
    for (at, record) in records.iter().enumerate() {
        if !record.local.is_empty() {
            copies.entry(record.local.as_str()).or_default().push(at);
        }
    }
    let mut out = Vec::with_capacity(records.len());
    for (at, record) in records.iter().enumerate() {
        let Some(group) = copies.get(record.local.as_str()) else {
            out.push(record.clone());
            continue;
        };
        let mut by_age: Vec<usize> = group.clone();
        by_age.sort_by(|a, b| {
            let activity = |k: &usize| records.get(*k).map_or(0.0, |r| r.last_activity_ms);
            crate::js::cmp_num(activity(a), activity(b)).then(a.cmp(b))
        });
        if by_age.last() != Some(&at) {
            continue;
        }
        let mut kept = record.clone();
        let mut earlier: Vec<String> = Vec::new();
        for copy in by_age
            .iter()
            .filter(|k| **k != at)
            .filter_map(|k| records.get(*k))
        {
            let named = copy
                .prior_cli
                .iter()
                .chain([&copy.cli, &copy.last_cli])
                .filter(|id| !id.is_empty());
            for id in named {
                if *id != kept.cli && !kept.prior_cli.contains(id) && !earlier.contains(id) {
                    earlier.push(id.clone());
                }
            }
        }
        earlier.append(&mut kept.prior_cli);
        kept.prior_cli = earlier;
        out.push(kept);
    }
    out
}

/// Every profile's `claude-code-sessions` folder under `local_app_data/Claude-Data`, found by walking the profiles of
/// whoever runs it, never by this PC's profile name (R-052). Sorted by name; a folder that cannot be listed gives none.
pub fn record_folders(local_app_data: &Path) -> Vec<PathBuf> {
    let Ok(profiles) = std::fs::read_dir(local_app_data.join("Claude-Data")) else {
        return Vec::new();
    };
    let mut folders: Vec<PathBuf> = profiles
        .filter_map(Result::ok)
        .map(|entry| entry.path().join("claude-code-sessions"))
        .filter(|folder| folder.is_dir())
        .collect();
    folders.sort();
    folders
}

/// Reads every `local_*.json` under `folders` (three levels deep, as `measure.mjs` walks). A file that does not parse
/// is skipped and counted in `diag` (FM-11, FM-21).
pub fn read_records(folders: &[PathBuf], diag: &mut Diag) -> Vec<AppRecord> {
    let mut records = Vec::new();
    for folder in folders {
        walk(folder, 0, &mut records, diag);
    }
    records
}

fn walk(dir: &Path, depth: usize, records: &mut Vec<AppRecord>, diag: &mut Diag) {
    let Ok(listing) = std::fs::read_dir(dir) else {
        return;
    };
    let mut entries: Vec<_> = listing.filter_map(Result::ok).collect();
    entries.sort_by_key(std::fs::DirEntry::file_name);
    for entry in entries {
        let path = entry.path();
        if path.is_dir() {
            if depth < WALK_DEPTH {
                walk(&path, depth.saturating_add(1), records, diag);
            }
            continue;
        }
        let name = entry.file_name().to_string_lossy().into_owned();
        if !(name.starts_with("local_") && name.ends_with(".json")) {
            continue;
        }
        match read_one(&path) {
            Ok(record) => records.push(record),
            Err(why) => skip(&path, &why, diag),
        }
    }
}

/// Counts a file that gave no record, naming it and the reason.
fn skip(path: &Path, why: &str, diag: &mut Diag) {
    diag.skipped = diag.skipped.saturating_add(1);
    diag.note(format!("{}: app record not read: {why}", show(path)));
}

/// A file as the reader shows it: forward slashes, no verbatim prefix (FM-22).
fn show(path: &Path) -> String {
    let text = path.to_string_lossy().replace('\\', "/");
    match text.strip_prefix("//?/") {
        Some(rest) => rest.to_string(),
        None => text,
    }
}

fn read_one(path: &Path) -> Result<AppRecord, String> {
    let bytes = std::fs::read(path).map_err(|e| e.to_string())?;
    let text = String::from_utf8_lossy(&bytes);
    let value: Value = serde_json::from_str(&text).map_err(|e| e.to_string())?;
    if !value.is_object() {
        return Err("not a JSON object".to_string());
    }
    Ok(record_of(&value, show(path)))
}

/// `x || ''` of the source, as text.
fn or_empty(v: Option<&Value>) -> String {
    if truthy(v) { display(v) } else { String::new() }
}

fn record_of(o: &Value, file: String) -> AppRecord {
    let summary = get(o, "postTurnSummary")
        .filter(|s| truthy(Some(s)))
        .map(|s| TurnSummary {
            category: or_empty(get(s, "status_category")),
            detail: or_empty(get(s, "status_detail")),
            needs_action: truthy(get(s, "needs_action")),
        });
    AppRecord {
        file,
        local: or_empty(get(o, "sessionId")),
        cli: or_empty(get(o, "cliSessionId")),
        last_cli: or_empty(get(o, "lastAssistantCliSessionId")),
        title: or_empty(get(o, "title")),
        created_ms: num(get(o, "createdAt")),
        last_activity_ms: num(get(o, "lastActivityAt")),
        last_turn_edge_ms: num(get(o, "lastTurnEdgeAt")),
        archived: truthy(get(o, "isArchived")),
        archived_ms: num(get(o, "archiveSetAtMs")),
        spawned_from: get(o, "spawnedFrom")
            .map_or_else(String::new, |s| or_empty(get(s, "sessionId"))),
        prior_cli: get(o, "priorCliSessionIds")
            .and_then(Value::as_array)
            .map(|list| {
                list.iter()
                    .filter_map(Value::as_str)
                    .filter(|id| !id.is_empty())
                    .map(str::to_string)
                    .collect()
            })
            .unwrap_or_default(),
        summary,
    }
}
