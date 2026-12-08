//! The read cache (U1): what each session file and hook log gave at the last read, so a read parses only the bytes
//! added since (a steady read costs what was appended), and the same kept in a file between starts, so a start parses
//! in full only the files changed since the last run.
//!
//! A file is known by its path, its length, its time of last change, a check of its first bytes and a check of the
//! bytes before the end of its last whole line. Same length and time: nothing is read. Longer, with both checks as
//! they were: only the bytes after the last whole line are read. Anything else (shorter, rewritten, new): the whole
//! file is read. A line not yet ended by a newline is read on every read and never kept, so a line half written
//! when it is read is read again whole. The result of a read with the cache equals a read without it.

use crate::asks::AskFold;
use crate::error::{Diag, ReadError};
use crate::hooks::LogLine;
use crate::model::LastAsk;
use crate::snapshot::JobCache;
use serde_json::Value;
use std::collections::{HashMap, HashSet};
use std::io::{Read, Seek, SeekFrom};
use std::path::{Path, PathBuf};

/// The program's identifier (`tauri.conf.json`): the name of its own folder in the user's cache folder.
pub const APP_ID: &str = "dev.harness.session-tool";
/// The cache file's name in that folder when the program's build cannot be told (a cache is then neither loaded nor
/// kept); a build's own file is `read-cache-<build>.bin` ([`cache_file_of`]).
pub const CACHE_FILE: &str = "read-cache.bin";
/// The start of the name of a build's own cache file.
const BUILD_FILE_PREFIX: &str = "read-cache-";
/// The cache files kept in the folder, this build's with the newest of other builds'. At most four copies of the
/// program run at once on one home (lanes 1 to 4, `app/src-tauri/src/main.rs`), so the four newest are those of the
/// copies that may be running; an older build's next start reads whole once.
const KEEP_BUILDS: usize = 4;
/// How many of a file's first bytes are checked.
const HEAD_BYTES: u64 = 4_096;
/// How many bytes before the end of the last whole line are checked.
const NEAR_BYTES: u64 = 64;
/// The cache file's first bytes.
const MAGIC: &[u8; 4] = b"U1RC";
/// The cache file's layout; a file of another layout or another build of the program is not used.
const FORMAT: u64 = 6;
/// The keys of a hook log's line the reader reads (`hooks::hook_line`, `read_hook_logs`, `snapshot::marks_of`; the
/// words of a refusal, `refusals::log_words`).
const HOOK_KEYS: [&str; 16] = [
    "t", "session", "sess", "decision", "ev", "error", "agent", "ctx", "line", "what", "tu",
    "desc", "why", "reason", "message", "found",
];

/// The folder where the program keeps its cache for the user whose home folder is `home`, found the way the desktop
/// app's own framework finds it for any user: `<home>/AppData/Local/<id>` on Windows, `<home>/Library/Caches/<id>` on
/// macOS, `$XDG_CACHE_HOME/<id>` (else `<home>/.cache/<id>`) elsewhere. A fixture's home gives the fixture's folder.
#[must_use]
pub fn cache_dir_of(home: &Path) -> PathBuf {
    let base = if cfg!(target_os = "macos") {
        home.join("Library").join("Caches")
    } else if cfg!(windows) {
        crate::app_data_of(home)
    } else {
        std::env::var_os("XDG_CACHE_HOME")
            .map(PathBuf::from)
            .filter(|p| p.is_absolute())
            .unwrap_or_else(|| home.join(".cache"))
    };
    base.join(APP_ID)
}

/// This build's cache file for the user whose home folder is `home` ([`cache_dir_of`]): one file per build of the
/// program, so builds that run on the same home (an installed program and a check's copy) do not throw away each
/// other's cache, as they did when all kept one file (tr-U16).
#[must_use]
pub fn cache_file_of(home: &Path) -> PathBuf {
    let name = build_key().map_or_else(
        || CACHE_FILE.to_string(),
        |key| format!("{BUILD_FILE_PREFIX}{key:016x}.bin"),
    );
    cache_dir_of(home).join(name)
}

/// Lets go of the cache files of other builds in `dir` past the [`KEEP_BUILDS`] newest (`own` counted among them);
/// a file that cannot be let go is left.
fn let_go_of_old_builds(dir: &Path, own: &Path) {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return;
    };
    let mut others: Vec<(std::time::SystemTime, PathBuf)> = entries
        .flatten()
        .map(|e| e.path())
        .filter(|p| {
            p != own
                && p.extension().is_some_and(|x| x == "bin")
                && p.file_name()
                    .and_then(|n| n.to_str())
                    .is_some_and(|n| n.starts_with(BUILD_FILE_PREFIX))
        })
        .filter_map(|p| Some((std::fs::metadata(&p).ok()?.modified().ok()?, p)))
        .collect();
    others.sort_by_key(|a| std::cmp::Reverse(a.0));
    let kept = KEEP_BUILDS.saturating_sub(1).min(others.len());
    for (_, p) in others.split_off(kept) {
        std::fs::remove_file(p).ok();
    }
}

