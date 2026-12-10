//! S3, the recorder of the machine's state (fairness controls): power source, load, free disk, the CLI's version,
//! and the scan for unrelated heavy processes before a run (OD14).

use crate::config::Config;
use crate::util::{Res, cmd, now};
use serde_json::{Value, json};
use std::collections::BTreeMap;
use std::time::Duration;

/// The machine runs on mains power.
#[must_use]
pub fn on_mains() -> bool {
    cmd("pmset", &["-g", "batt"], None).is_ok_and(|o| o.contains("'AC Power'"))
}

/// The CLI's version line.
pub fn cli_version(cfg: &Config) -> Res<String> {
    Ok(cmd(&cfg.s("claude")?, &["--version"], None)?.trim().to_owned())
}

/// What is recorded with every run.
pub fn snapshot(cfg: &Config) -> Value {
    let t = |prog: &str, args: &[&str]| cmd(prog, args, None).map(|s| s.trim().to_owned()).unwrap_or_default();
    json!({
        "t": now(),
        "cli": cli_version(cfg).unwrap_or_default(),
        "os": t("sw_vers", &["-productVersion"]),
        "machine": t("sysctl", &["-n", "machdep.cpu.brand_string"]),
        "load": t("sysctl", &["-n", "vm.loadavg"]),
        "free_disk": t("df", &["-h", &cfg.work.to_string_lossy()]).lines().last().unwrap_or_default().to_owned(),
        "mains": on_mains(),
    })
}

/// Seconds of CPU time from `ps`'s `time` column (`[[dd-]hh:]mm:ss.ss`).
fn cpu_secs(s: &str) -> f64 {
    let (days, rest) = s.split_once('-').map_or((0.0, s), |(d, r)| (d.parse().unwrap_or(0.0), r));
    let parts: Vec<f64> = rest.split(':').map(|p| p.parse().unwrap_or(0.0)).collect();
    let mut total = days * 86_400.0;
    let mut mult = 1.0;
    for p in parts.iter().rev() {
        total += p * mult;
        mult *= 60.0;
    }
    total
}

/// pid → (CPU seconds, command name).
fn sample() -> Res<BTreeMap<u32, (f64, String)>> {
    let out = cmd("ps", &["-Ao", "pid=,time=,comm="], None)?;
    let mut m = BTreeMap::new();
    for l in out.lines() {
        let mut it = l.split_whitespace();
        let (Some(pid), Some(time)) = (it.next(), it.next()) else {
            continue;
        };
        let comm = it.collect::<Vec<_>>().join(" ");
        let name = comm.rsplit('/').next().unwrap_or_default().to_owned();
        if let Ok(p) = pid.parse::<u32>() {
            m.insert(p, (cpu_secs(time), name));
        }
    }
    Ok(m)
}

/// The unrelated heavy processes over the configured window, as `name (pid) N % of a core`. A process counts when it
/// averaged at least the threshold; a named process (builds, indexing, backups, updates) counts when it used any
/// processor time at all in the window (at least 1 % of a core: those daemons are always present and mostly idle).
/// Processes in `mine` (the rig and what it started) are left out.
pub fn heavy(cfg: &Config, mine: &[u32]) -> Res<Vec<String>> {
    let window = cfg.n("cpu_window_s").unwrap_or(10);
    let threshold = crate::util::f(cfg.n("cpu_threshold_pct").unwrap_or(25));
    let names = cfg.list("heavy_names");
    let a = sample()?;
    std::thread::sleep(Duration::from_secs(window));
    let b = sample()?;
    let mut out = Vec::new();
    for (pid, (t1, name)) in &b {
        if mine.contains(pid) || *pid == std::process::id() {
            continue;
        }
        let t0 = a.get(pid).map_or(0.0, |x| x.0);
        let pct = (t1 - t0) / crate::util::f(window) * 100.0;
        let named = names.iter().any(|n| n == name);
        if pct >= threshold || (named && pct >= 1.0) {
            out.push(format!("{name} ({pid}) {} % of a core", kit_core::js::to_fixed(pct, 0)));
        }
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ps_times_are_read_in_seconds() {
        assert!((cpu_secs("332:47.62") - 19_967.62).abs() < 0.01);
        assert!((cpu_secs("1-01:00:00") - 90_000.0).abs() < 0.01);
        assert!((cpu_secs("0:00.08") - 0.08).abs() < 0.001);
    }
}
