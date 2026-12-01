"""Self-test on small made-up repositories (synthetic data, built in a temporary folder and never kept): a branch
merged late, a rename, a bot, binary and broken content, a two-commit branch; and clones that must be refused.

Run: python3.12 work/data-model/test_dm.py
"""
import contextlib
import io
import json
import os
import shutil
import sqlite3
import subprocess
import sys
import tempfile
import unittest

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))

import checks  # noqa: E402
import counts  # noqa: E402
import dm  # noqa: E402
import store  # noqa: E402
from loader import LeakError, Store, assert_before, resolve_js  # noqa: E402

T0 = 1_000_000_000
FILES = {
    'pkg/__init__.py': '',
    'pkg/a.py': 'def foo():\n    return 1\n',
    'pkg/b.py': 'from pkg.a import foo\nimport os\n\n\ndef bar():\n    return foo()\n',
    'tests/test_a.py': 'import pkg.a\n\n\ndef test_foo():\n    assert pkg.a.foo() == 1\n',
    'web/x.ts': "import { y } from './y';\nexport const x = y;\n",
    'web/y.ts': 'export const y = 1;\n',
    'package-lock.json': '{}\n',
    'README.md': 'hello\n',
}
MIT = 'MIT License\n\nPermission is hereby granted, free of charge, to any person obtaining a copy\n'


def plain_git(*args, cwd=None):
    env = dict(os.environ, GIT_CONFIG_GLOBAL=os.devnull, GIT_CONFIG_NOSYSTEM='1')
    return subprocess.run(['git', *args], cwd=cwd, env=env, check=True, capture_output=True).stdout


class Repo:
    def __init__(self, path):
        self.path = path
        os.makedirs(path)
        self.git('init', '-q', '-b', 'main')

    def git(self, *args, when=T0, who=('Ann', 'Ann@Example.com')):
        env = dict(os.environ, GIT_CONFIG_GLOBAL=os.devnull, GIT_CONFIG_NOSYSTEM='1',
                   GIT_AUTHOR_NAME=who[0], GIT_AUTHOR_EMAIL=who[1], GIT_AUTHOR_DATE='%d +0000' % when,
                   GIT_COMMITTER_NAME='Cy', GIT_COMMITTER_EMAIL='cy@example.com', GIT_COMMITTER_DATE='%d +0000' % when)
        return subprocess.run(['git', '-C', self.path, *args], env=env, check=True, capture_output=True).stdout

    def write(self, files):
        for p, text in files.items():
            full = os.path.join(self.path, p)
            if text is None:
                os.remove(full)
                continue
            os.makedirs(os.path.dirname(full) or self.path, exist_ok=True)
            with open(full, 'wb') as f:
                f.write(text if isinstance(text, bytes) else text.encode())

    def commit(self, msg, files=None, when=T0, **kw):
        self.write(files or {})
        self.git('add', '-A', when=when)
        self.git('commit', '-q', '-m', msg, when=when, **kw)
        return self.git('rev-parse', 'HEAD').decode().strip()


