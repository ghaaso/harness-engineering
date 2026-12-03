# ctree-counts:1 = python:3.11-slim-bookworm plus the 8 hash-locked wheels of wheels.lock. Built with --network none.
# Stage 0 of the session tree build runs its counts and the model build's map code (mb-PARSE, mb-REPLAY, mb-STORES) in it,
# in place of d2-embed-gpu:4 (x86_64 + GPU), on an arm64 Mac without a card. Parsers: Python, JavaScript, TypeScript, TSX,
# as in d2-embed-gpu:4; other languages raise GrammarUnavailable there and here.
# Build: docker build --network none -t ctree-counts:1 --build-context lock=<this folder> -f <this>/Dockerfile ~/ctree-build/wheels
FROM python:3.11-slim-bookworm
COPY --from=lock wheels.lock /tmp/wheels.lock
COPY . /tmp/wheels
RUN pip install --no-cache-dir --no-index --no-deps --require-hashes --find-links /tmp/wheels -r /tmp/wheels.lock \
    && rm -rf /tmp/wheels /tmp/wheels.lock \
    && apt-get -v >/dev/null && command -v git >/dev/null || true
