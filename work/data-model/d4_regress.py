"""Extra regression test: the old D4 extractor against the new store, on clones that are on this Mac.

Not decision 1's check (that needs FixFlow, the clinic and Zulip, on the PC). The old code is used unchanged, from
commit 49a8fd3 (research-tree/build/runbig/card/d4), copied out with `git archive`.

  python3.12 d4_regress.py extract OUT            # shadow repos at the pinned commits, then the old extract.mjs
  VENV/bin/python -B d4_regress.py tasks OUT      # the old d4lib.py (numpy, scipy): tasks, leak assertion, scores
  python3.12 d4_regress.py compare OUT            # old outputs and git's raw stream against the new stores

OUT holds source-49a8fd3/ (the old code), shadows/, old/<repo>/ (extract.mjs output), tasks/, compare/.
"""
import hashlib, json, os, sqlite3, subprocess, sys, time

from store import has_score

REPOS = {  # name: (clone, pinned commit, run folder of its store), the commits of the 29 Nov pilot
    'Twin-ai': ('~/Repos/Twin-ai', '22163766406585c8d473ccfe9c8ca4417796a1e7', '2026-11-29-pilot-ts'),
    'campusmind-frontend': ('~/work-rc/campusmind-frontend', '9de09b0be5047519eb3aad86f7ed93038eca6999',
                            '2026-11-29-pilot-ts'),
    'fomi-backend': ('~/Repos/fomi-backend', '7630d3b9ec78f2ead1052e6079fe94d4599c2ef5', '2026-11-29-pilot'),
    'fomi-frontend': ('~/Repos/fomi-frontend', '60ee48599ea26acbefb0b8359c5d0b5325d0fc65', '2026-11-29-pilot-ts'),
    'harness-engineering-kit': ('~/Repos/harness-engineering-kit', '8bc7d906a2ff864168b495af615c50b6e7ff28b6',
                                '2026-11-29-pilot-ts'),
    'homebrew-brew': ('/opt/homebrew', 'f6daa52483fad3cf7dc41da4401438bc49d08f69', '2026-11-29-pilot'),
}
RUNS = os.path.expanduser('~/data-model-runs')
D4 = 'source-49a8fd3/research-tree/build/runbig/card/d4'
# Offline and independent of this Mac's git config, as for the new pipeline. The old code ran with the PC's config.
ENV = dict(os.environ, GIT_NO_LAZY_FETCH='1', GIT_ALLOW_PROTOCOL='', GIT_TERMINAL_PROMPT='0', GIT_OPTIONAL_LOCKS='0',
           GIT_CONFIG_GLOBAL='/dev/null', GIT_CONFIG_NOSYSTEM='1', GIT_NO_REPLACE_OBJECTS='1')


def git(d, *a):
    return subprocess.run(['git', '-C', d, *a], env=ENV, check=True, capture_output=True).stdout


def refs_digest(clone):
    return hashlib.sha256(git(clone, 'for-each-ref', '--format=%(refname) %(objectname)')
                          + git(clone, 'rev-parse', 'HEAD')).hexdigest()


def shadow(out, name, clone, sha):
    """A bare repository that borrows the clone's objects read-only and has HEAD at the pinned commit."""
    d = os.path.join(out, 'shadows', name + '.git')
    if not os.path.exists(d):
        subprocess.run(['git', 'init', '-q', '--bare', d], env=ENV, check=True)
        objs = git(clone, 'rev-parse', '--path-format=absolute', '--git-path', 'objects').decode().strip()
        with open(os.path.join(d, 'objects', 'info', 'alternates'), 'w') as f:
            f.write(objs + '\n')
        with open(os.path.join(d, 'HEAD'), 'w') as f:
            f.write(sha + '\n')
    assert git(d, 'rev-parse', 'HEAD').decode().strip() == sha
    return d


