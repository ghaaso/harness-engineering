// The twenty steps of the final pipeline, as the picture's specification gives them (plain words only).
// Shared by build-diagram.mjs (the picture) and build-page.mjs (the page).
export const STEPS = [
  { n: 1, kind: 'person', label: 'The request and the codebase', small: "the person's words; the code at one fixed version", from: '' },
  { n: 2, kind: 'program', label: 'Check the set-up and prove the guards', small: 'plant one fault per guard; a guard that does not refuse stops the job', from: 'process safety' },
  { n: 3, kind: 'program', label: 'Choose the way', small: 'wide, or one of the side roads (the band below)', from: 'workflow engines' },
  { n: 4, kind: 'model', label: 'Name the places the request touches', small: 'in stages, on outlines a program made', from: 'software maintenance' },
  { n: 5, kind: 'model', label: 'The head writes what places must agree on', small: 'names, shapes, contracts, the order: the agreed text', from: 'genome pipelines; compilers' },
  { n: 6, kind: 'program', label: 'Check the agreed text', small: 'every name resolves; no ring; it builds as stubs; one writer per text', from: 'build systems' },
  { n: 7, kind: 'program', label: 'Cut the job into places', small: 'prove which places are independent; what cannot be proved stays in one hand', from: 'compilers' },
  { n: 8, kind: 'program', label: 'Plan the job', small: "floors for this job, model and effort per kind, the looks each kind needs, the budget", from: 'plant control; process safety' },
  { n: 9, kind: 'program', label: 'Put each request together', small: "shared text first (kept in the cache), the place's own text last", from: 'the tree code' },
  { n: 10, kind: 'program', label: 'Admit starts', small: 'the least of the limits decides; redoing comes before new places', from: 'plant control' },
  { n: 11, kind: 'model', label: 'Workers write one place each', small: 'many at once; each returns a proposed change, or says what it lacks', from: 'the cell; genome pipelines' },
  { n: 12, kind: 'program', label: 'Check the form of each answer', small: 'it parses; every name exists; nothing outside its own text', from: '' },
  { n: 13, kind: 'program', label: 'Build and tests that reach the place', small: 'in a check slot', from: '' },
  { n: 14, kind: 'model', label: 'A model looks at the change', small: 'only where no program can test; told nothing of the writer', from: 'process safety' },
  { n: 15, kind: 'program', label: 'Accept', small: 'four tests: current, not stale, inside its own text, the agreed text kept', from: 'databases; build systems' },
  { n: 16, kind: 'program', label: 'Put all accepted changes on one copy', small: 'any order', from: 'genome pipelines' },
  { n: 17, kind: 'program', label: "The codebase's whole check", small: 'once per round; it reports test by test', from: 'large-scale code changes' },
  { n: 18, kind: 'program', label: 'Land once', small: 'only when the whole check has passed on exactly this result', from: 'the cell: a hold that rests closed' },
  { n: 19, kind: 'person', label: 'The change is handed back, with a report', small: "every measure set against this job's floor", from: '' },
  { n: 20, kind: 'program', label: 'Count tokens at every answer', small: 'three levels under each line of the plan: shed, stop, trip', from: 'process safety; plant control' },
];

// What each step takes and gives (the specification's arrow labels).
export const FLOWS = {
  1: { takes: [], gives: ['the request, the base'] },
  2: { takes: ['the request, the base'], gives: ['the set-up holds'] },
  3: { takes: ['the set-up holds'], gives: ['a wide job'] },
  4: { takes: ['a wide job'], gives: ['the start set, with the kind of each change'] },
  5: { takes: ['the start set, with the kind of each change'], gives: ['the agreed text'] },
  6: { takes: ['the agreed text'], gives: ['the agreed text, checked; more places that must adapt'] },
  7: { takes: ['the agreed text, checked; more places that must adapt'], gives: ['places, pieces, the width the job can have'] },
  8: { takes: ['places, pieces, the width the job can have'], gives: ['the plan and the budget'] },
  9: { takes: ['the plan and the budget'], gives: ['ready requests'] },
  10: { takes: ['ready requests', "room left under the budget and the plan's lines"], gives: ['starts'] },
  11: { takes: ['starts'], gives: ['proposed changes', 'four token counts per request'] },
  12: { takes: ['proposed changes'], gives: ['changes in form'] },
  13: { takes: ['changes in form'], gives: ['changes that pass the programs (only where a look is needed)', 'changes that passed their looks'] },
  14: { takes: ['changes that pass the programs (only where a look is needed)'], gives: ['changes that passed their looks'] },
  15: { takes: ['changes that passed their looks'], gives: ['accepted changes'] },
  16: { takes: ['accepted changes'], gives: ['the whole change on one copy'] },
  17: { takes: ['the whole change on one copy'], gives: ['"the whole check passed"'] },
  18: { takes: ['"the whole check passed"'], gives: ["the person's files, changed once"] },
  19: { takes: ["the person's files, changed once"], gives: [] },
  20: { takes: ['four token counts per request'], gives: ["room left under the budget and the plan's lines"] },
};

