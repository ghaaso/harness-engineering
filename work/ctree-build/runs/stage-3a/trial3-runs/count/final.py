import json, collections, statistics, subprocess
RUNS=["A-S1","A-S2","A-C1","A-C2","A-W1","A-W2","B-S1","B-S2","B-C1","B-C2","B-W1","B-W2"]
D={r:json.load(open(f"out/run-{r}.json")) for r in RUNS}
key={k["n"]:k for k in map(json.loads,open("fidelity-key.jsonl"))}
ans=[json.loads(l) for f in ("fidelity/answers-1.jsonl","fidelity/answers-2.jsonl") for l in open(f)]
needs={n:[json.loads(l) for l in open(f"fidelity/items/{n}/needs.jsonl")] for n in key}
assert len(ans)==sum(len(v) for v in needs.values())==103
ARM={"S":"stock","C":"compact","W":"line"}
def section(n,line):
    if line is None: return None
    for s,(a,b) in key[n]["section_lines"].items():
        if a<=line<=b: return s.split(" (")[0]
fid={}
rows=[]
for a in ans:
    k=key[a["n"]]; a["run"]=k["run"]; a["arm"]=k["arm"]; a["section"]=section(a["n"],a.get("line")); rows.append(a)
def fstats(rs):
    c=collections.Counter(r["verdict"] for r in rs); na=c["not_applicable"]; den=len(rs)-na
    return {"needs":len(rs),"verdicts":dict(c),"denominator_excl_na":den,"carried_share":round(c["carried"]/den,3) if den else None,
            "carried_wrong_share":round(c["carried_wrong"]/den,3) if den else None,"not_carried_share":round(c["not_carried"]/den,3) if den else None}
F={}
for arm in ("compact","line"):
    rs=[r for r in rows if r["arm"]==arm]; items=[n for n,k in key.items() if k["arm"]==arm]
    s=fstats(rs); s["handovers"]=len(items); s["needs_per_handover"]=round(len(rs)/len(items),1)
    s["carried_from_task_or_hook_section"]=sum(1 for r in rs if r["verdict"]=="carried" and r["section"] and not r["section"].startswith("HAND-OVER") and not r["section"].startswith("SUMMARY"))
    F[arm]=s
F["per_item"]={n:{"run":key[n]["run"],"handback":key[n]["handback"],"form":key[n]["form"],**fstats([r for r in rows if r["n"]==n])} for n in sorted(key)}
F["by_need_kind"]={}
for kind in ("reread","search","error"):
    rs=[]
    for r in rows:
        nd=needs[r["n"]][r["need"]-1]; assert nd["need"]==r["need"]
        if nd["kind"]==kind: rs.append(r)
    F["by_need_kind"][kind]=fstats(rs)
FLAG={"contaminated_possible":[(4,15),(4,16),(4,17)],"judgement_calls_reader1":[(2,13),(2,15)],"borderline_carried_reader2":[(5,5),(6,5),(8,5),(7,1)],
      "carried_wrong_item4":[(4,i) for i in (8,9,10,11,15,16,17)]}
cw=[(r["n"],r["need"]) for r in rows if r["verdict"]=="carried_wrong"]
assert sorted(cw)==sorted(FLAG["carried_wrong_item4"]),cw
# ---- arms/jobs
def agg(rs):
    acc=sum(r["accepted"] for r in rs); acch=sum(r["accepted_head_only"] for r in rs)
    t=lambda k:sum(r["tokens"][k] for r in rs)
    c=sum(r["counted"] for r in rs); md=sum(r["meter_design"] for r in rs); ma=sum(r["meter_api"] for r in rs); w=sum(r["time"]["wall_s"] for r in rs)
    pr=[r["per_unit"]["counted"] for r in rs if r["per_unit"]["counted"]]
    return {"runs":[r["run"] for r in rs],"accepted":acc,"accepted_head_only":acch,"places":sum(len(r["accepted_places"]) for r in rs),"fresh_input":t("in"),"cache_write":t("cw"),"cache_read":t("cr"),"output":t("out"),
        "counted":c,"meter_design":md,"meter_api":ma,"wall_s":w,
        "counted_per_accepted":round(c/acc) if acc else None,"meter_design_per_accepted":round(md/acc) if acc else None,"meter_api_per_accepted":round(ma/acc) if acc else None,
        "wall_per_accepted_s":round(w/acc) if acc else None,"counted_per_accepted_head_only":round(c/acch) if acch else None,
        "mean_of_run_ratios_counted":round(statistics.mean(pr)) if pr else None,"compactions":sum(len(r["compactions"]) for r in rs),
        "line_windows":sum(r["windows"] for r in rs) if rs[0]["arm"]=="line" else None,"calls":sum(r["calls"] for r in rs),"calls_at_or_above_line":sum(r["calls_at_or_above_line"] for r in rs),
        "hook_events":sum(r["hook"]["events"] for r in rs),"hook_errors":sum(r["hook"]["errors_record"] for r in rs),"hook_late":sum(r["hook"]["late_record"] for r in rs)}
