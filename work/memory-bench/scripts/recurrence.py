#!/usr/bin/env -S uv run --quiet --script
# /// script
# requires-python = ">=3.12"
# ///
"""Recurrence labels (PLAN.md §5b, step R4): which real test problems repeat a problem solved before the cut-off.

    scripts/recurrence.py [--real bank/real.json] [--store stores/sessions.db] [--lanes 4] [--show ID]

Every test problem in bank/real.json (scripts/replay.py; kept or dropped, since a lookup needs only its first error)
goes to a blind judge, Fable, which neither drafted (Sonnet) nor reviewed (Opus) these lessons. It reads the problem's
first error and its session excerpt (ingest.span_text, the excerpt R2 drafted lessons from), then every earlier lesson
(real.json's pre-cut-off store: error as first seen, cause, fix) in a shuffled order, numbered. It never sees ids,
dates, statuses, what a lookup returns, the problem's own lesson, or what the labels are for. It writes the problem's
cause, whether the excerpt shows a clear fixed cause, and one verdict per lesson: same, related or different.
A problem recurs when at least one lesson is "same"; the real recurrence rate is the share that recur.

Checking the judge: a test problem that has its own lesson in --store (written from its own session, after the
cut-off) is judged a second time with that lesson added, in a new order. It must come back "same" (a planted
positive), and the verdicts on the other lessons are a repeat whose agreement is reported.

Writes bank/recurrence.json (gitignored: judge replies on private sessions; per problem the lesson ids judged same,
for step 6's T1 on real problems) and results/recurrence.md (the rate, and a table for Eashah's hand check).
A re-run judges only problems without a good reply for the same pre-cut-off store (sha256), so weekly runs add new ones.
"""

import argparse
import json
import random
import re
import sys
from concurrent.futures import ThreadPoolExecutor, as_completed
from datetime import datetime, timezone
from pathlib import Path

HERE = Path(__file__).resolve().parents[1]
sys.path[:0] = [str(HERE / "memory"), str(HERE / "scripts")]
import ingest  # noqa: E402
import mem  # noqa: E402

REAL = HERE / "bank" / "real.json"
LABELS = HERE / "bank" / "recurrence.json"
REPORT = HERE / "results" / "recurrence.md"
JUDGE = mem.FABLE
VERDICTS = ["same", "related", "different"]
ERROR_CHARS, LESSON_ERROR_CHARS = 4000, 1000

REPLY = {
    "type": "object",
    "additionalProperties": False,
    "required": ["cause", "clear", "verdicts"],
    "properties": {
        "cause": {"type": "string"},
        "clear": {"type": "boolean"},
        "verdicts": {"type": "array", "items": {
            "type": "object", "additionalProperties": False, "required": ["lesson", "verdict", "why"],
            "properties": {"lesson": {"type": "integer"}, "verdict": {"enum": VERDICTS}, "why": {"type": "string"}}}},
    },
}

PROMPT = """Below is a problem met in a coding session: the first error a check printed, and an excerpt of the \
session from that error to the moment the check passed. After it are lessons, each the cause and fix of a problem \
solved in an earlier session, numbered in no particular order.

- cause: the problem's root cause, from the excerpt, in 1-2 sentences naming the file, value or rule. If it had \
several unrelated causes, name each.
- clear: false when the excerpt shows no root cause that was fixed: the error was never fixed, the check passed for \
another reason (for example a filter hid the errors), or the failure came from the environment or a tool.
- verdicts: exactly one for every lesson, by its number.
  - same: the lesson's cause is this problem's cause (or one of its causes): the same mistake through the same \
mechanism (the same module, type, mock, config or library behaviour), so someone who read the lesson first would \
have gone straight to the fix.
  - related: the same general kind of mistake, but another mechanism or other code, so the lesson would only hint \
at what to look for.
  - different: anything else.
  Judge by cause, not by how the error looks: similar error text with another cause is not "same". In why, say in \
one sentence what the two causes share or do not.

Plain text, no Markdown.

The problem (project {project}).

The first error, as the check printed it:

{error}

The session excerpt (long blocks shortened):

{span}

The earlier lessons:

{lessons}"""

