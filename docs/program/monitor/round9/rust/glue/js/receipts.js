// What became of each answer, stop and undo the page sent (repair O4, unit tr-U9). The page says only what the tool's
// server reported, never more:
//   saved      the line is in the outbox and no relay carries it (a server without one)
//   accepted   the relay queued it under an id; no session has taken it yet
//   refused    the server did not take it (the session does not wait now, a short id, an empty answer), with the reason
//   delivered  the session's relay took it
//   applied    the session acted on it (a turn started with the answer; the abort of a stop returned)
//   too-late   a stop that met no running turn, or an undo after the stop had gone
//   undone     a stop taken back before it was sent
//   failed     the session's relay said it did not work, no session took it in time, or the server did not answer
// States only move forward: a late "delivered" after "applied" changes nothing. The reply to POST /outbox gives the
// first state and the id; the stream's `receipt` events give the rest. An event that comes before its reply is kept and
// applied once the reply names its id.
// Plain script with no page access: the page uses window.Receipts, node loads it with require (receipts.test.mjs).
(function (root) {
  'use strict';
  var RANK = { saved: 0, accepted: 1, delivered: 2, applied: 3, failed: 3, refused: 3, 'too-late': 3, undone: 3 };
  var FINAL = 3;
  var NAME = { answer: 'Answer', prompt: 'Message', stop: 'Stop' };

  function known(state) { return typeof state === 'string' && Object.prototype.hasOwnProperty.call(RANK, state); }

  function create() {
    var byId = {};       // id -> receipt
    var early = {};      // id -> events heard before the reply that names the id
    var local = 0;       // ids for actions the server gave none (refused, not sent)

    // Moves a receipt to `state` when that is a step forward from a state that is not final; true when it moved.
    function move(r, state, reason) {
      if (!known(state) || RANK[r.state] >= FINAL || RANK[state] <= RANK[r.state]) return false;
      r.state = state;
      r.reason = reason || '';
      return true;
    }

    // The reply to POST /outbox for an action of `kind` on the session tagged `tag`. `status` is the HTTP status (0 when
    // the request failed), `body` the parsed JSON or null. Returns the receipt the page shows.
    function reply(kind, tag, status, body) {
      var b = body && typeof body === 'object' ? body : null;
      var state = b && known(b.state) ? b.state : '';
      var reason = b && typeof b.reason === 'string' ? b.reason : '';
      if (!state) {
        state = 'failed';
        reason = status ? 'the tool\'s server answered ' + status + ' without saying what became of it' : 'the tool\'s server did not answer';
      }
      var id = b && typeof b.id === 'string' && b.id ? b.id : '';
      if (kind === 'undo-stop') {
        // the undo's own result; it names the stop it was about
        var stop = id ? byId[id] || null : null;
        if (stop && state === 'undone') move(stop, 'undone', '');
        return { id: id, kind: kind, tag: tag, state: state, reason: reason, about: stop };
      }
      local += 1;
      var r = { id: id || 'local-' + local, kind: kind, tag: tag, state: state, reason: reason };
      byId[r.id] = r;
      (early[r.id] || []).forEach(function (e) { move(r, e.state, e.reason); });
      delete early[r.id];
      return r;
    }

    // A `receipt` event of the stream: { id, session, state, at, reason? }. Returns the receipt when it moved, else null.
    function event(e) {
      if (!e || typeof e.id !== 'string' || !known(e.state)) return null;
      var r = byId[e.id];
      if (!r) { (early[e.id] = early[e.id] || []).push({ state: e.state, reason: e.reason || '' }); return null; }
      return move(r, e.state, e.reason) ? r : null;
    }

    function get(id) { return byId[id] || null; }

    return { reply: reply, event: event, get: get };
  }

  // The words for a receipt: what happened to it, and nothing that has not.
  function words(r) {
    var who = String(r.tag || 'the session');
    var why = r.reason ? ': ' + r.reason : '';
    if (r.kind === 'undo-stop') {
      if (r.state === 'undone') return 'Undone: the stop for ' + who + ' was taken back before it was sent.';
      if (r.state === 'too-late') return 'Too late to undo: the stop for ' + who + ' had already gone to the session.';
      if (r.state === 'refused') return 'Nothing to undo for ' + who + why + '.';
      return 'The undo for ' + who + ' failed' + why + '.';
    }
    var what = (NAME[r.kind] || 'Action') + ' for ' + who;
    switch (r.state) {
      case 'saved': return what + ' is saved in the outbox. Nothing carries it into the session.';
      case 'accepted': return r.kind === 'stop'
        ? what + ' accepted. It goes to the session in 8 s unless you undo it; not yet delivered.'
        : what + ' accepted. Waiting for the session to take it; not yet delivered.';
      case 'delivered': return what + ' reached the session. Not yet applied.';
      case 'applied': return r.kind === 'stop'
        ? what + ' applied: the session aborted its running turn.'
        : what + ' applied: the session started a turn with it.';
      case 'too-late': return what + ' came too late' + why + '.';
      case 'undone': return what + ' was undone before it was sent.';
      case 'refused': return what + ' was refused' + why + '.';
      default: return what + ' failed' + why + '.';
    }
  }

  var api = { create: create, words: words, STATES: Object.keys(RANK) };
  if (typeof module !== 'undefined' && module.exports) module.exports = api; else root.Receipts = api;
})(typeof window !== 'undefined' ? window : globalThis);