/// What the last read parsed.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct ReadStats {
    /// Bytes of session files and hook logs given to the parser.
    pub bytes_parsed: u64,
    /// Session files and hook logs of which some bytes were parsed.
    pub files_parsed: u64,
    /// Of those, the ones read whole (new, rewritten or shrunk).
    pub files_whole: u64,
}

impl ReadStats {
    pub(crate) fn count(&mut self, bytes: u64, whole: bool) {
        if bytes > 0 || whole {
            self.bytes_parsed = self.bytes_parsed.saturating_add(bytes);
            self.files_parsed = self.files_parsed.saturating_add(1);
        }
        if whole {
            self.files_whole = self.files_whole.saturating_add(1);
        }
    }
}

/// What the reads of one run of the program keep: per session file its fold, per hook log its lines.
#[derive(Default)]
pub struct Cache {
    pub(crate) files: HashMap<PathBuf, JobCache>,
    logs: HashMap<PathBuf, LogEntry>,
    logs_read: HashSet<PathBuf>,
    pub(crate) stats: ReadStats,
    /// Per transcript whose end the asks read (`asks.rs`): its mark and the fold of its lines; kept in the file with the
    /// rest, so a start reads no unchanged transcript's end again.
    asks: HashMap<PathBuf, AskEntry>,
    /// The bytes the last read's asks read took from the files.
    ask_bytes: u64,
}

impl Cache {
    /// What the last read parsed.
    #[must_use]
    pub const fn stats(&self) -> ReadStats {
        self.stats
    }

    /// How many files the cache holds.
    #[must_use]
    pub fn len(&self) -> usize {
        self.files.len().saturating_add(self.logs.len())
    }

    /// Whether it holds none.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.files.is_empty() && self.logs.is_empty()
    }

    /// The bytes the last read's asks (`asks::read_asks_with`) read from the transcripts' ends: 0 when none changed.
    #[must_use]
    pub const fn ask_bytes(&self) -> u64 {
        self.ask_bytes
    }

    /// The asks' entries, taken out for a read of the asks; the read puts back those of the transcripts it read
    /// ([`Self::keep_ask`]), so a transcript the asks no longer read is let go.
    pub(crate) fn take_asks(&mut self) -> HashMap<PathBuf, AskEntry> {
        std::mem::take(&mut self.asks)
    }

    /// What the asks' read of `file` left (`ask_since`): its entry kept for the next read, its bytes counted.
    pub(crate) fn keep_ask(&mut self, file: PathBuf, entry: Option<AskEntry>, bytes: u64) {
        self.ask_bytes = self.ask_bytes.saturating_add(bytes);
        if let Some(e) = entry {
            self.asks.insert(file, e);
        }
    }

    /// The entries a read of part of the store did not come to, put back for the reads that will.
    pub(crate) fn put_back_asks(&mut self, rest: HashMap<PathBuf, AskEntry>) {
        for (file, e) in rest {
            self.asks.entry(file).or_insert(e);
        }
    }

    /// A read begins: its counts start at 0.
    pub(crate) fn begin(&mut self) {
        self.stats = ReadStats::default();
        self.ask_bytes = 0;
        self.logs_read.clear();
    }

    /// A read ended: the logs it did not read are let go (session files are let go by the read of the files).
    pub(crate) fn end(&mut self) {
        let read = std::mem::take(&mut self.logs_read);
        self.logs.retain(|p, _| read.contains(p));
    }

    /// The cache kept in `file` by an earlier run of this build of the program; an empty one when there is none, or
    /// when it was written by another build or cannot be read (noted in `diag`; the read is then whole, never wrong).
    pub fn load(file: &Path, diag: &mut Diag) -> Self {
        let bytes = match std::fs::read(file) {
            Ok(b) => b,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Self::default(),
            Err(e) => {
                diag.note(format!("{}: read cache not read: {e}", file.display()));
                return Self::default();
            }
        };
        let mut d = Dec::new(&bytes);
        match build_key().and_then(|key| Self::take(&mut d, key)) {
            Some(c) => c,
            None => {
                diag.note(format!(
                    "{}: read cache of another build or damaged, not used",
                    file.display()
                ));
                Self::default()
            }
        }
    }

    /// Keeps the cache in `file` (its folder made when missing), written whole to a file beside it and then put in
    /// its place, so a run stopped while writing leaves the last whole cache. Other builds' files beside it past the
    /// newest few are let go.
    ///
    /// # Errors
    /// `ReadError::Io` when the folder or the file cannot be written, or this build cannot be told apart from another.
    pub fn save(&self, file: &Path) -> Result<(), ReadError> {
        let io = |source: std::io::Error| ReadError::Io {
            path: file.to_path_buf(),
            source,
        };
        let key = build_key().ok_or_else(|| {
            io(std::io::Error::other(
                "the program's own file cannot be read to tell its build",
            ))
        })?;
        let mut e = Enc::default();
        e.bytes(MAGIC);
        e.u64(FORMAT);
        e.u64(key);
        let files: Vec<(&str, &JobCache)> = self
            .files
            .iter()
            .filter_map(|(p, c)| Some((p.to_str()?, c)))
            .collect();
        e.len(files.len());
        for (p, c) in files {
            e.str(p);
            c.put(&mut e);
        }
        let logs: Vec<(&str, &LogEntry)> = self
            .logs
            .iter()
            .filter_map(|(p, l)| Some((p.to_str()?, l)))
            .collect();
        e.len(logs.len());
        for (p, l) in logs {
            e.str(p);
            l.put(&mut e);
        }
        let asks: Vec<(&str, &AskEntry)> = self
            .asks
            .iter()
            .filter_map(|(p, a)| Some((p.to_str()?, a)))
            .collect();
        e.len(asks.len());
        for (p, a) in asks {
            e.str(p);
            a.mark.put(&mut e);
            a.fold.put(&mut e);
        }
        if let Some(dir) = file.parent() {
            std::fs::create_dir_all(dir).map_err(io)?;
        }
        let part = file.with_extension("part");
        std::fs::write(&part, e.0).map_err(io)?;
        std::fs::rename(&part, file).map_err(io)?;
        if let Some(dir) = file.parent() {
            let_go_of_old_builds(dir, file);
        }
        Ok(())
    }

    fn take(d: &mut Dec<'_>, key: u64) -> Option<Self> {
        if d.raw(MAGIC.len())? != MAGIC || d.u64()? != FORMAT || d.u64()? != key {
            return None;
        }
        let mut c = Self::default();
        for _ in 0..d.len()? {
            let p = PathBuf::from(d.str()?);
            c.files.insert(p, JobCache::take(d)?);
        }
        for _ in 0..d.len()? {
            let p = PathBuf::from(d.str()?);
            c.logs.insert(p, LogEntry::take(d)?);
        }
        for _ in 0..d.len()? {
            let p = PathBuf::from(d.str()?);
            let mark = Mark::take(d)?;
            c.asks.insert(
                p,
                AskEntry {
                    mark,
                    fold: AskFold::take(d)?,
                },
            );
        }
        d.done().then_some(c)
    }
}

