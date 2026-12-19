# Brief: common failure modes of Rust development and of JavaScript-to-Rust migrations (collect, Sonnet)

token limit 4 M (expected about 2.8 M, basis r57-0188)

## The owner's words (they outrank this brief)
> identify common failure modes with Rust development and migrations from JavaScript to Rust, and then taking all of
> those into consideration, saving that, creating a hook to so that these skills, information, and failure modes are
> enforced and avoided by the developer helpers

> compile all of what we have right now, the information, the important information that we cannot afford to mistake
> and have to retract backwards and have to redo stuff again

## What will be built (for relevance only; never put any of this in a search)
A small Windows 11 desktop program, in three levels: (1) a Rust program with its own window (Tauri 2, WebView2) around
an existing HTML/JavaScript canvas picture; it reads JSON-lines log files from disk, watches them live (file change
events on Windows), keeps a store, serves the files and a live feed to the window, installs in one step; (2) the
picture's logic (layout, hit-testing, animation, about 130 KB of JavaScript) moved to Rust compiled to WebAssembly,
drawing the same shapes on a canvas; (3) short-lived command-line programs started on every tool call of an AI coding
agent (start-up time matters), replacing Node scripts. The builders are AI coding agents (Sonnet and Opus models).

## Two helpers, two halves
- Helper RFM1: failure modes of **Rust development**, by people and by AI coding agents: what goes wrong and recurs
  (ownership and borrow-checker detours, needless clone and Arc<Mutex>, unwrap and panics, lifetimes, async pitfalls
  such as blocking in async code or a lock held across await, error handling, unsafe, compile times, dependency bloat,
  serde and JSON edge cases, file watching and paths on Windows, the MSVC linker and toolchain on Windows, antivirus and
  locked files, binary size, start-up time of small programs), and published studies of errors in LLM-written Rust.
- Helper RFM2: failure modes of **migrations from JavaScript or TypeScript to Rust** and of the two targets used here:
  rewrites that lost behaviour or stalled (published post-mortems, including migrations away from Rust), parity
  testing, big-bang against step-by-step; Tauri 2 (IPC and serialisation cost, capabilities and permissions, content
  security policy, asset protocol, WebView2 differences, window and event lifecycles, installers and signing on
  Windows, updater); Rust to WebAssembly (boundary-crossing cost, strings and copies, glue size, many small canvas calls
  from WebAssembly, memory growth, panics and debugging, bundling); and published studies of AI agents translating code
  into Rust (error categories, how often the output compiles but behaves differently).

## For each failure mode
Write: an id (RFM1-nn or RFM2-nn); what goes wrong, in one or two plain sentences; how common or costly it is, quoted
from the source with URL and date read (a company's own figure: say self-reported; one blog post: say so); which level
it touches (1, 2, 3 or all); **how it is avoided** (a rule a builder follows); **how it is caught** (a check a script or
hook can run: a clippy lint by name, a compiler flag, a test, a measurement with a number, a file the hook can read).
A failure mode with no way to catch it is listed under "cannot be caught by a check" with why. Keep only what is common
or costly and relevant to this program: about 20 to 30 entries, ranked by cost to this build.

## Rules
- Privacy (CLAUDE.md rule 4): searches use generic words only. No project name, path, file name, person's name or code
  from this repository in any search or request.
- The web fetch tool returns a short summary, not the page. Quote only what you read in full: for that, use
  `curl -sL --ssl-no-revoke <URL>` to standard output (strip markup with sed if needed). Never save a download to disk,
  never install or run anything fetched (CLAUDE.md rule 3). Say plainly what you could not read.
- Call budget: about 70 tool calls.
- Write only `docs/program/monitor/round9/migration/failure-modes/<your helper id>.md`. Last section: your tokens; run
  `node research-tree/build/tools/tokens-self.mjs "<your helper id>"` and put its output in the file.
- Your final reply: under 150 words: the file path, the five costliest failure modes, your token figure.