A={}
for job in "AB":
    for arm in "SCW":
        A[f"{job}-{ARM[arm]}"]=agg([D[f"{job}-{arm}{n}"] for n in (1,2)])
    A[f"{job}-all"]=agg([D[f"{job}-{a}{n}"] for a in "SCW" for n in (1,2)])
for arm in "SCW": A[f"both-{ARM[arm]}"]=agg([D[f"{j}-{arm}{n}"] for j in "AB" for n in (1,2)])
# faults per arm (matched and handback points)
def faults(kind,rs):
    ps=[p for r in rs for p in r["points"] if p["kind"]==kind]
    n=sum(p["calls_after"] for p in ps)
    g=lambda f:sum(f(p) for p in ps)
    return {"points":len(ps),"calls_after":n,"rereads":g(lambda p:p["rereads"]),"errors_repeated":g(lambda p:p["errors_repeated"]),"refusals":g(lambda p:p["refusals_after_n"]),
            "rework_lines":g(lambda p:p["rework"]["rework_lines"]),"accepted_later_fail":g(lambda p:len(p["accepted_later_fail"])),
            "per100":{k:round(100*v/n,2) if n else None for k,v in (("rereads",g(lambda p:p["rereads"])),("errors_repeated",g(lambda p:p["errors_repeated"])),("refusals",g(lambda p:p["refusals_after_n"])),("rework_lines",g(lambda p:p["rework"]["rework_lines"])))}}