/// This build of the program: its format, its version, and a check of the bytes of the program's own file (read once
/// a run). A cache of another build is not used, since a change of the code or of its embedded parts list changes what
/// a read gives; the same program copied or installed elsewhere, or given another time, is the same build and keeps it.
fn build_key() -> Option<u64> {
    static KEY: std::sync::OnceLock<Option<u64>> = std::sync::OnceLock::new();
    *KEY.get_or_init(|| {
        let program = std::fs::read(std::env::current_exe().ok()?).ok()?;
        let mut h = Fnv::default();
        h.add(&FORMAT.to_le_bytes());
        h.add(env!("CARGO_PKG_VERSION").as_bytes());
        h.add(&program);
        Some(h.0)
    })
}

// ---- A file's mark and what to read of it ------------------------------------------------------------------------

/// FNV-1a, 64 bits: the same on every build and every machine (the check of a file's bytes kept between starts).
struct Fnv(u64);

impl Default for Fnv {
    fn default() -> Self {
        Self(0xcbf2_9ce4_8422_2325)
    }
}

impl Fnv {
    fn add(&mut self, bytes: &[u8]) {
        for b in bytes {
            self.0 = (self.0 ^ u64::from(*b)).wrapping_mul(0x0100_0000_01b3);
        }
    }
}

fn hash(bytes: &[u8]) -> u64 {
    let mut h = Fnv::default();
    h.add(bytes);
    h.0
}

/// A time of last change in ns since 1970 (0 when it cannot be told).
fn modified_of(meta: &std::fs::Metadata) -> u64 {
    meta.modified()
        .ok()
        .and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok())
        .map_or(0, |d| u64::try_from(d.as_nanos()).unwrap_or(u64::MAX))
}

/// What is known of a file at its last read.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub(crate) struct Mark {
    /// The bytes read.
    len: u64,
    /// Its time of last change before the read.
    modified: u64,
    /// The check of its first `head_len` bytes.
    head: u64,
    head_len: u64,
    /// The end of its last whole line (the byte after its newline).
    pub(crate) offset: u64,
    /// The check of the `near_len` bytes before `offset`.
    near: u64,
    near_len: u64,
}

impl Mark {
    /// The mark of a file read whole: `bytes` from its start, `modified` its time before the read.
    fn whole(bytes: &[u8], modified: u64) -> Self {
        let head_len = to_u64(bytes.len()).min(HEAD_BYTES);
        let offset = to_u64(whole_lines(bytes));
        let mut m = Self {
            len: to_u64(bytes.len()),
            modified,
            head: hash(bytes.get(..to_usize(head_len)).unwrap_or(&[])),
            head_len,
            offset: 0,
            near: hash(&[]),
            near_len: 0,
        };
        m.advance(bytes, 0, offset);
        m
    }

    /// The mark after the file grew by `bytes` (its bytes from this mark's offset), `modified` its time before the read.
    fn grown(&self, bytes: &[u8], modified: u64) -> Self {
        let mut n = *self;
        n.len = self.offset.saturating_add(to_u64(bytes.len()));
        n.modified = modified;
        let to = self.offset.saturating_add(to_u64(whole_lines(bytes)));
        n.advance(bytes, self.offset, to);
        n
    }

