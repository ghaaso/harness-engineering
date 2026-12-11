#!/usr/bin/env node
import { readFileSync } from 'node:fs';

const io = {
  out: (s) => process.stdout.write(s),
  err: (s) => process.stderr.write(s),
  readText: (path) => readFileSync(path === '-' ? 0 : path, 'utf8'),
};

function fail(message) {
  process.stderr.write(`evlog: ${message}\nusage: evlog <subcommand> [args]\n`);
  process.exitCode = 2;
}

const name = process.argv[2];
if (name === '--version') {
  const pkg = JSON.parse(readFileSync(new URL('../package.json', import.meta.url), 'utf8'));
  process.stdout.write(`evlog ${pkg.version}\n`);
} else if (!name || !/^[a-z][a-z-]*$/.test(name)) {
  fail('missing or bad subcommand');
} else {
  let mod = null;
  try {
    mod = await import(new URL(`../src/cli/${name}.js`, import.meta.url).href);
  } catch (e) {
    if (e.code !== 'ERR_MODULE_NOT_FOUND') throw e;
  }
  if (!mod || typeof mod.run !== 'function') {
    fail(`unknown subcommand ${name}`);
  } else {
    process.exitCode = await mod.run(process.argv.slice(3), io);
  }
}