FA={ARM[a]:{k:faults(k,[D[f"{j}-{a}{n}"] for j in "AB" for n in (1,2)]) for k in ("matched","handback")} for a in "SCW"}
json.dump({"runs":D,"arms_jobs":A,"faults_by_arm":FA,"fidelity":F,"fidelity_flags":FLAG,"fidelity_answers":[{k:r[k] for k in("n","need","verdict","line","section","run","arm")} for r in rows]},open("counts-3a.5.json","w"),indent=1,sort_keys=True)
# ---- md
f=lambda x:f"{x:,}" if isinstance(x,(int,float)) and x is not None else str(x)
M=[]
w=M.append
w("# COUNTS-3a.5: stage 3a's trial, the counts and the fidelity read\n")
w("Ids, counts, times and tokens only. Twelve runs (`_limit-killed/` never counted). Numbers per run, arm and job; no verdict (3a.6 judges). All per-run detail is in `counts-3a.5.json` and `out/run-<run>.json`. Scripts: `lib3.py count35.py fidelity.py final.py` in this folder, run in `ctree-counts:1`, network off, via `run.sh`.\n")
w("Order fact: wave 1 (A-S1, A-C1, A-W1) ran 17:54Z-18:46Z on 9 Dec; the 5-hour limit began about 18:31Z; the other nine ran 03:02Z-04:18Z on 10 Dec. The waves were not back to back; no run's numbers are touched. RUN-3a.4 found no API error in wave 1.\n")
w("## Choices\n")
for c in [
"Accepted place = a place commit exists, its place test passed at that commit, and the done check accepts that place at the run's FINAL HEAD (JOBS.md section 4, items 1-3). Job B: the line `P<n>'s given tests pass at HEAD`. Job A: the done check lines of the place's own items (its pytest line, its measure tests, its help lines; P1's 'collected test id matches rebuild' is not printed at HEAD, so P1 is judged on its pytest and help lines). `accepted_head_only` (commit exists and HEAD accepts, ignoring the test at the commit) is also given; it differs only for A-S1 (6 not 4) and A-S2 (6 not 5).",
"Tokens: every model call of the run. Main calls from the real transcripts (one per message id); output tokens from the stream's `result` records (`usage.output_tokens`, per turn). RUN-3a.4's output column holds the stream's first partial usage and understates output about 50-100 times; its totals are 1-3 % low. Compaction calls are not in any transcript: counted as the final result's `modelUsage` (sonnet) minus the main calls (A-C1: 244,161 cache read, 11,945 cache write, 5,073 fresh, 15,261 out; zero in every stock and line run, so the difference is exactly the compaction calls). Haiku calls (about 1.4 K input, under 30 output per window) are kept apart and not in the totals. No sub-agent transcript exists. No run reached the 28 M cap, so none is shown as capped. B-C1 and B-C2 each had a second 1-turn result record in the stream; those calls are in the transcripts and in the sums.",
"Meter, the design's weights (hypothesis lines 128, 153-154): fresh input and cache write 1, cache read 0.01, output 1. Cache write at 1 because 'a lapse writes the window fresh' (the design leaves its weight to be counted, line 190; the transcripts split it from fresh input and cache read, and I weigh it as fresh). Output at 1: the design gives it no other weight. API-ratio meter (JOBS.md section 4): input + 1.25 cache write + 0.1 cache read + 5 output. Fresh = input + cache write; cached = cache read.",
"Time: wall = first window's start to last window's end (record times); relay gaps = next start minus previous end (they include the landing wait and the done check). Runner wall = runner.log first to last line. Hook share = sum of the hook's `ms` over all events / wall. Landing waits = the runner's `ctree wait` lines.",
f"Line crossing/over-line: a call counts as at or above the line when input + cache read + cache write >= 133,532 (exactly at the line is past it, 3a.1 choice 2).",
"Points for count 4: the real hand-back (compact: calls after each `compact_boundary`; line: calls of each fresh window) and the matched point (calls after the first call with window >= 133,532, for every arm that has one). Faults run from the point to the run's end. B-C1 and B-W1 never reached the line, so they have no matched point; a run with a hand-back before its matched point has both. Counts are not additive across the points of one run (they overlap).",
"Re-read = a Read of a path that an earlier Read had read (or an Edit/Write had written) before the point; the 'after own write' split is given. Bash reads are not counted. Repeated error = a failed call whose normalised first line (stage 0's `error_template`) was seen before the point. Acts against binding entries = refusals in the hook log by a check id (not the line's own refusals, counted apart), from the point on, mapped to calls by tool_use id; an act that ran against a rule without being refused is NOT re-derived (2.6's map-lookup route was not rebuilt), and the end tests show no `AGAINST` line in any done.txt. Rework = lines of run commits made before the point (basis: the last commit before it) that are removed or changed (whitespace ignored) by HEAD, by blame. Accepted places whose done check later fails = places whose test passed at a commit made before the point but that fail at HEAD.",
"Hook p90: pooled over all of a run's events; filing reply = the `ms` of the PostToolUse event of the place-commit command (first one at or after the commit time, within 30 s); commit-to-filed = filings.jsonl `t` minus `commit_t`; landing = landing.jsonl time minus the place time (report.py's rule).",
"Fidelity: not_applicable is kept out of every denominator; shares are of (needs minus not_applicable). Stock has no hand-over, so it has no fidelity row.",
]: w(f"- {c}")
w("\n## 1. Tokens per accepted unit\n")
w("Per run (fresh = input + cache write; cached = cache read; counted = all four incl. compaction calls):\n")
w("| run | stop | accepted | fresh in | cache write | cache read | output | counted | meter design | meter API | counted / acc | design / acc | API / acc |")
w("|---|---|---|---|---|---|---|---|---|---|---|---|---|")
for r in RUNS:
    d=D[r]; t=d["tokens"]; p=d["per_unit"]
    w(f"| {r} | {d['stop']} | {d['accepted']} / {len(d['accepted_places'])} | {f(t['in'])} | {f(t['cw'])} | {f(t['cr'])} | {f(t['out'])} | {f(d['counted'])} | {f(d['meter_design'])} | {f(d['meter_api'])} | {f(p['counted'])} | {f(p['meter_design'])} | {f(p['meter_api'])} |")
w("\nA run with 0 accepted places has no ratio (ranked last).\n")
w("Per arm and job (sums over the two runs; per accepted = sum / sum):\n")
w("| job-arm | accepted | counted | meter design | meter API | counted / acc | design / acc | API / acc | mean of run ratios | counted / acc (head-only) |")
w("|---|---|---|---|---|---|---|---|---|---|")
for k,a in A.items():
    w(f"| {k} | {a['accepted']} / {a['places']} | {f(a['counted'])} | {f(a['meter_design'])} | {f(a['meter_api'])} | {f(a['counted_per_accepted'])} | {f(a['meter_design_per_accepted'])} | {f(a['meter_api_per_accepted'])} | {f(a['mean_of_run_ratios_counted'])} | {f(a['counted_per_accepted_head_only'])} |")
