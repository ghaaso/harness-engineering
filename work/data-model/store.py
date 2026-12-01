"""The derived store: one time-stamped fact per row, rebuilt from a git clone by code.

The clone is the raw layer. Nothing here writes to it, and build() can always be rerun from it.
One SQLite file per repository. Standard library only. Design: Data Hypothesis, decisions 3, 5 and 6.
"""
import ast
import bisect
import hashlib
import hmac
import io
import json
import os
import posixpath
import re
import shutil
import sqlite3
import subprocess
import sys
import threading
import time
import tokenize
import zlib

SCHEMA = """
-- Where the store came from: the clone, the exact commit, the code and the checks it passed (validation, JSON).
-- data_kind: 'real' for a project's own history, 'synthetic' for made-up repositories (tests). Never mixed.
CREATE TABLE source(repo TEXT PRIMARY KEY, path TEXT, git_dir TEXT, main_ref TEXT, ref_full TEXT, ref_kind TEXT,
  ref_fetched_at TEXT, main_sha TEXT, origin_url TEXT, refs_sha256 TEXT, git_version TEXT, git_env TEXT,
  diff_options TEXT, parser TEXT, code_sha256 TEXT, data_kind TEXT NOT NULL CHECK(data_kind IN ('real', 'synthetic')),
  validation TEXT, built_at INTEGER);
-- Filled by the draw of decision 2 (cluster, stratum, probability), never by build().
CREATE TABLE repository(repo TEXT PRIMARY KEY, cluster TEXT, stratum TEXT, inclusion_prob REAL, licence TEXT);
-- visible_time: when the commit reached the main line (decision 6). Authors are keyed codes, never text.
CREATE TABLE commits(sha TEXT PRIMARY KEY, tree TEXT, author_code TEXT, author_time INTEGER, commit_time INTEGER,
  message TEXT, n_parents INTEGER, is_bot INTEGER, mainline_seq INTEGER, arrived_seq INTEGER, visible_time INTEGER);
CREATE TABLE parents(sha TEXT, idx INTEGER, parent TEXT, PRIMARY KEY(sha, idx));
CREATE TABLE tree_entries(tree TEXT, name TEXT, mode TEXT, child TEXT, PRIMARY KEY(tree, name)) WITHOUT ROWID;
CREATE TABLE blobs(sha TEXT PRIMARY KEY, size INTEGER, is_binary INTEGER, generated INTEGER, data BLOB);
-- One row per changed path per parent: merges included, nothing filtered. added/removed NULL = binary.
-- score: git's similarity index for a rename or copy, the digits git prints after R or C in `diff-tree --raw`
-- (R086 -> 86; options in source.diff_options). Copied, never computed: git can print R100 for changed content.
-- NULL for every other status. A store built before 30 Nov 2026 has no score column at all (see has_score).
CREATE TABLE changes(sha TEXT, parent_idx INTEGER, path TEXT, old_path TEXT, status TEXT, old_blob TEXT,
  new_blob TEXT, old_mode TEXT, new_mode TEXT, added INTEGER, removed INTEGER, file_id INTEGER, generated INTEGER,
  score INTEGER, PRIMARY KEY(sha, parent_idx, path));
CREATE INDEX changes_file ON changes(file_id);
-- Stable file identity on the main line: file_id held `path` from main-line step from_seq until to_seq.
CREATE TABLE lineage(file_id INTEGER, path TEXT, from_seq INTEGER, to_seq INTEGER, PRIMARY KEY(file_id, from_seq));
-- Facts parsed from content, keyed by content (and the language it was parsed as) alone.
CREATE TABLE parses(blob TEXT, lang TEXT, depth TEXT, error TEXT, PRIMARY KEY(blob, lang));
CREATE TABLE facts(blob TEXT, lang TEXT, kind TEXT, value TEXT, PRIMARY KEY(blob, lang, kind, value)) WITHOUT ROWID;
-- Their resolution, keyed by tree. target NULL = failed, with its reason. Filled when a tree is first read.
CREATE TABLE resolutions(tree TEXT, path TEXT, value TEXT, target TEXT, reason TEXT,
  PRIMARY KEY(tree, path, value)) WITHOUT ROWID;
CREATE TABLE resolved_trees(tree TEXT PRIMARY KEY);
-- Host layer. No code fills these yet: fetching needs the owner's word and his token.
CREATE TABLE pull_requests(number INTEGER PRIMARY KEY, opened_time INTEGER, merged_time INTEGER, merge_sha TEXT,
  title TEXT, body TEXT);
CREATE TABLE pr_commits(number INTEGER, idx INTEGER, sha TEXT, PRIMARY KEY(number, idx));
CREATE TABLE issues(number INTEGER PRIMARY KEY, opened_time INTEGER);
CREATE TABLE issue_versions(number INTEGER, version_time INTEGER, title TEXT, body TEXT,
  PRIMARY KEY(number, version_time));
CREATE TABLE links(issue INTEGER, target_kind TEXT, target TEXT, kind TEXT, link_time INTEGER,
  PRIMARY KEY(issue, target_kind, target, kind));
-- Error tiers are never pooled (decision 10): reported in an issue, recorded by a check, re-run by us, planted by
-- us (training only), or from a labelled set. The tier is part of every row.
CREATE TABLE error_texts(id TEXT PRIMARY KEY, tier TEXT NOT NULL CHECK(tier IN ('reported', 'recorded', 'rerun',
  'planted', 'labelled_set')), source TEXT, text TEXT, seen_time INTEGER, fix_target TEXT);
"""

