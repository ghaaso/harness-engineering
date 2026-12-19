// Preloaded with NODE_OPTIONS=--import=<this file> and FIXED_NOW=<epoch ms> into today's server on a fixture (the live
// checks): Date.now() and new Date() start at that moment and run on, so the server's 30 s gap between reads still passes.
// (fixed-now.mjs holds the moment still, for the one-shot read of the data checks.)
const fixed = Number(process.env.FIXED_NOW);
if (fixed) {
  const Real = Date, start = Real.now();
  class Shifted extends Real { constructor(...a) { if (a.length === 0) super(fixed + (Real.now() - start)); else super(...a); } static now() { return fixed + (Real.now() - start); } }
  globalThis.Date = Shifted;
}
