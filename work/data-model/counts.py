"""The first three counts of the design (all from the clone, no download), what the clone shows of the host's
records, and the naive baselines with the measures of decision 12. Every share is weighted so that one unit of
work weighs one (decision 11). Everything is per repository and per tier; nothing here pools either."""
import hashlib
import posixpath
import random
import re
import statistics

from checks import head_files, quantiles, tier_units, unit_examples
from loader import CODE_LINKS, RANKED, TEST
from store import lang_of

IMPORTS_OR_FOLDER = {'import', 'test_import', 'folder'}
UNREAD = ('none', 'failed', 'not stored')  # parse depths at which nothing was read
TIERS = ('merge', 'commit')
CI_FILE = re.compile(r'^(\.github/workflows/|\.gitlab-ci\.ya?ml$|Jenkinsfile$|\.circleci/|azure-pipelines\.ya?ml$'
                     r'|\.travis\.ya?ml$|bitbucket-pipelines\.ya?ml$|\.buildkite/)')
CLOSING = re.compile(r'\b(close[sd]?|fix(?:e[sd])?|resolve[sd]?)\s*:?\s+#(\d+)', re.I)
BLOCKED_HOST = 'blocked: kept on the host; needs its API, an access token and the owner\'s word'


def share(k, n):
    return round(k / n, 4) if n else None


def sample_units(st, tier, n, seed):
    units = tier_units(st, tier)
    return units if n is None or n >= len(units) else random.Random(seed).sample(units, n)


def tier_exs(st, tier, units, max_seeds=20):
    """The examples of each unit, one list per unit."""
    for u, members in units:
        yield unit_examples(st, tier, u, members, max_seeds)


def names_read(st):
    """Languages whose defines and uses a parser read in this store, so name references can exist there."""
    return tuple(sorted(r[0] for r in st.db.execute(
        "SELECT DISTINCT lang FROM parses WHERE depth NOT IN ('pattern', 'none', 'failed')")))


def count1(unit_exs, read_langs):
    """How many right files each kind of link reaches from the starting files, with and without earlier joint
    change (decision 5). It is wrong if, over right files with no earlier joint change, all code links together
    reach no more than imports and folders already do."""
    groups = {g: dict(weight=0.0, rows=0, reach={}) for g in ('all', 'with_joint_change', 'no_joint_change',
                                                               'no_joint_change_seed_names_read')}
    kinds = dict(alive=0.0, deleted=0.0, new=0.0, not_alive=0.0)
    n_units = n_labels = 0
    for exs in unit_exs:
        n_units += 1
        for ex in exs:
            if not ex['labels']:
                continue
            # Name references can only exist where a starting file's names were read (read_langs).
            seed_names_read = any(lang_of(s['path']) in read_langs for s in ex['seeds'])
            links = {c['path']: set(c['links']) for c in ex['candidates']}
            for lab in ex['labels']:
                n_labels += 1
                w = ex['weight'] / len(ex['labels'])
                kinds[lab['kind']] += w
                if lab['kind'] not in RANKED:
                    continue
                ks = links[lab['path']]
                ks |= {'any_code'} if ks & set(CODE_LINKS) else set()
                ks |= {'imports_or_folder'} if ks & IMPORTS_OR_FOLDER else set()
                ks |= {'any_link'} if ks else {'no_link'}
                gs = ['all', 'with_joint_change' if 'cochange' in ks else 'no_joint_change']
                if seed_names_read and 'cochange' not in ks:
                    gs.append('no_joint_change_seed_names_read')
                for g in gs:
                    groups[g]['weight'] += w
                    groups[g]['rows'] += 1
                    for k in ks:
                        groups[g]['reach'][k] = groups[g]['reach'].get(k, 0) + w
    total = sum(kinds.values())
    ranked = sum(kinds[k] for k in RANKED)
    out = dict(units=n_units, units_with_right_files=round(total, 2), right_file_rows=n_labels,
               right_files_by_kind={k: share(v, total) for k, v in kinds.items()})
    for g, v in groups.items():
        out[g] = dict(share_of_findable_right_files=share(v['weight'], ranked), right_file_rows=v['rows'],
                      weight_in_units=round(v['weight'], 2),
                      reached_by={k: share(x, v['weight']) for k, x in sorted(v['reach'].items())})
    # Decision 5 is tested only where name references could exist at all; elsewhere "all code links" and
    # "imports or folder" differ only by path strings and test names, and a verdict would test the parser's gap.
    no = out['no_joint_change_seed_names_read']['reached_by']
    out['decision_5_refuted'] = (no.get('any_code', 0) <= no.get('imports_or_folder', 0)) if no else None
    out['decision_5_basis'] = ('right files with no earlier joint change, from starting files whose names were read '
                               '(%s)' % ', '.join(read_langs)) if no else \
        ('not testable here: no right file without an earlier joint change came from a starting file whose names '
         'were read (names read: %s)' % (', '.join(read_langs) or 'none'))
    return out