export const LOOPS = [
  { id: 'A', from: '12, 13 or 14', to: 11, text: 'thrown away, made again (few tries)', pace: 'seconds to a minute' },
  { id: 'B', from: 11, to: 9, text: 'the worker lacks text: add it once, send again', pace: 'one more pass' },
  { id: 'C', from: 10, to: 11, text: 'a second start for a slow one', pace: 'seconds' },
  { id: 'D', from: 15, to: 5, text: 'the agreed text is wrong or silent: held to the end of the round, the head amends', pace: 'a round; three at most; only what was given a changed text runs again' },
  { id: 'E', from: 17, to: 16, text: 'the whole check failed: find the place, swap in a spare or make it again', pace: 'a check' },
  { id: 'F', from: 20, to: 10, text: 'the meter slows the starts', pace: 'every answer' },
  { id: 'G', from: 19, to: 8, text: "counted results set the next job's plan", pace: 'from job to job' },
];

export const QUEUES = [
  { at: 'before step 5', text: 'waits for the naming' },
  { at: 'before step 11', text: 'waits for the agreed text and its checks' },
  { at: 'before step 13', text: 'answers wait for a check slot (kept short)', first: true },
  { at: 'beside step 15', text: 'places on a contested agreement wait for the end of the round' },
  { at: 'before step 17', text: 'everything waits for the last places, then for the whole check' },
  { at: 'under step 10', text: "the whole job waits at the plan's line, and goes on at the reset" },
];

export const SIDE = [
  { t: 'one request (a small job)', session: false },
  { t: 'one hand (places that depend on each other)', session: true },
  { t: 'a pattern (one change at many sites, applied by a program)', session: false },
  { t: 'a search (no clue where to start)', session: true },
  { t: 'with the person (work no check can judge)', session: true },
];
// SIDE order note: the specification says the second, fourth and fifth are sessions.

export const LIMITS = [
  "the person's files change once, after the whole check",
  "the job's budget and the plan's lines",
  'one writer per text',
];

export const PACE = "Whichever limit is tightest: first the head, then the check slots or the meter, then the whole check. The record keeps its name.";

// The stages of the page's first screen: consecutive steps, named in the specification's own words.
export const STAGES = [
  { id: 'setup', name: 'Set up, choose the way', steps: [1, 2, 3], words: null },
  { id: 'name', name: 'Name places, agree the text', steps: [4, 5, 6], words: '1. A model names the places your request touches. One stronger request writes down what those places must agree on.' },
  { id: 'cut', name: 'Cut and plan', steps: [7, 8, 9], words: '2. A program cuts the job into places and proves which are independent. What it cannot prove stays in one hand.' },
  { id: 'write', name: 'Start the workers', steps: [10, 11], words: '3. Many requests write one place each, at once, from shared text kept in the cache.' },
  { id: 'check', name: 'Check the answers', steps: [12, 13, 14], words: '4. Programs check every answer; a model looks only where no program can test. A failed attempt is thrown away and made again, never mended.' },
  { id: 'join', name: 'Accept and join', steps: [15, 16, 17], words: '5. Accepted changes go onto one copy, your codebase’s own checks run on it, and your files change once, at the end.' },
  { id: 'land', name: 'Land, hand back', steps: [18, 19], words: null },
];
