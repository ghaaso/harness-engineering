//! kit3: harness kit v3 (`harness-kit-v3/ARCHITECTURE.md`, Bilal's commit d4da5c21), built in the order of D123 and
//! section 11: platform facts first, then the unit, then the template, then paired jobs.
//!
//! ```text
//! kit3 probe --config <build/config.json> <load|prefix|width|facts>   3-P   platform facts 1, 2, 4, 5
//! kit3 jobs --config <build/jobs/config.json> prepare                   the jobs, by kit2's job4::prepare
//! kit3 unit --config <build/config.json> run [--only ids] | report      3-U   the unit (section 11, no. 6)
//! ```
//!
//! `session.rs`, `util.rs`, `config.rs` and the other kit2 modules are copied unchanged from kit2 (`harness-kit-v2/rust/crates/kit2/src`, the
//! uncommitted build of 9 Dec 2026; sha256 7be37127…, 15ba9593…, db4e41aa… in that order).

mod bench3;
mod config;
mod map3;
mod pipe3;
mod plant3;
mod run3;
mod probe3;
mod req3;
mod unit3;
mod work3;
mod session;
mod util;

// kit2's modules, copied unchanged (sha256 of each in harness-kit-v3/build/NOTES.md, "Provenance"); v3 keeps the
// map, the checks, the baseline and the hand-back from them (ARCHITECTURE.md section 12, "Kept").
#[allow(dead_code, unused_imports)]
mod check;
#[allow(dead_code, unused_imports)]
mod check4;
#[allow(dead_code, unused_imports)]
mod commits;
#[allow(dead_code, unused_imports)]
mod dispatch4;
#[allow(dead_code, unused_imports)]
mod git;
#[allow(dead_code, unused_imports)]
mod go;
#[allow(dead_code, unused_imports)]
mod gojobs;
#[allow(dead_code, unused_imports)]
mod gosort;
#[allow(dead_code, unused_imports)]
mod job4;
#[allow(dead_code, unused_imports)]
mod lane4;
#[allow(dead_code, unused_imports)]
mod lang4;
#[allow(dead_code, unused_imports)]
mod ledger;
#[allow(dead_code, unused_imports)]
mod machine;
#[allow(dead_code, unused_imports)]
mod memory4;
#[allow(dead_code, unused_imports)]
mod pipe4;
#[allow(dead_code, unused_imports)]
mod plan3;
#[allow(dead_code, unused_imports)]
mod probe;
#[allow(dead_code, unused_imports)]
mod prompts;
#[allow(dead_code, unused_imports)]
mod py;
#[allow(dead_code, unused_imports)]
mod report;
#[allow(dead_code, unused_imports)]
mod report2;
#[allow(dead_code, unused_imports)]
mod report3;
#[allow(dead_code, unused_imports)]
mod review;
#[allow(dead_code, unused_imports)]
mod review2;
#[allow(dead_code, unused_imports)]
mod review3;
#[allow(dead_code, unused_imports)]
mod rs;
#[allow(dead_code, unused_imports)]
mod site;
#[allow(dead_code, unused_imports)]
mod step1;
#[allow(dead_code, unused_imports)]
mod step2;
#[allow(dead_code, unused_imports)]
mod step3;
#[allow(dead_code, unused_imports)]
mod step4;
#[allow(dead_code, unused_imports)]
mod work4;

use std::process::ExitCode;

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match run(&args) {
        Ok(text) => {
            kit_queue::sys::out(&text);
            ExitCode::SUCCESS
        }
        Err(why) => {
            kit_queue::sys::err(&format!("kit3: {why}\n"));
            ExitCode::from(1)
        }
    }
}

/// The subcommand named first.
fn run(args: &[String]) -> util::Res<String> {
    let rest = args.get(1..).unwrap_or_default();
    match args.first().map(String::as_str) {
        Some("probe") => probe3::main(rest),
        // v2's job preparation and self-tests, unchanged, on a v3 config (build/jobs/config.json).
        Some("jobs") => step4::main(rest),
        Some("unit") => unit3::main(rest),
        Some("job") => pipe3::main(rest),
        Some("pair") => run3::main(rest),
        _ => Err("usage: kit3 probe --config <build/config.json> <load|prefix|width|facts> (see src/main.rs)".to_owned()),
    }
}