ZERO = '0' * 40
BOT = re.compile(r'\[bot\]|^dependabot|^renovate|github-actions|pre-commit-ci|greenkeeper|snyk-bot', re.I)
GENERATED_PATH = re.compile(r'(^|/)(package-lock\.json|yarn\.lock|pnpm-lock\.yaml|poetry\.lock|uv\.lock|Pipfile\.lock'
                            r'|Cargo\.lock|go\.sum|composer\.lock|Gemfile\.lock)$|\.min\.(js|css)$|_pb2\.py$|\.pb\.go$')
GENERATED_HEAD = re.compile(rb'@generated|DO NOT EDIT|Code generated|[Aa]uto-?generated')
EXT_LANG = {'.py': 'python', '.pyi': 'python', '.js': 'javascript', '.jsx': 'javascript', '.mjs': 'javascript',
            '.cjs': 'javascript', '.ts': 'typescript', '.tsx': 'typescript', '.mts': 'typescript', '.cts': 'typescript'}
PARSER = 'ast:%d.%d' % sys.version_info[:2]  # Python's own parser; which syntax it accepts depends on this version
PATHLIKE = re.compile(r'^(?=.*[A-Za-z])[\w.\-~@:{}]*/[\w.\-/~@:{}]*$')
JS_IMPORT = re.compile(r'''(?:\bfrom\s*|\bimport\s*\(?\s*|\brequire\s*\(\s*)['"]([^'"\n]+)['"]''')
JS_STRING = re.compile(r'''['"`]([^'"`\s]{1,200})['"`]''')


def lang_of(path):
    ext = posixpath.splitext(path)[1].lower()
    return EXT_LANG.get(ext) or ('ext' + ext if ext else 'none')


EMPTY_TREE = '4b825dc642cb6eb9a060e54bf8d69288fbee4904'  # git knows this object in every repository
# Every git call runs with these: nothing reaches the network, and nothing depends on this machine's settings or on
# what is checked out, so the same commit gives the same store anywhere.
GIT_ENV = dict(
    GIT_NO_LAZY_FETCH='1',        # a partial clone would otherwise download missing content mid-run, without asking
    GIT_ALLOW_PROTOCOL='',        # and every transport, local paths included, is refused ("transport not allowed")
    GIT_TERMINAL_PROMPT='0',      # never ask for a password
    GIT_NO_REPLACE_OBJECTS='1',   # objects as stored, not local replacements
    GIT_OPTIONAL_LOCKS='0',       # never take the index lock, so nothing in the clone is written
    GIT_CONFIG_GLOBAL=os.devnull, GIT_CONFIG_NOSYSTEM='1',  # this machine's git settings play no part
    GIT_ATTR_SOURCE=EMPTY_TREE)   # nor the checkout's .gitattributes (they change line counts and binary marks)
OFFLINE = dict(os.environ, **GIT_ENV)
# Rename detection, its limit and the diff algorithm stated, so a repository's own config cannot change them.
DIFF_OPTS = ('-M50%', '-l1000', '--diff-algorithm=myers')
MIN_GIT = (2, 44)


def has_score(conn):
    """Whether the store keeps git's rename score. Older stores don't; their renames have no score, not a guess."""
    return 'score' in {r[1] for r in conn.execute('PRAGMA table_info(changes)')}


class GitError(RuntimeError):
    pass


def git(repo, *args, input=None):
    p = subprocess.run(['git', '-C', repo, *args], input=input, capture_output=True, env=OFFLINE)
    if p.returncode:
        raise GitError('git %s failed in %s: %s' % (' '.join(args[:4]), repo,
                                                     p.stderr.decode('utf-8', 'replace').strip()[:800]))
    return p.stdout


