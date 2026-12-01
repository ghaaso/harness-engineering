"""The loader: builds each question from the store as of its asking time, and serves nothing dated later.

Decisions 6 (time), 8 (the change question), 9 (the commit-message tier) and 14 (what a model is handed).
Tiers are kept apart: every example names its tier ('merge', 'commit', 'commit_message') and no function pools them.
"""
import bisect
import posixpath
import random
import re
import sqlite3

from store import ZERO, Lineage, lang_of

PARSED = ('python', 'javascript', 'typescript')
TEST = re.compile(r'(^|/)(tests?|__tests__)/|(^|/)(test_[^/]*\.py|[^/]*_test\.py|conftest\.py'
                  r'|[^/]*\.(test|spec)\.[cm]?[jt]sx?)$')
TEST_SUBJECT = [re.compile(p) for p in (r'^test_(.+)\.py$', r'^(.+)_test\.py$', r'^(.+)\.(test|spec)\.[cm]?[jt]sx?$')]
JS_TRY = ('', '.ts', '.tsx', '.js', '.jsx', '.mjs', '.cjs', '.d.ts',
          '/index.ts', '/index.tsx', '/index.js', '/index.jsx')
# TypeScript's ESM rule: './x.js' names the source x.ts when no x.js exists (and .jsx -> .tsx, .mjs -> .mts, ...).
JS_SWAP = {'.js': ('.ts', '.tsx', '.d.ts'), '.jsx': ('.tsx',), '.mjs': ('.mts', '.d.mts'), '.cjs': ('.cts', '.d.cts')}
CODE_LINKS = ('import', 'test_import', 'test_name', 'test_name_ambiguous', 'reference', 'reference_ambiguous',
              'path_mention', 'folder')
# Right files a ranking can find: they are among the files alive at the asking time. 'new' and 'not_alive' are
# labels too, of their own kinds, but no candidate can stand for them.
RANKED = ('alive', 'deleted')
SEED_KEYS = ('path', 'old_path', 'status', 'old_blob', 'new_blob', 'added', 'removed')


def label_kind(ch, files):
    p = ch['old_path'] or ch['path']
    if ch['status'] in 'AC':
        return 'new'
    if p not in files:
        return 'not_alive'
    return 'deleted' if ch['status'] == 'D' else 'alive'


class LeakError(AssertionError):
    pass


def assert_before(times, t, what):
    """The loader's own check: every fact served for a question is dated strictly before its asking time."""
    late = [x for x in times if x is None or x >= t]
    if late:
        raise LeakError('%s: %d facts dated at or after the asking time %d' % (what, len(late), t))


def stem(path):
    return posixpath.basename(path).split('.')[0]


def test_subject(path):
    b = posixpath.basename(path)
    for pat in TEST_SUBJECT:
        m = pat.match(b)
        if m:
            return m.group(1)
    return None


def resolve_py(importer, value, paths, names):
    mod, _, name = value.partition(':')
    level = len(mod) - len(mod.lstrip('.'))
    mod = mod[level:]
    full = (mod + '.' + name if mod else name) if name and name != '*' else ''
    tries = [n for n in (full, mod) if n]
    d = posixpath.dirname(importer)
    d = d.split('/') if d else []
    if level:
        if level - 1 > len(d):
            return None, 'relative_beyond_root'
        roots = ['/'.join(d[:len(d) - (level - 1)])]
        tries.append('')  # `from . import x` where x is a name in the package's __init__.py
    else:
        roots = ['/'.join(d[:k]) for k in range(len(d) + 1)]  # shortcut: each folder above the importer may be a source root
    for root in roots:
        for n in tries:
            rel = n.replace('.', '/')
            for cand in ((rel + '.py', rel + '/__init__.py', rel + '.pyi') if rel else ('__init__.py',)):
                p = posixpath.join(root, cand) if root else cand
                if p in paths:
                    return p, None
    if level:
        return None, 'relative_not_found'
    return None, 'missing_in_tree' if (mod or name).split('.')[0] in names else 'external'


