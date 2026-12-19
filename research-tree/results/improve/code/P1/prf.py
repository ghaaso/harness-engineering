"""P1: the trees with a second pass read from their own first pass's top files (pseudo-relevance feedback), the cheap form
of the hybrid's one mechanism. Hypothesis and scoring fixed before the run in
docs/program/hypotheses/hybrid-counts/PRF-SCORING-2026-11-30.md. Tuning only; held-out blocks, tables and truth are never read.
usage (inside run.sh):
  prf.py oof     first pass on the training blocks, cross-fitted: four folds of blocks per repository, B2's frozen settings
                 and tree counts, no tuning data -> /out/oof/<repo>.npy (training-table row order)
  prf.py cols    the four columns for every training and tuning block -> /out/prf/<COL>/<repo>/<k>.npy ([tasks, files])
  (fit)          rank_t2.py frozen --tag PRF --extra COL=/out/prf/COL ... --add COLS  (T2's code, unchanged)
  prf.py score   B2+PRF against B2 (T2's saved refit) with T2's scorer helpers -> /out/score.json"""
import json, os, sys, time
import numpy as np
import pandas as pd
import scipy.sparse as sp
import d4lib as L
import u4lib as U
import rank_t2 as RK

OUT = '/out'
TOPK = 10
FOLDS = 4
COLS = ['PRF_NCO', 'PRF_NIMP', 'PRF_NDIR', 'PRF_WCO']
CH = json.load(open(os.path.join(U.U4, 'rank', 'B2', 'choice.json')))


def cfg_of(r):
    c = CH[r]['cfg']
    return dict({k: v for k, v in c.items() if k != 'trees'}, cols=CH[r]['cols'])


def params(cfg):   # exactly rank_t2.fit's parameters
    return dict(objective='lambdarank', metric='None', learning_rate=cfg['lr'], num_leaves=cfg['leaves'], min_data_in_leaf=50,
                feature_fraction=0.8, bagging_fraction=0.8, bagging_freq=1, lambdarank_truncation_level=30, num_threads=4,
                seed=7, deterministic=True, force_row_wise=True, verbose=-1)


def folds(r):
    return {k: i % FOLDS for i, k in enumerate(sorted(RK.train_blocks(r)))}


def oof():
    import lightgbm as lgb
    os.makedirs(f'{OUT}/oof', exist_ok=True)
    groups = {}
    for r in L.REPOS:
        groups.setdefault(json.dumps(cfg_of(r), sort_keys=True), []).append(r)
    tabs = {r: RK.table(r, 'train') for r in L.REPOS}
    fo = {r: folds(r) for r in L.REPOS}
    for key, reps in groups.items():
        cfg = json.loads(key)
        ntrees = max(CH[r]['cfg']['trees'] for r in reps)
        res = {r: np.full(len(tabs[r]), np.nan) for r in reps}
        for f in range(FOLDS):
            t0 = time.time()
            parts = []
            for r in (L.REPOS if cfg['train'] == 'pooled' else reps):
                d = RK.span_filter(tabs[r], cfg['span'])
                parts.append(d[d['k'].map(fo[r]).values != f])
            tr = pd.concat(parts, ignore_index=True)
            X, names = RK.matrix(tr, cfg['cols'], cfg['qnorm'])
            grp = tr.groupby('qid', sort=False).size().values
            assert len(grp) == tr['qid'].nunique() and (np.diff(tr['qid'].values) != 0).sum() + 1 == len(grp), 'queries not contiguous'
            bst = lgb.train(params(cfg), lgb.Dataset(X, label=tr['label'].values, group=grp, feature_name=names), num_boost_round=ntrees)
            for r in reps:
                m = (tabs[r]['k'].map(fo[r]) == f).values
                res[r][m] = bst.predict(RK.matrix(tabs[r][m], cfg['cols'], cfg['qnorm'])[0], num_iteration=CH[r]['cfg']['trees'])
            print('oof', reps, 'fold', f, 'rows', len(tr), 'trees', ntrees, '%.0f s' % (time.time() - t0), flush=True)
        for r in reps:
            assert not np.isnan(res[r]).any(), r
            np.save(f'{OUT}/oof/{r}.npy', res[r])


