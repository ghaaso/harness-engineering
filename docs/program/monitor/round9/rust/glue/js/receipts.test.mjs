// node --test glue/js/receipts.test.mjs : the receipts of the page's actions, logic only (repair O4). Each action id
// goes through the states the tool's server reports (saved, accepted, refused, too late, delivered, applied, failed),
// only forward, and the words never claim a state that was not reported.
import test from 'node:test';
import assert from 'node:assert/strict';
import { createRequire } from 'node:module';
const Receipts = createRequire(import.meta.url)('./receipts.js');

const accepted = (id) => ({ ok: true, queued: true, id, state: 'accepted' });

test('an answer goes accepted, delivered, applied as the server reports, and says only that', () => {
  const t = Receipts.create();
  const r = t.reply('answer', 'TMBP', 200, accepted('r1'));
  assert.equal(r.id, 'r1');
  assert.equal(r.state, 'accepted');
  assert.doesNotMatch(Receipts.words(r), /applied|reached|outbox/);
  assert.equal(t.event({ id: 'r1', session: '9c62e3ac', state: 'delivered', at: 1 }), r);
  assert.equal(r.state, 'delivered');
  assert.match(Receipts.words(r), /reached the session\. Not yet applied/);
  t.event({ id: 'r1', session: '9c62e3ac', state: 'applied', at: 2 });
  assert.equal(r.state, 'applied');
  assert.match(Receipts.words(r), /applied/);
});

test('a late delivered after applied does not move it back', () => {
  const t = Receipts.create();
  const r = t.reply('answer', 'TMBP', 200, accepted('r2'));
  t.event({ id: 'r2', state: 'applied' });
  assert.equal(t.event({ id: 'r2', state: 'delivered' }), null);
  assert.equal(r.state, 'applied');
});

test('a refused answer is refused with its reason and no id of the server, never queued', () => {
  const t = Receipts.create();
  const r = t.reply('answer', 'ISFT', 409, { ok: false, queued: false, state: 'refused', reason: 'it does not wait for you now' });
  assert.equal(r.state, 'refused');
  assert.match(r.id, /^local-/);
  const w = Receipts.words(r);
  assert.match(w, /refused: it does not wait for you now/);
  assert.doesNotMatch(w, /outbox|accepted|reached|applied/);
  assert.equal(t.event({ id: r.id, state: 'applied' }), null);
  assert.equal(r.state, 'refused');
});

test('saved: a server with no relay says nothing carries it', () => {
  const t = Receipts.create();
  const r = t.reply('answer', 'TMB2', 200, { ok: true, queued: true, state: 'saved' });
  assert.equal(r.state, 'saved');
  assert.match(Receipts.words(r), /Nothing carries it/);
});

test('failed: an item no session took, a relay that could not act, a server that did not answer', () => {
  const t = Receipts.create();
  const r = t.reply('answer', 'FPCA', 200, accepted('r3'));
  t.event({ id: 'r3', state: 'failed', reason: 'no session took it within 60 s' });
  assert.equal(r.state, 'failed');
  assert.match(Receipts.words(r), /failed: no session took it within 60 s/);
  const down = t.reply('stop', 'FPCA', 0, null);
  assert.equal(down.state, 'failed');
  assert.match(Receipts.words(down), /did not answer/);
  const odd = t.reply('answer', 'FPCA', 500, { ok: false, reason: 'the outbox could not be written' });
  assert.equal(odd.state, 'failed');
});

test('a stop that met no running turn is too late', () => {
  const t = Receipts.create();
  const r = t.reply('stop', 'RMTA', 200, accepted('r4'));
  assert.match(Receipts.words(r), /8 s unless you undo it; not yet delivered/);
  t.event({ id: 'r4', state: 'delivered' });
  t.event({ id: 'r4', state: 'too-late', reason: 'no turn was running when it came' });
  assert.equal(r.state, 'too-late');
  assert.match(Receipts.words(r), /too late: no turn was running/);
});

test('an undo in time marks the stop undone; an undo after delivery is too late and leaves the stop delivered', () => {
  const t = Receipts.create();
  const held = t.reply('stop', 'TMBP', 200, accepted('r5'));
  const undo = t.reply('undo-stop', 'TMBP', 200, { ok: true, queued: true, id: 'r5', state: 'undone' });
  assert.equal(undo.state, 'undone');
  assert.equal(held.state, 'undone');
  assert.match(Receipts.words(undo), /taken back before it was sent/);

  const gone = t.reply('stop', 'ISFT', 200, accepted('r6'));
  t.event({ id: 'r6', state: 'delivered' });
  const late = t.reply('undo-stop', 'ISFT', 409, { ok: false, queued: false, id: 'r6', state: 'too-late', reason: 'the stop had gone' });
  assert.equal(late.state, 'too-late');
  assert.equal(gone.state, 'delivered');
  assert.match(Receipts.words(late), /Too late to undo/);
  assert.doesNotMatch(Receipts.words(late), /^Undone/);
});

test('an event heard before its reply is applied once the reply names the id', () => {
  const t = Receipts.create();
  assert.equal(t.event({ id: 'r7', state: 'delivered' }), null);
  const r = t.reply('answer', 'TMBP', 200, accepted('r7'));
  assert.equal(r.state, 'delivered');
});

test('the states are the seven the server reports, and undone', () => {
  assert.deepEqual([...Receipts.STATES].sort(), ['accepted', 'applied', 'delivered', 'failed', 'refused', 'saved', 'too-late', 'undone']);
});