def count2(st, endings=None, endings_source=None):
    """What the old filters cut: changed files outside the old endings, right files that are new files, commits
    outside 2 to 50 files, commits whose commit time and arrival on the main line differ (decisions 3, 6, 8); and
    how often a merged branch's first commit touches fewer files than the whole branch (decision 8)."""
    c = st.db
    by_commit = {}
    for sha, path, status in c.execute(
            'SELECT ch.sha, ch.path, ch.status FROM changes ch JOIN commits co ON co.sha = ch.sha '
            'WHERE co.n_parents <= 1 AND ch.parent_idx = 0'):
        by_commit.setdefault(sha, []).append((path, status))
    sizes = [len(v) for v in by_commit.values()]
    new_share = [sum(s in 'AC' for _, s in v) / len(v) for v in by_commit.values() if len(v) >= 2]
    out = dict(non_merge_commits_with_changes=len(sizes))
    outside = sum(not 2 <= s <= 50 for s in sizes)
    out['commits_outside_2_to_50_files'] = dict(n=outside, of=len(sizes), share=share(outside, len(sizes)),
                                                one_file=sum(s == 1 for s in sizes),
                                                over_50=sum(s > 50 for s in sizes))
    if endings:
        code = lambda p: posixpath.splitext(p)[1].lower() in endings
        n_ch = sum(sizes)
        off = sum(not code(p) for v in by_commit.values() for p, _ in v)
        code_sizes = [sum(code(p) for p, _ in v) for v in by_commit.values()]
        k = sum(not 2 <= s <= 50 for s in code_sizes)
        out['endings'] = dict(list=sorted(endings), source=endings_source)
        out['changed_files_outside_endings'] = dict(n=off, of=n_ch, share=share(off, n_ch))
        out['commits_outside_2_to_50_code_files'] = dict(n=k, of=len(code_sizes), share=share(k, len(code_sizes)))
    else:
        out['changed_files_outside_endings'] = 'needs --endings: the old extractor\'s seven file endings'
    out['right_files_new'] = dict(share=round(statistics.mean(new_share), 4) if new_share else None,
                                  units=len(new_share), rule='per commit of 2+ files: added files / files; '
                                                             'mean over commits')
    n = c.execute('SELECT COUNT(*) FROM commits').fetchone()[0]
    differ = c.execute('SELECT COUNT(*) FROM commits WHERE visible_time != commit_time').fetchone()[0]
    delays = [r[0] / 3600 for r in c.execute('SELECT visible_time - commit_time FROM commits '
                                             'WHERE mainline_seq IS NULL')]
    skew = c.execute('SELECT COUNT(*) FROM commits WHERE mainline_seq IS NOT NULL AND visible_time != commit_time'
                     ).fetchone()[0]
    out['arrival_differs_from_commit_time'] = dict(
        n=differ, of=n, share=share(differ, n), branch_commits=len(delays),
        branch_commits_hours_until_arrival=quantiles([round(d, 1) for d in delays]),
        main_line_commits_dated_before_the_step_before=skew)
    merges = st.merge_units()
    multi = [(m, ms) for m, ms in merges if len(ms) >= 2]
    fewer = 0
    for m, ms in multi:
        order, _ = st.merge_order(ms)
        first = {ch['path'] for ch in st.unit_changes(order[0])}
        whole = {ch['path'] for s in ms for ch in st.unit_changes(s)}
        fewer += len(first) < len(whole)
    out['merged_branches'] = dict(merges_on_main_line=len(merges), with_2_or_more_commits=len(multi),
                                  first_commit_touches_fewer_files_than_the_whole=fewer,
                                  share_of_merges=share(fewer, len(merges)))
    return out