def validate(repo, ref):
    """Can a store be built from this clone at `ref`, and from exactly what. Reads only; downloads nothing.
    Returns {ok, problems, notes, facts}. Any problem makes build() refuse, with the problems as its message."""
    repo = os.path.abspath(repo)
    problems, notes, facts = [], [], dict(path=repo, ref=ref)
    out = dict(ok=False, problems=problems, notes=notes, facts=facts)
    if not os.path.isdir(repo):
        problems.append('no such folder: %s' % repo)
        return out
    try:
        gd = git(repo, 'rev-parse', '--path-format=absolute', '--git-common-dir').decode().strip()
    except GitError as e:
        problems.append('not a git repository: %s' % e)
        return out
    facts['git_dir'] = gd
    facts['git_version'] = git(repo, '--version').decode().strip()
    if tuple(int(x) for x in re.findall(r'\d+', facts['git_version'])[:2]) < MIN_GIT:
        problems.append('%s is older than git %d.%d, which this code was tested with' % ((facts['git_version'],)
                                                                                         + MIN_GIT))
    if git(repo, 'rev-parse', '--is-shallow-repository').strip() == b'true':
        with open(os.path.join(gd, 'shallow')) as f:
            cut = len(f.read().split())
        problems.append('shallow clone: history is cut off at %d commit(s) (%s). Completing it '
                        '(`git fetch --unshallow`) downloads, so it needs the owner\'s word.' % (cut, gd + '/shallow'))
    p = subprocess.run(['git', '-C', repo, 'config', '--get-regexp',
                        r'^(extensions\.partialclone|remote\..*\.(promisor|partialclonefilter))$'],
                       capture_output=True, env=OFFLINE)
    if p.stdout.strip():
        problems.append('partial clone (%s): content is fetched on demand, so the history is not all on disk. '
                        'A full clone downloads, so it needs the owner\'s word.'
                        % '; '.join(p.stdout.decode().split('\n')).strip('; '))
    if os.path.exists(os.path.join(gd, 'info', 'grafts')):
        problems.append('%s/info/grafts rewrites parent links locally: the history read would not be the '
                        'project\'s' % gd)
    n_replace = len(git(repo, 'for-each-ref', 'refs/replace').splitlines())
    if n_replace:
        notes.append('%d replace refs are ignored: objects are read as stored (GIT_NO_REPLACE_OBJECTS)' % n_replace)
    alt = os.path.join(gd, 'objects', 'info', 'alternates')
    if os.path.exists(alt):
        with open(alt) as f:
            facts['alternates'] = f.read().split()
        notes.append('objects are borrowed from %s: the store is complete only while that exists'
                     % ', '.join(facts['alternates']))
    if os.path.exists(os.path.join(gd, 'info', 'attributes')):
        notes.append('%s/info/attributes exists and still applies to line counts' % gd)
    try:
        facts['sha'] = git(repo, 'rev-parse', '--verify', '--end-of-options', ref + '^{commit}').decode().strip()
    except GitError:
        if not git(repo, 'for-each-ref', '--count=1', 'refs').strip() and not \
                subprocess.run(['git', '-C', repo, 'rev-parse', '--verify', '-q', 'HEAD'], capture_output=True,
                               env=OFFLINE).stdout.strip():
            problems.append('empty repository: it has no commits')
        else:
            problems.append('%r names no commit in this clone (see `git -C %s branch -a`)' % (ref, repo))
        return out
    # rev-parse echoes `--end-of-options` back; the full name, if `ref` is a ref at all, is the refs/ line.
    full = next((ln for ln in git(repo, 'rev-parse', '--symbolic-full-name', '--end-of-options', ref).decode().split()
                 if ln.startswith('refs/')), '')
    facts['ref_full'] = full or None
    facts['ref_kind'] = ('remote-tracking' if full.startswith('refs/remotes/') else 'local branch'
                         if full.startswith('refs/heads/') else 'tag' if full.startswith('refs/tags/')
                         else 'commit')
    if facts['ref_kind'] == 'remote-tracking':
        fh = os.path.join(gd, 'FETCH_HEAD')
        facts['ref_fetched_at'] = time.strftime('%Y-%m-%dT%H:%M:%S%z', time.localtime(os.path.getmtime(fh))) \
            if os.path.exists(fh) else None
        notes.append('%s is the server\'s branch as of the last fetch (%s); nothing is fetched here'
                     % (ref, facts['ref_fetched_at'] or 'time unknown'))
    elif facts['ref_kind'] == 'local branch':
        up = subprocess.run(['git', '-C', repo, 'rev-list', '--count', '%s..%s@{upstream}' % (ref, ref)],
                            capture_output=True, env=OFFLINE)
        if up.returncode == 0 and int(up.stdout or 0):
            notes.append('%s is %d commits behind its upstream; the upstream ref may be the one meant'
                         % (ref, int(up.stdout)))
    url = subprocess.run(['git', '-C', repo, 'config', '--get', 'remote.origin.url'], capture_output=True,
                         env=OFFLINE).stdout.decode().strip()
    facts['origin_url'] = re.sub(r'//[^@/]+@', '//', url) or None  # never keep a credential in a URL
    facts['commits'] = int(git(repo, 'rev-list', '--count', facts['sha']))
    miss = subprocess.run(['git', '-C', repo, 'rev-list', '--objects', '--missing=print', facts['sha']],
                          capture_output=True, env=OFFLINE)
    if miss.returncode:
        problems.append('history cannot be walked: %s' % miss.stderr.decode('utf-8', 'replace').strip()[:500])
    else:
        gone = [ln[1:] for ln in miss.stdout.decode().splitlines() if ln.startswith('?')]
        if gone:
            problems.append('%d objects reachable from %s are missing from the clone (first: %s)'
                            % (len(gone), ref, ', '.join(gone[:3])))
    facts['refs_sha256'] = hashlib.sha256(git(repo, 'for-each-ref', '--format=%(objectname) %(refname)')).hexdigest()
    out['ok'] = not problems
    return out