LESSON = """Lesson {n} (project {project})
The error, as first seen:
{symptom}
Cause: {cause}
Fix: {fix}
"""


def project(name: str) -> str:
    return re.sub(r"^-Users-[^-]+-(?:Repos-)?", "", name)


def lessons(store: Path, ids: set[str] | None = None) -> dict[str, dict]:
    db = mem.connect(store, read_only=True)
    rows = db.execute("SELECT id, symptom, cause, fix, provenance FROM entries WHERE status != 'retired' ORDER BY id")
    out = {i: {"symptom": s, "cause": c, "fix": f, "project": json.loads(p).get("project", "")}
           for i, s, c, f, p in rows if ids is None or i in ids}
    db.close()
    return out


def prompt(find: dict, pool: dict[str, dict], seed: str) -> tuple[str, list[str]]:
    """The judge's prompt, and the lesson ids in the order shown (lesson n is order[n - 1]).
    shortcut: every lesson goes in one prompt; past ~50 lessons (mode C), shortlist by project or lookup first."""
    order = sorted(pool)
    random.Random(seed).shuffle(order)
    shown = "\n".join(LESSON.format(n=n, project=project(pool[i]["project"]), cause=pool[i]["cause"], fix=pool[i]["fix"],
                                    symptom=ingest.cut(pool[i]["symptom"], LESSON_ERROR_CHARS))
                      for n, i in enumerate(order, 1))
    text = PROMPT.format(project=project(find["project"]), error=ingest.cut(find["first_error"]["output"], ERROR_CHARS),
                         span=ingest.span_text(find["path"], *find["span"]), lessons=shown)
    return text, order


def judge(find: dict, pool: dict[str, dict], seed: str, ask=mem.ask) -> dict:
    text, order = prompt(find, pool, seed)
    reply = ask(JUDGE, text, REPLY)
    out = reply.get("structured_output") or {}
    got = [v["lesson"] for v in out.get("verdicts", [])]
    error = None
    if not out:
        error = str(reply.get("result"))[:500]
    elif sorted(got) != list(range(1, len(order) + 1)):
        error = f"verdicts for lessons {sorted(got)}, {len(order)} shown"
    verdicts = {} if error else {order[v["lesson"] - 1]: {"verdict": v["verdict"], "why": v["why"]} for v in out["verdicts"]}
    return {"seed": seed, "order": order, "cause": out.get("cause"), "clear": out.get("clear"), "verdicts": verdicts,
            "cost_usd": reply.get("total_cost_usd"), "usage": reply.get("usage"), "prompt_chars": len(text), "error": error}


def same(result: dict, kind: str = "same") -> list[str]:
    return [i for i, v in result["verdicts"].items() if v["verdict"] == kind]


def cell(text) -> str:
    return str(text or "").replace("|", "\\|").replace("\n", " ").strip()


def pct(k: int, n: int) -> str:
    return f"{k} of {n} ({100 * k / n:.0f}%)" if n else f"{k} of 0"


def hand(path: Path = REPORT) -> dict[str, str]:
    """Eashah's hand-check answers already in the report's last column, so a re-run keeps them."""
    rows = (re.split(r"(?<!\\)\|", line)[1:-1] for line in (path.read_text().splitlines() if path.exists() else []))
    return {r[0].strip(" `"): r[-1].strip().replace("\\|", "|") for r in rows if len(r) == 8 and r[0].strip().startswith("`")}