def write_shim(out):
    """`git` on PATH for the grep-P variant: rewrites -E to -P in `git -C DIR grep ...` only. Apple git's -E reads
    \\s as the letter s; Git for Windows (the PC) reads it as whitespace, and so does -P."""
    d = os.path.join(out, 'gitshim')
    os.makedirs(d, exist_ok=True)
    real = subprocess.run(['/usr/bin/which', 'git'], capture_output=True, text=True, check=True).stdout.strip()
    p = os.path.join(d, 'git')
    with open(p, 'w') as f:  # python, not sh: arguments hold quotes and parentheses
        f.write('#!%s\nimport os, sys\na = sys.argv[1:]\n'
                'if len(a) > 2 and a[0] == "-C" and a[2] == "grep":\n'
                '    a = [("-P" if x == "-E" else x) for x in a]\n'
                'os.execv(%r, [%r] + a)\n' % (sys.executable, real, real))
    os.chmod(p, 0o755)
    return d


def do_extract(out):
    log = []
    shim = write_shim(out)
    for variant in ('as-is', 'grep-P'):
      env = dict(ENV, PATH=shim + os.pathsep + ENV['PATH']) if variant == 'grep-P' else ENV
      for name, (clone, sha, _) in REPOS.items():
        clone = os.path.expanduser(clone)
        dest = os.path.join(out, 'old', variant, name)
        if os.path.exists(os.path.join(dest, 'plan.json')):
            print(variant, name, 'kept (plan.json exists)'); continue
        before = refs_digest(clone)
        sh = shadow(out, name, clone, sha)
        os.makedirs(dest, exist_ok=True)
        t = time.time()
        p = subprocess.run(['node', os.path.join(out, D4, 'extract.mjs'), name, sh, dest], env=env,
                           capture_output=True, text=True)
        row = dict(variant=variant, repo=name, sha=sha, exit=p.returncode, seconds=round(time.time() - t, 1),
                   stdout=p.stdout.strip(), stderr=p.stderr.strip()[-2000:],
                   clone_refs_unchanged=refs_digest(clone) == before)
        print(json.dumps(row), flush=True)
        log.append(row)
    with open(os.path.join(out, 'extract-log-%d.json' % time.time()), 'w') as f:
        json.dump(log, f, indent=1)


VARIANTS = ('as-is', 'grep-P')


def do_tasks(out):
    """The old d4lib.py, unchanged: tasks per block, its leak assertion, pre-test 1 and two untrained arms."""
    sys.path.insert(0, os.path.join(out, D4))
    import numpy as np
    import d4lib as L
    os.makedirs(os.path.join(out, 'tasks'), exist_ok=True)
    for variant in VARIANTS:
        L.DATA = os.path.join(out, 'old', variant)
        for name in REPOS:
            dest = os.path.join(out, 'tasks', '%s.%s.json' % (variant, name))
            plan = json.load(open(os.path.join(L.DATA, name, 'plan.json')))
            if os.path.exists(dest) or not plan['blocks']:
                continue
            r = L.Repo(name)
            # test_d4.py check 1, copied: history strictly before the block's tasks; tuning before held-out, disjoint
            for k in r.block_ids():
                m = r.blocks_meta[k]
                first = min(r.commits[t]['ct'] for t in m['tasks'])
                assert all(c['ct'] < first for c in r.commits[:m['hend']]), (name, k)
                assert m['hend'] <= min(m['tasks'])
            tune_t = [t for b in r.plan['blocks'] if b['split'] == 'tune' for t in b['tasks']]
            test_t = [t for b in r.plan['blocks'] if b['split'] == 'test' for t in b['tasks']]
            assert not tune_t or not test_t or (max(tune_t) < min(test_t) and not set(tune_t) & set(test_t))
            res = dict(repo=name, variant=variant, splits={}, tasks=[], leak_checks='passed')
            for k in r.block_ids():
                b = r.block(k)  # d4lib asserts here: 'history leaks past the cutoff'
                s = res['splits'].setdefault(b.split, dict(blocks=0, task_commits=0, tasks=0, truth=0,
                                                           prior_cochange=0, reach_2hop=0, pc=[], rrf=[]))
                s['blocks'] += 1
                if not len(b.tasks):
                    continue
                # pre-test 1, the loop of pretest.py lines 9-21 (its graph sizes need kge.py, so torch, and are left out)
                W = b.W(); A, n = L.structural_graph(b); A = A.tocsr(); A2 = (A @ A) + A
                for t, sd, truth in b.tasks:
                    res['tasks'].append([r.commits[t]['sha'], b.paths[sd], sorted(b.paths[f] for f in truth), b.split, k])
                    for f in truth:
                        s['truth'] += 1
                        if W[sd, f] > 0:
                            s['prior_cochange'] += 1
                        elif A2[sd, f] > 0:
                            s['reach_2hop'] += 1
                s['tasks'] += len(b.tasks)
                for arm, S in (('pc', L.arm_decay(b)), ('rrf', L.arm_rrf(b))):
                    s[arm] += [list(map(float, v)) for v in L.per_commit(b, S).values()]
                s['task_commits'] += len({t for t, _, _ in b.tasks})
            for s in res['splits'].values():
                for arm in ('pc', 'rrf'):
                    v = np.array(s.pop(arm)).reshape(-1, 2)
                    s[arm + '_p10'], s[arm + '_recall10'] = (float(x) for x in (v.mean(axis=0) if len(v) else (np.nan,) * 2))
            json.dump(res, open(dest, 'w'))
            print(variant, name, json.dumps(res['splits']), flush=True)


