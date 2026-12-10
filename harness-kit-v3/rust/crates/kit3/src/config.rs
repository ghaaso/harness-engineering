//! `step1/config.json`: every setting of the step and where it came from (the owner, the user, or Claude's labelled
//! recommendation). Stages read it; nothing in the code carries an experimental value of its own.

use crate::util::{Res, opt, read_json};
use serde_json::Value;
use std::path::{Path, PathBuf};

/// The loaded settings.
#[derive(Debug, Clone)]
pub struct Config {
    /// The JSON as written.
    pub v: Value,
    /// The step's folder (where the config sits): `harness-kit-v2/step1`.
    pub step1: PathBuf,
    /// The repository the commit is read from.
    pub repo: PathBuf,
    /// The chosen commit (full id).
    pub commit: String,
    /// The chosen crate (the site).
    pub krate: String,
    /// The working folder outside every git repository (fixed folder, check copies, build caches).
    pub work: PathBuf,
}

impl Config {
    /// Reads `--config <file>`.
    pub fn load(args: &[String]) -> Res<Self> {
        let path = PathBuf::from(opt(args, "--config").ok_or("--config <step1/config.json> is required")?);
        let v = read_json(&path)?;
        let step1 = path
            .parent()
            .map(Path::to_path_buf)
            .ok_or("the config has no folder")?;
        let s = |k: &str| {
            v.get(k)
                .and_then(Value::as_str)
                .map(str::to_owned)
                .ok_or_else(|| format!("config: `{k}` is missing"))
        };
        Ok(Self {
            repo: PathBuf::from(s("repo")?),
            commit: s("commit")?,
            krate: s("crate")?,
            work: PathBuf::from(s("work")?),
            step1,
            v,
        })
    }

    /// A text setting.
    pub fn s(&self, k: &str) -> Res<String> {
        self.v
            .get(k)
            .and_then(Value::as_str)
            .map(str::to_owned)
            .ok_or_else(|| format!("config: `{k}` is missing"))
    }

    /// A whole-number setting; `None` when not set yet (an open decision).
    #[must_use]
    pub fn n(&self, k: &str) -> Option<u64> {
        self.v.get(k).and_then(Value::as_u64)
    }

    /// A whole-number setting that a stage needs: an error naming the open decision when it is missing.
    pub fn need(&self, k: &str, decision: &str) -> Res<u64> {
        self.n(k)
            .ok_or_else(|| format!("config: `{k}` is not set ({decision} is still open)"))
    }

    /// A list of texts.
    #[must_use]
    pub fn list(&self, k: &str) -> Vec<String> {
        self.v
            .get(k)
            .and_then(Value::as_array)
            .map(|a| a.iter().filter_map(Value::as_str).map(str::to_owned).collect())
            .unwrap_or_default()
    }

    /// The parent of the commit.
    #[must_use]
    pub fn parent(&self) -> String {
        format!("{}^", self.commit)
    }

    /// The crate's folder from the repository root.
    pub fn crate_dir(&self) -> Res<String> {
        Ok(format!("{}/{}", self.s("crates_root")?, self.krate))
    }

    /// A folder under the working folder.
    #[must_use]
    pub fn w(&self, name: &str) -> PathBuf {
        self.work.join(name)
    }

    /// A path under the step's folder.
    #[must_use]
    pub fn out(&self, rel: &str) -> PathBuf {
        self.step1.join(rel)
    }
}
