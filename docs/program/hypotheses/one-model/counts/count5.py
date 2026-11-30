import os, sys, json, time, statistics, glob, torch, transformers
from transformers import AutoTokenizer, AutoModelForCausalLM, AutoModelForSequenceClassification
RUN = '/run'; OUT = '/out'
MODELS = {'qwen3-reranker-0.6b': RUN + '/models/qwen3-reranker-0.6b',
          'gte-reranker-modernbert-base': RUN + '/models/gte-reranker-modernbert-base'}
LENS = [700, 350]; BATCHES = [8, 16, 32, 64]; NPAIRS = 128; WARM = 2; REPS = 3; QTOK = 200
res = {'torch': torch.__version__, 'transformers': transformers.__version__,
       'device': torch.cuda.get_device_name(0), 'settings': [], 'together': {}}
def log(*a):
    print(*a, flush=True)
    with open(OUT + '/result.json', 'w') as f: json.dump(res, f, indent=1)
free, total = torch.cuda.mem_get_info(); res['card_free_at_start_MiB'] = free // 2**20; res['card_total_MiB'] = total // 2**20
log('start', res['device'], 'free MiB', res['card_free_at_start_MiB'], 'of', res['card_total_MiB'])
texts = []
for p in sorted(glob.glob(RUN + '/inputs/*')):
    texts.append(open(p, encoding='utf-8', errors='replace').read())
log('input files', len(texts), 'chars', sum(map(len, texts)))
def chunks(tok, n, count, offset):
    # count distinct token chunks of n tokens each, taken from the files
    out = []; k = 0
    while len(out) < count:
        ids = tok(texts[(k + offset) % len(texts)], add_special_tokens=False)['input_ids']
        start = ((k * 7919 + offset * 131) % max(1, len(ids) - n)) if len(ids) > n else 0
        piece = ids[start:start + n]
        k += 1
        if len(piece) == n: out.append(piece)
        if k > 100000: raise SystemExit('not enough text')
    return out
def build_qwen(tok, L):
    pre = tok("<|im_start|>system\nJudge whether the Document meets the requirements based on the Query and the Instruct provided. Note that the answer can only be \"yes\" or \"no\".<|im_end|>\n<|im_start|>user\n", add_special_tokens=False)['input_ids']
    suf = tok("<|im_end|>\n<|im_start|>assistant\n<think>\n\n</think>\n\n", add_special_tokens=False)['input_ids']
    ins = tok("<Instruct>: Given a question about a code repository, retrieve the source file that answers it\n<Query>: ", add_special_tokens=False)['input_ids']
    mid = tok("\n<Document>: ", add_special_tokens=False)['input_ids']
    fixed = len(pre) + len(suf) + len(ins) + len(mid)
    q = QTOK if L == 700 else 100
    d = L - fixed - q
    qs = chunks(tok, q, NPAIRS, 1); ds = chunks(tok, d, NPAIRS, 5)
    seqs = [pre + ins + a + mid + b + suf for a, b in zip(qs, ds)]
    assert all(len(s) == L for s in seqs), set(len(s) for s in seqs)
    return seqs, {'question_tokens': q, 'code_tokens': d, 'template_tokens': fixed}
def build_gte(tok, L):
    q = QTOK if L == 700 else 100
    d = L - q - 3
    qs = chunks(tok, q, NPAIRS, 1); ds = chunks(tok, d, NPAIRS, 5)
    seqs = [[tok.cls_token_id] + a + [tok.sep_token_id] + b + [tok.sep_token_id] for a, b in zip(qs, ds)]
    assert all(len(s) == L for s in seqs), set(len(s) for s in seqs)
    return seqs, {'question_tokens': q, 'code_tokens': d, 'template_tokens': 3}
def load(name):
    path = MODELS[name]
    tok = AutoTokenizer.from_pretrained(path, local_files_only=True, trust_remote_code=False)
    if name.startswith('qwen'):
        tok.padding_side = 'left'
        m = AutoModelForCausalLM.from_pretrained(path, local_files_only=True, trust_remote_code=False, use_safetensors=True, torch_dtype=torch.float16)
    else:
        m = AutoModelForSequenceClassification.from_pretrained(path, local_files_only=True, trust_remote_code=False, use_safetensors=True, torch_dtype=torch.float16)
    return tok, m.to('cuda').eval()