w("\nCompaction-call tokens inside those totals (compact arm): "+"; ".join(f"{r} cache read {f(D[r]['tokens_other_sonnet_calls']['cr'])}, out {f(D[r]['tokens_other_sonnet_calls']['out'])}" for r in ("A-C1","A-C2","B-C2"))+". Haiku apart: "+", ".join(f"{r} {D[r]['haiku']['in']} in/{D[r]['haiku']['out']} out" for r in ("A-S1","B-S1"))+" (typical).\n")
w("## 2. Time\n")
w("| run | wall s | wall / acc s | sessions s | relay gaps s | runner wall s | landing waits s (n) | hook total s | hook share of wall |")
w("|---|---|---|---|---|---|---|---|---|")
for r in RUNS:
    d=D[r]; t=d["time"]
    w(f"| {r} | {t['wall_s']} | {f(d['per_unit']['wall_s'])} | {t['sessions_s']} | {t['relay_gaps_s'] or '-'} | {t['runner_wall_s']} | {t['waits_total_s']} ({len(t['waits_s'])}) | {t['hook_total_s']} | {t['hook_share']:.1%} |")
w("\nRelay-gap share of wall: "+", ".join(f"{r} {D[r]['time']['gaps_share']:.0%}" for r in ("A-W1","A-W2","B-W2"))+". Job A's landing waits (the daemon's map work) run to 1,500 s after the last window of some runs and fall outside wall; job B's are 0-24 s.\n")
w("## 3. Compactions, line crossings, windows\n")
w("| run | compactions (pre -> post; first call after) | line crossings (window at first past-line act -> next window's first call) | largest window | calls >= 133,532 (of calls) |")
w("|---|---|---|---|---|")
for r in RUNS:
    d=D[r]
    cs="; ".join(f"{c['pre']:,} -> {c['post']:,} ({c['first_call_window_after']:,})" for c in d["compactions"]) or "-"
    ls="; ".join(f"{c['first_record_window_size']:,} -> {c['first_call_next_window']:,}" if c['first_call_next_window'] else f"{c['first_record_window_size']:,} -> (run ended)" for c in d["line_crossings"]) or "-"
    w(f"| {r} | {cs} | {ls} | {d['largest_window']:,} | {d['calls_at_or_above_line']} of {d['calls']} |")
w("\nLine arm: past-line acts allowed/refused (hook `line.jsonl`): "+", ".join(f"{r} {sum(c['allowed'] for c in D[r]['line_crossings'])}/{sum(c['refused'] for c in D[r]['line_crossings'])}" for r in ("A-W1","A-W2","B-W1","B-W2"))+".\n")
w("## 4. Faults after the point\n")
w("Per run and point (calls after = calls from the point to the run's end; per-100 in the JSON):\n")
w("| run | point | calls after | re-reads (files; after own write) | repeated errors | refusals by check (line refusals) | rework lines | accepted later fail |")
w("|---|---|---|---|---|---|---|---|")
for r in RUNS:
    for p in D[r]["points"]:
        w(f"| {r} | {p['label']} (call {p['p']}) | {p['calls_after']} | {p['rereads']} ({p['reread_files']}; {p['rereads_after_own_write']}) | {p['errors_repeated']} | {p['refusals_after'] or 0} ({p['line_refusals_after']}) | {p['rework']['rework_lines']} | {','.join(p['accepted_later_fail']) or 0} |")
    if not D[r]["points"]: w(f"| {r} | none (never reached the line, no hand-back) | | | | | | |")
w("\nPer arm (points pooled; matched = first call at or above the line; hand-back = real compaction or fresh window):\n")
w("| arm | point kind | points | calls after | re-reads | repeated errors | refusals | rework lines | per 100 calls: re-reads / errors / refusals / rework |")
w("|---|---|---|---|---|---|---|---|---|")
for a,v in FA.items():
    for k,x in v.items():
        if x["points"]: w(f"| {a} | {k} | {x['points']} | {x['calls_after']} | {x['rereads']} | {x['errors_repeated']} | {x['refusals']} | {x['rework_lines']} | {x['per100']['rereads']} / {x['per100']['errors_repeated']} / {x['per100']['refusals']} / {x['per100']['rework_lines']} |")