# ---------------------------------------------------------------- comparison against the new stores (read-only)
CODE = __import__('re').compile(r'\.(py|js|jsx|ts|tsx|mjs|cjs)$')  # extract.mjs CODE and SKIP, copied
SKIP = __import__('re').compile(r'(^|/)(node_modules|vendor|third|\.git|dist|build)/|\.min\.js$')
CQ = {0x07: 'a', 0x08: 'b', 0x09: 't', 0x0a: 'n', 0x0b: 'v', 0x0c: 'f', 0x0d: 'r', 0x22: '"', 0x5c: '\\'}


def is_code(p):
    return bool(CODE.search(p)) and not SKIP.search(p)


def cquote(p):
    """A path as `git log --name-status` prints it with core.quotePath on (git's quote_c_style)."""
    b = p.encode('utf-8', 'surrogateescape')
    if not any(c < 0x20 or c in CQ or c >= 0x7f for c in b):
        return p
    return '"' + ''.join('\\' + CQ[c] if c in CQ else chr(c) if 0x20 <= c < 0x7f else '\\%03o' % c for c in b) + '"'


def subject(msg):
    """git's %s: the first paragraph, its lines joined by one space; then extract.mjs's cut to 600 UTF-16 units."""
    lines = msg.split('\n')
    while lines and not lines[0].strip():
        lines.pop(0)
    para = []
    for l in lines:
        if not l.strip():
            break
        para.append(l.rstrip())
    s = ' '.join(para)
    return s.encode('utf-16-le', 'surrogatepass')[:1200].decode('utf-16-le', 'surrogatepass')


def norm(line):
    """A name-status line with the rename score reduced to what extract.mjs uses: 100 or below 100."""
    f = line.split('\t')
    if f[0][0] in 'RC':
        f[0] = f[0][0] + ('100' if f[0][1:] == '100' else '<100')
    return '\t'.join(f)


def node(*a):
    p = subprocess.run(['node', *a], env=ENV, capture_output=True, text=True)
    if p.returncode:
        raise RuntimeError(p.stderr[-2000:])
    return p.stdout


def jl(path):
    return [json.loads(l) for l in open(path) if l.strip()]


