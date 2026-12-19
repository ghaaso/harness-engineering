// node build/detail.mjs <order> <step>: runs works of the step's reference and prints the full assertion messages
import { spawnSync } from 'node:child_process';
const [order, step] = process.argv.slice(2);
const r = spawnSync('node', ['build/dev.mjs', order, step], { encoding: 'utf8' });
for (const l of r.stdout.split('\n')) if (l.startsWith('REF') && !l.endsWith('exit 0 ')) console.log(l.replaceAll(' | ', '\n   | '));