def report(real: dict, labels: dict, pool: dict[str, dict], answers: dict[str, str] | None = None) -> str:
    probs = [p for p in real["problems"] if p["id"] in labels["problems"]]
    runs = [labels["problems"][p["id"]] for p in probs]
    n = len(probs)
    recur = [bool(same(r["pass"])) for r in runs]
    loose = [bool(same(r["pass"]) or same(r["pass"], "related")) for r in runs]
    clear = [bool(r["pass"]["clear"]) for r in runs]
    checks = [r for r in runs if r.get("check")]
    found = sum(r["check"]["verdicts"][r["check"]["own"]]["verdict"] == "same" for r in checks)
    pairs = [(i, r["pass"]["verdicts"][i]["verdict"], r["check"]["verdicts"][i]["verdict"], pid)
             for pid, r in labels["problems"].items() if r.get("check") for i in r["pass"]["verdicts"]]
    differ = [f"`{pid}` × `{i}`: {a}, then {b}" for i, a, b, pid in pairs if a != b]
    flipped = sorted({f"`{pid}`" for i, a, b, pid in pairs if a != b and "same" in (a, b)})
    cost = sum((r[k] or {}).get("cost_usd") or 0 for r in runs for k in ("pass", "check") if r.get(k))
    store = labels["store"]
    no_lesson = real["counts"]["before the cut-off"] - len(store["entries"])
    out = [
        "# Real recurrence rate (step R4)", "",
        f"Made {labels['made'][:10]} (UTC) by `scripts/recurrence.py`. The question (PLAN.md §5b): how often does later work hit "
        "a problem already solved and stored as a lesson?", "",
        f"**Result: {pct(sum(recur), n)} later problems repeat the cause of an earlier lesson.** "
        f"With \"related\" (the same kind of mistake in other code) counted too: {pct(sum(loose), n)}. "
        f"The judge saw a clear, fixed cause in {sum(clear)} of {n}; of those, "
        f"{pct(sum(r and c for r, c in zip(recur, clear)), sum(clear))} recur."
        + (f" Unstable: the \"same\" verdict for {', '.join(flipped)} changed when judged again (below)." if flipped else ""),
        "",
        f"- **Earlier lessons:** the {len(store['entries'])} lessons from hard problems solved before the cut-off "
        f"{real['cutoff']} (`stores/sessions-pre.db`, sha256 `{store['sha256'][:12]}`). {no_lesson} earlier hard finds "
        "have no lesson (R2 refused them at drafting or review), so they can't count.",
        f"- **Later problems:** the {n} hard problems from sessions after the cut-off (`bank/real.json`), whether or not "
        "they replay, because this needs only the first error and the session.",
        f"- **Judge:** Fable (`{JUDGE}`), blind. It reads the later problem's first error and session excerpt, then the "
        "earlier lessons, shuffled and numbered. It never sees ids, dates, statuses, lookup results, or what the labels "
        "are for. Fable neither drafted (Sonnet) nor reviewed (Opus) these lessons.",
        "- **Verdicts:** same = the lesson's cause is this problem's cause (or one of them), so reading it first leads "
        "straight to the fix. related = the same general kind of mistake, another mechanism or other code. "
        "different = anything else.",
        f"- **Cost:** ${cost:.2f} for {len(runs) + len(checks)} judge calls.", "",
        "## Checking the judge", "",
        f"- **Planted positives:** {len(checks)} later problems have their own lesson (written from their own session). "
        f"Judged again with it added, the judge called it \"same\" {found} of {len(checks)} times. These are easy "
        "positives: they show the judge reads and matches, not that it finds hard recurrences.",
        f"- **Repeat:** on those re-judged problems, {pct(sum(a == b for _, a, b, _ in pairs), len(pairs))} verdicts on "
        "the other lessons matched the first pass, with the lessons in a new order."
        + (f" Changed: {'; '.join(differ)}." if differ else ""),
        "- **Hand check (Eashah):** the sample is all of them, since there are few. In each row, read the judge's cause "
        "and the lesson it matched (causes are listed below), then write yes or no in the last column. "
        "To see what the judge read: `scripts/recurrence.py --show <problem>`.", "",
        "## Per problem", "",
        "| Problem | Started | Hard by | Judge's cause | Clear | Same cause as (judge's why) | Related | Eashah agrees? |",
        "|---|---|---|---|---|---|---|---|",
    ]
    for p, r in zip(probs, runs):
        res = r["pass"]
        why = "; ".join(f"`{i}`: {res['verdicts'][i]['why']}" for i in same(res)) or "none"
        out.append(f"| `{p['id']}` | {p['started'][:10]} | {', '.join(p['hard'])} | {cell(res['cause'])} | "
                   f"{'yes' if res['clear'] else 'no'} | {cell(why)} | "
                   f"{', '.join(f'`{i}`' for i in same(res, 'related')) or '—'} | {cell((answers or {}).get(p['id']))} |")
    out += ["", "## Earlier lessons (what the judge compared against)", "", "| Lesson | Project | Cause |", "|---|---|---|"]
    out += [f"| `{i}` | {project(pool[i]['project'])} | {cell(pool[i]['cause'])} |" for i in sorted(pool)]
    return "\n".join(out) + "\n"