def cat_batch(repo, shas):
    """Yield (sha, type, bytes) for each sha, streamed through one `git cat-file --batch`."""
    p = subprocess.Popen(['git', '-C', repo, 'cat-file', '--batch'], stdin=subprocess.PIPE, stdout=subprocess.PIPE,
                         env=OFFLINE)

    def feed():
        for s in shas:
            p.stdin.write(s.encode() + b'\n')
        p.stdin.close()
    threading.Thread(target=feed, daemon=True).start()
    for _ in shas:
        head = p.stdout.readline().split()
        if not head or head[1] == b'missing':
            p.kill()
            raise GitError('%s: object %s is not in the clone; the store would be incomplete, so the build stops'
                           % (repo, head[0].decode() if head else '(no answer from git cat-file)'))
        data = p.stdout.read(int(head[2]))
        p.stdout.read(1)
        yield head[0].decode(), head[1].decode(), data
    p.stdout.close()
    p.wait()


def author_key(path):
    """The secret that turns an author's email into a code. Kept outside the store, so the store holds no names."""
    path = os.path.expanduser(path)
    if not os.path.exists(path):
        os.makedirs(os.path.dirname(path), exist_ok=True)
        fd = os.open(path, os.O_WRONLY | os.O_CREAT | os.O_EXCL, 0o600)
        os.write(fd, os.urandom(32))
        os.close(fd)
    with open(path, 'rb') as f:
        return f.read()


def parse_diff_tree(out):
    """Blocks of `git diff-tree --stdin --always --raw --numstat -z`: [(sha, [change dict])]."""
    toks, i, blocks = out.split(b'\0'), 0, []
    while i < len(toks):
        t = toks[i]
        i += 1
        if not t:
            continue
        if t[:1] == b':':
            om, nm, ob, nb, st = t[1:].decode().split(' ')
            src = toks[i].decode('utf-8', 'replace')
            dst = src
            if st[0] in 'RC':
                dst = toks[i + 1].decode('utf-8', 'replace')
                i += 1
            i += 1
            blocks[-1][1].append(dict(status=st[0], path=dst, old_path=src if st[0] in 'RC' else None,
                                      old_mode=om, new_mode=nm, old_blob=ob, new_blob=nb,
                                      score=int(st[1:]) if st[0] in 'RC' and st[1:].isdigit() else None))
        elif b'\t' in t:
            a, r, rest = t.split(b'\t', 2)
            if not rest:
                i += 2  # rename or copy: the two paths follow
            blocks[-1][2].append((None if a == b'-' else int(a), None if r == b'-' else int(r)))
        else:
            blocks.append((t.decode(), [], []))
    result = []
    for sha, raw, num in blocks:
        assert len(raw) == len(num), 'raw and numstat entries differ for ' + sha
        for ch, (a, r) in zip(raw, num):
            ch['added'], ch['removed'] = a, r
        result.append((sha, raw))
    return result


