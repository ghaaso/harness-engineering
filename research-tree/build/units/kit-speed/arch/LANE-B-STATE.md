# Lane B state (third session, 1 December 2026, late evening): the lane's list is done

Session 1 (9f30feb8) built `LANE-B.md` from 24 builder and product texts. Session 2 (9db13fb5) read the open systems'
design documents (OpenHands, SWE-agent, LangGraph and Deep Agents, AutoGen and Magentic-One, MetaGPT); its notes:
`C:\Users\User\Documents\projects\research-runs\kit-arch-2026-12-01\B\_b2-notes.md`.

Session 3 (this one) did the whole "Remaining" list of session 2:
- Read, from their own pages: ADAS, DGM, GPTSwarm, DSPy (optimizers, overview); AFlow's paper for its method only
  (sections 3, 4 and the set-up of 5.1). Answered what each optimises, what score and runs it needs, what it cannot:
  `LANE-B.md` G14, K14, and section 5's rewritten sentence on learned orchestration.
- Read ChatDev 1.0 (wiki, phase chain), Agent Orchestrator's architecture, SWE-AF's README.
- Resumed MetaGPT's ICLR slides with a byte range (complete, 5,487,352 bytes, ends in %%EOF), extracted the text layer
  (`metagpt/iclr-slides.txt`, 6,055 bytes) and read it: no principle changed.
- Folded into `LANE-B.md`: G1 rewritten; additions to G3, G5, G6, G7, G8, G12, G13; G14 (search fitted offline to one
  score) and G15 (failure ladder) new; five rows in the who-decides table (ChatDev split out); eleven pairings; K12
  to K14 new, K3 extended; section 0 and section 5 updated; ledger now 37 teaching texts against 1 paper (method only);
  section 8 updated.

Remaining (optional, none needed for session D): LangChain's subagents and handoffs tutorials (fetched, low value);
SWE-AF's `docs/ARCHITECTURE.md` (not fetched) would say whether a dependency level waits for its slowest issue.

Tool used to save the window: `node <scratch>/strip.js in.md out.md` replaces fenced code blocks by a line count; the
script was in session 3's scratchpad and may be gone.

Not changed: nothing in the repository besides `LANE-B.md` and this file; no commit.
