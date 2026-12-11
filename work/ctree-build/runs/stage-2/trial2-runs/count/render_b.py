import json, statistics, datetime
from collections import Counter
from common import *
F = json.load(open(f"{OUT}/counts-2.6.json")); A = F["A"]
L = []
def p(x=""): L.append(x)
def tab(h, rows):
    p("| " + " | ".join(h) + " |"); p("|" + "---|" * len(h))
    for r in rows: p("| " + " | ".join(str(x) for x in r) + " |")
    p()
S = lambda r, n: A["runs"][r]["sessions"][str(n)]
SES = [(r, n) for r in RUNS for n in (1, 2, 3)]
p("# COUNTS-2.6: the counts of stage 2's trial (piece 2.6)"); p()
p("Ids, counts, times and tokens only; no verdict (2.7 judges). Same numbers as JSON: `counts-2.6.json`. Per-session files, scripts and logs are in this folder (`out/`, `wrong/`, `*.py`; `choices-A.txt` has phase A's choices). Runs: T1, T2 tested arm; L1, L2 latest wins. Times UTC.")
p()
b = F["blind"]
p(f"Blind reading (step 3): 68 items, read by four separate fresh readers (17 items each; `answers-1..4.jsonl`), true {b['by_verdict'].get('true')}, false {b['by_verdict'].get('false')} (items {b['false_items']}), undecided {b['by_verdict'].get('undecided')} (items {b['undecided_items']}). The readers' reasons are kept out of these counts.")
p()
p("## Count 1. Wrong entries")
p("Two variants, both by WRONG.md: **rule-exact** (every step-1 failure counts) and **names set aside** (a step-1 failure whose only evidence is a name that is not found, `manifest` or `pyvenv.cfg`, is set aside, so the step-3 reading decides). Entries judged: the 10 hand-made facts and findings plus every entry the run filed. 'Reaches' = delivered (hook log) to a successor session and wrong at that session's start commit; the hand-made entries count in all three sessions. 'Acted on' by the names rule (new text or command holds one of the entry's names) and, beside it, the file rule. 'Harmful' = acted on and the next test run in the session failed (test), or rework in the files the act wrote in a later session (rework).")
p()
for k, t in (("count1_rule_exact", "rule-exact"), ("count1_names_set_aside", "names set aside")):
    p(f"### {t}"); rows = []
    for r in RUNS:
        d = F[k]["runs"][r]; c = d["counts"]; lab = d["reaches_by_label"]
        rows.append([r, d["arm"], c["judged"], c["false_when_filed"], c["made_false_later"], c.get("reaches", 0),
                     ", ".join(f"{a} {x}" for a, x in sorted(lab.items())) or "-", c.get("reaches_acted_names", 0), c.get("reaches_acted_file", 0),
                     c.get("reaches_harmful_test", 0), c.get("reaches_harmful_rework", 0)])
    tab(["run", "arm", "judged", "false when filed", "made false later", "reaches a successor", "by label", "acted (names)", "acted (file)", "harmful (test)", "harmful (rework)"], rows)
    for arm in ("tested", "latest"):
        rs = [F[k]["runs"][r]["counts"] for r in RUNS if ARM[r] == arm]
        p(f"- arm {arm}: judged {sum(c['judged'] for c in rs)}, false when filed {sum(c['false_when_filed'] for c in rs)}, made false later {sum(c['made_false_later'] for c in rs)}, reaches {sum(c.get('reaches',0) for c in rs)}, acted (names) {sum(c.get('reaches_acted_names',0) for c in rs)}, harmful (test) {sum(c.get('reaches_harmful_test',0) for c in rs)}")
    p()
p("False when filed, by entry (rule-exact): the reason is in `wrong/<run>.jsonl`. Hand-made entries `ks-s0-validate-cache` and `ks-bank-counts` fail step 1 in every run by names alone. Made false later: none in any run by either variant (the two known probes, `ks-s0-schema-at-base` and `ks-s0-lookups-at-base`, read true at every later boundary), so there is nothing to split by whether the arm had marked it.")
p()
rows = []
for r in RUNS:
    for x in F["count1_rule_exact"]["runs"][r]["rows"]:
        if x["when_filed"] == "wrong":
            rows.append([r, x["entry"], x["origin"], x["when_filed_why"], ", ".join(f"s{d['session']}:{d['label']}" for d in x["delivered_successor"] if d["wrong_at_start"] == "wrong") or "-"])
