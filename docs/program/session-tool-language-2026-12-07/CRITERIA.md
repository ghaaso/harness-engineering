# Criteria, fixed before the code was read (tool-lang, 2026-12-07 18:15 UTC)

## The field and its way of deciding

This is a **language (technology) selection for an existing system**, a question of software architecture
evaluation. The field decides it in two parts, and both are borrowed whole:

1. **Pugh concept selection (Stuart Pugh, total design, 1991)** with the existing design as the *datum*.
   Each alternative is scored against the datum, criterion by criterion: `+` better, `0` same or not shown,
   `-` worse. No weights are invented: a part moves only by **dominance** (better on at least one criterion,
   worse on none), or when a `+` is on a criterion the owner has named as binding and the `-` are small and
   measured. Here the datum is the Rust part as it could best be, the alternative is the C++ part as it
   could best be.
2. **ATAM-style sensitivity (SEI, Kazman, Klein, Clements)**: for every `+` or `-`, the *sensitivity point*
   is named, the place in the part where the language actually decides the outcome. A score with no
   sensitivity point in the language is `0` (the brief's rule: a cost that another algorithm or build
   setting in the same language removes is not charged to the language).
3. **Switching cost (rewrite economics)**: a move is a rewrite. Its cost is counted from this repository's
   own record of the JavaScript to Rust move (tokens, rounds, faults found after), not guessed. A part that
   wins the Pugh matrix still stays if the gain on the seven measures does not pay the switching cost over
   a stated horizon.

## The criteria (the owner's seven measures, as they fall on this tool)

What the person feels (quality, time):
- C1 Screen speed: time from a session event on disk to the screen showing it; frame and draw time of the picture.
- C2 Start-up: time from launching the program to the first full screen.
- C3 Memory and CPU at rest while watching many sessions.
- C4 Correctness that reaches him: wrong status, crashes, hangs (the tool showing unknown as fact counts).

What building and changing it costs (token count, token cost, time taken, throughput, hallucinations):
- C5 Build time: clean and incremental, measured from logs and directories.
- C6 Disk: build directories, toolchain.
- C7 Tokens per change and how often a session gets a change wrong (hallucinations): the model writes this code,
  not a person, so how well the model writes the language and how much the compiler catches before a run.
- C8 Safety net: what the compiler and lints refuse before a test runs (the protected lint table).

Where it must run:
- C9 Windows today, a Mac installer asked for: cross-compilation, toolchain, packaging, signing.

The program as a whole:
- C10 Borders: calls across languages (Wasm in the page, the desktop shell, plugin hooks), and the cost of
  keeping two languages: two toolchains, two build systems, two lint regimes, two sets of model habits.

## Rules of evidence

Each score says what it rests on: **measured here** (this PC, nothing installed), **quoted** (a source read),
or **reasoned**. A claim that needs a C++ toolchain or a prototype is written as what would have to be
installed and built, and left there.
Each verdict says what would show it wrong.

## Verdict words
"stays in Rust", "moves to C++", "no difference shown".
