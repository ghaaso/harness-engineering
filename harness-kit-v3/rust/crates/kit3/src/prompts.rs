//! Every text a session is sent, in one place, so that every arm gets the same words.

/// A probe's message, as short as a request can be.
pub const OK: &str = "Reply with the single word: ok";

/// The loader's one message: the site record, read once (design part 3).
#[must_use]
pub fn loader(record: &str) -> String {
    format!(
        "Below is the site record of one area of this repository, made by programs. Read it once. Later messages will ask \
         you to work at one of its places. Reply with the single word: loaded\n\n{record}"
    )
}

/// The worker's appended message, the same for every arm: the join, the checks, its place, and the proposal form
/// (design part 6 and rule 8: workers propose, programs apply). It starts with a random run tag, so that no run reads
/// another run's identical message from the cache (S4 saw a repeated message read whole from the cache).
#[must_use]
pub fn worker(tag: &str, join_diff: &str, checks: &str, qual: &str, file: &str, line: usize) -> String {
    format!(
        "Run {tag}.\n\nYou are a worker for one place in this repository. Propose a change; do not write any file (your tools only read).\n\n\
         The join: a shared decision that is already made and is already in the code. It is the commit's change at the \
         shared definitions:\n\n```diff\n{join_diff}```\n\n\
         Each place must pass these checks, in this order:\n{checks}\n\
         Your place: `{qual}` in {file}, starting at line {line}. Change this place, and only this place, so that it fits \
         the join and passes the checks.\n\n\
         Answer with your change as exact-text replacements in one fenced block tagged json, and nothing after it:\n\n\
         ```json\n[{{\"file\": \"<path from the repository root>\", \"old\": \"<text exactly as it is in the file now; it must \
         occur exactly once in the file>\", \"new\": \"<the text to put in its place>\"}}]\n```"
    )
}

/// What a worker is sent after a failed attempt (rule 9: a failure goes back to its worker in a few lines).
#[must_use]
pub fn feedback(applied: bool, what: &str) -> String {
    let head = if applied { "Your change was applied and checked." } else { "Your change could not be applied." };
    format!(
        "{head} {what}\n\nPropose a corrected change in the same form: one json block of exact-text replacements \
         against the files as they are in this folder (your earlier change is not in them)."
    )
}

/// The probe's question about what reached the window at start.
pub const INSTRUCTIONS: &str = "Answer from what is already in this conversation and in your instructions; do not use any tool.\n\
1. For every CLAUDE.md, AGENTS.md, CLAUDE.local.md or memory file whose contents you were given, write its path and quote its first line exactly.\n\
2. Quote the first line of any text you were given at session start by a hook, a plugin or an output style.\n\
3. List the names of the skills you were told are available.\n\
4. Say whether you were given instructions about a persistent memory folder, and its path if so.\n\
Write `none` for a part with nothing.";
