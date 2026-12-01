#!/usr/bin/env python3
"""Data model command line. Every command reads a git clone or a store built from one; none downloads anything,
and none writes to the clone.

  dm.py validate CLONE --main REF                       can a store be built, and from exactly which commit
  dm.py build CLONE STORE.db --main REF [--repo-id N]   build the derived store from a clone
  dm.py check STORE.db CLONE                            loss and leak tests, description, gaps
  dm.py count STORE.db [--endings .py,.ts,...]          counts 1-3 of the design, per tier, and what git shows
                                                        of the host's records
  dm.py score STORE.db                                  naive baselines with the measures of decision 12
  dm.py run OUT_DIR --repo NAME=CLONE@REF ...           all of the above for each repository, one folder each
  dm.py report OUT_DIR                                  the repositories side by side, never pooled
"""
import argparse
import json
import os
import sys
import time

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))

import checks  # noqa: E402
import counts  # noqa: E402
import store  # noqa: E402
from loader import Store  # noqa: E402


def endings_of(a):
    return {e.strip().lower() for e in a.endings.split(',')} if a.endings else None


def do_check(db, clone, a):
    out = dict(loss=checks.loss_test(db, clone, n=a.commits),
               leak=checks.leak_tests(db, n=a.units_leak, max_seeds=a.seeds),
               description=checks.describe(db), missing=checks.missing(db))
    out['ok'] = out['loss']['ok'] and out['leak']['ok']
    return out


def do_count(db, a):
    st = Store(db)
    out = dict(count2=counts.count2(st, endings_of(a), a.endings_source), count3=counts.count3(st),
               availability=counts.availability(st))
    for tier in counts.TIERS:
        units = counts.sample_units(st, tier, a.units, a.seed)
        out['count1_' + tier] = counts.count1(counts.tier_exs(st, tier, units, a.seeds), counts.names_read(st))
    return out


def do_score(db, a):
    st = Store(db)
    return {tier: counts.score(counts.tier_exs(st, tier, counts.sample_units(st, tier, a.units, a.seed), a.seeds))
            for tier in counts.TIERS}


def write_new(path, obj):
    """Write a result file that must not exist yet; a half-written file never takes its name."""
    if os.path.exists(path):
        raise SystemExit('%s exists; not overwriting it' % path)
    with open(path + '.part', 'w') as f:
        json.dump(obj, f, indent=1, sort_keys=True)
    os.replace(path + '.part', path)


def run_repo(out_dir, name, clone, ref, a):
    """One repository: validate, build, check, count, score. A step whose output exists is kept, not redone."""
    d = os.path.join(out_dir, name)
    os.makedirs(d, exist_ok=True)
    log = dict(repo=name, clone=os.path.abspath(clone), ref=ref, started=time.strftime('%Y-%m-%dT%H:%M:%S%z'),
               steps={})
    fresh = store.validate(clone, ref)
    log['validation_now'] = dict(ok=fresh['ok'], problems=fresh['problems'], sha=fresh['facts'].get('sha'),
                                 refs_sha256=fresh['facts'].get('refs_sha256'))

    def step(fname, fn):
        p = os.path.join(d, fname)
        if os.path.exists(p):
            log['steps'][fname] = 'kept: already there'
            with open(p) as f:
                return json.load(f)
        t0 = time.time()
        res = fn()
        write_new(p, res)
        log['steps'][fname] = 'made in %.0f s' % (time.time() - t0)
        return res

    try:
        if not fresh['ok'] and not os.path.exists(os.path.join(d, 'validate.json')):
            log['stopped'] = 'refused: ' + '; '.join(fresh['problems'])  # not saved, so a fixed clone is retried
            return log
        v = step('validate.json', lambda: fresh)
        db = os.path.join(d, 'store.db')
        if fresh['facts'].get('sha') != v['facts']['sha']:
            if not os.path.exists(db):  # a build now would read a different commit than the folder was made for
                log['stopped'] = ('%s now names %s, but this folder was made for %s; use a new OUT_DIR to build '
                                  'the new commit' % (ref, fresh['facts'].get('sha'), v['facts']['sha']))
                return log
            # The other steps read the commit the store records, which is still in the clone.
            log['note'] = '%s has moved to %s since; this folder stays on %s' % (ref, fresh['facts'].get('sha'),
                                                                                v['facts']['sha'])
        if os.path.exists(db):
            log['steps']['store.db'] = 'kept: already there'
        else:
            t0 = time.time()
            store.build(clone, db, ref, repo_id=name, key_file=a.key_file, data_kind=a.data_kind, ts_dir=a.ts_parser)
            log['steps']['store.db'] = 'made in %.0f s' % (time.time() - t0)
        log['check_ok'] = step('check.json', lambda: do_check(db, clone, a))['ok']
        step('count.json', lambda: do_count(db, a))
        step('score.json', lambda: do_score(db, a))
    except Exception as e:  # one repository failing must not stop the others; the failure is recorded
        log['stopped'] = '%s: %s' % (type(e).__name__, e)
    finally:
        after = store.validate(clone, ref)['facts'].get('refs_sha256')
        # The pipeline never writes to the clone; a change here is someone else's fetch or commit during the run.
        log['clone_refs_unchanged'] = after == log['validation_now']['refs_sha256']
        log['finished'] = time.strftime('%Y-%m-%dT%H:%M:%S%z')
        stamp, k = time.strftime('%Y%m%dT%H%M%S'), 0
        while os.path.exists(os.path.join(d, 'run-%s-%d.json' % (stamp, k))):
            k += 1  # two runs in one second each keep their own log
        write_new(os.path.join(d, 'run-%s-%d.json' % (stamp, k)), log)
    return log