def count3(st):
    """What content costs and how much the parser leaves unresolved (decisions 4, 5, 9)."""
    c = st.db
    sizes = sorted(r[0] for r in c.execute('SELECT size FROM blobs'))
    out = dict(distinct_contents=len(sizes), total_bytes=sum(sizes),
               total_mb=round(sum(sizes) / 2 ** 20, 1),
               size_bytes=dict(p50=sizes[len(sizes) // 2], p90=sizes[int(len(sizes) * 0.9)], max=sizes[-1])
               if sizes else None,
               share_binary=round(c.execute('SELECT AVG(is_binary) FROM blobs').fetchone()[0] or 0, 4),
               share_generated=round(c.execute('SELECT AVG(generated) FROM blobs').fetchone()[0] or 0, 4))
    by_lang = {}
    for lang, depth, k in c.execute('SELECT lang, depth, COUNT(*) FROM parses GROUP BY lang, depth'):
        by_lang.setdefault(lang, {})[depth] = k
    top = sorted(by_lang.items(), key=lambda kv: -sum(kv[1].values()))
    out['contents_by_language_and_parse_depth'] = dict(top[:12])
    out['contents_in_other_languages'] = sum(sum(v.values()) for _, v in top[12:])
    if not st.ml_tree:
        return out
    tree = st.ml_tree[-1]
    info = st.tree_info(tree)
    depth = dict(((b, l), d) for b, l, d in c.execute('SELECT blob, lang, depth FROM parses'))
    now = {}
    for p, b in info['files'].items():
        lang = lang_of(p)
        d = depth.get((b, lang), 'not stored')
        now.setdefault(lang, {}).setdefault(d, 0)
        now[lang][d] += 1
    top = sorted(now.items(), key=lambda kv: -sum(kv[1].values()))
    out['files_now_by_language_and_parse_depth'] = dict(top[:12])
    out['files_now'] = len(info['files'])
    n_depth = lambda test: sum(k for v in now.values() for d, k in v.items() if test(d))
    out['share_files_now_by_parser'] = share(n_depth(lambda d: d not in UNREAD + ('pattern',)), len(info['files']))
    out['share_files_now_by_pattern_only'] = share(n_depth(lambda d: d == 'pattern'), len(info['files']))
    out['share_files_now_unparsed'] = share(n_depth(lambda d: d in UNREAD),
                                            len(info['files']))
    res = {}
    for path, reason in c.execute('SELECT path, reason FROM resolutions WHERE tree=?', (tree,)):
        res.setdefault(lang_of(path), {}).setdefault(reason or 'resolved', 0)
        res[lang_of(path)][reason or 'resolved'] += 1
    out['imports_now_by_language_and_outcome'] = res
    read = names_read(st)
    out['names'] = {'languages_read': list(read), 'other_languages': 'not extracted: no parser (or by pattern only)'}
    for lang in read:
        used = {n for p, f in info['facts'].items() if lang_of(p) == lang for n in f.get('use', ())}
        out['names'][lang] = dict(names_used=len(used),
                                  share_with_no_definition_in_repo=share(len(used - set(info['definers'])), len(used)))
    return out


def availability(st):
    """What the clone itself shows of the host's records, tests and errors. Only references are in git; the
    records they point to are not, and are marked blocked rather than estimated."""
    c = st.db
    msgs = [r[0] for r in c.execute('SELECT message FROM commits')]
    first = [m.split('\n', 1)[0] for m in msgs]
    merge_pr = [int(m.group(1)) for m in (re.match(r'Merge pull request #(\d+)', f) for f in first) if m]
    squash = [int(m.group(1)) for m in (re.search(r'\(#(\d+)\)\s*$', f) for f in first) if m]
    closing = [int(n) for m in msgs for _, n in CLOSING.findall(m)]
    files = head_files(st)
    tests = [p for p in files if TEST.search(p)]
    touching = c.execute("SELECT COUNT(DISTINCT ch.sha) FROM changes ch JOIN commits co ON co.sha = ch.sha "
                         "WHERE co.n_parents <= 1 AND ch.parent_idx = 0").fetchone()[0]
    test_shas = {r[0] for r in c.execute('SELECT ch.sha, ch.path FROM changes ch JOIN commits co ON co.sha = ch.sha '
                                         'WHERE co.n_parents <= 1 AND ch.parent_idx = 0') if TEST.search(r[1])}
    tiers = dict(c.execute('SELECT tier, COUNT(*) FROM error_texts GROUP BY tier').fetchall())
    return dict(
        pull_requests=dict(merge_commits_naming_one=len(merge_pr), squash_subjects_naming_one=len(squash),
                           distinct_numbers=len(set(merge_pr) | set(squash)),
                           title_body_commits_reviews_checks=BLOCKED_HOST),
        issues=dict(closing_words_naming_one=len(closing), distinct_numbers=len(set(closing)),
                    text_with_every_version_and_links=BLOCKED_HOST),
        tests=dict(test_files_now=len(tests), share_files_now=share(len(tests), len(files)),
                   commits_changing_a_test=len(test_shas), share_of_commits=share(len(test_shas), touching),
                   running_them='blocked: runs other people\'s code and installs their dependencies; needs the '
                                'owner\'s word each time'),
        errors=dict(ci_config_files_now=sum(bool(CI_FILE.match(p)) for p in files),
                    check_logs=BLOCKED_HOST + ' (and the host keeps them for a limited time)',
                    error_texts_in_store={t: tiers.get(t, 0) for t in ('reported', 'recorded', 'rerun', 'planted',
                                                                       'labelled_set')},
                    note='no real error source is in git; synthetic faults are never put in a real store'))


# Baselines (decision 12): each scores every candidate; higher is ranked first.
BASELINES = dict(
    cochange=lambda c: c['cochange'],
    recent=lambda c: -c['age'] if c['age'] is not None else float('-inf'),
    same_folder=lambda c: 'folder' in c['links'],
    import_neighbours=lambda c: bool({'import', 'test_import'} & set(c['links'])))


def tiebreak(ex, path):
    key = '%s|%s|%s' % (ex['unit'], '|'.join(s['path'] for s in ex['seeds']), path)
    return hashlib.blake2b(key.encode(), digest_size=8).digest()


def measures(ex, score):
    """Rank of each right file among all files alive at the asking time, and the measures read from those ranks."""
    right = {lab['path'] for lab in ex['labels'] if lab['kind'] in RANKED}
    if not right:
        return None
    order = sorted(ex['candidates'], key=lambda c: (-float(score(c)), tiebreak(ex, c['path'])))
    ranks = sorted(i + 1 for i, c in enumerate(order) if c['path'] in right)
    m = {'recall@%d' % k: sum(r <= k for r in ranks) / len(right) for k in (1, 5, 10, 20)}
    m['mrr_first'] = 1 / ranks[0]
    m['hits@10_over_min(10,n)'] = sum(r <= 10 for r in ranks) / min(10, len(right))
    m['ranks'] = ranks
    return m


def score(unit_exs):
    """Each baseline's measures for one repository and one tier: the mean over units (each unit weighs one, split
    over its examples) and the spread across units, which the pilot sets against the spread between repositories."""
    per = {b: [] for b in BASELINES}
    n_units = unscored = 0
    for exs in unit_exs:
        n_units += 1
        for b, fn in BASELINES.items():
            ms = [(ex['weight'], measures(ex, fn)) for ex in exs]
            ms = [(w, m) for w, m in ms if m]
            if not ms:
                continue
            tw = sum(w for w, _ in ms)
            per[b].append({k: sum(w * m[k] for w, m in ms) / tw for k in ms[0][1] if k != 'ranks'})
        unscored += not any(measures(ex, BASELINES['cochange']) for ex in exs)
    out = dict(units=n_units, units_scored=n_units - unscored, units_with_no_findable_right_file=unscored)
    for b, rows in per.items():
        out[b] = {k: dict(mean=round(statistics.mean(r[k] for r in rows), 4),
                          sd_across_units=round(statistics.pstdev(r[k] for r in rows), 4))
                  for k in rows[0]} if rows else None
    return out