def compare_repo(out, name, here, tag=''):
    clone, sha, run = REPOS[name]
    db = sqlite3.connect('file:%s?mode=ro' % os.path.join(RUNS, run, name, 'store.db'), uri=True)
    assert db.execute('SELECT main_sha FROM source').fetchone()[0] == sha
    d = os.path.join(out, 'compare' + ('-' + tag if tag else ''), name)
    os.makedirs(d, exist_ok=True)
    extract = os.path.join(out, D4, 'extract.mjs')
    raw = os.path.join(out, 'compare', name, 'git-stream.jsonl')  # git's side, the same whatever the store
    os.makedirs(os.path.dirname(raw), exist_ok=True)
    if not os.path.exists(raw):
        node(os.path.join(here, 'd4_raw.mjs'), 'dump', extract, os.path.join(out, 'shadows', name + '.git'), raw)
    g = jl(raw)
    R = dict(repo=name, commit=sha, store=run)

    # 1. commits: the old extractor's set (no merges) against the store's commits with at most one parent
    st = {s: (ct, m) for s, ct, m in db.execute('SELECT sha, commit_time, message FROM commits WHERE n_parents <= 1')}
    gs = {c['sha'] for c in g}
    R['commits'] = dict(old=len(g), new_nonmerge=len(st), new_all=db.execute('SELECT COUNT(*) FROM commits').fetchone()[0],
                        only_old=len(gs - set(st)), only_new=len(set(st) - gs),
                        time_differs=sum(st[c['sha']][0] != c['ct'] for c in g if c['sha'] in st),
                        subject_differs=[c['sha'] for c in g if c['sha'] in st and subject(st[c['sha']][1]) != c['msg']][:20])
    R['commits']['subject_differs_n'] = sum(1 for c in g if c['sha'] in st and subject(st[c['sha']][1]) != c['msg'])

    # 2. changes: git's name-status lines against lines rebuilt from the store (score: 100 when content is unchanged)
    # A store with git's rename score gives git's line exactly; an older one only has content hashes, so the score
    # is reduced to what extract.mjs uses (100, or below), and the content hashes stand in for it.
    scored = has_score(db)
    key = (lambda l: l) if scored else norm
    chg = {}
    for s, p, op, stt, ob, nb, sc in db.execute('SELECT ch.sha, path, old_path, status, old_blob, new_blob, %s FROM '
                                                'changes ch JOIN commits c ON c.sha = ch.sha WHERE c.n_parents <= 1 '
                                                'AND parent_idx = 0' % ('score' if scored else 'NULL')):
        if stt in 'RC':
            assert not scored or sc is not None, ('a rename without git score', s, p)
            line = '%s%s\t%s\t%s' % (stt, '%03d' % sc if scored else '100' if ob == nb else '099', cquote(op), cquote(p))
        else:
            line = '%s\t%s' % (stt, cquote(p))
        chg.setdefault(s, []).append((p, line))
    differ, quoted, n_lines, order_differs, rows = [], 0, 0, 0, []
    for c in g:
        mine = [l for _, l in sorted(chg.get(c['sha'], []))]  # byte order of the path, as git lists a tree diff
        n_lines += len(c['lines'])
        quoted += sum('"' in l for l in c['lines'])
        if sorted(map(key, mine)) != sorted(map(key, c['lines'])):
            a, b = set(map(key, c['lines'])), set(map(key, mine))
            differ.append(dict(sha=c['sha'], only_git=sorted(a - b)[:5], only_store=sorted(b - a)[:5]))
        elif list(map(key, mine)) != list(map(key, c['lines'])):
            order_differs += 1
        rows.append(dict(sha=c['sha'], ct=c['ct'], msg=subject(st[c['sha']][1]) if c['sha'] in st else '', lines=mine))
    R['changes'] = dict(lines=n_lines, commits_differ=len(differ), examples=differ[:10], quoted_paths=quoted,
                        commits_order_differs=order_differs,
                        rename_score='git score stored: lines compared exactly' if scored else
                        'not stored: compared as 100 or below, from content hashes')

    # 3. the old rules on the store's facts: extract.mjs's own replay over the rebuilt stream, against its own output
    sf = os.path.join(d, 'store-stream.jsonl')
    with open(sf, 'w') as f:
        for r in rows:
            f.write(json.dumps(r) + '\n')
    node(os.path.join(here, 'd4_raw.mjs'), 'replay', extract, sf, os.path.join(d, 'store-replay.jsonl'))
    new_ev = [c['ev'] for c in jl(os.path.join(d, 'store-replay.jsonl'))]
    old = jl(os.path.join(out, 'old', 'grep-P', name, 'commits.jsonl'))
    assert [c['sha'] for c in old] == [c['sha'] for c in g]
    first = next((i for i, (a, b) in enumerate(zip(old, new_ev)) if a['ev'] != b), None)
    R['events'] = dict(events=sum(len(c['ev']) for c in old), identical=first is None and len(old) == len(new_ev),
                       first_difference=first)
    elig = lambda evs: [i for i, ev in enumerate(evs) if 2 <= sum(e[1] == 'M' for e in ev) <= 50]  # main()'s rule
    R['eligible'] = dict(old=json.load(open(os.path.join(out, 'old', 'grep-P', name, 'plan.json')))['eligible'],
                         from_store=len(elig(new_ev)), same_commits=elig(new_ev) == elig([c['ev'] for c in old]))

    # same output from both variants, apart from import edges
    va, vb = (os.path.join(out, 'old', v, name) for v in VARIANTS)
    same = lambda f: open(os.path.join(va, f), 'rb').read() == open(os.path.join(vb, f), 'rb').read()
    plan = json.load(open(os.path.join(vb, 'plan.json')))
    blocks = {v: [json.load(open(os.path.join(out, 'old', v, name, 'blocks', '%d.json' % b['k']))) for b in plan['blocks']]
              for v in VARIANTS}
    R['variants'] = dict(commits_jsonl_same=same('commits.jsonl'), plan_same=same('plan.json'),
                         alive_same=all(a['alive'] == b['alive'] for a, b in zip(*blocks.values())),
                         import_edges={v: sum(len(b['imports']) for b in blocks[v]) for v in VARIANTS})

    # main line as the new pipeline sees it: lineage rows, main-line commit by time
    lin = db.execute('SELECT file_id, path, from_seq, to_seq FROM lineage').fetchall()
    ml = db.execute('SELECT mainline_seq, visible_time, tree FROM commits WHERE mainline_seq IS NOT NULL '
                    'ORDER BY mainline_seq').fetchall()
    import bisect
    vts = [r[1] for r in ml]
    seq_before = lambda t: bisect.bisect_left(vts, t) - 1  # last main-line step strictly before t
    by_path = {}
    for fid, p, a, b in lin:
        by_path.setdefault(p, []).append((a, b, fid))
    def fid_at(p, s):
        return next((fid for a, b, fid in by_path.get(p, ()) if a <= s and (b is None or s < b)), None)
    def files_at(s):
        return {p for p, rs in by_path.items() if any(a <= s and (b is None or s < b) for a, b, _ in rs)}

    # 4. files alive at each block's cutoff: the old replay of all non-merge commits against the new main line
    al = dict(blocks=0, old=0, new=0, both=0, old_only_examples=[], new_only_examples=[])
    ids = {}
    for bm, blk in zip(plan['blocks'], blocks['grep-P']):
        s = seq_before(bm['cutoff_ct'])
        o = set(blk['alive'].values())
        n = {p for p in files_at(s) if is_code(p)} if s >= 0 else set()
        al['blocks'] += 1; al['old'] += len(o); al['new'] += len(n); al['both'] += len(o & n)
        al['old_only_examples'] += sorted(o - n)[:2]; al['new_only_examples'] += sorted(n - o)[:2]
        for i, p in blk['alive'].items():
            ids.setdefault(int(i), set()).add((p, fid_at(p, s) if s >= 0 else None))
    al['old_only_examples'], al['new_only_examples'] = al['old_only_examples'][:8], al['new_only_examples'][:8]
    R['alive'] = al

    # 5. file identity: an old id seen under two paths (a rename), and the new file_id of each
    ren = {i: v for i, v in ids.items() if len({p for p, _ in v}) > 1}
    split = {i: v for i, v in ren.items() if len({f for _, f in v} - {None}) > 1}
    joined = {}
    for i, v in ids.items():
        for _, f in v:
            if f is not None:
                joined.setdefault(f, set()).add(i)
    R['identity'] = dict(old_ids=len(ids), old_renamed=len(ren), renamed_one_new_id=sum(
        len({f for _, f in v} - {None}) == 1 for v in ren.values()), old_one_id_new_two=len(split),
        new_one_id_old_two=sum(len(v) > 1 for v in joined.values()),
        examples=[sorted(map(list, v)) for v in list(split.values())[:3]])

    # 6. import links at the cutoff: old edges (each variant) against the store's resolved imports of that tree
    trees = {t for (t,) in db.execute('SELECT tree FROM resolved_trees')}
    imp = {v: dict(blocks=0, old=0, new=0, both=0) for v in VARIANTS}
    for j, bm in enumerate(plan['blocks']):
        s = seq_before(bm['cutoff_ct'])
        if s < 0 or ml[s][2] not in trees:
            continue
        alive = blocks['grep-P'][j]['alive']
        new = {(p, t) for p, t in db.execute('SELECT path, target FROM resolutions WHERE tree=? AND target IS NOT NULL',
                                             (ml[s][2],)) if p != t and is_code(p) and is_code(t)}
        for v in VARIANTS:
            o = {(alive[a], alive[b]) for a, b in (e.split(',') for e in blocks[v][j]['imports'])}
            x = imp[v]; x['blocks'] += 1; x['old'] += len(o); x['new'] += len(new); x['both'] += len(o & new)
    R['imports'] = imp

    # 7. the examples: each old task commit's starting files against the new commit tier under the old rules
    tf = os.path.join(out, 'tasks', 'grep-P.%s.json' % name)
    if os.path.exists(tf):
        tasks = json.load(open(tf))['tasks']
        old_seeds = {}
        for sha_, seed, truth, split_, k in tasks:
            old_seeds.setdefault(sha_, set()).add(seed)
        units = {r[0] for r in db.execute('SELECT ch.sha FROM changes ch JOIN commits c ON c.sha = ch.sha WHERE '
                                          'c.n_parents <= 1 AND parent_idx = 0 GROUP BY ch.sha HAVING COUNT(*) >= 2')}
        ex = dict(old_task_commits=len(old_seeds), old_tasks=len(tasks), new_unit=0, same_seeds=0, examples=[])
        for sha_, so in old_seeds.items():
            if sha_ not in units:
                continue
            ex['new_unit'] += 1
            at, vt = db.execute('SELECT author_time, visible_time FROM commits WHERE sha=?', (sha_,)).fetchone()
            s = seq_before(min(at, vt))  # the loader's asking time and main-line state
            files = files_at(s) if s >= 0 else set()
            sn = {op or p for p, op, stt, ob, nb in db.execute('SELECT path, old_path, status, old_blob, new_blob FROM changes '
                                                         'WHERE sha=? AND parent_idx=0', (sha_,))
                  if (stt == 'M' and is_code(p) or stt == 'R' and ob != nb and is_code(p) and is_code(op))
                  and (op or p) in files}
            if sn == so:
                ex['same_seeds'] += 1
            elif len(ex['examples']) < 6:
                ex['examples'].append(dict(sha=sha_, only_old=sorted(so - sn)[:3], only_new=sorted(sn - so)[:3]))
        R['examples'] = ex
    json.dump(R, open(os.path.join(d, 'compare.json'), 'w'), indent=1)
    return R