def parse_python(text):
    tree = ast.parse(text)
    facts = set()
    for node in tree.body:
        if isinstance(node, (ast.FunctionDef, ast.AsyncFunctionDef, ast.ClassDef)):
            facts.add(('define', node.name))
        elif isinstance(node, (ast.Assign, ast.AnnAssign)):
            for t in node.targets if isinstance(node, ast.Assign) else [node.target]:
                if isinstance(t, ast.Name):
                    facts.add(('define', t.id))
    for node in ast.walk(tree):
        if isinstance(node, ast.Import):
            facts.update(('import', a.name) for a in node.names)
        elif isinstance(node, ast.ImportFrom):
            mod = '.' * node.level + (node.module or '')
            facts.update(('import', mod + ':' + a.name) for a in node.names)
        elif isinstance(node, ast.Name) and isinstance(node.ctx, ast.Load) and len(node.id) >= 3:
            facts.add(('use', node.id))
        elif isinstance(node, ast.Attribute) and len(node.attr) >= 3:
            facts.add(('use', node.attr))
        elif isinstance(node, ast.Constant) and isinstance(node.value, str) and len(node.value) <= 200 \
                and PATHLIKE.match(node.value):
            facts.add(('path', node.value))
    error = None
    try:
        facts.update(('comment', t.string) for t in tokenize.generate_tokens(io.StringIO(text).readline)
                     if t.type == tokenize.COMMENT)
    except (tokenize.TokenError, SyntaxError) as e:
        error = 'comments: %s' % e
    return facts, error


def parse_js(text):
    """Without a JS/TS parser: imports and path strings by pattern, no names."""
    facts = {('import', m.group(1)) for m in JS_IMPORT.finditer(text)}
    facts.update(('path', m.group(1)) for m in JS_STRING.finditer(text) if PATHLIKE.match(m.group(1)))
    return facts, None


TS_FACTS = os.path.join(os.path.dirname(os.path.abspath(__file__)), 'ts_facts.js')


def ts_parser(ts_dir):
    """The JS/TS parser: a `typescript` package already on disk, run by node. Named by version and file hash,
    because the facts depend on exactly which parser read them."""
    node, lib = shutil.which('node'), os.path.join(ts_dir, 'lib', 'typescript.js')
    if not node or not os.path.isfile(lib):
        raise SystemExit('no JS/TS parser: need node on PATH and %s' % lib)
    with open(os.path.join(ts_dir, 'package.json')) as f:
        version = json.load(f)['version']
    with open(lib, 'rb') as f:
        digest = hashlib.sha256(f.read()).hexdigest()
    node_v = subprocess.run([node, '--version'], capture_output=True, text=True).stdout.strip()
    return dict(node=node, dir=os.path.realpath(ts_dir), depth='typescript:' + version,
                label='typescript:%s (%s, lib sha256 %s, node %s)' % (version, os.path.realpath(ts_dir), digest, node_v))


def parse_js_ts(items, ts):
    """[(text, 'ts' | 'js')] -> [(depth, error, facts)], one node run per batch. Node's permission model lets the
    parser read only its own files: it cannot write anywhere, start programs, or open workers."""
    cmd = [ts['node'], '--permission', '--allow-fs-read=' + ts['dir'], '--allow-fs-read=' + TS_FACTS, TS_FACTS,
           ts['dir']]
    env = {k: v for k, v in os.environ.items() if not k.startswith('NODE_')}  # no injected --require
    p = subprocess.run(cmd, input=''.join(json.dumps(dict(t=t, x=x)) + '\n' for t, x in items).encode(),
                       capture_output=True, env=env)
    lines = p.stdout.decode('utf-8').split('\n')[:-1]  # not splitlines(): JSON keeps U+2028 unescaped
    if p.returncode or len(lines) != len(items):
        raise RuntimeError('ts_facts.js gave %d results for %d contents (exit %d): %s'
                           % (len(lines), len(items), p.returncode, p.stderr.decode('utf-8', 'replace')[-500:]))
    out = []
    for ln in lines:
        r = json.loads(ln)
        facts = {(k, v) for k, v in r['f'] if k != 'str'}
        facts.update(('path', v) for k, v in r['f'] if k == 'str' and PATHLIKE.match(v))
        out.append((r.get('d') or ts['depth'], r['e'], facts))
    return out