    /// Moves the end of the last whole line to `offset`, `bytes` being the file's bytes from `from`.
    fn advance(&mut self, bytes: &[u8], from: u64, offset: u64) {
        if offset <= self.offset {
            return;
        }
        let near_len = offset.min(NEAR_BYTES).min(offset.saturating_sub(from));
        let end = to_usize(offset.saturating_sub(from));
        let start = end.saturating_sub(to_usize(near_len));
        self.near = hash(bytes.get(start..end).unwrap_or(&[]));
        self.near_len = near_len;
        self.offset = offset;
    }
}

fn to_u64(n: usize) -> u64 {
    u64::try_from(n).unwrap_or(u64::MAX)
}

fn to_usize(n: u64) -> usize {
    usize::try_from(n).unwrap_or(usize::MAX)
}

/// The length of the whole lines at the start of `bytes`: up to and with the last newline.
pub(crate) fn whole_lines(bytes: &[u8]) -> usize {
    bytes
        .iter()
        .rposition(|b| *b == b'\n')
        .map_or(0, |k| k.saturating_add(1))
}

/// What a read of a file found.
pub(crate) enum Got {
    /// Unchanged since its mark, every line whole: nothing read.
    Same,
    /// Its bytes from the mark's offset (it only grew); the new mark's length and time.
    Added(Vec<u8>, u64),
    /// The whole file (new, rewritten or shrunk), with its time before the read.
    Whole(Vec<u8>, u64),
    /// No such file.
    Missing,
    /// It could not be read.
    Failed(std::io::Error),
}

impl Got {
    /// The mark after this read, from the last one (`None` for a file read whole).
    pub(crate) fn mark(&self, last: Option<&Mark>) -> Option<Mark> {
        match (self, last) {
            (Self::Same, Some(m)) => Some(*m),
            (Self::Added(bytes, modified), Some(m)) => Some(m.grown(bytes, *modified)),
            (Self::Whole(bytes, modified), _) => Some(Mark::whole(bytes, *modified)),
            _ => None,
        }
    }
}

/// Reads what changed in the file at `path` since its mark `last` (the whole file when there is none).
pub(crate) fn read_since(path: &Path, last: Option<&Mark>) -> Got {
    let meta = match std::fs::metadata(path) {
        Ok(m) => m,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Got::Missing,
        Err(e) => return Got::Failed(e),
    };
    let modified = modified_of(&meta);
    if let Some(m) = last {
        if m.len == meta.len() && m.modified == modified && m.offset == m.len {
            return Got::Same;
        }
        if meta.len() >= m.offset
            && let Ok(Some(bytes)) = added(path, m)
        {
            return Got::Added(bytes, modified);
        }
    }
    match std::fs::read(path) {
        Ok(b) => Got::Whole(b, modified),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Got::Missing,
        Err(e) => Got::Failed(e),
    }
}

/// The bytes of a file after its mark's offset, when its first bytes and the bytes before the offset are as the mark
/// has them; `None` when they are not.
fn added(path: &Path, m: &Mark) -> std::io::Result<Option<Vec<u8>>> {
    let mut f = std::fs::File::open(path)?;
    let mut head = vec![0u8; to_usize(m.head_len)];
    f.read_exact(&mut head)?;
    if hash(&head) != m.head {
        return Ok(None);
    }
    let mut near = vec![0u8; to_usize(m.near_len)];
    f.seek(SeekFrom::Start(m.offset.saturating_sub(m.near_len)))?;
    f.read_exact(&mut near)?;
    if hash(&near) != m.near {
        return Ok(None);
    }
    let mut rest = Vec::new();
    f.read_to_end(&mut rest)?;
    Ok(Some(rest))
}

// ---- Hook logs -------------------------------------------------------------------------------------------------

/// A hook log at its last read: its objects up to its last whole line, kept with the keys the reader reads.
#[derive(Debug, Clone, Default)]
struct LogEntry {
    mark: Mark,
    /// The whole lines read (the number of the last one).
    lines: u64,
    /// Each line's object with the byte offset of the line's start (`hooks::log_lines`).
    objects: Vec<LogLine>,
    skipped: u64,
    notes: Vec<String>,
}

impl LogEntry {
    fn diag(&self) -> Diag {
        Diag {
            skipped: self.skipped,
            notes: self.notes.clone(),
        }
    }

    fn put(&self, e: &mut Enc) {
        self.mark.put(e);
        e.u64(self.lines);
        e.len(self.objects.len());
        for (off, o) in &self.objects {
            e.u64(*off);
            e.value(Some(o));
        }
        e.u64(self.skipped);
        e.strs(&self.notes);
    }

    fn take(d: &mut Dec<'_>) -> Option<Self> {
        Some(Self {
            mark: Mark::take(d)?,
            lines: d.u64()?,
            objects: d.list(|d| Some((d.u64()?, d.value().flatten()?)))?,
            skipped: d.u64()?,
            notes: d.strs()?,
        })
    }
}

