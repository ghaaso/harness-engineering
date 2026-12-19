# The file-prediction model, graphs and embeddings

Its purpose: say which files a task will need, on a repository the model was not trained on.

| Folder | What is in it | Where it was before 19 December 2026 |
|---|---|---|
| `model2/` | the model's code in this repository (the build's own clone is outside it) | `research-tree/build/model2/` |
| `design/` | the hypotheses (`DATA-*`, `MODEL-*`, `GRAPH-TRANSFORMER-*`, `PRIOR-WORK-*`), their working folders, and the two passed documents under `one-model/` | `docs/program/hypotheses/` |
| `results/` | the build's reviews and hand-backs, the reading round for one general model | `research-tree/build/model-build/`, `model-handback/`, `units/one-model/` |
| `rounds/` | the state files and plans of its rounds, the plan rows (`model-plan/`), the workers' skills table; `briefs/` | `research-tree/build/` |

Start with `handover/model-build-2026-12-02/`. Before designing or judging a model, read `docs/learning/` in full
and `docs/RESEARCH-METHOD-RULES-2026-11-25.md`; the hypothesis gate holds any step under the model root to the two
passed documents in `design/one-model/`.

The papers here name the paths of their day. `node tools/moved.mjs <old path>` gives a path's place today.