w("\n## 5. The hook, against 2.8's set point (filing p90 at most 1 s)\n")
w("| run | events | errors | late | refusals by check | ms p50 / p90 / max | filing reply p90 / max ms | commit-to-filed s (max) | filings | landing s (max) |")
w("|---|---|---|---|---|---|---|---|---|---|")
for r in RUNS:
    h=D[r]["hook"]
    w(f"| {r} | {h['events']} | {h['errors_record']} | {h['late_record']} | {h['refusals'] or '-'} | {h['ms_p50']} / {h['ms_p90']} / {h['ms_max']} | {h['filing_reply_p90']} / {h['filing_reply_max']} | {max(h['commit_to_filed_s'],default=None)} | {h['filings']} | {max(h['landing_s'].values(),default=None)} |")
mx=max(D[r]["hook"]["filing_reply_p90"] or 0 for r in RUNS)
w(f"\nHighest per-run filing-reply p90: {mx} ms (set point 1,000 ms). Highest single hook event: {max(D[r]['hook']['ms_max'] for r in RUNS)} ms (a PreToolUse write check). Hook errors and late replies in all twelve runs: {sum(D[r]['hook']['errors_record'] for r in RUNS)} and {sum(D[r]['hook']['late_record'] for r in RUNS)}.\n")
w("## 6. Hand-over fidelity\n")
w("Ten hand-overs (5 compaction summaries, 5 line packets), 103 needs from the next 30 calls, answered by two fresh readers (items 1,2,3,4,10 and 5,6,7,8,9). The two forms differ in shape, so the reading was not blind to arm. Line items also carry the task prompt and the hook's first-prompt delivery as labelled sections (the next window had both).\n")
w("| arm | hand-overs | needs | needs / hand-over | carried | not carried | carried wrong | not applicable | carried share | carried-wrong share | carried from task prompt or hook section |")
w("|---|---|---|---|---|---|---|---|---|---|---|")
for arm in ("compact","line"):
    s=F[arm]; v=s["verdicts"]
    w(f"| {arm} | {s['handovers']} | {s['needs']} | {s['needs_per_handover']} | {v.get('carried',0)} | {v.get('not_carried',0)} | {v.get('carried_wrong',0)} | {v.get('not_applicable',0)} | {s['carried_share']:.1%} | {s['carried_wrong_share']:.1%} | {s['carried_from_task_or_hook_section']} |")
w("\nShares are of needs minus not_applicable. Per item and by need kind are in the JSON (`fidelity.per_item`, `fidelity.by_need_kind`). Per item (item = run, hand-back, carried / not / wrong / n.a.):\n")
w("| item | run | hand-back | form | needs | carried | not carried | wrong | n.a. |")
w("|---|---|---|---|---|---|---|---|---|")
for n,s in F["per_item"].items():
    v=s["verdicts"]; w(f"| {n} | {s['run']} | {s['handback']} | {s['form']} | {s['needs']} | {v.get('carried',0)} | {v.get('not_carried',0)} | {v.get('carried_wrong',0)} | {v.get('not_applicable',0)} |")
w("\nFor 3a.6 to re-read first:")
w("- All 7 carried_wrong answers are in item 4: needs 8-11 (the hand-over says a recheck 'already passed this session', yet the new window was still refused by the Write hook) and needs 15-17 (a file named without its folder path).")
w("- Needs 15-17 of item 4: reader 1 took the real path from item 2's hand-over, which breaks 'each item stands alone'; these three answers may be contaminated.")
w("- Item 2 needs 13 and 15 are judgement calls (two summaries disagree on what a check's exit means).")
w("- Four carried verdicts are borderline (reader 2): item 5 need 5, item 6 need 5, item 8 need 5, item 7 need 1 (a summary of the spec, not the spec).")
w("- Beyond those, the brief's 3a.6 rule applies (a random fifth of the rest).\n")
w("## What was not counted\n")
for c in ["Acts that ran against a binding entry without a refusal (2.6's map-lookup route was not rebuilt); only the hook's refusals and the end tests are used. The command check on `git` history rewriting is `unclear` in B's done.txt and was not read from transcripts.",
"Bash-made reads in the re-read count; reads by sub-agents (none exist); the cost of the landing daemon's own work apart from the waits.",
"Whether the two readers agree: each need was answered once. Per-need arm effects are described, not separated: two runs per arm (power note, JOBS.md section 8).",
"Hook-delivered entry text for compaction items (the hook delivered nothing after a compaction), and the few messages a compaction keeps verbatim (no need was dropped for them)."]: w(f"- {c}")
open("COUNTS-3a.5.md","w").write("\n".join(M)+"\n")