/// An object of a hook log with only the keys the reader reads.
fn slim_hook(mut o: Value) -> Value {
    if let Some(m) = o.as_object_mut() {
        m.retain(|k, _| HOOK_KEYS.contains(&k.as_str()));
    }
    o
}

/// The objects of a JSON-lines text of whole lines (and, last, the file's unended line) that starts at byte `at` of the
/// file with line `first`: as `lines::read_jsonl` reads them (`hooks::log_lines`), each with its line's offset.
fn log_objects_of(text: &[u8], at: u64, first: u64, path: &Path, diag: &mut Diag) -> Vec<LogLine> {
    crate::hooks::log_lines_numbered(text, at, to_usize(first), path, diag)
        .into_iter()
        .map(|(off, line, o)| (off, crate::hooks::with_line(slim_hook(o), line)))
        .collect()
}

/// The objects of the hook log at `path` as `lines::read_jsonl` gives them (with only the keys the reader reads),
/// parsing only what was added since the cache's last read of it; its skipped lines and notes go to `diag`.
pub(crate) fn log_objects(cache: &mut Cache, path: &Path, diag: &mut Diag) -> Vec<LogLine> {
    cache.logs_read.insert(path.to_path_buf());
    let last = cache.logs.remove(path);
    let got = read_since(path, last.as_ref().map(|l| &l.mark));
    let mark = got.mark(last.as_ref().map(|l| &l.mark));
    let (mut entry, bytes, whole, at) = match got {
        Got::Missing => return Vec::new(),
        Got::Failed(e) => {
            diag.note(format!("{}: not read: {e}", path.display()));
            return Vec::new();
        }
        Got::Same => match last {
            Some(l) => {
                let out = l.objects.clone();
                diag.absorb(l.diag());
                cache.logs.insert(path.to_path_buf(), l);
                return out;
            }
            None => return Vec::new(),
        },
        Got::Added(b, _) => {
            let l = last.unwrap_or_default();
            let at = l.mark.offset;
            (l, b, false, at)
        }
        Got::Whole(b, _) => (LogEntry::default(), b, true, 0),
    };
    cache.stats.count(to_u64(bytes.len()), whole);
    let cut = whole_lines(&bytes);
    let (done, rest) = bytes.split_at(cut.min(bytes.len()));
    let mut d = entry.diag();
    let more = log_objects_of(done, at, entry.lines.saturating_add(1), path, &mut d);
    entry.objects.extend(more);
    entry.lines = entry
        .lines
        .saturating_add(to_u64(done.iter().filter(|b| **b == b'\n').count()));
    entry.skipped = d.skipped;
    entry.notes.clone_from(&d.notes);
    if let Some(m) = mark {
        entry.mark = m;
    }
    let mut out = entry.objects.clone();
    if !rest.is_empty() {
        out.extend(log_objects_of(
            rest,
            at.saturating_add(to_u64(done.len())),
            entry.lines.saturating_add(1),
            path,
            &mut d,
        ));
    }
    diag.absorb(d);
    cache.logs.insert(path.to_path_buf(), entry);
    out
}

// ---- The ends of transcripts read for the asks -------------------------------------------------------------------

/// A transcript's end as the asks last read it: its mark (the end of its last whole line read) and the fold of the
/// whole lines read up to there.
#[derive(Debug, Clone)]
pub(crate) struct AskEntry {
    mark: Mark,
    fold: AskFold,
}

/// What one read of a transcript's end gave: its last ask (`None` when it cannot be read), the entry for the next read
/// (`None` when there is nothing to go on from), and the bytes the read took from the file.
pub(crate) struct AskRead {
    pub(crate) ask: Option<LastAsk>,
    pub(crate) entry: Option<AskEntry>,
    pub(crate) bytes: u64,
}