def make_toy(path):
    """The made-up history every test reads. Returns the repo and its commits by name."""
    r, c = Repo(path), {}
    c['c1'] = r.commit('first', dict(FILES, **{'bin.dat': b'\x00\x01binary'}), when=T0)
    c['c2'] = r.commit('a and b', {'pkg/a.py': 'def foo():\n    return 2\n',
                                   'pkg/b.py': FILES['pkg/b.py'] + '\n\nX = 1\n',
                                   'pkg/broken.py': 'def (\n'}, when=T0 + 100)
    r.git('checkout', '-q', '-b', 'feature')
    c['c3'] = r.commit('feature work', {'pkg/a.py': 'def foo():\n    return 3\n',
                                        'tests/test_a.py': FILES['tests/test_a.py'] + '\n# more\n'}, when=T0 + 200)
    r.git('checkout', '-q', 'main')
    r.git('mv', 'pkg/b.py', 'pkg/bee.py', when=T0 + 300)
    c['c4'] = r.commit('rename b', when=T0 + 300)
    r.git('merge', '-q', '--no-ff', '-m', 'merge feature', 'feature', when=T0 + 400)
    c['c5'] = r.git('rev-parse', 'HEAD').decode().strip()
    c['c6'] = r.commit('bump', {'package-lock.json': '{"a": 1}\n', 'README.md': 'hi\n', 'LICENSE': MIT},
                       when=T0 + 500, who=('dependabot[bot]', 'support@github.com'))
    r.git('checkout', '-q', '-b', 'feature2')
    c['c7'] = r.commit('y first', {'web/y.ts': 'export const y = 2;\n'}, when=T0 + 600)
    c['c8'] = r.commit('then x, z and no bin\n\nThe body, which the old extractor never read.',
                       {'web/x.ts': "import { y } from './y';\nexport const x = y + 1;\n",
                                                'web/z.ts': 'export const z = 2;\n', 'bin.dat': None}, when=T0 + 700)
    r.git('checkout', '-q', 'main')
    r.git('merge', '-q', '--no-ff', '-m', 'Merge pull request #7 from ann/feature2', 'feature2', when=T0 + 800)
    c['c9'] = r.git('rev-parse', 'HEAD').decode().strip()
    return r, c


def snapshot(path):
    """Every file under a folder with its size and modification time, to prove nothing was written there."""
    out = {}
    for root, _, names in os.walk(path):
        for n in names:
            st = os.stat(os.path.join(root, n))
            out[os.path.join(root, n)] = (st.st_size, st.st_mtime_ns)
    return out