def resolve_js(importer, spec, paths):
    spec = spec.split('?')[0]
    if spec.startswith('.'):
        base = posixpath.normpath(posixpath.join(posixpath.dirname(importer), spec))
        if base.startswith('..'):
            return None, 'relative_beyond_root'
        for e in JS_TRY:
            if base + e in paths:
                return base + e, None
        stem, ext = posixpath.splitext(base)
        for e in JS_SWAP.get(ext, ()):
            if stem + e in paths:
                return stem + e, None
        return None, 'relative_not_found'
    if spec.startswith(('@/', '~/')):
        return None, 'alias_unresolved'  # shortcut: tsconfig `paths` are not read yet
    return None, 'package'


def resolve(importer, value, paths, names):
    if lang_of(importer) == 'python':
        return resolve_py(importer, value, paths, names)
    return resolve_js(importer, value, paths)


class Store:
    def __init__(self, db):
        self.db = sqlite3.connect(db, timeout=60)
        self._trees = {}
        ml = self.db.execute('SELECT visible_time, tree FROM commits WHERE mainline_seq IS NOT NULL '
                             'ORDER BY mainline_seq').fetchall()
        self.ml_vt = [r[0] for r in ml]
        self.ml_tree = [r[1] for r in ml]
        self.lineage = Lineage(self.db.execute('SELECT * FROM lineage').fetchall())
        self._info = {}
        self._recency = (None, None)

    def state_before(self, t):
        """The last main-line step that became visible strictly before t; -1 if none."""
        return bisect.bisect_left(self.ml_vt, t) - 1

    def _subtree(self, tree):
        if tree not in self._trees:
            out = []
            rows = self.db.execute('SELECT name, mode, child FROM tree_entries WHERE tree=?', (tree,)).fetchall()
            for name, mode, child in rows:
                if mode == '40000':
                    out.extend((name + '/' + p, b) for p, b in self._subtree(child))
                elif mode != '160000':
                    out.append((name, child))
            if len(self._trees) > 4096:
                self._trees.clear()
            self._trees[tree] = tuple(out)
        return self._trees[tree]

    def files(self, tree):
        return dict(self._subtree(tree)) if tree else {}

    def blob_facts(self, pairs):
        """{(blob, lang): {kind: set(values)}} for the given (blob, lang) pairs; comments left out.
        Read only: a write here would open a transaction that holds the store locked."""
        pairs, out = set(pairs), {}
        blobs = sorted({b for b, _ in pairs})
        for i in range(0, len(blobs), 500):
            chunk = blobs[i:i + 500]
            for b, l, k, v in self.db.execute("SELECT blob, lang, kind, value FROM facts WHERE kind != 'comment' "
                                              "AND blob IN (%s)" % ','.join('?' * len(chunk)), chunk):
                if (b, l) in pairs:
                    out.setdefault((b, l), {}).setdefault(k, set()).add(v)
        return out

    def tree_info(self, tree):
        """What one tree knows: its files, their parsed facts, imports resolved (stored, keyed by tree), who defines
        and who uses each name, and the subject of each test file."""
        if tree in self._info:
            return self._info[tree]
        files = self.files(tree)
        by_pair = {}
        for p, b in files.items():
            if lang_of(p) in PARSED:
                by_pair.setdefault((b, lang_of(p)), []).append(p)
        facts = {}
        for pair, f in self.blob_facts(by_pair).items():
            for p in by_pair[pair]:
                facts[p] = f
        if tree and not self.db.execute('SELECT 1 FROM resolved_trees WHERE tree=?', (tree,)).fetchone():
            names = {seg for p in files for seg in p.split('/')} | {stem(p) for p in files}
            rows = [(tree, p, v) + resolve(p, v, files, names) for p, f in facts.items() for v in f.get('import', ())]
            self.db.executemany('INSERT INTO resolutions VALUES (?,?,?,?,?)', rows)
            self.db.execute('INSERT INTO resolved_trees VALUES (?)', (tree,))
            self.db.commit()
        imports_in = {}
        for p, target in self.db.execute('SELECT path, target FROM resolutions WHERE tree=? AND target IS NOT NULL',
                                         (tree,)):
            imports_in.setdefault(target, set()).add(p)
        definers, users, subjects = {}, {}, {}
        for p, f in facts.items():
            for n in f.get('define', ()):
                definers.setdefault(n, set()).add(p)
            for n in f.get('use', ()):
                users.setdefault(n, set()).add(p)
        for p in files:
            if not TEST.search(p):
                subjects.setdefault(stem(p), set()).add(p)
        info = dict(tree=tree, files=files, facts=facts, imports_in=imports_in, definers=definers, users=users,
                    subjects=subjects, names={seg for p in files for seg in p.split('/')} | set(subjects))
        if len(self._info) >= 4:
            self._info.pop(next(iter(self._info)))
        self._info[tree] = info
        return info

    def last_change(self, t):
        """{file_id: when it last changed} over units visible before t."""
        if self._recency[0] != t:
            rows = self.db.execute('SELECT ch.file_id, MAX(c.visible_time) FROM changes ch JOIN commits c '
                                   'ON c.sha = ch.sha WHERE c.visible_time < ? AND c.n_parents <= 1 '
                                   'AND ch.parent_idx = 0 GROUP BY ch.file_id', (t,)).fetchall()
            assert_before([r[1] for r in rows], t, 'recency')
            self._recency = (t, dict(rows))
        return self._recency[1]

    def asking_time(self, sha):
        """When the question is put: the commit's author time, or its arrival if git dates the authoring later."""
        at, vt = self.db.execute('SELECT author_time, visible_time FROM commits WHERE sha=?', (sha,)).fetchone()
        return min(at, vt)

    def change_units(self):
        """Units of the change question's commit tier: commits that are not merges and change two or more paths."""
        return [r[0] for r in self.db.execute(
            'SELECT c.sha FROM commits c JOIN changes ch ON ch.sha = c.sha AND ch.parent_idx = 0 '
            'WHERE c.n_parents <= 1 GROUP BY c.sha HAVING COUNT(*) >= 2 ORDER BY c.visible_time, c.sha')]

    def unit_changes(self, sha):
        cols = ('path', 'old_path', 'status', 'old_blob', 'new_blob', 'added', 'removed', 'generated')
        return [dict(zip(cols, r)) for r in self.db.execute(
            'SELECT %s FROM changes WHERE sha=? AND parent_idx=0 ORDER BY path' % ', '.join(cols), (sha,))]

    def examples(self, sha, max_seeds=None):
        """Commit tier: each changed file in turn, with its diff, asks for the others. The unit weighs one, split
        over its examples. With max_seeds, a random sample of the starting files (fixed by the unit's sha) stands
        for a larger unit, so a commit of 6,000 files costs no more than one of max_seeds."""
        t, chs = self.asking_time(sha), self.unit_changes(sha)
        ks = range(len(chs))
        if max_seeds and len(chs) > max_seeds:
            ks = sorted(random.Random(sha).sample(ks, max_seeds))
        exs = [self.example(sha, t, [chs[k]], chs[:k] + chs[k + 1:], 'commit') for k in ks]
        for e in exs:
            e['weight'] = 1 / len(exs)
        return exs

    def merge_units(self):
        """Merge tier, from git alone: each merge on the main line with the commits that reached the main line
        through it, merges inside the branch left out. [(merge sha, [member shas])], in main-line order."""
        members = {}
        for seq, sha in self.db.execute('SELECT arrived_seq, sha FROM commits WHERE mainline_seq IS NULL '
                                        'AND n_parents <= 1'):
            members.setdefault(seq, []).append(sha)
        return [(m, sorted(members.get(seq, ()))) for m, seq in self.db.execute(
            'SELECT sha, mainline_seq FROM commits WHERE n_parents > 1 AND mainline_seq IS NOT NULL '
            'ORDER BY mainline_seq')]

    def merge_order(self, members):
        """The unit's commits by author time (rewriting a branch resets commit times, not author times), and
        whether that order contradicts the parent links, which marks a rewritten branch."""
        rows = {r[0]: r[1:] for r in self.db.execute(
            'SELECT sha, author_time, commit_time FROM commits WHERE sha IN (%s)' % ','.join('?' * len(members)),
            members)}
        order = sorted(members, key=lambda s: (rows[s][0], rows[s][1], s))
        rewritten = any(rows[p][0] > rows[c][0] for c, p in self.db.execute(
            'SELECT sha, parent FROM parents WHERE sha IN (%s)' % ','.join('?' * len(members)), members) if p in rows)
        return order, rewritten

    def merge_example(self, merge, members):
        """Merge tier of the change question (decision 8, first tier): the branch's first commit, with its diff,
        asks for the files its later commits touch. None if the branch has fewer than two commits. The unit weighs
        one. `members` is passed in, so the question can be rebuilt from a store cut before the merge."""
        if len(members) < 2:
            return None
        order, rewritten = self.merge_order(members)
        seeds = self.unit_changes(order[0])
        seen = {p for ch in seeds for p in (ch['path'], ch['old_path']) if p}
        later = []
        for c in order[1:]:
            for ch in self.unit_changes(c):
                if ch['path'] in seen or (ch['old_path'] or ch['path']) in seen:
                    continue
                seen.update(p for p in (ch['path'], ch['old_path']) if p)
                later.append(ch)  # a file's first change in the branch decides its kind (new, deleted, alive)
        ex = self.example(merge, self.asking_time(order[0]), seeds, later, 'merge')
        ex['weight'] = 1
        ex['flags'] = dict(rewritten=rewritten, commits=len(members), first_commit=order[0])
        return ex

    def example(self, unit, t, seeds, others, tier):
        """One question: the `seeds` (changes known at asking time t) ask for the files of `others`, against the
        main line as it stood strictly before t. Every fact used is asserted to be dated before t."""
        s = self.state_before(t)
        if s >= 0:
            assert_before([self.ml_vt[s]], t, 'tree')
        info = self.tree_info(self.ml_tree[s] if s >= 0 else None)
        files = info['files']
        seed_paths = {ch['old_path'] or ch['path'] for ch in seeds}  # where the seeds lived before the change
        seed_fids = {self.lineage.lookup(p, s) for p in seed_paths if p in files} - {None}
        labels = [dict(path=ch['old_path'] or ch['path'], status=ch['status'], generated=ch['generated'],
                       kind=label_kind(ch, files)) for ch in others]

        events = {}
        if seed_fids:
            for e, vt, fid in self.db.execute(
                    'SELECT c.sha, c.visible_time, o.file_id FROM changes ch JOIN commits c ON c.sha = ch.sha '
                    'JOIN changes o ON o.sha = ch.sha AND o.parent_idx = 0 WHERE ch.file_id IN (%s) '
                    'AND ch.parent_idx = 0 AND c.n_parents <= 1 AND c.visible_time < ?'
                    % ','.join('?' * len(seed_fids)), (*seed_fids, t)):
                events.setdefault(e, [vt, set()])[1].add(fid)
        assert_before([v[0] for v in events.values()], t, 'events')
        co, co_n = {}, {}
        for vt, fids in events.values():
            k = len(fids & seed_fids)  # one-over-(n-1) per seed the earlier change shared with the candidate
            for f in fids - seed_fids:
                co[f] = co.get(f, 0) + k / (len(fids) - 1)
                co_n[f] = co_n.get(f, 0) + 1
        recency = self.last_change(t)

        links = {}
        for ch in seeds:
            for p, kinds in self.seed_links(info, ch, ch['old_path'] or ch['path']).items():
                links.setdefault(p, set()).update(kinds)
        seed_dirs = {posixpath.dirname(p) for p in seed_paths}
        cands = []
        for p, b in files.items():
            if p in seed_paths:
                continue
            fid = self.lineage.lookup(p, s)
            kinds = set(links.get(p, ()))
            if posixpath.dirname(p) in seed_dirs:
                kinds.add('folder')
            if co_n.get(fid):
                kinds.add('cochange')
            last = recency.get(fid)
            cands.append(dict(path=p, blob=b, cochange=co.get(fid, 0.0), cochange_n=co_n.get(fid, 0),
                              age=None if last is None else t - last, links=sorted(kinds)))
        return dict(unit=unit, tier=tier, asking_time=t, state=s, weight=None, n_files_in_unit=len(seeds) + len(others),
                    seeds=[{key: ch[key] for key in SEED_KEYS} for ch in seeds],
                    events=sorted((dict(age=t - vt, n_files=len(f)) for vt, f in events.values()),
                                  key=lambda e: e['age']),
                    labels=labels, candidates=cands,
                    missing=dict(no_main_line_yet=s < 0, seed_not_alive=not seed_fids,
                                 seed_unparsed=all(lang_of(ch['path']) not in PARSED for ch in seeds)))

    def seed_links(self, info, seed, seed_path):
        """{candidate path: [link kinds]} from the seed by code: imports, tests, names, path strings."""
        files, out = info['files'], {}

        def add(p, kind):
            if p in files and p != seed_path:
                out.setdefault(p, set()).add(kind)
        lang = lang_of(seed['path'])
        # The seed's old content is in the tree; its new content is the question itself. Both are known at asking.
        pairs = {(b, lang) for b in (seed['old_blob'], seed['new_blob']) if b != ZERO}
        f = {}
        for v in self.blob_facts(pairs).values():
            for kind, vals in v.items():
                f.setdefault(kind, set()).update(vals)
        is_test = bool(TEST.search(seed_path))
        targets = {resolve(seed['path'], v, files, info['names'])[0] for v in f.get('import', ())} - {None}
        for p in targets | info['imports_in'].get(seed_path, set()):
            add(p, 'test_import' if is_test or TEST.search(p) else 'import')
        subj = test_subject(seed_path)
        if subj:
            for p in info['subjects'].get(subj, ()):
                add(p, 'test_name' if len(info['subjects'][subj]) == 1 else 'test_name_ambiguous')
        elif not is_test:
            tests = [p for p in files if test_subject(p) == stem(seed_path)]
            for p in tests:
                add(p, 'test_name' if len(info['subjects'].get(stem(seed_path), ())) <= 1 else 'test_name_ambiguous')
        for n in f.get('use', ()):
            ds = info['definers'].get(n, set()) - {seed_path}
            for p in ds:
                add(p, 'reference' if len(ds) == 1 else 'reference_ambiguous')
        for n in f.get('define', ()):
            others = info['definers'].get(n, set()) - {seed_path}
            for p in info['users'].get(n, ()):
                add(p, 'reference_ambiguous' if others else 'reference')
        for s in f.get('path', ()):
            s = s.lstrip('./')
            hits = [p for p in files if p == s or p.endswith('/' + s)] if s else []
            for p in hits:
                add(p, 'path_mention')
        return out

    def message_question(self, sha):
        """Task-words question, weakest tier (marked): the full commit message, written after the change, asks for
        the commit's files. Never pooled with the issue tier."""
        t = self.asking_time(sha)
        s = self.state_before(t)
        msg = self.db.execute('SELECT message FROM commits WHERE sha=?', (sha,)).fetchone()[0]
        files = self.files(self.ml_tree[s] if s >= 0 else None)
        return dict(unit=sha, tier='commit_message', asking_time=t, text=msg, labels=[
            dict(path=ch['old_path'] or ch['path'], status=ch['status'], kind=label_kind(ch, files))
            for ch in self.unit_changes(sha)])