/// The last ask of the transcript at `path`, read from its entry `last` of the previous read: nothing read when its
/// length and time are unchanged and its last line whole; only the bytes after the last whole line read when it only
/// grew, by at most `tail` (its first bytes and the bytes before that line's end checked as for the session files);
/// else its last `tail` bytes, the first line dropped when it may be cut. Each way gives what reading its last `tail`
/// bytes gives, as long as the last turn (from his last message) lies within them.
pub(crate) fn ask_since(path: &Path, last: Option<&AskEntry>, tail: u64) -> AskRead {
    let none = |bytes| AskRead {
        ask: None,
        entry: None,
        bytes,
    };
    let Ok(meta) = std::fs::metadata(path) else {
        return none(0);
    };
    let size = meta.len();
    let modified = modified_of(&meta);
    if let Some(e) = last {
        let m = &e.mark;
        if m.len == size && m.modified == modified && m.offset == m.len {
            return AskRead {
                ask: Some(e.fold.result()),
                entry: Some(e.clone()),
                bytes: 0,
            };
        }
        if size >= m.offset
            && size.saturating_sub(m.offset) <= tail
            && let Ok(Some(bytes)) = added(path, m)
        {
            let read = m
                .head_len
                .saturating_add(m.near_len)
                .saturating_add(to_u64(bytes.len()));
            let cut = whole_lines(&bytes);
            let (done, rest) = bytes.split_at(cut.min(bytes.len()));
            let mut fold = e.fold.clone();
            fold.bytes(done);
            return AskRead {
                ask: Some(ask_with_rest(&fold, rest)),
                entry: Some(AskEntry {
                    mark: m.grown(&bytes, modified),
                    fold,
                }),
                bytes: read,
            };
        }
    }
    let Ok((buf, from, head)) = tail_of(path, size, tail) else {
        return none(0);
    };
    // the first bytes are read apart only when the tail does not hold them
    let read = if from > 0 {
        to_u64(buf.len()).saturating_add(to_u64(head.len()))
    } else {
        to_u64(buf.len())
    };
    // a read from inside the file drops its first line, which may be cut; a tail with no newline is one cut line
    let start = if from == 0 {
        Some(0)
    } else {
        buf.iter()
            .position(|b| *b == b'\n')
            .map(|k| k.saturating_add(1))
    };
    let Some(start) = start else {
        return AskRead {
            ask: Some(LastAsk::default()),
            entry: None,
            bytes: read,
        };
    };
    let cut = whole_lines(&buf).max(start);
    let mut fold = AskFold::default();
    fold.bytes(buf.get(start..cut).unwrap_or(&[]));
    let rest = buf.get(cut..).unwrap_or(&[]);
    let mut mark = Mark {
        len: from.saturating_add(to_u64(buf.len())),
        modified,
        head: hash(&head),
        head_len: to_u64(head.len()),
        offset: from,
        near: hash(&[]),
        near_len: 0,
    };
    mark.advance(&buf, from, from.saturating_add(to_u64(cut)));
    AskRead {
        ask: Some(ask_with_rest(&fold, rest)),
        entry: Some(AskEntry { mark, fold }),
        bytes: read,
    }
}

/// The last ask of `fold` with the file's unended last line `rest` read too (the fold itself keeps whole lines only).
fn ask_with_rest(fold: &AskFold, rest: &[u8]) -> LastAsk {
    if rest.is_empty() {
        return fold.result();
    }
    let mut f = fold.clone();
    f.bytes(rest);
    f.result()
}

/// The last `tail` bytes of the file at `path` of `size` bytes, the byte they start at, and its first bytes for the
/// mark (read apart only when the tail does not hold them).
fn tail_of(path: &Path, size: u64, tail: u64) -> std::io::Result<(Vec<u8>, u64, Vec<u8>)> {
    let mut f = std::fs::File::open(path)?;
    let from = size.saturating_sub(tail);
    let head_len = size.min(HEAD_BYTES);
    let mut head = Vec::new();
    if from > 0 {
        head = vec![0u8; to_usize(head_len)];
        f.read_exact(&mut head)?;
    }
    f.seek(SeekFrom::Start(from))?;
    let mut buf = Vec::new();
    f.take(tail).read_to_end(&mut buf)?;
    if from == 0 {
        head = buf.get(..to_usize(head_len)).unwrap_or(&buf).to_vec();
    }
    Ok((buf, from, head))
}

// ---- The cache file's encoding -------------------------------------------------------------------------------------

/// The cache file being written: numbers little-endian, a float by its bits (so `NaN` stays `NaN`), a text or a list
/// led by its length, a JSON value as its text.
#[derive(Default)]
pub(crate) struct Enc(Vec<u8>);

impl Enc {
    fn bytes(&mut self, b: &[u8]) {
        self.0.extend_from_slice(b);
    }
    pub(crate) fn u64(&mut self, v: u64) {
        self.bytes(&v.to_le_bytes());
    }
    pub(crate) fn f64(&mut self, v: f64) {
        self.u64(v.to_bits());
    }
    pub(crate) fn bool(&mut self, v: bool) {
        self.0.push(u8::from(v));
    }
    pub(crate) fn len(&mut self, n: usize) {
        self.u64(to_u64(n));
    }
    pub(crate) fn str(&mut self, s: &str) {
        self.len(s.len());
        self.bytes(s.as_bytes());
    }
    pub(crate) fn opt_str(&mut self, s: Option<&str>) {
        self.bool(s.is_some());
        if let Some(s) = s {
            self.str(s);
        }
    }
    pub(crate) fn strs(&mut self, v: &[String]) {
        self.len(v.len());
        for s in v {
            self.str(s);
        }
    }
    pub(crate) fn f64s(&mut self, v: &[f64]) {
        self.len(v.len());
        for x in v {
            self.f64(*x);
        }
    }
    pub(crate) fn value(&mut self, v: Option<&Value>) {
        self.opt_str(v.map(Value::to_string).as_deref());
    }
}

/// The cache file being read; every read is `None` past its end or on a value that is not what was written.
pub(crate) struct Dec<'a> {
    b: &'a [u8],
    at: usize,
}