REPORT_ROWS = [
    ('Last run', 'last_run.state'), ('Clone refs unchanged by the run', 'last_run.clone_refs_unchanged'),
    ('Branch used', 'description.source.main_ref'), ('Commit', 'description.source.main_sha'),
    ('Licence', 'description.source.licence'),
    ('Commits', 'description.commits'), ('Main-line steps', 'description.main_line_steps'),
    ('Merges', 'description.merges'), ('Authors (coded)', 'description.authors'),
    ('Loss test passed', 'loss.ok'), ('Store holds every object git reaches', 'loss.complete.ok'),
    ('Diffs rebuilt and matched', 'loss.diffs_rebuilt'),
    ('Leak tests passed', 'leak.ok'), ('Leak: commit units tested', 'leak.commit.units_tested'),
    ('Leak: merge units tested', 'leak.merge.units_tested'),
    ('Distinct contents', 'count3.distinct_contents'), ('Contents, MB', 'count3.total_mb'),
    ('Files now: by a parser / by pattern only / unparsed', ('count3.share_files_now_by_parser',
                                                              'count3.share_files_now_by_pattern_only',
                                                              'count3.share_files_now_unparsed')),
    ('Changed files outside the 7 endings', 'count2.changed_files_outside_endings.share'),
    ('Commits outside 2-50 files', 'count2.commits_outside_2_to_50_files.share'),
    ('Commits outside 2-50 code files', 'count2.commits_outside_2_to_50_code_files.share'),
    ('Right files that are new (commit tier)', 'count2.right_files_new.share'),
    ('Arrival differs from commit time', 'count2.arrival_differs_from_commit_time.share'),
    ('Branch commits: median hours to arrival', 'count2.arrival_differs_from_commit_time.'
                                                'branch_commits_hours_until_arrival.p50'),
    ('Merged branches, 2+ commits', 'count2.merged_branches.with_2_or_more_commits'),
    ('...first commit touches fewer files', 'count2.merged_branches.first_commit_touches_fewer_files_than_the_whole'),
]
for _tier in counts.TIERS:
    REPORT_ROWS += [
        ('%s tier: units counted' % _tier, 'count1_%s.units' % _tier),
        ('%s tier: right files new / not alive' % _tier, ('count1_%s.right_files_by_kind.new' % _tier,
                                                           'count1_%s.right_files_by_kind.not_alive' % _tier)),
        ('%s tier: no earlier joint change' % _tier, 'count1_%s.no_joint_change.share_of_findable_right_files' % _tier),
        ('%s tier: reached by co-change' % _tier, 'count1_%s.all.reached_by.cochange' % _tier),
        ('%s tier: reached by import' % _tier, ('count1_%s.all.reached_by.import' % _tier,
                                                'count1_%s.all.reached_by.test_import' % _tier)),
        ('%s tier: reached by name reference' % _tier, ('count1_%s.all.reached_by.reference' % _tier,
                                                        'count1_%s.all.reached_by.reference_ambiguous' % _tier)),
        ('%s tier: reached by test name' % _tier, ('count1_%s.all.reached_by.test_name' % _tier,
                                                   'count1_%s.all.reached_by.test_name_ambiguous' % _tier)),
        ('%s tier: reached by path in code' % _tier, 'count1_%s.all.reached_by.path_mention' % _tier),
        ('%s tier: reached by folder' % _tier, 'count1_%s.all.reached_by.folder' % _tier),
        ('%s tier: reached by no link at all' % _tier, 'count1_%s.all.reached_by.no_link' % _tier),
        ('%s tier: no joint change, any code link' % _tier, 'count1_%s.no_joint_change.reached_by.any_code' % _tier),
        ('%s tier: no joint change, imports or folder' % _tier,
         'count1_%s.no_joint_change.reached_by.imports_or_folder' % _tier),
        ('%s tier: no joint change, names read: any code link / imports or folder' % _tier,
         ('count1_%s.no_joint_change_seed_names_read.reached_by.any_code' % _tier,
          'count1_%s.no_joint_change_seed_names_read.reached_by.imports_or_folder' % _tier)),
        ('%s tier: decision 5 refuted (— = not testable) / right files behind it / their weight in units' % _tier,
         ('count1_%s.decision_5_refuted' % _tier,
          'count1_%s.no_joint_change_seed_names_read.right_file_rows' % _tier,
          'count1_%s.no_joint_change_seed_names_read.weight_in_units' % _tier)),
        ('%s tier: co-change recall@10' % _tier, 'score.%s.cochange.recall@10.mean' % _tier),
        ('%s tier: recent recall@10' % _tier, 'score.%s.recent.recall@10.mean' % _tier),
        ('%s tier: same folder recall@10' % _tier, 'score.%s.same_folder.recall@10.mean' % _tier),
        ('%s tier: imports recall@10' % _tier, 'score.%s.import_neighbours.recall@10.mean' % _tier),
    ]
