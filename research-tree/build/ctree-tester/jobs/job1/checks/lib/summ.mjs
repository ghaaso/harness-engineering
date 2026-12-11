// Summaries written out by hand for the format checks.
export const S1 = {
  count: 5,
  first: '2026-03-01T10:00:00Z',
  kinds: { build: { count: 2, counts: { cached: 3, targets: 9 } }, deploy: { count: 3, counts: { failed: 1, files: 7 } } },
  last: '2026-03-01T10:09:00Z',
  totals: { cached: 3, failed: 1, files: 7, targets: 9 },
};
export const S0 = { count: 0, first: null, kinds: {}, last: null, totals: {} };
export const S2 = {
  count: 3,
  first: '2026-03-01T10:00:00Z',
  kinds: { 'a,b': { count: 1, counts: { 'x|y': 2 } }, 'say "hi"': { count: 1, counts: { n: 1 } }, 'sp ace': { count: 1, counts: { 'x|y': 5, n: 4 } } },
  last: '2026-03-01T10:00:09Z',
  totals: { n: 5, 'x|y': 7 },
};
