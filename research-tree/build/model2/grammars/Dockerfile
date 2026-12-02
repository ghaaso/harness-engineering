# d2-embed-gpu:5 = d2-embed-gpu:4 plus the language pack's parsers archive (mb-GRAM, spec M14). Built with --network none.
# Build context: C:/research-runs/model2/grammars (the archive and parsers.json); the lock comes as the named context "lock".
FROM d2-embed-gpu:4
COPY --from=lock grammars.lock /tmp/grammars.lock
COPY parsers-linux-x86_64.tar.zst parsers.json /tmp/g/
RUN python - <<'PY'
import hashlib, os
from backports.zstd import tarfile
lock = {l.split()[0]: l.split() for l in open('/tmp/grammars.lock') if l.strip() and not l.startswith('#')}
for name in ('parsers-linux-x86_64.tar.zst', 'parsers.json'):
    p = '/tmp/g/' + name
    _, sha, size = lock[name]
    assert os.path.getsize(p) == int(size), name
    assert hashlib.sha256(open(p, 'rb').read()).hexdigest() == sha, name
libs = '/opt/ts-pack/tree-sitter-language-pack/v1.28.0/libs'
os.makedirs(libs)
with tarfile.open('/tmp/g/parsers-linux-x86_64.tar.zst') as t:
    t.extractall(libs, filter='data')
PY
RUN cp /tmp/g/parsers.json /opt/ts-pack/tree-sitter-language-pack/v1.28.0/manifest.json && rm -rf /tmp/g /tmp/grammars.lock
ENV TREE_SITTER_LANGUAGE_PACK_CACHE_DIR=/opt/ts-pack