def block_cols(b, S):
    """S: [T, N] first-pass scores (-inf = not a candidate). Columns over each task's top TOPK files other than the candidate."""
    T, N = S.shape
    Cb = (b.W() > 0).astype(np.float32).tocsr()                 # joint change before the cut-off (2..50-file commits)
    Wi = b.W(365, True).tocsr()                                 # the card's INV365 weight
    if b.imports:
        a = np.array(b.imports)
        A = sp.coo_matrix((np.ones(len(a), np.float32), (a[:, 0], a[:, 1])), shape=(N, N)).tocsr()
        A = ((A + A.T) > 0).astype(np.float32).tolil(); A.setdiag(0); A = A.tocsr()
    else:
        A = sp.csr_matrix((N, N), dtype=np.float32)
    dirs = np.unique([os.path.dirname(p) for p in b.paths], return_inverse=True)[1]
    S = S.copy(); S[np.arange(T), b.seeds] = -np.inf
    order = np.argsort(-S, axis=1, kind='stable')[:, :TOPK]
    out = {c: np.zeros((T, N), np.float32) for c in COLS}
    for t in range(T):
        G = order[t][np.isfinite(S[t, order[t]])]
        if not len(G):
            continue
        w = 1.0 / np.arange(1, len(G) + 1)
        out['PRF_NCO'][t] = np.asarray(Cb[G].sum(0)).ravel()     # no diagonal: a file is never counted against itself
        out['PRF_NIMP'][t] = np.asarray(A[G].sum(0)).ravel()
        nd = np.bincount(dirs[G], minlength=dirs.max() + 1)[dirs].astype(np.float32)
        nd[G] -= 1
        out['PRF_NDIR'][t] = nd
        out['PRF_WCO'][t] = w @ Wi[G].toarray()
    return out


def cols():
    for r in L.REPOS:
        t0 = time.time()
        rep = L.Repo(r)
        for split, src in (('train', f'{OUT}/oof/{r}.npy'), ('tune', f'/t2/rank/B2/{r}.npy')):
            df = RK.table(r, split)
            s = np.load(src); assert len(s) == len(df), (r, split, len(s), len(df))
            for k, g in df.groupby('k').groups.items():
                idx = np.asarray(g); b = rep.block(int(k))
                S = np.full((len(b.tasks), b.N), -np.inf)
                S[df['task'].values[idx], df['cand'].values[idx]] = s[idx]
                for c, M in block_cols(b, S).items():
                    d = f'{OUT}/prf/{c}/{r}'; os.makedirs(d, exist_ok=True)
                    np.save(f'{d}/{int(k)}.npy', M)
        print('cols', r, '%.0f s' % (time.time() - t0), flush=True)


def score():
    import score as SC   # T2's scorer helpers, unchanged
    res = {}
    for r in L.REPOS:
        df = RK.table(r, 'tune')
        for name, f in (('B2', f'/t2/rank/B2/{r}.npy'), ('PRF', f'{OUT}/rank/PRF/{r}.npy')):
            s = np.load(f); assert len(s) == len(df)
            for m, v in SC.commit_means(SC.per_query(df, s), r).items():
                res.setdefault(name, {}).setdefault(m, {}).update(v)
    out = {}
    for m in ('p10', 'r10', 'r10_without', 'r10_with'):
        for scope in L.REPOS + ['pooled']:
            fx = {c: v for c, v in res['PRF'][m].items() if scope == 'pooled' or c[0] == scope}
            fy = {c: v for c, v in res['B2'][m].items() if scope == 'pooled' or c[0] == scope}
            out['PRF-B2|%s|%s' % (m, scope)] = v = SC.compare(fx, fy)
            print('%-28s %.4f vs %.4f  %+.4f [%+.4f, %+.4f] n=%d' % ('%s %s' % (m, scope), v['a'], v['b'], v['diff'], v['lo'], v['hi'], v['n']))
    json.dump(out, open(f'{OUT}/score.json', 'w'), indent=1)


if __name__ == '__main__':
    {'oof': oof, 'cols': cols, 'score': score}[sys.argv[1]]()