def main(argv=None) -> int:
    ap = argparse.ArgumentParser(description=__doc__.split("\n")[0])
    ap.add_argument("--real", type=Path, default=REAL)
    ap.add_argument("--index", type=Path, default=ingest.INDEX)
    ap.add_argument("--store", type=Path, default=ingest.STORE, help="every mined lesson, for the planted positives")
    ap.add_argument("--lanes", type=int, default=4)
    ap.add_argument("--show", metavar="ID", help="print the prompt the judge gets for this problem, and stop")
    args = ap.parse_args(argv)
    real = json.loads(args.real.read_text())
    store = real["store"]
    pool = lessons(Path(store["path"]))
    if sorted(pool) != sorted(store["entries"]):
        sys.exit(f"{store['path']} holds {sorted(pool)}, real.json says {store['entries']}: re-run scripts/replay.py")
    finds = {f["id"]: f for f in ingest.finds(args.index, set())}
    if args.show:
        print(prompt(finds[args.show], pool, args.show)[0])
        return 0
    old = json.loads(LABELS.read_text()) if LABELS.exists() else {}
    done = {k: v for k, v in old.get("problems", {}).items() if old["store"]["sha256"] == store["sha256"]
            and not v["pass"]["error"] and not (v.get("check") or {}).get("error")}
    todo = [p for p in real["problems"] if p["id"] not in done]
    own = lessons(args.store, {p["lesson"] for p in todo if p["lesson"]})

    def one(p: dict) -> tuple[str, dict]:
        find = finds[p["id"]]
        r = {"pass": judge(find, pool, p["id"])}
        if p["lesson"] in own:
            r["check"] = {"own": p["lesson"], **judge(find, {**pool, p["lesson"]: own[p["lesson"]]}, p["id"] + "/check")}
        return p["id"], r

    labels = {"judge": JUDGE, "cutoff": real["cutoff"], "store": store, "problems": done}
    with ThreadPoolExecutor(args.lanes) as pool_:
        for job in as_completed([pool_.submit(one, p) for p in todo]):
            pid, r = job.result()
            labels["problems"][pid] = r
            res = r["pass"]
            print(f"{pid}  {res['error'] or ('same as ' + ', '.join(same(res)) if same(res) else 'no recurrence')}"
                  + (f"; own lesson: {r['check']['error'] or r['check']['verdicts'][r['check']['own']]['verdict']}"
                     if r.get("check") else ""), flush=True)
            labels["made"] = datetime.now(timezone.utc).isoformat(timespec="seconds")
            labels["same"] = {k: same(v["pass"]) for k, v in labels["problems"].items()}
            LABELS.write_text(json.dumps(labels, indent=1, ensure_ascii=False) + "\n")
    bad = [k for k, v in labels["problems"].items() if v["pass"]["error"] or (v.get("check") or {}).get("error")]
    if bad:
        print(f"judge failed on {', '.join(bad)}: re-run to retry them; results/recurrence.md not written")
        return 1
    if not todo and not LABELS.exists():
        return 0
    REPORT.parent.mkdir(exist_ok=True)
    REPORT.write_text(report(real, json.loads(LABELS.read_text()), pool, hand()))
    print(f"wrote {REPORT.relative_to(HERE)} and {LABELS.relative_to(HERE)}")
    return 0


if __name__ == "__main__":
    sys.exit(main())
