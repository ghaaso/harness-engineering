"""Checks on the data (decision 13): nothing lost, nothing leaked, each repository described, each gap counted.

Each check returns a dict with `ok` and the evidence. None of them changes the store or the clone.
"""
import hashlib
import json
import os
import random
import re
import shutil
import sqlite3
import subprocess
import tempfile
import zlib

from loader import TEST, Store
from store import DIFF_OPTS, EMPTY_TREE, OFFLINE, ZERO, git, has_score, lang_of, parse_diff_tree

# The same hunks from both sides, whatever either side's config says.
HUNK_OPTS = ('--no-color', '--no-ext-diff', '--no-textconv', '-U3', '--inter-hunk-context=0', '--diff-algorithm=myers')
# Outside a repository GIT_ATTR_SOURCE is an error (there is no tree to read), and an empty folder has no
# attributes anyway, so the rebuilt side runs without it.
NO_REPO_ENV = {k: v for k, v in OFFLINE.items() if k != 'GIT_ATTR_SOURCE'}


def complete(db, repo):
    """Nothing missing, nothing extra, over the whole store: its commits, trees and contents are exactly the
    objects git reaches from the commit the store was built from."""
    conn = sqlite3.connect(db)
    sha = conn.execute('SELECT main_sha FROM source').fetchone()[0]
    # rev-list prints commits as bare ids and the filtered objects as "id path" (a root tree as "id ").
    objs = lambda kind: {ln.split(' ')[0] for ln in git(repo, 'rev-list', '--objects', '--filter=object:type=' + kind,
                                                         sha).decode().splitlines() if ' ' in ln}
    want = dict(commits=set(git(repo, 'rev-list', sha).decode().split()), trees=objs('tree') - {EMPTY_TREE},
                contents=objs('blob'))
    have = dict(commits={r[0] for r in conn.execute('SELECT sha FROM commits')},
                trees={r[0] for r in conn.execute('SELECT DISTINCT tree FROM tree_entries')},
                contents={r[0] for r in conn.execute('SELECT sha FROM blobs')})
    out = {k: dict(git=len(want[k]), store=len(have[k]), missing=sorted(want[k] - have[k])[:5],
                   extra=sorted(have[k] - want[k])[:5]) for k in want}
    out['ok'] = all(not v['missing'] and not v['extra'] for v in out.values())
    return out


def blob(conn, sha):
    return b'' if sha == ZERO else zlib.decompress(conn.execute('SELECT data FROM blobs WHERE sha=?', (sha,)).fetchone()[0])


def hunks(patch):
    """A unified diff without the headers that name paths: what must match between git's diff and ours."""
    out, inside = [], False
    for ln in patch.decode('utf-8', 'replace').splitlines():
        if ln.startswith('Binary files') or ln.startswith('GIT binary patch'):
            return ['BINARY']
        if ln.startswith('diff --git'):
            inside = False
        elif ln.startswith('@@'):
            inside = True
        if inside and ln[:1] in '@+- \\':
            out.append(ln)
    return out


