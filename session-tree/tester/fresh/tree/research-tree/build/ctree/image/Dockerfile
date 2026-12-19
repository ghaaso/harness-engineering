# ctree-counts:1 = python:3.11-slim-bookworm plus the 8 hash-locked wheels of wheels.lock. Built with --network none.
# Stage 0 of the session tree build runs its counts and the model build's map code (mb-PARSE, mb-REPLAY, mb-STORES) in it,
# in place of d2-embed-gpu:4 (x86_64 + GPU), on an arm64 Mac without a card. Parsers: Python, JavaScript, TypeScript, TSX,
# as in d2-embed-gpu:4; other languages raise GrammarUnavailable there and here.
# git (the model build's replay runs git) comes from the 17 Debian packages of debs.lock, as d2-embed-gpu's base gets it by apt.
# Build: docker build --network none -t ctree-counts:1 --build-context lock=<this folder> --build-context debs=~/ctree-build/debs
#        -f <this>/Dockerfile ~/ctree-build/wheels
FROM python:3.11-slim-bookworm
COPY --from=lock wheels.lock /tmp/wheels.lock
COPY . /tmp/wheels
RUN pip install --no-cache-dir --no-index --no-deps --require-hashes --find-links /tmp/wheels -r /tmp/wheels.lock \
    && rm -rf /tmp/wheels /tmp/wheels.lock
COPY --from=lock debs.lock /tmp/debs.lock
COPY --from=debs . /tmp/debs
RUN cd /tmp/debs && grep -v '^#' /tmp/debs.lock | sha256sum -c --quiet - \
    && dpkg -i /tmp/debs/*.deb >/dev/null && rm -rf /tmp/debs /tmp/debs.lock && git --version
