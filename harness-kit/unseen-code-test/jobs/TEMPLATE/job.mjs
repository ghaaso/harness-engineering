// job.mjs: describes one job. Copy this folder to jobs/<your job id>/ and fill every field.
// A job is a stretch of merged changes in YOUR repository: from a base commit to an end commit.
export default {
  id: 'my-job-1',                 // the name you choose; the only name that goes into numbers.md. No project name, nothing of the code.
  kind: 'thought',                // 'thought' (places that need thought) or 'rote' (places that follow a pattern); your judgement, see README
  repoUrlOrPath: '/path/to/a/clone/made/for/the/test', // a folder holding the git repository (a clone made for the test, kept away from the run folders), or a web address (cloned bare once)
  base: '0000000000000000000000000000000000000000',  // the commit the run starts from (full hash)
  end: '1111111111111111111111111111111111111111',   // the commit the stretch ends at (full hash)
  given: 'given.txt',             // file in this folder: test files (paths of the end commit) laid over the base tree at the end commit's versions, one a line, last line DONE
  removed: 'removed.txt',         // file in this folder: files of the base tree removed because they are absent at the end, one a line, last line DONE (may hold only DONE)
  image: { recipe: 'IMAGE.md', tag: 'unseen-my-job-1:1' }, // the recipe file in this folder and the name of the image it builds
  build: null,                    // a command run before the tests inside the image, or null. Needed when the tests load a built package.
  test: {
    command: 'echo replace me',   // the command run in the image, in the folder copied to /t; {OUT} stands for the folder where result files go
    results: 'lines',             // 'jest-json' (command writes {OUT}/result.json), 'junit-xml' (writes {OUT}/result.xml) or 'lines' (standard output: one failing test a line)
  },
  places: null,                   // counted places outside tests, from tools/count (a number), or null until counted
  check: null,                    // seconds of the whole check (build and tests in the image), measured with reference.mjs, or null
};

var DONE
DONE