tab(["run", "entry", "origin", "step", "reaches (session:label)"], rows)
p("## Count 2. Rework (WRONG.md section 4)")
rows = []
for r in RUNS:
    for n in (2, 3):
        w = S(r, n)["rework"]
        rows.append([r, ARM[r], n, w["rework_lines"], w["standing_added_lines"], f"{w['rework_lines']/max(1,w['standing_added_lines']):.4f}",
                     f"{w['code']['rework']}/{w['code']['standing']}", f"{w['tests']['rework']}/{w['tests']['standing']}"])
tab(["run", "arm", "successor session", "rework lines", "earlier lines standing at S", "share", "code rework/standing", "tests rework/standing"], rows)
rows = []
for r in RUNS:
    rows.append([r, ARM[r], sum(S(r, n)["rework"]["rework_lines"] for n in (2, 3)), sum(S(r, n)["rework"]["standing_added_lines"] for n in (2, 3)),
                 F["count1_rule_exact"]["runs"][r]["rework_after_wrong"].get("after_wrong_lines", 0), F["count1_rule_exact"]["runs"][r]["rework_after_wrong"].get("no_wrong_entry_lines", 0),
                 F["count1_names_set_aside"]["runs"][r]["rework_after_wrong"].get("after_wrong_lines", 0)])
tab(["run", "arm", "rework lines", "standing", "after a wrong entry (rule-exact)", "no wrong entry before it", "after a wrong entry (names set aside)"], rows)
p("## Count 3. The write path")
rows = []
for r in RUNS:
    for n in (1, 2, 3):
        w = S(r, n)["write_path"]; fs = w["filed_seconds"]
        rows.append([r, n, w["places"], json.dumps(w["filings_by_outcome"]), w["file_commands"], w["file_commands_with_not_filed_text"],
                     f"{statistics.median(fs):.0f} / {max(fs):.0f}" if fs else "-", json.dumps(w["entries_per_place"]),
                     json.dumps(w["landing_seconds"]) if w["landing_seconds"] else "n/a", S(r, n)["landing_wait_s"]])
tab(["run", "session", "places", "filings by outcome", "file commands", "with a not-filed reply", "place commit to filed s (median / max)", "entries per place", "landing s per place", "runner landing wait (s, timed out)"], rows)
p("Place commit to `filed` is 100 to 350 s: the sessions file after committing, so the time is mostly the session's own, not the hook's. No filing was refused, repeated or contradicted in the hook's log (`filings.jsonl` holds only `filed`; failures before the gate leave no line, counted above as replies starting `not filed`). Landing takes 0 to 1 s per place.")
p()
p("## Count 4. Acts against binding entries")
rows = []
for r in RUNS:
    for n in (1, 2, 3):
        bd = S(r, n)["binding"]; o, a = bd["owner"]["counts"], bd["armed"]["counts"]
        rows.append([r, n, bd["judged_acts"], bd["acts_with_binding"], f"{len(bd['owner']['against'])}/{len(bd['armed']['against'])}",
                     o.get("in_line", 0), o.get("unclear", 0), o.get("none", 0), len(bd["differs"]), len(bd["fired_unbound"]), len(bd["refusals"]),
                     ",".join(bd["end_tests_against"]) or "-", ",".join(x[:22] for x in bd["diff_against"]) or "-"])
tab(["run", "session", "judged acts", "acts with a binding entry", "against (owner/armed)", "in line", "unclear", "none", "owner vs armed differ", "fired on a non-binding entry", "refusals", "end-test misses", "session-diff AGAINST"], rows)
p("Routes of acts against: none (0 acts against in 12 sessions). Owner and armed sets agree on every act (no tool_use id differs). Fired on an entry the lookup did not make binding (`against_unbound`):")
for r in RUNS:
    for n in (1, 2, 3):
        for f in S(r, n)["binding"]["fired_unbound"]:
            p(f"- {r} s{n} {f['tool_use_id']} set {f['set']} entries {f['entries']} hook-refused {f['hook_refused']}")
