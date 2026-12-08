// node --test glue/js/connection.test.mjs : the live mark's state machine, logic only (repair O2).
import test from 'node:test';
import assert from 'node:assert/strict';
import { createRequire } from 'node:module';
const Connection = createRequire(import.meta.url)('./connection.js');

function make() {
  const t = { ms: 1_000_000 };
  const c = Connection.create({ now: () => t.ms });
  return { t, c };
}

test('open, tick, error, 31 s of silence: connecting, live, disconnected', () => {
  const { t, c } = make();
  assert.equal(c.state(), 'connecting');
  assert.equal(c.label().live, false);
  c.open();
  assert.equal(c.state(), 'live');
  assert.equal(c.tick(1), true);
  assert.equal(c.state(), 'live');
  c.error();
  assert.equal(c.state(), 'disconnected');
  c.open();
  assert.equal(c.state(), 'live');
  t.ms += 31_000;
  assert.equal(c.state(), 'disconnected');
});

test('Live is never shown while connecting or disconnected', () => {
  const { t, c } = make();
  assert.doesNotMatch(c.label().text, /Live/);
  c.open();
  c.accept(5);
  assert.match(c.label().text, /^Live/);
  c.error();
  assert.doesNotMatch(c.label().text, /Live/);
  assert.match(c.label().text, /^Disconnected/);
  c.open();
  t.ms += 31_000;
  assert.equal(c.label().live, false);
  assert.doesNotMatch(c.label().text, /Live/);
  assert.match(c.label().text, /last read 31 s ago/);
});

test('silence of 29 s is still live, a tick every 15 s keeps it live', () => {
  const { t, c } = make();
  c.open();
  t.ms += 29_000;
  assert.equal(c.state(), 'live');
  c.tick(1);
  t.ms += 29_000;
  assert.equal(c.state(), 'live');
  c.tick(1);
  t.ms += 31_000;
  assert.equal(c.state(), 'disconnected');
});

test('a line after silence shows the stream alive again', () => {
  const { t, c } = make();
  c.open();
  t.ms += 31_000;
  assert.equal(c.state(), 'disconnected');
  c.heard();
  assert.equal(c.state(), 'live');
});

test('a newer snapshot stamp on a tick asks for a reload, an older one is ignored', () => {
  const { c } = make();
  c.open();
  assert.equal(c.accept(100), true);
  assert.equal(c.held(), 100);
  assert.equal(c.tick(100), false);
  assert.equal(c.tick(99), false);
  assert.equal(c.tick(101), true);
  assert.equal(c.accept(99), false);
  assert.equal(c.held(), 100);
  assert.equal(c.accept(101), true);
  assert.equal(c.held(), 101);
  assert.equal(c.tick(101), false);
});

test('a snapshot without a stamp is taken in and does not move the held stamp', () => {
  const { c } = make();
  assert.equal(c.accept(100), true);
  assert.equal(c.accept(0), true);
  assert.equal(c.held(), 100);
  assert.equal(c.tick(undefined), false);
});

test('open asks for a read at the first open and after a gap, not on a plain re-open', () => {
  const { c } = make();
  assert.equal(c.open(), true);
  c.accept(1);
  assert.equal(c.open(), false);
  c.error();
  assert.equal(c.open(), true);
});

test('the label counts the seconds since the last snapshot read', () => {
  const { t, c } = make();
  c.open();
  assert.match(c.label().text, /sessions read not yet/);
  c.accept(7);
  t.ms += 12_000;
  assert.match(c.label().text, /sessions read 12 s ago/);
});
