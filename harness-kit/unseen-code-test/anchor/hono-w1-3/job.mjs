// job.mjs of the anchor job: a stretch of public Hono, the job the plain-session pace was measured on here.
export default {
  id: 'hono-w1-3',
  kind: 'thought',                 // places that need thought (an assumption, see JOB.md)
  repoUrlOrPath: 'https://github.com/honojs/hono.git', // cloned bare once into a cache folder (UNSEEN_CACHE, else the temp folder)
  base: '00adeb7bcb90761ab567b8b0cfd464e278eebdd5',
  end: '9da10ac44ba01b1c9f058a9deae6c94f56bbaf12',
  given: 'given.txt',               // test files laid over the base tree at the end commit's versions
  removed: 'removed.txt',           // files of the base tree removed because they are absent at the end
  image: { recipe: 'IMAGE.md', tag: 'unseen-hono-w1-3:1' },
  build: 'yarn build',              // Hono's tests load the built package: build first
  test: { command: 'node_modules/.bin/jest --json --outputFile={OUT}/result.json', results: 'jest-json' },
  places: 646,                      // counted places outside tests (see JOB.md)
  check: 275,                       // seconds of the whole check (see JOB.md)
};

var DONE
DONE