def loss_test(db, repo, n=50, per_diff=20, seed=0):
    """Nothing lost: for sampled commits, (1) the stored content still hashes to git's ids, (2) the stored changes
    equal a fresh `git diff-tree` of the clone, (3) the stored trees give the same changes, and (4) a diff rebuilt
    from stored content matches git's own diff, hunk for hunk."""
    conn, st = sqlite3.connect(db), Store(db)
    shas = sorted(r[0] for r in conn.execute('SELECT sha FROM commits'))
    rng = random.Random(seed)
    rng.shuffle(shas)
    fails, n_changes, n_patches = [], 0, 0
    cols = 'status, path, old_path, old_mode, new_mode, old_blob, new_blob, added, removed'
    scored = has_score(conn)  # a store from before 30 Nov 2026 has no rename score to compare
    if scored:
        cols += ', score'
    for sha in shas[:n]:
        tree = conn.execute('SELECT tree FROM commits WHERE sha=?', (sha,)).fetchone()[0]
        parents = conn.execute('SELECT idx, parent FROM parents WHERE sha=? ORDER BY idx', (sha,)).fetchall()
        for idx, parent in parents or [(0, None)]:
            stored = sorted(conn.execute('SELECT %s FROM changes WHERE sha=? AND parent_idx=?' % cols, (sha, idx)),
                            key=str)
            n_changes += len(stored)
            line = '%s %s\n' % (sha, parent) if parent else sha + '\n'
            fresh = parse_diff_tree(git(repo, 'diff-tree', '--stdin', '--root', '--always', '-r', *DIFF_OPTS, '--raw',
                                        '--numstat', '-z', '--no-abbrev', input=line.encode()))[0][1]
            fresh = sorted(((c['status'], c['path'], c['old_path'], c['old_mode'], c['new_mode'], c['old_blob'],
                             c['new_blob'], c['added'], c['removed']) + ((c['score'],) if scored else ())
                            for c in fresh), key=str)
            if stored != fresh:
                fails.append(dict(sha=sha, parent=idx, check='changes differ from git'))
            for b in {r[5] for r in stored} | {r[6] for r in stored}:
                row = conn.execute('SELECT data FROM blobs WHERE sha=?', (b,)).fetchone()
                if row and hashlib.sha1(b'blob %d\0' % len(zlib.decompress(row[0])) + zlib.decompress(row[0])
                                        ).hexdigest() != b:
                    fails.append(dict(sha=sha, blob=b, check='content does not hash to its id'))
            ptree = conn.execute('SELECT tree FROM commits WHERE sha=?', (parent,)).fetchone()[0] if parent else None
            a, b = st.files(ptree), st.files(tree)
            by_tree = {(p, a.get(p), b.get(p)) for p in set(a) | set(b) if a.get(p) != b.get(p)}
            by_changes = set()
            for s_, path, old, om, nm, ob, nb, *_ in stored:
                if '160000' in (om, nm) or (s_ in 'MT' and ob == nb):  # submodule, or a mode-only change
                    continue
                if s_ in 'RC':
                    by_changes.add((path, a.get(path), nb))
                    if s_ == 'R':
                        by_changes.add((old, ob, b.get(old)))
                else:
                    by_changes.add((path, None if ob == ZERO else ob, None if nb == ZERO else nb))
            if by_tree != by_changes:
                fails.append(dict(sha=sha, parent=idx, check='stored trees disagree with stored changes'))
            text = [r for r in stored if '160000' not in (r[3], r[4])]
            for s_, path, old, om, nm, ob, nb, *_ in rng.sample(text, min(per_diff, len(text))):
                n_patches += 1
                theirs = hunks(git(repo, '--literal-pathspecs', 'diff', *HUNK_OPTS, *DIFF_OPTS,
                                   parent or EMPTY_TREE, sha, '--', *([old] if old else []), path))
                with tempfile.TemporaryDirectory() as d:
                    for name, bs in (('a', ob), ('b', nb)):
                        with open(os.path.join(d, name), 'wb') as f:
                            f.write(blob(conn, bs))
                    ours = subprocess.run(['git', 'diff', '--no-index', *HUNK_OPTS, 'a', 'b'], cwd=d,
                                          capture_output=True, env=NO_REPO_ENV)
                    if ours.returncode not in (0, 1):  # 1 = the files differ
                        raise RuntimeError('git diff --no-index failed: %s' % ours.stderr.decode()[:300])
                    ours = hunks(ours.stdout)
                # Attributes are off on both sides (GIT_ATTR_SOURCE), so even a binary mark must agree.
                if theirs != ours:
                    fails.append(dict(sha=sha, parent=idx, path=path, check='rebuilt diff differs from git'))
    whole = complete(db, repo)
    if not whole['ok']:
        fails.append(dict(check='store and clone hold different objects', detail=whole))
    return dict(ok=not fails, commits=min(n, len(shas)), changes=n_changes, diffs_rebuilt=n_patches,
                rename_score='compared with git' if scored else 'not stored (store built before the field)',
                complete=whole, fails=fails[:20])


