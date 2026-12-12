// tokens.mjs: tokens of a session by kind, counted from its transcript, once per message id.
import fs from 'node:fs';
import { usage, fail, countTokens } from './lib.mjs';

usage(`usage: node tokens.mjs <transcript file or folder>
  Counts input, cache creation, cache read and output tokens and their total from the transcript (.jsonl) of a session,
  once per message id (the last record of each id), the session's subagents folder included. A folder: every .jsonl
  file in it and below, ids counted once over all. Prints one line of JSON. Count from the transcript, never from a
  session's own statement of its tokens or its clock.`);

const p = process.argv[2];
if (!fs.existsSync(p)) fail(`${p} does not exist`);
console.log(JSON.stringify(countTokens(p)));

var DONE
DONE