impl<'a> Dec<'a> {
    const fn new(b: &'a [u8]) -> Self {
        Self { b, at: 0 }
    }
    fn raw(&mut self, n: usize) -> Option<&'a [u8]> {
        let end = self.at.checked_add(n)?;
        let s = self.b.get(self.at..end)?;
        self.at = end;
        Some(s)
    }
    fn done(&self) -> bool {
        self.at == self.b.len()
    }
    pub(crate) fn u64(&mut self) -> Option<u64> {
        Some(u64::from_le_bytes(self.raw(8)?.try_into().ok()?))
    }
    pub(crate) fn f64(&mut self) -> Option<f64> {
        Some(f64::from_bits(self.u64()?))
    }
    pub(crate) fn bool(&mut self) -> Option<bool> {
        match self.raw(1)? {
            [0] => Some(false),
            [1] => Some(true),
            _ => None,
        }
    }
    pub(crate) fn len(&mut self) -> Option<usize> {
        usize::try_from(self.u64()?).ok()
    }
    pub(crate) fn str(&mut self) -> Option<String> {
        let n = self.len()?;
        String::from_utf8(self.raw(n)?.to_vec()).ok()
    }
    pub(crate) fn opt_str(&mut self) -> Option<Option<String>> {
        if self.bool()? {
            self.str().map(Some)
        } else {
            Some(None)
        }
    }
    pub(crate) fn strs(&mut self) -> Option<Vec<String>> {
        self.list(Self::str)
    }
    pub(crate) fn f64s(&mut self) -> Option<Vec<f64>> {
        self.list(Self::f64)
    }
    /// A JSON value written by [`Enc::value`]: `Some(None)` when none was written.
    pub(crate) fn value(&mut self) -> Option<Option<Value>> {
        match self.opt_str()? {
            Some(s) => serde_json::from_str(&s).ok().map(Some),
            None => Some(None),
        }
    }
    /// A list led by its length, each item read by `item`.
    pub(crate) fn list<T>(
        &mut self,
        mut item: impl FnMut(&mut Self) -> Option<T>,
    ) -> Option<Vec<T>> {
        let n = self.len()?;
        let mut out = Vec::new();
        for _ in 0..n {
            out.push(item(self)?);
        }
        Some(out)
    }
}

impl Mark {
    pub(crate) fn put(&self, e: &mut Enc) {
        for v in [
            self.len,
            self.modified,
            self.head,
            self.head_len,
            self.offset,
            self.near,
            self.near_len,
        ] {
            e.u64(v);
        }
    }

