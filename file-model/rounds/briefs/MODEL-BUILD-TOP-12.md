# Brief: the model build's top session, twelfth (kind orchestrate, model Opus): the hand-over to his teammate

You take over from the eleventh top session (98c249c2), which handed over at its window line on 2 Dec 2026 after the
build finished: all 21 units landed on `mb/land` (1650a011) in the build's clone `C:/model-build/repo`, the smoke test on
his card worked, his report page is published. You coordinate; helpers build (CLAUDE.md rule 5).

## His words (verbatim, typed in the eleventh top session on 2 Dec 2026; they outrank this brief)

> We're going to tell you those decisions later. For now, since the model, all of it is done. I'll be handing it over
> to my teammate who's going to train it on her data. Since she's the data model handler, and she's gonna train it. So
> we need to make it properly transferable and very easy for her to find. So committing and pushing to GitHub on the
> repo is going to be the better option here, because this is going to be handed off to her.

Read as: (1) the three design decisions wait for him (he gives them later): no addendum now. (2) The deliverable is the
whole model build committed and pushed to the repository on GitHub, in a form his teammate finds at once and can take
over: she handles the data and will train the model on her data. His word covers the commit and the push.

token limit 12 M for your own calls (expected about 9 M, basis r57-0173 r57-0171)

## Read, in this order, and nothing else yourself

`CLAUDE.md` (rules 5 to 8 and "Branches and owners"); in `research-tree/build/MODEL-BUILD-STATE.md` everything from "##
The eleventh top session" to the end; `research-tree/build/MODEL-BUILD-REPORT-2026-12-02.md`; the memory notes
`reference-gate-tripwires.md`, `reference-shared-folder-commit-paths.md` and `feedback-commit-and-push-before-limits.md`;
`git show --stat` of the two precedents below.

## The facts (read at about 20:35 UTC on 2 Dec)

- The model code, its tests, the card record and the units' notes are on the local line `mb/land` at 1650a011 in
  `C:/model-build/repo` (a clone with no remote; the code sits under the gated model root and the build's tool
  folders). By the branch scheme a landing line is local and never pushed: at the round's end it is folded into
  `bilal/build` and deleted. **Precedent of that fold:** commit 1a085f60 on `bilal/build`, "Session tool on Rust: fold
  the landing line into the working line (owner: r58-0084)": do it the same way.
- `bilal/build` in the main checkout is at 1a085f60, level with `origin/bilal/build`. The open draft pull request from
  `bilal/build` to `main` is number 9 on GitHub (`ghaaso/harness-engineering`), titled "Working line to 25 November:
  ...".
- The main checkout holds about 236 uncommitted entries, most of them other sessions' work: commit only the build's
  own files (the state file, the build's briefs, the report, the handback notes, the reviews, the plan rows, the
  build's tools); check each path; a path list from `git status` takes in other sessions' files (the memory note says
  how to take one back out).
- **Precedent of a hand-over for her:** commit 5ef29f36, "Hand-over folder for the session tree build, for the
  teammate" (a folder with a `00-README.md` and numbered parts). Use its form.
- Gates: the migration gate refuses a shell command whose text holds the words of a git merge (the memory note and the
  fold precedent show the plain way round); the hypothesis gate refuses a helper start or a non-read shell command that
  names the path of the gated model root (say "the gated model root" in prompts); the owner guard holds `OWNERS.json`:
  her branches, pull requests and files are never touched.

## The deliverable

1. The landed model build on `bilal/build`: `mb/land` folded in as the precedent did, with the build's records.
2. A hand-over folder for her in the precedent's form; its `00-README.md` is the one place she starts: what the model
   is and what it is for (one paragraph); where the code, tests, card record and notes are; what her data must look
   like (the data contract: `research-tree/build/DATA-CONTRACT-STATE.md` and the contract it names) and how her data
   goes in; how to run the tests and the smoke test (the Docker image `d2-embed-gpu:4`, network off, the card gate);
   how a training run is started and resumed (the trainer, the pod's plan); what is open: the three design decisions
   (he gives them later; until then the arm without the sampling correction and the two-pass reading read nothing),
   about 230 smaller points and where they are listed, the downloads not done (the intended retriever, 547,945,013
   bytes, and the readers' weights), the rental of the RTX 6000 cards. Written for someone who did not follow the
   build: plain words, no session ids (paths are fine for her). Built by a helper (build, Sonnet) from the files;
   checked once by you against the files (CLAUDE.md rule 8: one targeted check, no review round).
3. Commit and push `bilal/build` (his word covers both). Make it findable: the pull request number 9 then carries it;
   give that pull request a title and first paragraph that point at the hand-over folder, or, if the branch scheme
   wants the model on `main` for her, the promotion route it names (`node tools/promote.mjs`). Decide from "Branches and
   owners", not by asking him.
4. Tell him in plain words where she finds it (the link) and what she needs to know first.

## Limits

No install, download, rental or training. Nothing of hers touched. Cap of the build 745 M (r58-0072); spent about 611 M
at 20:30 UTC. Hand over at your window line at the first quiet point.