def parse_blob(data, lang):
    """(depth, error, facts) for one piece of content parsed as `lang`. A failure is a value, kept with its reason."""
    if lang not in ('python', 'javascript', 'typescript'):
        return 'none', 'no parser for ' + lang, set()
    text = data.decode('utf-8', 'replace')
    if lang == 'python':
        try:
            facts, error = parse_python(text)
            return PARSER, error, facts
        except (SyntaxError, ValueError, RecursionError) as e:
            return 'failed', '%s: %s' % (type(e).__name__, e), set()
    facts, error = parse_js(text)
    return 'pattern', error, facts


class Lineage:
    """Stable file identities on the main line: which file_id held a path at main-line step seq."""

    def __init__(self, rows):
        self.by_path = {}
        for fid, path, from_seq, _ in sorted(rows, key=lambda r: r[2]):
            self.by_path.setdefault(path, ([], []))
            self.by_path[path][0].append(from_seq)
            self.by_path[path][1].append(fid)

    def lookup(self, path, seq):
        """The file that last held `path` at or before step seq (a file renamed away keeps its id)."""
        froms, fids = self.by_path.get(path, ((), ()))
        k = bisect.bisect_right(froms, seq)
        return fids[k - 1] if k else None


def build_lineage(mainline, diffs):
    rows, cur, open_row, next_id = [], {}, {}, [0]

    def start(fid, path, seq):
        cur[path] = fid
        open_row[fid] = [fid, path, seq, None]
        rows.append(open_row[fid])

    def new(path, seq):
        if path in cur:  # added over a path git still held: end the old file rather than leave it open
            close(path, seq)
        next_id[0] += 1
        start(next_id[0], path, seq)

    def close(path, seq):
        fid = cur.pop(path, None)
        if fid is not None:
            open_row.pop(fid)[3] = seq
        return fid
    for seq, m in enumerate(mainline):
        chs = diffs.get((m, 0), [])
        gone = {}
        for ch in chs:  # removals first, so a rename and a new file at the old path in one commit stay apart
            if ch['status'] == 'D':
                close(ch['path'], seq)
            elif ch['status'] == 'R':
                gone[ch['path']] = close(ch['old_path'], seq)
        for ch in chs:
            if ch['status'] in 'AC' or (ch['status'] == 'R' and gone[ch['path']] is None) \
                    or (ch['status'] in 'MT' and ch['path'] not in cur):
                new(ch['path'], seq)
            elif ch['status'] == 'R':
                start(gone[ch['path']], ch['path'], seq)
    return rows


LICENCE_FILE = re.compile(r'^(licen[cs]e|copying|unlicense)([.-][\w.-]*)?$', re.I)
# shortcut: the licence is read from the top-level licence file by its opening words (else package.json's
# "license" field); a file this list does not know is recorded as unrecognised, not guessed. A real SPDX matcher
# would replace it if licences decide which repositories may be used.
LICENCES = [('MIT', rb'Permission is hereby granted, free of charge'), ('Apache-2.0', rb'Apache License,?\s+Version 2\.0'),
            ('AGPL-3.0', rb'GNU AFFERO GENERAL PUBLIC LICENSE'), ('LGPL', rb'GNU LESSER GENERAL PUBLIC'),
            ('GPL-3.0', rb'GNU GENERAL PUBLIC LICENSE\s+Version 3'), ('GPL-2.0', rb'GNU GENERAL PUBLIC LICENSE\s+Version 2'),
            ('MPL-2.0', rb'Mozilla Public License,? (v\. |[Vv]ersion )?2\.0'), ('ISC', rb'^ISC License|ISC license'),
            ('BSD-3-Clause', rb'Neither the name'), ('BSD-2-Clause', rb'Redistribution and use in source and binary'),
            ('Unlicense', rb'This is free and unencumbered software')]


def licence_of(conn, root_tree):
    entries = conn.execute("SELECT name, child FROM tree_entries WHERE tree=? AND mode LIKE '100%'",
                           (root_tree,)).fetchall()
    data = lambda b: zlib.decompress(conn.execute('SELECT data FROM blobs WHERE sha=?', (b,)).fetchone()[0])
    for name, b in sorted(entries):
        if LICENCE_FILE.match(name):
            text = data(b)[:20000]
            hit = next((spdx for spdx, pat in LICENCES if re.search(pat, text, re.I | re.M)), None)
            return '%s (%s)' % (hit, name) if hit else 'unrecognised (%s)' % name
    pj = dict(entries).get('package.json')
    if pj:
        m = re.search(rb'"license"\s*:\s*"([^"]{1,80})"', data(pj))
        if m:
            return '%s (package.json "license")' % m.group(1).decode('utf-8', 'replace')
    return 'none found'