    pub(crate) fn take(d: &mut Dec<'_>) -> Option<Self> {
        Some(Self {
            len: d.u64()?,
            modified: d.u64()?,
            head: d.u64()?,
            head_len: d.u64()?,
            offset: d.u64()?,
            near: d.u64()?,
            near_len: d.u64()?,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn temp(name: &str) -> PathBuf {
        std::env::temp_dir().join(format!("u1-cache-{name}-{}", std::process::id()))
    }

    #[test]
    fn a_file_that_only_grew_gives_only_its_new_bytes() {
        let p = temp("grew");
        assert!(std::fs::write(&p, b"{\"a\":1}\n{\"b\"").is_ok());
        let first = read_since(&p, None);
        let mark = first.mark(None);
        assert!(matches!(first, Got::Whole(ref b, _) if b.len() == 12));
        assert!(mark.is_some_and(|m| m.offset == 8));
        assert!(std::fs::write(&p, b"{\"a\":1}\n{\"b\":2}\n").is_ok());
        let second = read_since(&p, mark.as_ref());
        assert!(matches!(second, Got::Added(ref b, _) if b.as_slice() == b"{\"b\":2}\n"));
        let mark = second.mark(mark.as_ref());
        assert!(mark.is_some_and(|m| m.offset == 16 && m.len == 16));
        assert!(matches!(read_since(&p, mark.as_ref()), Got::Same));
        assert!(std::fs::remove_file(&p).is_ok());
    }

    #[test]
    fn a_rewritten_or_shorter_file_is_read_whole() {
        let p = temp("rewritten");
        assert!(std::fs::write(&p, b"{\"a\":1}\n").is_ok());
        let mark = read_since(&p, None).mark(None);
        assert!(std::fs::write(&p, b"{\"z\":1}\n{\"b\":2}\n").is_ok());
        assert!(matches!(read_since(&p, mark.as_ref()), Got::Whole(..)));
        assert!(std::fs::write(&p, b"{}\n").is_ok());
        assert!(matches!(read_since(&p, mark.as_ref()), Got::Whole(..)));
        assert!(std::fs::remove_file(&p).is_ok());
        assert!(matches!(read_since(&p, mark.as_ref()), Got::Missing));
    }

    fn asked(r: &AskRead) -> Option<String> {
        r.ask.as_ref()?.question.as_ref().map(|q| q.text.clone())
    }

    fn ask_line(q: &str) -> String {
        format!(
            "{{\"type\":\"assistant\",\"message\":{{\"content\":[{{\"type\":\"tool_use\",\"id\":\"{q}\",\"name\":\"AskUserQuestion\",\"input\":{{\"question\":\"{q}\"}}}}]}}}}\n"
        )
    }

    /// An unchanged transcript is not read; one that grew is read from its last whole line, checks included; one that
    /// grew by more than the tail is read from its end again; each gives what a read of its end gives.
    #[test]
    fn an_asks_read_goes_on_from_its_last_whole_line_and_gives_the_tail_read() {
        let p = temp("asks");
        let human = "{\"type\":\"user\",\"turnOrigin\":\"human\"}\n";
        let text = format!("{human}{}", ask_line("a"));
        assert!(std::fs::write(&p, &text).is_ok());
        let first = ask_since(&p, None, 1_000);
        assert_eq!(first.bytes, to_u64(text.len()));
        assert_eq!(asked(&first).as_deref(), Some("a"));
        let same = ask_since(&p, first.entry.as_ref(), 1_000);
        assert_eq!(same.bytes, 0);
        assert_eq!(asked(&same).as_deref(), Some("a"));
        let head = to_u64(text.len().min(4_096));
        let more = format!("{human}{}", ask_line("b"));
        let text = format!("{text}{more}");
        assert!(std::fs::write(&p, &text).is_ok());
        let grown = ask_since(&p, same.entry.as_ref(), 1_000);
        let checks = head.saturating_add(NEAR_BYTES);
        assert_eq!(grown.bytes, to_u64(more.len()).saturating_add(checks));
        assert_eq!(asked(&grown), asked(&ask_since(&p, None, 1_000)));
        assert_eq!(asked(&grown).as_deref(), Some("b"));
        let long = format!("{human}{}\n{}", "x".repeat(2_000), ask_line("c"));
        assert!(std::fs::write(&p, format!("{text}{long}")).is_ok());
        let far = ask_since(&p, grown.entry.as_ref(), 1_000);
        let size = to_u64(text.len().saturating_add(long.len()));
        assert_eq!(
            far.bytes,
            size.min(4_096).saturating_add(1_000),
            "the end again, and the first bytes"
        );
        assert_eq!(asked(&far).as_deref(), Some("c"));
        assert!(std::fs::remove_file(&p).is_ok());
        assert!(ask_since(&p, far.entry.as_ref(), 1_000).ask.is_none());
    }

    #[test]
    fn the_encoding_reads_back_what_was_written() {
        let mut e = Enc::default();
        e.f64(f64::NAN);
        e.f64(-0.5);
        e.opt_str(None);
        e.strs(&["x".to_string(), "\u{e9}".to_string()]);
        e.value(Some(&serde_json::json!({"a": [1, 2.5, "b"]})));
        let mut d = Dec::new(&e.0);
        assert!(d.f64().is_some_and(f64::is_nan));
        assert!(d.f64().is_some_and(|x| x.to_bits() == (-0.5f64).to_bits()));
        assert_eq!(d.opt_str(), Some(None));
        assert_eq!(d.strs(), Some(vec!["x".to_string(), "\u{e9}".to_string()]));
        assert_eq!(
            d.value(),
            Some(Some(serde_json::json!({"a": [1, 2.5, "b"]})))
        );
        assert!(d.done());
        assert_eq!(d.u64(), None);
    }

    /// Each build keeps its own file; of other builds' files the newest are kept beside it, older ones let go, and a
    /// file that is not a build's cache file is left alone.
    #[test]
    fn a_save_keeps_its_builds_file_and_the_newest_of_other_builds() {
        let dir = temp("builds");
        std::fs::remove_dir_all(&dir).ok();
        assert!(std::fs::create_dir_all(&dir).is_ok());
        let base =
            std::time::SystemTime::UNIX_EPOCH + std::time::Duration::from_secs(1_790_000_000);
        for k in 0..6_u64 {
            let p = dir.join(format!("{BUILD_FILE_PREFIX}{k:016x}.bin"));
            assert!(std::fs::write(&p, b"x").is_ok());
            let f = std::fs::File::options().write(true).open(&p);
            assert!(f.is_ok_and(|f| {
                f.set_modified(base + std::time::Duration::from_secs(k * 60))
                    .is_ok()
            }));
        }
        assert!(std::fs::write(dir.join(CACHE_FILE), b"old").is_ok());
        let own = dir.join(format!("{BUILD_FILE_PREFIX}{:016x}.bin", 99));
        assert!(Cache::default().save(&own).is_ok());
        let mut left: Vec<String> = std::fs::read_dir(&dir)
            .map(|es| {
                es.flatten()
                    .map(|e| e.file_name().to_string_lossy().into_owned())
                    .collect()
            })
            .unwrap_or_default();
        left.sort();
        let name = |k: u64| format!("{BUILD_FILE_PREFIX}{k:016x}.bin");
        let mut want = vec![name(3), name(4), name(5), name(99), CACHE_FILE.to_string()];
        want.sort();
        assert_eq!(left, want);
        assert!(cache_file_of(Path::new("C:/h")).ends_with(name(build_key().unwrap_or_default())));
        std::fs::remove_dir_all(&dir).ok();
    }

    #[test]
    fn the_cache_folder_is_the_users_own_under_the_home_given() {
        let home = Path::new("C:/fixture/home");
        let dir = cache_dir_of(home);
        assert!(dir.ends_with(APP_ID));
        if cfg!(windows) {
            assert_eq!(dir, home.join("AppData").join("Local").join(APP_ID));
        }
        assert_eq!(cache_file_of(home).parent(), Some(dir.as_path()));
    }
}