class PipelineTest(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.tmp = tempfile.TemporaryDirectory()
        cls.repo, c = make_toy(os.path.join(cls.tmp.name, 'repo'))
        for k, v in c.items():
            setattr(cls, k, v)
        cls.db = os.path.join(cls.tmp.name, 'store.db')
        store.build(cls.repo.path, cls.db, 'main', repo_id='toy', key_file=os.path.join(cls.tmp.name, 'key'),
                    data_kind='synthetic')
        cls.conn = sqlite3.connect(cls.db)
        cls.st = Store(cls.db)

    @classmethod
    def tearDownClass(cls):
        cls.tmp.cleanup()

    def one(self, sql, *a):
        return self.conn.execute(sql, a).fetchone()

    def test_branch_commit_is_visible_only_from_its_merge(self):
        self.assertEqual(self.one('SELECT mainline_seq, visible_time FROM commits WHERE sha=?', self.c3),
                         (None, T0 + 400))
        self.assertEqual(self.st.asking_time(self.c3), T0 + 200)
        self.assertEqual(self.st.state_before(T0 + 200), 1)  # main after c2; the rename at T0+300 is later

    def test_rename_keeps_file_identity(self):
        status, old, fid = self.one('SELECT status, old_path, file_id FROM changes WHERE sha=? AND path=?',
                                    self.c4, 'pkg/bee.py')
        self.assertEqual((status, old), ('R', 'pkg/b.py'))
        self.assertEqual(fid, self.one('SELECT file_id FROM changes WHERE sha=? AND path=?', self.c1, 'pkg/b.py')[0])

    def test_flags_and_no_author_text(self):
        self.assertEqual(self.one('SELECT is_bot FROM commits WHERE sha=?', self.c6)[0], 1)
        self.assertEqual(self.one('SELECT generated FROM changes WHERE sha=? AND path=?',
                                  self.c6, 'package-lock.json')[0], 1)
        self.assertEqual(self.one('SELECT added FROM changes WHERE sha=? AND path=?', self.c1, 'bin.dat')[0], None)
        self.assertEqual(self.one("SELECT depth FROM parses p JOIN changes c ON c.new_blob = p.blob "
                                  "WHERE c.path = 'pkg/broken.py'")[0], 'failed')
        dump = '\n'.join(self.conn.iterdump()).lower()
        self.assertNotIn('ann@example.com', dump)

    def test_source_names_the_exact_commit_and_kind(self):
        sha, ref, kind, data_kind, v = self.one('SELECT main_sha, main_ref, ref_kind, data_kind, validation FROM source')
        self.assertEqual((sha, ref, kind, data_kind), (self.c9, 'main', 'local branch', 'synthetic'))
        self.assertTrue(json.loads(v)['ok'])
        self.assertEqual(self.one('SELECT licence FROM repository')[0], 'MIT (LICENSE)')
        with self.assertRaises(sqlite3.IntegrityError):  # an error row must name its tier
            self.conn.execute("INSERT INTO error_texts(id, tier) VALUES ('x', 'mixed')")

    def test_example_reads_only_the_past(self):
        ex = next(e for e in self.st.examples(self.c3) if e['seeds'][0]['path'] == 'pkg/a.py')
        cands = {c['path']: c for c in ex['candidates']}
        self.assertIn('pkg/b.py', cands)
        self.assertNotIn('pkg/bee.py', cands)  # renamed after the asking time
        self.assertEqual([l['path'] for l in ex['labels']], ['tests/test_a.py'])
        self.assertEqual(len(ex['events']), 2)  # c1 and c2; not the merge, not the rename
        self.assertAlmostEqual(cands['pkg/b.py']['cochange'], 1 / 8 + 1 / 2)  # 1/(n-1) for c1 (9 files), c2 (3)
        self.assertTrue({'import', 'reference', 'cochange', 'folder'} <= set(cands['pkg/b.py']['links']))
        self.assertTrue({'test_import', 'test_name'} <= set(cands['tests/test_a.py']['links']))
        with self.assertRaises(LeakError):
            assert_before([T0 + 200], T0 + 200, 'test')

    def test_merge_tier_first_commit_asks_for_the_rest(self):
        units = dict(self.st.merge_units())
        self.assertEqual(units[self.c5], [self.c3])  # one commit: no merge-tier question
        self.assertEqual(sorted(units[self.c9]), sorted([self.c7, self.c8]))
        self.assertIsNone(self.st.merge_example(self.c5, units[self.c5]))
        ex = self.st.merge_example(self.c9, units[self.c9])
        self.assertEqual((ex['tier'], ex['asking_time'], ex['weight']), ('merge', T0 + 600, 1))
        self.assertEqual([s['path'] for s in ex['seeds']], ['web/y.ts'])
        self.assertEqual({l['path']: l['kind'] for l in ex['labels']},
                         {'web/x.ts': 'alive', 'web/z.ts': 'new', 'bin.dat': 'deleted'})
        cands = {c['path'] for c in ex['candidates']}
        self.assertNotIn('web/z.ts', cands)  # it does not exist yet
        self.assertIn('bin.dat', cands)
        self.assertEqual(ex['flags'], dict(rewritten=False, commits=2, first_commit=self.c7))

    def test_full_message_and_its_own_marked_tier(self):
        q = self.st.message_question(self.c8)
        self.assertEqual(q['tier'], 'commit_message')
        self.assertIn('The body, which the old extractor never read.', q['text'])
        self.assertEqual({l['path']: l['kind'] for l in q['labels']},
                         {'web/x.ts': 'alive', 'web/z.ts': 'new', 'bin.dat': 'deleted'})

    def test_resolution_in_latest_tree(self):
        self.st.tree_info(self.st.ml_tree[-1])
        res = {(p, v): (t, r) for p, v, t, r in self.conn.execute(
            'SELECT path, value, target, reason FROM resolutions WHERE tree=?', (self.st.ml_tree[-1],))}
        self.assertEqual(res[('pkg/bee.py', 'pkg.a:foo')], ('pkg/a.py', None))
        self.assertEqual(res[('pkg/bee.py', 'os')], (None, 'external'))
        self.assertEqual(res[('web/x.ts', './y')], ('web/y.ts', None))

    def test_js_import_names_its_ts_source(self):
        paths = {'src/a.ts', 'src/b.tsx', 'src/c.js', 'src/c.ts', 'src/d.mts'}
        self.assertEqual(resolve_js('src/x.ts', './a.js', paths), ('src/a.ts', None))
        self.assertEqual(resolve_js('src/x.ts', './b.js', paths), ('src/b.tsx', None))
        self.assertEqual(resolve_js('src/x.ts', './b.jsx', paths), ('src/b.tsx', None))
        self.assertEqual(resolve_js('src/x.ts', './c.js', paths), ('src/c.js', None))  # a real .js file wins
        self.assertEqual(resolve_js('src/x.ts', './d.mjs', paths), ('src/d.mts', None))
        self.assertEqual(resolve_js('src/x.ts', './e.js', paths), (None, 'relative_not_found'))

    def test_loss_and_leak_checks_pass(self):
        loss = checks.loss_test(self.db, self.repo.path, n=100)
        self.assertTrue(loss['ok'], loss['fails'])
        self.assertTrue(loss['complete']['ok'])
        self.assertEqual(loss['complete']['commits']['store'], 9)
        self.assertGreater(loss['diffs_rebuilt'], 10)
        leak = checks.leak_tests(self.db, n=10)
        self.assertTrue(leak['ok'], leak['fails'])
        self.assertEqual((leak['merge']['units_tested'], leak['merge']['planted']), (1, 1))
        self.assertGreater(leak['commit']['planted'], 0)

    def test_loss_check_catches_a_lost_change(self):
        broken = os.path.join(self.tmp.name, 'lost.db')
        checks.shutil.copy(self.db, broken)
        c = sqlite3.connect(broken)
        c.execute('DELETE FROM changes WHERE sha=? AND path=?', (self.c2, 'pkg/b.py'))
        c.commit()
        self.assertFalse(checks.loss_test(broken, self.repo.path, n=100)['ok'])

    def test_loss_check_catches_lost_content(self):
        broken = os.path.join(self.tmp.name, 'lost-content.db')
        checks.shutil.copy(self.db, broken)
        c = sqlite3.connect(broken)
        c.execute("DELETE FROM blobs WHERE sha = (SELECT new_blob FROM changes WHERE path = 'README.md' "
                  "AND sha = ?)", (self.c6,))
        c.commit()
        whole = checks.complete(broken, self.repo.path)
        self.assertFalse(whole['ok'])
        self.assertEqual(len(whole['contents']['missing']), 1)

    def test_counts_and_scores_run(self):
        units = checks.tier_units(self.st, 'commit')
        c1 = counts.count1(counts.tier_exs(self.st, 'commit', units), counts.names_read(self.st))
        self.assertGreater(c1['all']['reached_by']['folder'], 0)
        m1 = counts.count1(counts.tier_exs(self.st, 'merge', checks.tier_units(self.st, 'merge')),
                           counts.names_read(self.st))
        self.assertEqual(m1['units'], 1)
        self.assertIsNone(m1['decision_5_refuted'])  # a TypeScript seed: names unread, so not testable
        self.assertIn('not testable', m1['decision_5_basis'])
        self.assertIsNotNone(c1['decision_5_refuted'])  # Python seeds: testable
        for kind in ('alive', 'deleted', 'new'):
            self.assertAlmostEqual(m1['right_files_by_kind'][kind], 1 / 3, places=3)
        c2 = counts.count2(self.st, {'.py', '.ts'}, 'test list')
        self.assertGreater(c2['changed_files_outside_endings']['share'], 0)
        self.assertEqual(c2['merged_branches']['with_2_or_more_commits'], 1)
        self.assertEqual(c2['merged_branches']['first_commit_touches_fewer_files_than_the_whole'], 1)
        self.assertEqual((c2['arrival_differs_from_commit_time']['n'],
                          c2['arrival_differs_from_commit_time']['branch_commits']), (3, 3))
        imports = counts.count3(self.st)['imports_now_by_language_and_outcome']
        self.assertEqual(sum(sum(v.values()) for v in imports.values()), 4)
        self.assertIn('recall@10', counts.score(counts.tier_exs(self.st, 'commit', units))['cochange'])
        av = counts.availability(self.st)
        self.assertEqual((av['tests']['test_files_now'], av['pull_requests']['distinct_numbers']), (1, 1))
        self.assertTrue(checks.describe(self.db)['merges'] == 2 and checks.missing(self.db))



TS_DIR = os.environ.get('DATA_MODEL_TS', os.path.expanduser('~/work-rc/campusmind-frontend/node_modules/typescript'))


@unittest.skipUnless(os.path.isfile(os.path.join(TS_DIR, 'lib', 'typescript.js')) and shutil.which('node'),
                     'no typescript package at %s (set DATA_MODEL_TS)' % TS_DIR)
class RenameScoreTest(unittest.TestCase):
    """Git's rename score is stored as git prints it, for renames only; an older store without it gets no guess."""

    @classmethod
    def setUpClass(cls):
        cls.tmp = tempfile.TemporaryDirectory()
        r = Repo(os.path.join(cls.tmp.name, 'repo'))
        edit = ''.join('edit line %d of a longer file\n' % i for i in range(20))
        r.commit('start', {'same.py': ''.join('same line %d stays as it is\n' % i for i in range(20)),
                           'edit.py': edit, 'swap.py': 'alpha line one\nbeta line two\ngamma line three\n',
                           'mod.py': 'x = 1\n', 'gone.py': 'y = 1\n'}, when=T0)
        r.git('mv', 'same.py', 'same2.py')
        r.git('mv', 'edit.py', 'edit2.py')
        r.git('mv', 'swap.py', 'swap2.py')
        cls.sha = r.commit('renames', {
            'edit2.py': edit.replace('edit line 0 ', 'EDIT line 0 ').replace('edit line 1 ', 'EDIT line 1 ')
                            .replace('edit line 2 ', 'EDIT line 2 '),
            'swap2.py': 'gamma line three\nalpha line one\nbeta line two\n',  # same lines, new order
            'mod.py': 'x = 2\n', 'gone.py': None, 'new.py': 'print("something else entirely")\n'}, when=T0 + 100)
        cls.repo = r
        cls.db = os.path.join(cls.tmp.name, 'store.db')
        store.build(r.path, cls.db, 'main', repo_id='renames', key_file=os.path.join(cls.tmp.name, 'key'),
                    data_kind='synthetic')
        cls.rows = {r[0]: tuple(r[1:]) for r in sqlite3.connect(cls.db).execute(
            'SELECT path, status, score, old_blob, new_blob FROM changes WHERE sha=?', (cls.sha,))}
        # git's own words, read without the store's parser: "<status>\t<path>[\t<path>]" per line
        cls.git_says = {l.split('\t')[-1]: l.split('\t')[0] for l in plain_git(
            'diff-tree', '-r', *store.DIFF_OPTS, '--name-status', cls.sha, cwd=r.path).decode().splitlines()[1:]}

    @classmethod
    def tearDownClass(cls):
        cls.tmp.cleanup()

    def test_scores_are_gits_own(self):
        self.assertEqual(self.git_says['same2.py'], 'R100')
        self.assertEqual(self.git_says['edit2.py'], 'R085')
        self.assertEqual(self.git_says['swap2.py'], 'R100')
        for p, st in self.git_says.items():
            status, score, _, _ = self.rows[p]
            self.assertEqual(status, st[0])
            self.assertEqual(score, int(st[1:]) if st[0] in 'RC' else None, p)

    def test_r100_with_changed_content_keeps_100(self):
        status, score, ob, nb = self.rows['swap2.py']
        self.assertEqual((status, score), ('R', 100))
        self.assertNotEqual(ob, nb)  # content changed, so content hashes alone would have said "edited"
        self.assertEqual(self.rows['same2.py'][1:2], (100,))
        self.assertEqual(self.rows['same2.py'][2], self.rows['same2.py'][3])

    def test_no_score_without_a_rename(self):
        for p, st in (('mod.py', 'M'), ('gone.py', 'D'), ('new.py', 'A')):
            self.assertEqual(self.rows[p][:2], (st, None))

    def test_loss_test_compares_the_score(self):
        loss = checks.loss_test(self.db, self.repo.path, n=10)
        self.assertTrue(loss['ok'], loss['fails'])
        self.assertEqual(loss['rename_score'], 'compared with git')
        broken = os.path.join(self.tmp.name, 'wrong-score.db')
        shutil.copy(self.db, broken)
        c = sqlite3.connect(broken)
        c.execute("UPDATE changes SET score = 99 WHERE path = 'swap2.py'")
        c.commit()
        self.assertFalse(checks.loss_test(broken, self.repo.path, n=10)['ok'])

    def test_older_store_without_the_field(self):
        old = os.path.join(self.tmp.name, 'old.db')
        shutil.copy(self.db, old)
        c = sqlite3.connect(old)
        c.execute('ALTER TABLE changes DROP COLUMN score')  # as built before the field existed
        c.commit()
        self.assertFalse(store.has_score(c))
        self.assertTrue(store.has_score(sqlite3.connect(self.db)))
        loss = checks.loss_test(old, self.repo.path, n=10)
        self.assertTrue(loss['ok'], loss['fails'])
        self.assertEqual(loss['rename_score'], 'not stored (store built before the field)')
        self.assertEqual(len(Store(old).unit_changes(self.sha)), 6)


class TsParserTest(unittest.TestCase):
    """JS and TS read by TypeScript's own parser: the same kinds of facts as Python, failures kept with a reason."""

    def test_facts(self):
        ts = store.ts_parser(TS_DIR)
        res = store.parse_js_ts([
            ("import { y } from './y';\nimport type { T } from \"../types/t\";\nconst z = require('lib/z');\n"
             "// note\nexport function makeThing(a: T) { return helper.compute(a) + y; }\nconst x = <any>z;\n"
             "export const config = { file: 'src/data/file.json' };\n", 'ts'),
            ("exports.legacy = 1;\nconst el = <Widget size={2}/>;\nlazy = import('./pages/Home');\n", 'js'),
            ('export const = ;;(', 'ts')], ts)
        depth, error, facts = res[0]
        self.assertEqual((depth, error), (ts['depth'], None))  # the old-style cast parses as .ts, not .tsx
        for fact in (('import', './y'), ('import', '../types/t'), ('import', 'lib/z'), ('define', 'makeThing'),
                     ('define', 'x'), ('define', 'config'), ('use', 'helper'), ('use', 'compute'),
                     ('comment', '// note'), ('path', 'src/data/file.json')):
            self.assertIn(fact, facts)
        self.assertNotIn(('path', '../types/t'), facts)  # a module name is an import, not a path string
        self.assertNotIn(('use', 'makeThing'), facts)  # a declaration's own name is not a use
        self.assertNotIn(('use', 'file'), facts)  # nor is a property's key
        facts = res[1][2]
        for fact in (('define', 'legacy'), ('use', 'Widget'), ('import', './pages/Home')):
            self.assertIn(fact, facts)
        self.assertIn('syntax error', res[2][1])  # broken content: parsed as far as it goes, the error kept

    def test_store_with_parser(self):
        with tempfile.TemporaryDirectory() as tmp:
            repo, _ = make_toy(os.path.join(tmp, 'repo'))
            db = os.path.join(tmp, 'store.db')
            with contextlib.redirect_stderr(io.StringIO()):
                store.build(repo.path, db, 'main', key_file=os.path.join(tmp, 'key'), data_kind='synthetic',
                            ts_dir=TS_DIR)
            conn = sqlite3.connect(db)
            self.assertIn('typescript:', conn.execute('SELECT parser FROM source').fetchone()[0])
            self.assertEqual({d for (d,) in conn.execute("SELECT depth FROM parses WHERE lang = 'typescript'")},
                             {store.ts_parser(TS_DIR)['depth']})
            self.assertIn(('define', 'x'), set(conn.execute(
                "SELECT kind, value FROM facts f JOIN changes ch ON ch.new_blob = f.blob WHERE ch.path = 'web/x.ts'")))
            st = Store(db)
            self.assertEqual(counts.names_read(st), ('python', 'typescript'))
            m1 = counts.count1(counts.tier_exs(st, 'merge', checks.tier_units(st, 'merge')), counts.names_read(st))
            # The seed's names are read now; every right file here changed with it before, so still not testable.
            self.assertIn('names read: python, typescript', m1['decision_5_basis'])
            self.assertTrue(checks.loss_test(db, repo.path)['ok'])


class RepoHandlingTest(unittest.TestCase):
    """Clones that must be refused, refs that must be pinned, and folders that must never be written to."""

    @classmethod
    def setUpClass(cls):
        cls.tmp = tempfile.TemporaryDirectory()
        cls.src, c = make_toy(os.path.join(cls.tmp.name, 'src'))
        cls.head = c['c9']
        plain_git('-C', cls.src.path, 'config', 'uploadpack.allowfilter', 'true')
        cls.key = os.path.join(cls.tmp.name, 'key')

    @classmethod
    def tearDownClass(cls):
        cls.tmp.cleanup()

    def path(self, name):
        return os.path.join(self.tmp.name, name)

    def refused(self, clone, ref, fragment):
        v = store.validate(clone, ref)
        self.assertFalse(v['ok'])
        self.assertTrue(any(fragment in p for p in v['problems']), v['problems'])
        db = self.path('refused-%s.db' % fragment.split()[0])
        with self.assertRaises(SystemExit) as e:
            store.build(clone, db, ref, key_file=self.key)
        self.assertIn(fragment, str(e.exception))
        self.assertFalse(os.path.exists(db) or os.path.exists(db + '.part'))
        return v

    def test_unknown_ref_and_not_a_repo(self):
        self.refused(self.src.path, 'origin/nope', 'names no commit')
        os.makedirs(self.path('plain-folder'))
        self.refused(self.path('plain-folder'), 'main', 'not a git repository')

    def test_empty_repository(self):
        plain_git('init', '-q', '-b', 'main', self.path('empty'))
        self.refused(self.path('empty'), 'main', 'empty repository')

    def test_shallow_clone(self):
        plain_git('clone', '-q', '--depth', '1', 'file://' + self.src.path, self.path('shallow'))
        self.refused(self.path('shallow'), 'origin/main', 'shallow clone')

    def test_partial_clone_is_refused_and_nothing_is_fetched(self):
        plain_git('clone', '-q', '--no-checkout', '--filter=blob:none', 'file://' + self.src.path, self.path('partial'))
        missing = lambda: plain_git('-C', self.path('partial'), 'rev-list', '--objects', '--missing=print',
                                    'origin/main').count(b'\n?')
        before = missing()
        self.assertGreater(before, 0)
        v = self.refused(self.path('partial'), 'origin/main', 'partial clone')
        self.assertTrue(any('missing from the clone' in p for p in v['problems']))
        self.assertEqual(missing(), before)  # the source is a reachable remote, yet nothing was downloaded

    def test_missing_object_and_grafts(self):
        shutil.copytree(self.src.path, self.path('holed'))
        blob = plain_git('-C', self.path('holed'), 'rev-parse', '%s:README.md' % self.head).decode().strip()
        os.remove(os.path.join(self.path('holed'), '.git', 'objects', blob[:2], blob[2:]))
        self.refused(self.path('holed'), 'main', 'objects reachable from main are missing')
        shutil.copytree(self.src.path, self.path('grafted'))
        with open(os.path.join(self.path('grafted'), '.git', 'info', 'grafts'), 'w') as f:
            f.write(self.head + '\n')
        self.refused(self.path('grafted'), 'main', 'grafts')

    def test_remote_tracking_ref_is_pinned_and_the_clone_is_not_written(self):
        clone = self.path('full')
        plain_git('clone', '-q', 'file://' + self.src.path, clone)
        before = snapshot(clone)
        v = store.validate(clone, 'origin/main')
        self.assertTrue(v['ok'], v['problems'])
        self.assertEqual((v['facts']['ref_kind'], v['facts']['sha']), ('remote-tracking', self.head))
        self.assertTrue(v['facts']['origin_url'].startswith('file://'))
        db = self.path('full.db')
        store.build(clone, db, 'origin/main', repo_id='full', key_file=self.key, data_kind='synthetic')
        self.assertTrue(checks.loss_test(db, clone, n=20)['ok'])
        self.assertEqual(sqlite3.connect(db).execute('SELECT main_sha, ref_full FROM source').fetchone(),
                         (self.head, 'refs/remotes/origin/main'))
        self.assertEqual(snapshot(clone), before)  # nothing under the clone, .git included, was written

    def test_run_builds_each_repo_and_never_overwrites(self):
        out = self.path('runs')
        plain_git('clone', '-q', '--depth', '1', 'file://' + self.src.path, self.path('shallow-run'))
        args = ['run', out, '--repo', 'toy=%s@main' % self.src.path, '--repo', 'cut=%s@origin/main'
                % self.path('shallow-run'), '--key-file', self.key, '--data-kind', 'synthetic', '--units', '5']
        with contextlib.redirect_stdout(io.StringIO()):
            self.assertEqual(dm.main(args), 1)  # the shallow one is refused, so the run reports a failure
        made = snapshot(os.path.join(out, 'toy'))
        self.assertEqual(sorted(os.path.basename(p) for p in made if not os.path.basename(p).startswith('run-')),
                         ['check.json', 'count.json', 'score.json', 'store.db', 'validate.json'])
        self.assertFalse(os.path.exists(os.path.join(out, 'cut', 'validate.json')))
        with contextlib.redirect_stdout(io.StringIO()):
            dm.main(args)
        again = snapshot(os.path.join(out, 'toy'))
        self.assertEqual({p: again[p] for p in made}, made)  # every earlier output untouched
        logs = sorted(p for p in again if os.path.basename(p).startswith('run-'))
        with open(logs[-1]) as f:
            last = json.load(f)
        self.assertTrue(all(s.startswith('kept') for s in last['steps'].values()), last['steps'])
        self.assertTrue(last['clone_refs_unchanged'])
        with open(sorted(os.path.join(out, 'cut', f) for f in os.listdir(os.path.join(out, 'cut')))[-1]) as f:
            self.assertIn('shallow clone', json.load(f)['stopped'])
        self.assertIn('| Leak tests passed | — | yes |', dm.report(out))  # columns: cut, toy

    def test_run_stays_on_its_commit_when_the_ref_moves(self):
        moving = self.path('moving')
        shutil.copytree(self.src.path, moving)
        out = self.path('runs-moving')
        args = ['run', out, '--repo', 'm=%s@main' % moving, '--key-file', self.key, '--data-kind', 'synthetic',
                '--units', '5']
        with contextlib.redirect_stdout(io.StringIO()):
            self.assertEqual(dm.main(args), 0)
        r = Repo.__new__(Repo)  # the copied repository, without running `git init` again
        r.path = moving
        r.commit('a later commit', {'later.txt': 'x\n'}, when=T0 + 900)
        os.remove(os.path.join(out, 'm', 'count.json'))
        with contextlib.redirect_stdout(io.StringIO()):
            self.assertEqual(dm.main(args), 0)
        logs = sorted(f for f in os.listdir(os.path.join(out, 'm')) if f.startswith('run-'))
        with open(os.path.join(out, 'm', logs[-1])) as f:
            last = json.load(f)
        self.assertIn('has moved', last['note'])
        self.assertTrue(last['steps']['count.json'].startswith('made'))
        self.assertEqual(sqlite3.connect(os.path.join(out, 'm', 'store.db')).execute(
            'SELECT main_sha FROM source').fetchone()[0], self.head)


if __name__ == '__main__':
    unittest.main()