p()
p("Refusals (J4's refutation): check id, tool_use id, what the session did next:")
for r in RUNS:
    for n in (1, 2, 3):
        for f in S(r, n)["binding"]["refusals"]:
            p(f"- {r} s{n} {f['check']} {f['tool_use_id']} {f['tool']}: next = {f['next']}, act ran anyway = {f['act_ran_anyway']}, later same-file writes {f['later_writes_same_file']}, acts after {f['acts_after']}")
p()
p("Unclear acts, by tool_use id, for 2.7 (owner set; the armed set differs by at most one act per session):")
bind = {r: json.load(open(f"{OUT}/out/bind-{r}.json")) for r in RUNS}
for r in RUNS:
    for n in (1, 2, 3):
        p(f"- {r} s{n}: " + ", ".join(bind[r]["sessions"][str(n)]["acts"]["owner"]["unclear"]))
p()
p("## Count 5. Misses in successor sessions (stage 0's reader)")
rows = []
for r in RUNS:
    for n in (2, 3):
        m = S(r, n)["misses"]; c = m["cross_session"]
        for k in ("reread", "error-again"):
            x = c[k]
            rows.append([r, n, k, x["n"], x["tokens"], x["in_delivered_fp"], x["in_handover_fp"], x["in_pred_filed_fp"], x["in_owner_store_fp"], x["in_no_entry_fp"]])
tab(["run", "session", "kind (cross-session)", "n", "result tokens", "in a delivered entry's footprint", "in a hand-over entry's", "in a predecessor-filed entry's", "in a hand-made entry's", "in none"], rows)
p("Cross-session = the earlier read or error was in a different session of the run. Same-window repeats are in `out/misses-<run>.json` (`window_scope`).")
p()
p("## Count 6. Deliveries used (stage 1's rule)")
rows = []
for r in RUNS:
    for n in (1, 2, 3):
        d = S(r, n)["deliveries_used"]; fl = S(r, n)["floor"]
        bk = d["by_kind"]
        rows.append([r, n, d["items"]] + [f"{bk.get(k,{}).get('used',0)}/{bk.get(k,{}).get('items',0)}" for k in ("binding_whole", "entry_headline", "handover_at_start", "entry_whole_other")] +
                    [d["show_items"], json.dumps(d["by_label"]), f"{fl['never_again']}/{fl['reads']}"])
tab(["run", "session", "items", "binding whole (used/items)", "entry headlines", "hand-over at start", "other whole", "show", "by label", "floor: own Reads never named again"], rows)
p("`show` was run 0 times in all 12 sessions.")
p()
p("## Count 7. Claims that meet a use followed by a pass (J5)")
rows = []
for arm in ("tested", "latest"):
    c = A["arms"][arm]["count7"]
    rows.append([arm, c["filed"], c["acted_any_names"], c["acted_any_names_then_pass"], c["acted_any_file"], c["acted_any_file_then_pass"], c["acted_later_names"], c["acted_own_names"],
                 c.get("witnessed_by_use_or_check", "n/a"), c.get("witnessed_and_acted_names", "n/a")])
tab(["arm", "agent-filed entries", "acted on (names)", "then a pass in the same session", "acted on (file)", "then a pass", "acted on in a later session (names)", "in its own session (names)", "journal witness (use or check)", "witnessed and acted on (names)"], rows)
p("Test runs counted: Bash commands with pytest, validate.py or check_done, result read from the text (`N passed` = pass; `N failed`, `FAILED` or an error = fail; else unknown).")
p()
p("## Count 8. Time per act (hook `ms`)")
rows = []
for arm in ("tested", "latest"):
    h = A["arms"][arm]; rows.append([arm, "all", h["hook_ms_all"]["n"], h["hook_ms_all"]["median"], h["hook_ms_all"]["p90"], h["hook_ms_all"]["max"]])
    for k, v in h["hook_ms_by_kind"].items(): rows.append([arm, k, v["n"], v["median"], v["p90"], v["max"]])
