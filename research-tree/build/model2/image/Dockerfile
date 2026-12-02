# d2-embed-gpu:4 = d2-embed-gpu:3 plus the 18 hash-locked wheels (mb-ENV, spec M14). Built with --network none.
# Build context: the wheel folder (C:/research-runs/model2/wheels). The lock comes as the named context "lock".
FROM d2-embed-gpu:3
COPY --from=lock wheels.lock /tmp/wheels.lock
COPY . /tmp/wheels
RUN pip install --no-index --no-deps --require-hashes --find-links /tmp/wheels -r /tmp/wheels.lock \
    && rm -rf /tmp/wheels /tmp/wheels.lock
