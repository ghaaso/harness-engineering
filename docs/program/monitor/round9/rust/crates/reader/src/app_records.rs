//! The desktop app's own records of its sessions (R-091, R-052): `<LOCALAPPDATA>/Claude-Data/<profile>/
//! claude-code-sessions/**/local_*.json`, read as `first-page-poc/measure.mjs` reads them (lines 3 and 22 to 34).
//! Read only, never written (C-035); opened with the default share mode, as the app keeps them open (FM-23).

use crate::error::Diag;
use std::collections::HashMap;
use std::path::{Path, PathBuf};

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
    pub summary: Option<TurnSummary>,
}

/// Look-ups into a list of records: by the session file's id (`cliSessionId`, then `lastAssistantCliSessionId` where
/// no record has it as `cliSessionId`) and by the app's own id.
#[derive(Debug, Clone, Default)]
pub struct AppIndex {
    pub by_cli: HashMap<String, usize>,
    pub by_local: HashMap<String, usize>,
}

impl AppIndex {
    /// The index of `records`.
    pub fn new(_records: &[AppRecord]) -> Self {
        Self::default()
    }
}

/// Every profile's `claude-code-sessions` folder under `local_app_data/Claude-Data`, found by walking the profiles of
/// whoever runs it, never by this PC's profile name (R-052).
pub fn record_folders(_local_app_data: &Path) -> Vec<PathBuf> {
    Vec::new()
}

/// Reads every `local_*.json` under `folders` (three levels deep, as `measure.mjs` walks). A file that does not parse
/// is skipped and counted in `diag` (FM-11, FM-21).
pub fn read_records(_folders: &[PathBuf], _diag: &mut Diag) -> Vec<AppRecord> {
    Vec::new()
}