def make_runner(name, tok, m):
    if name.startswith('qwen'):
        yes = tok.convert_tokens_to_ids('yes'); no = tok.convert_tokens_to_ids('no')
        def run(batch):  # batch: list of equal-length id lists; left padding is a no-op for equal lengths
            ids = torch.tensor(batch, device='cuda'); att = torch.ones_like(ids)
            h = m.model(input_ids=ids, attention_mask=att).last_hidden_state[:, -1, :]
            lg = m.lm_head(h)[:, [no, yes]].float()
            return torch.log_softmax(lg, dim=1)[:, 1].exp()
    else:
        def run(batch):
            ids = torch.tensor(batch, device='cuda'); att = torch.ones_like(ids)
            return m(input_ids=ids, attention_mask=att).logits.view(-1).float()
    return run
def timed_pass(run, seqs, bs):
    torch.cuda.synchronize(); t = time.perf_counter()
    for i in range(0, len(seqs), bs): run(seqs[i:i + bs])
    torch.cuda.synchronize(); return time.perf_counter() - t
def bench(name, tok, m, run, L, seqs, info, bs, mem_note=None):
    rec = {'model': name, 'length': L, 'batch': bs, **info}
    try:
        torch.cuda.empty_cache(); torch.cuda.reset_peak_memory_stats()
        with torch.inference_mode():
            for i in range(WARM): run(seqs[i * bs % NPAIRS:][:bs] if (i * bs % NPAIRS) + bs <= NPAIRS else seqs[:bs])
            ts = [timed_pass(run, seqs, bs) for _ in range(REPS)]
        t = statistics.median(ts); tps = NPAIRS * L / t
        rec.update(times_s=ts, median_s=t, tokens_per_s=tps, seconds_per_64000=64000 / tps,
                   peak_alloc_MiB=torch.cuda.max_memory_allocated() // 2**20)
    except torch.cuda.OutOfMemoryError as e:
        rec.update(oom=True); torch.cuda.empty_cache()
    res['settings'].append(rec); log(json.dumps(rec))
    return rec
built = {}
best = {}
for name in MODELS:
    tok, m = load(name); run = make_runner(name, tok, m)
    res.setdefault('weights_MiB', {})[name] = torch.cuda.memory_allocated() // 2**20
    log('loaded', name, 'weights MiB', res['weights_MiB'][name])
    for L in LENS:
        seqs, info = (build_qwen if name.startswith('qwen') else build_gte)(tok, L)
        built[(name, L)] = (seqs, info)
        for bs in BATCHES: bench(name, tok, m, run, L, seqs, info, bs)
    ok = [r for r in res['settings'] if r['model'] == name and r['length'] == 700 and 'tokens_per_s' in r]
    best[name] = max(ok, key=lambda r: r['tokens_per_s'])['batch']; res.setdefault('best_batch_700', {})[name] = best[name]
    del m, run; torch.cuda.empty_cache()
# both together
loaded = {n: load(n) for n in MODELS}
runners = {n: make_runner(n, *loaded[n]) for n in MODELS}
res['together']['weights_MiB'] = torch.cuda.memory_allocated() // 2**20
torch.cuda.reset_peak_memory_stats()
for n in MODELS:
    seqs, info = built[(n, 700)]; bs = best[n]
    with torch.inference_mode():
        for i in range(WARM): runners[n](seqs[:bs])
        t = timed_pass(runners[n], seqs, bs)
    res['together'][n] = {'batch': bs, 'seconds': t, 'tokens_per_s': NPAIRS * 700 / t}
    log('together', n, json.dumps(res['together'][n]))
res['together']['peak_alloc_MiB'] = torch.cuda.max_memory_allocated() // 2**20
free, total = torch.cuda.mem_get_info(); res['together']['card_free_after_MiB'] = free // 2**20
res['done'] = True; log('done', json.dumps(res['together']))