def code_sha256():
    """The code that derives the store, so a store names the exact code that made it."""
    h = hashlib.sha256()
    for name in ('store.py', 'loader.py', 'ts_facts.js'):
        with open(os.path.join(os.path.dirname(os.path.abspath(__file__)), name), 'rb') as f:
            h.update(f.read())
    return h.hexdigest()


def build(repo, db, main, repo_id=None, key_file='~/.config/data-model/author.key', data_kind='real', ts_dir=None):
    """Build the store for one clone at the commit `main` names now. Refuses to overwrite, and refuses any clone
    validate() finds a problem with. The commit is fixed once, so a fetch during the build changes nothing.
    With ts_dir (a `typescript` package on disk), JS and TS are read by its parser; without, by pattern."""
    if os.path.exists(db):
        raise SystemExit('%s exists; delete it to rebuild' % db)
    ts = ts_parser(ts_dir) if ts_dir else None
    parser = PARSER + '; ' + (ts['label'] if ts else 'javascript/typescript by pattern')
    v = validate(repo, main)
    if not v['ok']:
        raise SystemExit('cannot build from %s at %r:\n  - %s' % (repo, main, '\n  - '.join(v['problems'])))
    repo, main_sha = v['facts']['path'], v['facts']['sha']
    repo_id = repo_id or os.path.basename(repo)
    key = author_key(key_file)
    part = db + '.part'  # renamed to db only when complete, so a failed build leaves no store that looks whole
    if os.path.exists(part):
        os.remove(part)
    conn = sqlite3.connect(part)
    conn.executescript(SCHEMA)
    say = lambda msg: print('[%s] %s' % (time.strftime('%H:%M:%S'), msg), file=sys.stderr)

    say('commits on %s (%s)' % (main, main_sha[:12]))
    fmt = '%H%x1f%T%x1f%P%x1f%aN%x1f%aE%x1f%at%x1f%ct%x1f%B'
    commits, parents = {}, {}
    for rec in git(repo, 'log', '-z', '--format=' + fmt, main_sha).decode('utf-8', 'replace').split('\0'):
        if not rec:
            continue
        f = rec.split('\x1f')
        sha, tree, ps, name, email, at, ct = f[:7]
        parents[sha] = ps.split()
        code = hmac.new(key, (repo_id + '\0' + email.strip().lower()).encode(), hashlib.sha256).hexdigest()[:16]
        commits[sha] = dict(tree=tree, author_code=code, author_time=int(at), commit_time=int(ct),
                            message='\x1f'.join(f[7:]), is_bot=int(bool(BOT.search(name) or BOT.search(email))))

    mainline = git(repo, 'rev-list', '--first-parent', '--reverse', main_sha).decode().split()
    arrived, vtime, latest = {}, [], None
    for seq, m in enumerate(mainline):
        # Monotonic: nothing can reach the main line before the step before it did (clock skew).
        latest = max(latest or commits[m]['commit_time'], commits[m]['commit_time'])
        vtime.append(latest)
        stack = [m]
        while stack:
            c = stack.pop()
            if c not in arrived:
                arrived[c] = seq
                stack.extend(p for p in parents[c] if p in parents and p not in arrived)
    mseq = {m: i for i, m in enumerate(mainline)}
    conn.executemany('INSERT INTO commits VALUES (?,?,?,?,?,?,?,?,?,?,?)', [
        (s, c['tree'], c['author_code'], c['author_time'], c['commit_time'], c['message'], len(parents[s]),
         c['is_bot'], mseq.get(s), arrived[s], vtime[arrived[s]]) for s, c in commits.items()])
    conn.executemany('INSERT INTO parents VALUES (?,?,?)',
                     [(s, i, p) for s, ps in parents.items() for i, p in enumerate(ps)])

    say('changes of %d commits' % len(commits))
    pairs = [(s, p, i) for s in commits for i, p in enumerate(parents[s] or [None])]
    out = git(repo, 'diff-tree', '--stdin', '--root', '--always', '-r', *DIFF_OPTS, '--raw', '--numstat', '-z',
              '--no-abbrev', input=''.join('%s %s\n' % (s, p) if p else s + '\n' for s, p, _ in pairs).encode())
    blocks = parse_diff_tree(out)
    if [b[0] for b in blocks] != [s for s, _, _ in pairs]:
        raise GitError('diff-tree answered %d blocks for %d (commit, parent) pairs' % (len(blocks), len(pairs)))
    diffs = {(s, i): chs for (s, _, i), (_, chs) in zip(pairs, blocks)}

    lin_rows = build_lineage(mainline, diffs)
    conn.executemany('INSERT INTO lineage VALUES (?,?,?,?)', lin_rows)
    lineage, extra = Lineage(lin_rows), {}
    rows, blob_lang = [], {}
    for (s, i), chs in diffs.items():
        for ch in chs:
            seq = arrived[s]
            fid = lineage.lookup(ch['path'], seq) or (ch['old_path'] and lineage.lookup(ch['old_path'], seq))
            if fid is None:  # a path that never reached the main line (added and removed inside a branch)
                fid = extra.setdefault(ch['path'], -(len(extra) + 1))
            rows.append((s, i, ch['path'], ch['old_path'], ch['status'], ch['old_blob'], ch['new_blob'],
                         ch['old_mode'], ch['new_mode'], ch['added'], ch['removed'], fid,
                         int(bool(GENERATED_PATH.search(ch['path']))), ch['score']))
            for b, m, p in ((ch['old_blob'], ch['old_mode'], ch['old_path'] or ch['path']),
                            (ch['new_blob'], ch['new_mode'], ch['path'])):
                if b != ZERO and m != '160000':  # 160000 = a submodule's commit, not content
                    blob_lang.setdefault(b, set()).add(lang_of(p))
    conn.executemany('INSERT INTO changes VALUES (?,?,?,?,?,?,?,?,?,?,?,?,?,?)', rows)

    say('content of %d blobs' % len(blob_lang))
    generated, pending, pending_bytes = [], [], 0

    def store_parse(sha, lang, depth, error, facts):
        conn.execute('INSERT INTO parses VALUES (?,?,?,?)', (sha, lang, depth, error))
        conn.executemany('INSERT INTO facts VALUES (?,?,?,?)', [(sha, lang, k, v) for k, v in facts])

    def flush():
        items = [(d.decode('utf-8', 'replace'), 'ts' if lang == 'typescript' else 'js') for _, lang, d in pending]
        for (sha, lang, _), res in zip(pending, parse_js_ts(items, ts)):
            store_parse(sha, lang, *res)
        pending.clear()

    for sha, kind, data in cat_batch(repo, list(blob_lang)):
        if kind != 'blob':
            raise GitError('%s is a %s, not content' % (sha, kind))
        gen = int(bool(GENERATED_HEAD.search(data[:2048])))
        generated += [sha] * gen
        conn.execute('INSERT INTO blobs VALUES (?,?,?,?,?)',
                     (sha, len(data), int(b'\0' in data[:8000]), gen, zlib.compress(data)))
        for lang in blob_lang[sha]:
            if ts and lang in ('javascript', 'typescript'):
                pending.append((sha, lang, data))
                pending_bytes += len(data)
                if len(pending) >= 500 or pending_bytes > 32 << 20:
                    flush()
                    pending_bytes = 0
            else:
                store_parse(sha, lang, *parse_blob(data, lang))
    if pending:
        flush()
    conn.executemany('UPDATE changes SET generated = 1 WHERE new_blob = ?', [(g,) for g in generated])

    trees = [ln.split(' ')[0] for ln in git(repo, 'rev-list', '--objects', '--filter=object:type=tree',
                                            main_sha).decode().splitlines() if ' ' in ln]
    say('%d tree objects' % len(trees))
    for sha, kind, data in cat_batch(repo, trees):
        if kind != 'tree':
            raise GitError('%s is a %s, not a tree' % (sha, kind))
        j, entries = 0, []
        while j < len(data):
            sp = data.index(b' ', j)
            nul = data.index(b'\0', sp)
            entries.append((sha, data[sp + 1:nul].decode('utf-8', 'replace'), data[j:sp].decode(),
                            data[nul + 1:nul + 21].hex()))
            j = nul + 21
        conn.executemany('INSERT INTO tree_entries VALUES (?,?,?,?)', entries)

    f = v['facts']
    conn.execute('INSERT INTO source VALUES (?,?,?,?,?,?,?,?,?,?,?,?,?,?,?,?,?,?)',
                 (repo_id, repo, f['git_dir'], main, f['ref_full'], f['ref_kind'], f.get('ref_fetched_at'), main_sha,
                  f['origin_url'], f['refs_sha256'], f['git_version'], json.dumps(GIT_ENV, sort_keys=True),
                  ' '.join(DIFF_OPTS), parser, code_sha256(), data_kind, json.dumps(v, sort_keys=True),
                  int(time.time())))
    conn.execute('INSERT INTO repository(repo, licence) VALUES (?, ?)', (repo_id, licence_of(conn, commits[main_sha]['tree'])))
    conn.commit()
    conn.close()
    os.replace(part, db)
    say('done: %s' % db)