def cut_copy(db, t, keep, out):
    """A copy of the store as it would have been built at time t: every fact visible at or after t removed,
    except the question's own commits `keep` (its seeds and its labels)."""
    shutil.copy(db, out)
    c = sqlite3.connect(out)
    late = [(r[0],) for r in c.execute('SELECT sha FROM commits WHERE visible_time >= ?', (t,)) if r[0] not in keep]
    for table in ('commits', 'parents', 'changes'):
        c.executemany('DELETE FROM %s WHERE sha=?' % table, late)
    c.commit()
    s = Store(out).state_before(t)
    c.execute('DELETE FROM lineage WHERE from_seq > ?', (s,))
    c.execute('UPDATE lineage SET to_seq = NULL WHERE to_seq > ?', (s,))
    c.execute('DELETE FROM resolutions')
    c.execute('DELETE FROM resolved_trees')
    used = 'SELECT old_blob FROM changes UNION SELECT new_blob FROM changes'
    for table, col in (('blobs', 'sha'), ('parses', 'blob'), ('facts', 'blob')):
        c.execute('DELETE FROM %s WHERE %s NOT IN (%s)' % (table, col, used))
    c.execute('CREATE TEMP TABLE keep_tree(tree TEXT PRIMARY KEY)')
    c.execute('INSERT OR IGNORE INTO keep_tree SELECT tree FROM commits')
    while c.execute("INSERT OR IGNORE INTO keep_tree SELECT child FROM tree_entries WHERE mode = '40000' "
                    "AND tree IN (SELECT tree FROM keep_tree)").rowcount:
        pass
    c.execute('DELETE FROM tree_entries WHERE tree NOT IN (SELECT tree FROM keep_tree)')
    c.commit()
    c.close()


def comparable(ex):
    return json.dumps(ex, sort_keys=True)


def tier_units(st, tier):
    """[(unit, member shas)] of one tier of the change question. A unit's members are its seeds and labels."""
    if tier == 'commit':
        return [(u, [u]) for u in st.change_units()]
    return [(m, ms) for m, ms in st.merge_units() if len(ms) >= 2]


def unit_examples(st, tier, unit, members, max_seeds):
    if tier == 'commit':
        return st.examples(unit, max_seeds)
    ex = st.merge_example(unit, members)
    return [ex] if ex else []


def one_example(st, ex, members):
    """Rebuild one example from another store (planted or cut), by the same rule that made it."""
    if ex['tier'] == 'merge':
        return st.merge_example(ex['unit'], members)
    chs = st.unit_changes(ex['unit'])
    k = [ch['path'] for ch in chs].index(ex['seeds'][0]['path'])
    return st.example(ex['unit'], ex['asking_time'], [chs[k]], chs[:k] + chs[k + 1:], 'commit')


