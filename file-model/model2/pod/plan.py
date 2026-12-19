"""The pod plan: which job runs on which card, in which lane, until which hard end, after which other jobs.

A plan is data (`plan-card-run.json`, CP M3's table); the commands that run each job are a second file written by the
units that own the jobs (`commands.json`: job name -> {"argv": [...], "bench": [...], "when": [...]}). `load` checks the
plan's structure; `load_commands` refuses a job without a command (no silent fallback).

Lanes. A card has one main lane and any number of small lanes (CP M2: small jobs beside the main job, under MPS); the
"cpu" card has the processor jobs (CP M4). The jobs of a lane run one after another. A job starts when the job before
it in its lane has ended and every job it names in "after" has ended (on any card), never before `jobs_from_min`
(0:20, after the speed check), and is stopped at its hard end `end_min` (minutes from the pod's start). A card whose
main lane is empty before the pod's end takes queue items (CP M8). How this reading of CP M3 was made: NOTES.md.
"""
import json

from . import constants as K

LANE_KINDS = ("main", "small", "cpu")


class PlanError(ValueError):
    pass


def _req(d, key, where):
    if key not in d:
        raise PlanError(f"{where}: missing field {key!r}")
    return d[key]


def load(path_or_dict, full=True):
    """Reads and checks a plan. Returns the plan dict with an added index `jobs` (name -> job, with card and lane).
    full=False (toy plans in tests only) skips the check that the drop order's and the never-dropped names exist."""
    p = path_or_dict
    if not isinstance(p, dict):
        with open(p, encoding="utf-8") as f:
            p = json.load(f)
    pod_end = _req(p, "pod_end_min", "plan")
    jobs_from = _req(p, "jobs_from_min", "plan")
    cards = _req(p, "cards", "plan")
    lanes = _req(p, "lanes", "plan")
    queue = _req(p, "queue", "plan")
    jobs = {}
    for li, lane in enumerate(lanes):
        card = _req(lane, "card", f"lane {li}")
        kind = _req(lane, "kind", f"lane {li}")
        if card not in cards:
            raise PlanError(f"lane {li}: unknown card {card!r}")
        if kind not in LANE_KINDS:
            raise PlanError(f"lane {li}: unknown kind {kind!r}")
        if (kind == "cpu") != (card == "cpu"):
            raise PlanError(f"lane {li}: the cpu lane lives on card 'cpu' and only there")
        for j in _req(lane, "jobs", f"lane {li}"):
            name = _req(j, "name", f"lane {li}")
            if name in jobs:
                raise PlanError(f"job {name!r} appears twice")
            end = _req(j, "end_min", name)
            start = _req(j, "start_min", name)
            if not (0 <= start < end <= pod_end):
                raise PlanError(f"job {name!r}: slot {start}-{end} not inside 0-{pod_end}")
            if not isinstance(j.get("count", False), bool) or (j.get("count") and kind != "main"):
                raise PlanError(f"job {name!r}: 'count' is true or false, and only a main lane's job is counted")
            jobs[name] = dict(j, card=card, lane=li, lane_kind=kind, after=list(j.get("after", [])),
                              groups=list(j.get("groups", [])))
    for q in queue:
        name = _req(q, "name", "queue item")
        if name in jobs:
            raise PlanError(f"queue item {name!r} is also a lane job")
        jobs[name] = dict(q, card=None, lane=None, lane_kind="queue", start_min=jobs_from,
                          end_min=q.get("end_min", pod_end), after=list(q.get("after", [])), groups=[])
    for name, j in jobs.items():
        for a in j["after"]:
            if a not in jobs:
                raise PlanError(f"job {name!r}: 'after' names unknown job {a!r}")
    _check_acyclic(lanes, jobs)
    for name in (K.DROP_ORDER if full else ()):
        if name not in jobs:
            raise PlanError(f"drop order names {name!r}, which is not in the plan")
    for name in (K.NEVER_DROPPED_NAMED if full else ()):
        if name not in jobs:
            raise PlanError(f"never-dropped job {name!r} is not in the plan")
    out = dict(p)
    out["jobs"] = jobs
    return out


def _check_acyclic(lanes, jobs):
    """A job waits for its lane predecessor and for its 'after' jobs; a cycle would wait for ever."""
    preds = {n: set(j["after"]) for n, j in jobs.items()}
    for lane in lanes:
        names = [j["name"] for j in lane["jobs"]]
        for a, b in zip(names, names[1:]):
            preds[b].add(a)
    seen, done = set(), set()

    def visit(n, path):
        if n in done:
            return
        if n in seen:
            raise PlanError(f"jobs wait on each other in a cycle: {' -> '.join(path + [n])}")
        seen.add(n)
        for m in preds[n]:
            visit(m, path + [n])
        done.add(n)

    for n in preds:
        visit(n, [])


def lane_jobs(plan, card):
    """[(lane kind, [job names in order])] for one card."""
    out = []
    for lane in plan["lanes"]:
        if lane["card"] == card:
            out.append((lane["kind"], [j["name"] for j in lane["jobs"]]))
    return out


def counted_jobs(plan, card=None):
    """The main jobs whose examples are counted by CP 322-323's rule (plan field "count"), in lane order; one card's or all."""
    return [j["name"] for lane in plan["lanes"] if lane["kind"] == "main" and card in (None, lane["card"])
            for j in lane["jobs"] if j.get("count")]


def lane_predecessor(plan, name):
    for lane in plan["lanes"]:
        names = [j["name"] for j in lane["jobs"]]
        if name in names:
            i = names.index(name)
            return names[i - 1] if i else None
    return None


def load_commands(plan, path_or_dict, names=None):
    """job name -> command entry; raises for a job of the plan (or of `names`) that has no argv."""
    c = path_or_dict
    if not isinstance(c, dict):
        with open(c, encoding="utf-8") as f:
            c = json.load(f)
    for name in (names if names is not None else plan["jobs"]):
        e = c.get(name)
        if not e or not e.get("argv"):
            raise PlanError(f"no command for job {name!r}")
        if not all(isinstance(x, str) for x in e["argv"]):
            raise PlanError(f"job {name!r}: argv must be a list of strings")
    return c