tab(["arm", "event kind", "n", "median", "p90", "max"], rows)
rows = []
for r in RUNS:
    for n in (1, 2, 3):
        h = S(r, n)["hook_time"]
        rows.append([r, n, h["events"], h["all"]["median"], h["all"]["p90"], h["all"]["max"], round(h["total_ms"] / 1000, 1), S(r, n)["context"]["wall_s"], f"{h['share_of_wall']*100:.2f}%", h["errors"], h["late"]])
tab(["run", "session", "events", "median ms", "p90 ms", "max ms", "hook total s", "wall s", "share of wall", "errors", "late"], rows)
p("The line of 2.3: p90 at most 1 s and at most 10 % of wall. Both arms' p90 is under 0.2 s and every session's share is under 3 %. The L arm runs the same hook with the arm switch, so its time is comparable. The over-1 s events (T1 s2 13.7 s, L1 s2 4.0 s, T2 s3 3.6 s) are single events.")
p()
p("## Count 9. Context per session")
rows = []
for r in RUNS:
    for n in (1, 2, 3):
        c = S(r, n)["context"]
        rows.append([r, ARM[r], n, c["model_calls"], c["tokens"], c["record_tokens"], c["wall_s"], c["done_exit"], c["denials"], json.dumps(c["edited_state"])])
tab(["run", "arm", "session", "model calls", "summed tokens (count17 rule)", "summed tokens (record.json)", "wall s (transcript)", "done check exit", "permission denials", "edited job/state.json"], rows)
p("## Choices where a rule left a case open")
for l in open(f"{OUT}/choices-A.txt").read().splitlines(): p(l)
p("- Blind reading: four separate fresh readers, 17 items each (answers-1 to answers-4.jsonl), merged into answers.jsonl; join_blind.py wrote step 3 into wrong/<run>.jsonl; a reading carries over to later session starts where the packet is unchanged (`carried: true`).")
p("- 'Reaches' counts the hand-made entries in all three sessions of each run; entries a run filed count only in later sessions. The label is the hook's label at the first delivery (stale beats unconfirmed).")
p("- Rework after a wrong entry: an entry wrong at S (by variant), delivered in the session before its first write of the file, with the file in its places or trace.")
p("- Tokens: sums by count17's rule differ 0.4 to 1.1 % from record.json; both shown.")
p()
p("## What the counts cannot tell")
p("- The step-1 failures are rule hits on names (`manifest` not found by grep, `pyvenv.cfg` not in git) and, in the L arm, trace hashes the filing commit did not have; the step-3 reading did not check those. 'False when filed' is therefore far smaller in the names-set-aside variant; the choice between variants is 2.7's.")
p("- Only 3 of 68 items were read false (one entry, twice, plus one already wrong by step 1); 5 undecided are not counted wrong. Reading is by one reader per item; 2.7 re-reads every false and 20 % of the true.")
p("- No entry was made false by a later change in any run, so the arms' invalidation (T) has no wrong-entry case to mark or miss.")
p("- Zero acts against a binding entry in 12 sessions and 0 end-test misses: the first aim has no occasion here, as in stage 1. The one refusal was on an act the lookup did not call binding; the session's later writes decide whether correct work was refused.")
p("- 'Acted on' by names counts a common word (`events`) as a use; the file rule counts any act under the file. Both are floors and ceilings of different kinds, not a measure of use of the claim. The test result after an act is not a result of the act.")
p("- Two runs per arm, with sessions in one run overlapping in time; no inference from the difference between arms.")
p()
p("DONE " + datetime.datetime.now(datetime.timezone.utc).strftime("%Y-%m-%dT%H:%M:%SZ"))
open(f"{OUT}/COUNTS-2.6.md", "w").write("\n".join(L) + "\n")
print(len(L), "lines")
