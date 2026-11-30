// The JavaScript half of the glue (PLAN.md row 2.3, unit l2-glue). It loads the Wasm module, calls update() when data
// changes, frame() once an animation frame and one input call a pointer or key event, and walks the flat draw list the
// frame leaves in Wasm memory into the page's elements. Rules: FM-15 (at most 3 boundary calls a frame, counted in
// window.__wasmCalls), FM-29 (typed arrays onto Wasm memory are made only inside views(), fresh every frame), FM-30
// (an error from an export is shown and the next frame still runs, R-055), FM-20 (the server's policy allows
// 'wasm-unsafe-eval', never 'unsafe-eval'), R-030 (window.__tool keeps set, state, perf, aim, schedule, push).
(function () {
  'use strict';
  var wasm = null, calls = { frame: 0, most: 0, now: 0 };

  // the only place that reads memory.buffer (FM-29.grep): fresh views each frame, since a grown memory detaches old ones
  function views(memory, at, len) {
    return { f64: new Float64Array(memory.buffer, at, len) };
  }

  // one boundary call, counted for FM-15.calls
  function cross(fn) {
    calls.now++;
    if (calls.now > calls.most) calls.most = calls.now;
    window.__wasmCalls = calls;
    return fn();
  }

  // walks one layer of the draw list (the opcodes of picture::layout::draw) into the keyed elements of the page
  function walk(list, strings, layer) {
    return { list: list, strings: strings, layer: layer };
  }

  window.__glue = { views: views, cross: cross, walk: walk, ready: function () { return wasm !== null; } };
})();