def explain_repo(out, name):
    """Why the old and new starting files differ, file by file; and samples of identity and import differences."""
    import bisect
    clone, sha, run = REPOS[name]
    db = sqlite3.connect('file:%s?mode=ro' % os.path.join(RUNS, run, name, 'store.db'), uri=True)
    tf = os.path.join(out, 'tasks', 'grep-P.%s.json' % name)
    if not os.path.exists(tf):
        return {}
    g = jl(os.path.join(out, 'compare', name, 'git-stream.jsonl'))
    idx = {c['sha']: i for i, c in enumerate(g)}
    plan = json.load(open(os.path.join(out, 'old', 'grep-P', name, 'plan.json')))
    hend = {b['k']: b['hend'] for b in plan['blocks']}
    ml = db.execute('SELECT visible_time, tree FROM commits WHERE mainline_seq IS NOT NULL ORDER BY mainline_seq').fetchall()
    vts = [r[0] for r in ml]
    by_path = {}
    for fid, p, a, b in db.execute('SELECT file_id, path, from_seq, to_seq FROM lineage'):
        by_path.setdefault(p, []).append((a, b, fid))
    alive_at = lambda p, s: any(a <= s and (b is None or s < b) for a, b, _ in by_path.get(p, ()))
    old_seeds, block_of = {}, {}
    for sha_, seed, truth, split_, k in json.load(open(tf))['tasks']:
        old_seeds.setdefault(sha_, set()).add(seed); block_of[sha_] = k
    why = {}
    seeds_old = seeds_new = 0
    for sha_, so in old_seeds.items():
        at, vt = db.execute('SELECT author_time, visible_time FROM commits WHERE sha=?', (sha_,)).fetchone()
        s = bisect.bisect_left(vts, min(at, vt)) - 1
        sn = {op or p for p, op, stt, ob, nb in db.execute('SELECT path, old_path, status, old_blob, new_blob FROM changes '
                                                     'WHERE sha=? AND parent_idx=0', (sha_,))
              if (stt == 'M' and is_code(p) or stt == 'R' and ob != nb and is_code(p) and is_code(op))
              and s >= 0 and alive_at(op or p, s)}
        seeds_old += len(so); seeds_new += len(sn)
        i, h = idx[sha_], hend[block_of[sha_]]
        added_in_block = {l.split('\t')[-1] for c in g[h:i] for l in c['lines'] if l[0] in 'ARC'}
        for p in sn - so:
            k = 'new only: added after the block cutoff, before the commit (old cut-off is per block)' \
                if cquote(p) in added_in_block else 'new only: other'
            why.setdefault(k, []).append((sha_, p))
        for p in so - sn:
            k = 'old only: not on the main line at asking time (old replays branch commits by their own date)' \
                if s < 0 or not alive_at(p, s) else 'old only: other'
            why.setdefault(k, []).append((sha_, p))
    return dict(old_seeds=seeds_old, new_seeds=seeds_new,
                causes={k: dict(n=len(v), examples=v[:12]) for k, v in why.items()})