REPORT_ROWS += [
    ('PR numbers named in git', 'availability.pull_requests.distinct_numbers'),
    ('Issue numbers named by closing words', 'availability.issues.distinct_numbers'),
    ('Test files now', 'availability.tests.test_files_now'),
    ('Commits changing a test (share)', 'availability.tests.share_of_commits'),
    ('CI config files now', 'availability.errors.ci_config_files_now'),
]


def pick(obj, path):
    if isinstance(path, tuple):
        vals = [pick(obj, p) for p in path]
        return None if all(v is None for v in vals) else ' / '.join('—' if v is None else str(v) for v in vals)
    for k in path.split('.'):
        if not isinstance(obj, dict) or k not in obj:
            return None
        obj = obj[k]
    return obj


def report(out_dir):
    names = sorted(n for n in os.listdir(out_dir) if os.path.isdir(os.path.join(out_dir, n)))
    data = {}
    for n in names:
        d, obj = os.path.join(out_dir, n), {}
        runs = sorted(f for f in os.listdir(d) if f.startswith('run-') and f.endswith('.json'))
        if runs:
            with open(os.path.join(d, runs[-1])) as fh:
                last = json.load(fh)
            obj['last_run'] = dict(state=last.get('stopped', 'complete')[:160],
                                   clone_refs_unchanged=last.get('clone_refs_unchanged'))
        for f in ('check', 'count', 'score'):
            p = os.path.join(d, f + '.json')
            if os.path.exists(p):
                with open(p) as fh:
                    part = json.load(fh)
                obj.update(part if f != 'score' else dict(score=part))
        data[n] = obj
    lines = ['| | %s |' % ' | '.join(names), '|---|' + '---|' * len(names)]
    for label, path in REPORT_ROWS:
        vals = []
        for n in names:
            v = pick(data[n], path)
            v = '—' if v is None else ('yes' if v is True else 'no' if v is False else
                                       v[:12] if isinstance(v, str) and len(v) == 40 else v)
            vals.append(str(v))
        lines.append('| %s | %s |' % (label, ' | '.join(vals)))
    return '\n'.join(lines)


