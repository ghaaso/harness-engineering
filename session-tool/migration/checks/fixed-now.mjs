// Preloaded with NODE_OPTIONS=--import=<this file> and FIXED_NOW=<epoch ms>: Date.now() and new Date() give that moment,
// so today's reader (monitor/build/snapshot.mjs takes Date.now()) can be run on a frozen fixture.
const fixed = Number(process.env.FIXED_NOW);
if (fixed) {
  const Real = Date;
  class Fixed extends Real { constructor(...a) { if (a.length === 0) super(fixed); else super(...a); } static now() { return fixed; } }
  globalThis.Date = Fixed;
}