def use_stores(stores):
    """NAME=RUN_FOLDER: read that repository's store from another run folder under ~/data-model-runs."""
    for o in stores:
        n, run = o.split('=', 1)
        REPOS[n] = REPOS[n][:2] + (run,)


def do_explain(out, tag='', *stores):
    use_stores(stores)
    res = {n: explain_repo(out, n) for n in REPOS}
    json.dump(res, open(os.path.join(out, 'explain-%s%d.json' % (tag + '-' if tag else '', time.time())), 'w'), indent=1)
    for n, r in res.items():
        print(n, json.dumps(r)[:1500])


def do_compare(out, tag='', *stores):
    """compare OUT [TAG [NAME=RUN_FOLDER ...]]: TAG writes to compare-TAG/; NAME=RUN_FOLDER reads that repository's
    store from another run folder under ~/data-model-runs."""
    here = os.path.dirname(os.path.abspath(__file__))
    use_stores(stores)
    allr = {}
    for name in REPOS:
        t = time.time()
        allr[name] = compare_repo(out, name, here, tag)
        allr[name]['seconds'] = round(time.time() - t, 1)
        print(name, json.dumps({k: v for k, v in allr[name].items() if k in ('commits', 'changes', 'events', 'eligible')}),
              flush=True)
    json.dump(allr, open(os.path.join(out, 'compare-%s%d.json' % (tag + '-' if tag else '', time.time())), 'w'),
              indent=1)


if __name__ == '__main__':
    cmd, out = sys.argv[1], os.path.abspath(os.path.expanduser(sys.argv[2]))
    {'extract': do_extract, 'tasks': do_tasks, 'compare': do_compare, 'explain': do_explain}[cmd](out, *sys.argv[3:])
