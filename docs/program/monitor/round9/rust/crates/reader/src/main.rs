//! `reader --now <ms> --home <dir> --repo <dir> --logs <dir>`: the page's data as JSON on stdout.
//! `reader measure --repo <dir> --home <dir>`: the links and the reads and writes, as JSON on stdout.
use reader::error::Diag;
use std::io::Write;
use std::process::ExitCode;

/// The measure command: the links and the reads and writes of the sessions.
fn measure(argv: &[String]) -> ExitCode {
    let mut err = std::io::stderr().lock();
    match reader::measure::parse_args(argv)
        .and_then(|(repo, home)| reader::measure::measure_all(&repo, &home))
    {
        Ok(data) => {
            let mut out = std::io::BufWriter::new(std::io::stdout().lock());
            if serde_json::to_writer(&mut out, &data).is_err() || out.flush().is_err() {
                return ExitCode::FAILURE;
            }
            ExitCode::SUCCESS
        }
        Err(e) => {
            if writeln!(err, "reader: {e}").is_err() {
                return ExitCode::FAILURE;
            }
            ExitCode::FAILURE
        }
    }
}

fn main() -> ExitCode {
    let argv: Vec<String> = std::env::args().skip(1).collect();
    if argv.first().is_some_and(|a| a == "measure") {
        return measure(&argv);
    }
    // The read runs on a thread with the stack that deeply nested lines need (see `lines::STACK_BYTES`).
    let worker = std::thread::Builder::new()
        .stack_size(reader::lines::STACK_BYTES)
        .spawn(move || {
            let mut diag = Diag::default();
            let result =
                reader::parse_args(&argv).and_then(|args| reader::read_all(&args, &mut diag));
            (result, diag)
        });
    let mut err = std::io::stderr().lock();
    let Some((result, diag)) = worker.ok().and_then(|h| h.join().ok()) else {
        if writeln!(
            err,
            "reader: the reading thread did not start or did not finish"
        )
        .is_err()
        {
            return ExitCode::FAILURE;
        }
        return ExitCode::FAILURE;
    };
    for note in &diag.notes {
        if writeln!(err, "reader: {note}").is_err() {
            return ExitCode::FAILURE;
        }
    }
    if diag.skipped > 0 && writeln!(err, "reader: {} lines skipped", diag.skipped).is_err() {
        return ExitCode::FAILURE;
    }
    match result {
        Ok(data) => {
            let mut out = std::io::BufWriter::new(std::io::stdout().lock());
            if serde_json::to_writer(&mut out, &data).is_err() || out.flush().is_err() {
                return ExitCode::FAILURE;
            }
            ExitCode::SUCCESS
        }
        Err(e) => {
            if writeln!(err, "reader: {e}").is_err() {
                return ExitCode::FAILURE;
            }
            ExitCode::FAILURE
        }
    }
}