def leak_tests(db, n=10, seed=0, max_seeds=20):
    """Nothing leaked, per tier. (1) Every example built from a store cut at its asking time equals the one built
    from the whole store. (2) A fact planted at the asking time never arrives; the same fact planted one second
    earlier does, so the test can see a plant at all. The loader's own assertion runs on every example built."""
    st = Store(db)
    rng = random.Random(seed)
    fails, out = [], {}
    with tempfile.TemporaryDirectory() as d:
        for tier in ('commit', 'merge'):
            units = tier_units(st, tier)
            sample = rng.sample(units, min(n, len(units)))
            n_ex = n_planted = 0
            for u, members in sample:
                full = unit_examples(st, tier, u, members, max_seeds)
                if not full:
                    continue
                n_ex += len(full)
                t = full[0]['asking_time']
                cut = os.path.join(d, 'cut.db')
                cut_copy(db, t, set(members), cut)
                if [comparable(e) for e in unit_examples(Store(cut), tier, u, members, max_seeds)] != \
                        [comparable(e) for e in full]:
                    fails.append(dict(tier=tier, unit=u, check='store cut at the asking time gives a different example'))
                os.remove(cut)
                ex = next((e for e in full if not e['missing']['seed_not_alive'] and e['candidates']), None)
                if ex is None:
                    continue
                n_planted += 1
                target = rng.choice(ex['candidates'])['path']
                seen = {}
                s = st.state_before(t)
                files = st.files(st.ml_tree[s])
                alive = [p for p in (sd['old_path'] or sd['path'] for sd in ex['seeds']) if p in files]
                fids = [st.lineage.lookup(p, s) for p in (alive[0], target)]
                for name, when in (('at', t), ('before', t - 1)):
                    planted = os.path.join(d, 'planted.db')
                    shutil.copy(db, planted)
                    c = sqlite3.connect(planted)
                    c.execute('INSERT INTO commits VALUES (?,?,?,?,?,?,?,?,?,?,?)',
                              ('f' * 40, None, 'planted', when, when, 'planted', 1, 0, None, None, when))
                    c.executemany('INSERT INTO changes(sha, parent_idx, path, status, file_id) VALUES (?,?,?,?,?)',
                                  [('f' * 40, 0, 'planted/%d' % i, 'M', f) for i, f in enumerate(fids)])
                    c.commit()
                    c.close()
                    got = one_example(Store(planted), ex, members)
                    seen[name] = len(got['events']) > len(ex['events'])
                    os.remove(planted)
                if seen['at'] or not seen['before']:
                    fails.append(dict(tier=tier, unit=u, check='planted fact', arrived_at_t=seen['at'],
                                      arrived_before_t=seen['before']))
            out[tier] = dict(units_in_tier=len(units), units_tested=len(sample), examples=n_ex, planted=n_planted)
    return dict(ok=not fails, fails=fails, **out)


