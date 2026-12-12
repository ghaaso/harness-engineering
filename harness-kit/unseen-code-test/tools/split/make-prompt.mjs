// make-prompt.mjs: the head's prompt from the sealed template, with the run's request word for word.
import fs from 'node:fs';
import path from 'node:path';
import { fileURLToPath } from 'node:url';

const HERE = path.dirname(fileURLToPath(import.meta.url));
if (process.argv[2] === undefined || process.argv[2] === '--help') {
  console.log(`usage: node make-prompt.mjs <request file> <out prompt file>
  Fills head-prompt.template.md with the request file's text (word for word, the final blank lines cut) and with the
  absolute path of validate-plan.mjs in this folder; drops the template's last line DONE. Writes <out prompt file>
  (made if absent). Run it once for each head, then start each head with tools/run/run-session.mjs.`);
  process.exit(0);
}
const [req, out] = process.argv.slice(2);
if (!req || !out) { console.error('FAULT: two arguments are needed'); process.exit(1); }
let tpl = fs.readFileSync(path.join(HERE, 'head-prompt.template.md'), 'utf8').replace(/\r\n/g, '\n').replace(/\n+$/, '');
if (tpl.endsWith('\nDONE')) tpl = tpl.slice(0, -5);
tpl = tpl.replace(/\n*$/, '\n');
const V = path.join(HERE, 'validate-plan.mjs').split(String.fromCharCode(92)).join('/');
fs.mkdirSync(path.dirname(path.resolve(out)), { recursive: true });
fs.writeFileSync(out, tpl.replace('{{REQUEST}}', () => fs.readFileSync(req, 'utf8').trimEnd()).replace('{{VALIDATOR}}', () => V));
console.log('prompt written: ' + out);

var DONE
DONE