def main(argv=None):
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    sub = ap.add_subparsers(dest='cmd', required=True)
    p = sub.add_parser('validate')
    p.add_argument('clone')
    p.add_argument('--main', required=True, help='the main-line ref, e.g. origin/main; stated, never guessed')
    b = sub.add_parser('build')
    b.add_argument('clone')
    b.add_argument('db')
    b.add_argument('--main', required=True, help='the main-line ref, e.g. origin/main; stated, never guessed')
    b.add_argument('--repo-id')
    r = sub.add_parser('run')
    r.add_argument('out_dir')
    r.add_argument('--repo', action='append', required=True, metavar='NAME=CLONE@REF',
                   help='one repository; repeat for more')
    rp = sub.add_parser('report')
    rp.add_argument('out_dir')
    for p in (b, r):
        p.add_argument('--key-file', default='~/.config/data-model/author.key',
                       help='secret that turns author emails into codes; created on first use, never stored')
        p.add_argument('--data-kind', choices=('real', 'synthetic'), default='real',
                       help='synthetic for made-up repositories; recorded in the store, never mixed with real')
        p.add_argument('--ts-parser', metavar='DIR', help='a `typescript` package already on disk (e.g. a '
                       'project\'s node_modules/typescript); JS and TS are then read by its parser, not by pattern')
    c = sub.add_parser('check')
    c.add_argument('db')
    c.add_argument('clone')
    for p in (c, r):
        p.add_argument('--commits', type=int, default=50, help='commits sampled for the loss test')
        p.add_argument('--units-leak', type=int, default=10, help='units per tier sampled for the leak tests')
    for name in ('count', 'score'):
        sub.add_parser(name).add_argument('db')
    for p in (c, r, sub.choices['count'], sub.choices['score']):
        p.add_argument('--seeds', type=int, default=20, help='starting files sampled per large unit')
    for p in (r, sub.choices['count'], sub.choices['score']):
        p.add_argument('--units', type=int, default=300, help='units of work sampled per tier (all if fewer)')
        p.add_argument('--seed', type=int, default=0)
    for p in (r, sub.choices['count']):
        p.add_argument('--endings', help='the old extractor\'s file endings, comma-separated')
        p.add_argument('--endings-source', help='where that list of endings was read from')
    a = ap.parse_args(argv)

    if a.cmd == 'validate':
        out = store.validate(a.clone, a.main)
        ok = out['ok']
    elif a.cmd == 'build':
        store.build(a.clone, a.db, a.main, repo_id=a.repo_id, key_file=a.key_file, data_kind=a.data_kind,
                    ts_dir=a.ts_parser)
        return 0
    elif a.cmd == 'check':
        out = do_check(a.db, a.clone, a)
        ok = out['ok']
    elif a.cmd == 'count':
        out, ok = do_count(a.db, a), True
    elif a.cmd == 'score':
        out, ok = do_score(a.db, a), True
    elif a.cmd == 'run':
        os.makedirs(a.out_dir, exist_ok=True)
        out = []
        for spec in a.repo:
            name, _, rest = spec.partition('=')
            clone, _, ref = rest.rpartition('@')
            if not (name and clone and ref) or os.sep in name:
                raise SystemExit('--repo takes NAME=CLONE@REF, got %r' % spec)
            print('[%s] %s' % (time.strftime('%H:%M:%S'), name), file=sys.stderr)
            out.append(run_repo(a.out_dir, name, clone, ref, a))
        ok = all('stopped' not in o and o.get('check_ok') for o in out)
    else:
        print(report(a.out_dir))
        return 0
    print(json.dumps(out, indent=1))
    return 0 if ok else 1


if __name__ == '__main__':
    sys.exit(main())