def quantiles(xs):
    if not xs:
        return None
    xs = sorted(xs)
    return dict(p50=xs[len(xs) // 2], p90=xs[int(len(xs) * 0.9)], p99=xs[int(len(xs) * 0.99)], max=xs[-1])


def head_files(st):
    return st.files(st.ml_tree[-1]) if st.ml_tree else {}


def describe(db):
    """A description of the repository: what its history and habits look like (decision 13)."""
    st = Store(db)
    c = st.db
    one = lambda sql, *a: c.execute(sql, a).fetchone()[0]
    n = one('SELECT COUNT(*) FROM commits')
    share = lambda k: round(k / n, 4) if n else None
    sizes = [r[0] for r in c.execute('SELECT COUNT(*) FROM changes ch JOIN commits co ON co.sha = ch.sha '
                                     'WHERE co.n_parents <= 1 AND ch.parent_idx = 0 GROUP BY ch.sha')]
    msgs = [r[0] for r in c.execute('SELECT message FROM commits')]
    files = head_files(st)
    langs = {}
    for p in files:
        langs[lang_of(p)] = langs.get(lang_of(p), 0) + 1
    span = c.execute('SELECT MIN(commit_time), MAX(commit_time) FROM commits').fetchone()
    src = dict(zip(('repo', 'path', 'main_ref', 'ref_kind', 'ref_fetched_at', 'main_sha', 'data_kind', 'licence'),
                   c.execute('SELECT s.repo, s.path, s.main_ref, s.ref_kind, s.ref_fetched_at, s.main_sha, s.data_kind, '
                             'r.licence FROM source s JOIN repository r ON r.repo = s.repo').fetchone()))
    return dict(
        source=src,
        commits=n, main_line_steps=len(st.ml_vt), merges=one('SELECT COUNT(*) FROM commits WHERE n_parents > 1'),
        authors=one('SELECT COUNT(DISTINCT author_code) FROM commits'),
        branch_commits=one('SELECT COUNT(*) FROM commits WHERE mainline_seq IS NULL'),
        first_and_last_commit_time=list(span),
        share_rewritten=share(one('SELECT COUNT(*) FROM commits WHERE author_time != commit_time')),
        share_arrived_later_than_committed=share(one('SELECT COUNT(*) FROM commits WHERE visible_time != commit_time')),
        share_bot=share(one('SELECT COUNT(*) FROM commits WHERE is_bot = 1')),
        files_per_commit=quantiles(sizes),
        share_commits_one_file=round(sum(s == 1 for s in sizes) / len(sizes), 4) if sizes else None,
        share_commits_over_50_files=round(sum(s > 50 for s in sizes) / len(sizes), 4) if sizes else None,
        share_changes_generated=round(one('SELECT AVG(generated) FROM changes') or 0, 4),
        share_squash_subjects=share(sum(bool(re.search(r'\(#\d+\)\s*$', m.split('\n')[0])) for m in msgs)),
        share_merge_pull_request=share(sum(m.startswith('Merge pull request #') for m in msgs)),
        share_closing_words=share(sum(bool(re.search(r'\b(close[sd]?|fix(e[sd])?|resolve[sd]?) #\d+', m, re.I))
                                      for m in msgs)),
        files_now=len(files), languages_now=dict(sorted(langs.items(), key=lambda kv: -kv[1])[:10]),
        share_test_files_now=round(sum(bool(TEST.search(p)) for p in files) / len(files), 4) if files else None)


def missing(db):
    """Every gap with its cause, by column. No row is dropped for a gap; this is where gaps are counted."""
    st = Store(db)
    c = st.db
    rows = []
    add = lambda table, column, cause, k, of: rows.append(dict(table=table, column=column, cause=cause, n=k, of=of))
    n_changes = c.execute('SELECT COUNT(*) FROM changes').fetchone()[0]
    add('changes', 'added/removed', 'binary content',
        c.execute("SELECT COUNT(*) FROM changes WHERE added IS NULL AND '160000' NOT IN (old_mode, new_mode)")
        .fetchone()[0], n_changes)
    add('changes', 'content', 'submodule (another repository)',
        c.execute("SELECT COUNT(*) FROM changes WHERE '160000' IN (old_mode, new_mode)").fetchone()[0], n_changes)
    add('changes', 'file_id', 'path never reached the main line',
        c.execute('SELECT COUNT(*) FROM changes WHERE file_id < 0').fetchone()[0], n_changes)
    n_parses = c.execute('SELECT COUNT(*) FROM parses').fetchone()[0]
    for depth, lang, k in c.execute("SELECT depth, CASE WHEN depth = 'none' THEN 'any' ELSE lang END, COUNT(*) "
                                    "FROM parses WHERE depth IN ('none', 'failed', 'pattern') GROUP BY 1, 2"):
        cause = dict(none='no parser for the language', failed='parser refused the content',
                     pattern='read by pattern only, no parser installed')[depth]
        add('facts', 'all', '%s (%s)' % (cause, lang), k, n_parses)
    for lang, k in c.execute("SELECT lang, COUNT(*) FROM parses WHERE error IS NOT NULL "
                             "AND depth NOT IN ('none', 'failed', 'pattern') GROUP BY lang"):
        add('facts', 'some', 'parsed, with an error noted; facts kept (%s)' % lang, k, n_parses)
    if st.ml_tree:
        st.tree_info(st.ml_tree[-1])
        n_res = c.execute('SELECT COUNT(*) FROM resolutions WHERE tree=?', (st.ml_tree[-1],)).fetchone()[0]
        for reason, k in c.execute('SELECT reason, COUNT(*) FROM resolutions WHERE tree=? AND target IS NULL '
                                   'GROUP BY reason', (st.ml_tree[-1],)):
            add('resolutions (latest tree)', 'target', reason, k, n_res)
    for table in ('pull_requests', 'issues', 'issue_versions', 'links', 'error_texts'):
        if not c.execute('SELECT COUNT(*) FROM %s' % table).fetchone()[0]:
            add(table, 'all', 'host not fetched (needs a token and the owner\'s word)', 0, 0)
    if c.execute('SELECT COUNT(*) FROM repository WHERE inclusion_prob IS NULL').fetchone()[0]:
        add('repository', 'cluster/stratum/inclusion_prob', 'draw not run (needs the event-archive list)', 1, 1)
    return rows
