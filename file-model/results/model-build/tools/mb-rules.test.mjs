// Each case names the break it catches: a row test that would run with the network on, on another image, or chain a
// second command, must be refused before the landing check runs it.
import test from 'node:test';
import assert from 'node:assert/strict';
import { refusal } from './mb-rules.mjs';

const ok = 'docker run --rm --network none -v $MB_COPY:/w -w /w --entrypoint python d2-embed-gpu:3 -m unittest -v';

test('the dry landing form runs', () => { assert.equal(refusal(ok), null); });
test('--network=none form runs', () => { assert.equal(refusal('docker run --rm --network=none d2-embed-gpu:4 python -V'), null); });
test('no network option: refused (default bridge has the network on)', () => {
  assert.match(refusal('docker run --rm d2-embed-gpu:3 python -V'), /network options \[\]/);
});
test('network host: refused', () => { assert.match(refusal('docker run --rm --network host d2-embed-gpu:3 python -V'), /network options/); });
test('none then a second --net bridge: refused', () => {
  assert.match(refusal('docker run --network none --net bridge d2-embed-gpu:3 python -V'), /network options/);
});
test('another image: refused', () => { assert.match(refusal('docker run --network none python:3.11 python -V'), /names no image/); });
test('a chained second command: refused', () => { assert.match(refusal(ok + ' && curl x'), /shell operator/); });
test('a command substitution: refused', () => { assert.match(refusal('docker run --network none d2-embed-gpu:3 $(curl x)'), /shell operator/); });
test('not docker run: refused', () => { assert.match(refusal('python -m unittest'), /docker run/); });
test('--privileged: refused', () => { assert.match(refusal('docker run --privileged --network none d2-embed-gpu:3 x'), /privileged/); });
