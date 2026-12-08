// The live mark's state machine (repair O2, unit tr-U8). The page shows what its data connection says, never more:
//   connecting   no open yet
//   live         the event stream is open and something (a tick, a data line, a hook line) was heard in the last 30 s
//   disconnected the stream reported an error, or nothing was heard for 30 s (two server ticks of 15 s)
// "Live" is only ever in the label of the state "live". The snapshot stamp (madeMs) is kept: a tick with a newer stamp
// asks the page to reload /data.json (it heals a missed data line); an older stamp is ignored.
// Plain script with no page access: the page uses window.Connection, node loads it with require (connection.test.mjs).
// The clock is given in, so a test runs 31 s of silence at once.
(function (root) {
  'use strict';
  var SILENCE_MS = 30000;

  function create(opts) {
    var o = opts || {};
    var clock = typeof o.now === 'function' ? o.now : function () { return Date.now(); };
    var silence = o.silenceMs > 0 ? o.silenceMs : SILENCE_MS;
    var st = 'connecting';     // the state as last set by an event
    var heard = 0;             // when something was last heard on the stream
    var held = 0;              // the newest snapshot stamp taken in (0: none yet)
    var readAt = 0;            // when a snapshot was last taken in (the clock's time)
    var wasDown = false;       // an error or silence happened since the last open

    function hear() { st = 'live'; heard = clock(); }

    // The state now: an open stream that has been silent too long counts as disconnected, whatever the last event said.
    function state() {
      if (st === 'live' && clock() - heard > silence) { st = 'disconnected'; wasDown = true; }
      return st;
    }

    var self = {
      state: state,
      // The stream opened. Returns true when the page should read /data.json (a first open, or after a gap).
      open: function () {
        var again = wasDown || readAt === 0;
        wasDown = false; hear();
        return again;
      },
      // The stream reported an error. EventSource reconnects by itself and fires open again.
      error: function () { st = 'disconnected'; wasDown = true; },
      // A line from the stream (data, hook): it proves the connection is alive.
      heard: hear,
      // A tick with the server's snapshot stamp. Returns true when the stamp is newer than the held one.
      tick: function (madeMs) {
        hear();
        return (+madeMs || 0) > held;
      },
      // A snapshot (a data.json) with its stamp is about to be taken in. False: it is older than the held one, ignore it.
      accept: function (madeMs) {
        var m = +madeMs || 0;
        if (m && m < held) return false;
        if (m > held) held = m;
        readAt = clock();
        return true;
      },
      held: function () { return held; },
      // What the bar shows: { state, live, text }. The seconds are those since a snapshot was taken in.
      label: function () {
        var s = state();
        var ago = readAt ? Math.max(0, Math.round((clock() - readAt) / 1000)) + ' s ago' : 'not yet';
        if (s === 'live') return { state: s, live: true, text: 'Live · sessions read ' + ago + ' · a hook call shows within a second' };
        if (s === 'disconnected') return { state: s, live: false, text: 'Disconnected · last read ' + ago };
        return { state: s, live: false, text: 'Connecting…' };
      }
    };
    return self;
  }

  var api = { create: create, SILENCE_MS: SILENCE_MS };
  if (typeof module !== 'undefined' && module.exports) module.exports = api; else root.Connection = api;
})(typeof window !== 'undefined' ? window : globalThis);
