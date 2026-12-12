// image.mjs: the build context of a job's image, from the job's IMAGE.md and its end commit.
import fs from 'node:fs';
import path from 'node:path';
import os from 'node:os';
import { spawnSync } from 'node:child_process';
import { usage, fail, loadJob, repoPath, git } from './lib.mjs';

usage(`usage: node image.mjs <job> [--build]
  <job>    a job folder (path, or its name under jobs/ or anchor/) holding job.mjs and IMAGE.md
  Writes the build context to a new temporary folder outside the job: the Dockerfile (the fenced block marked
  "dockerfile" in IMAGE.md) and the files named in the block marked "context-files" (one path of the end commit a line;
  a line with * is a pattern: * is not a slash, ** is anything), taken from the end commit with git.
  Prints the docker build command. With --build runs it (the network is on for the build only) and removes the folder.
  Needs: node 18 or later, git, docker.`);

const [jobArg, ...flags] = process.argv.slice(2);
const { dir, job } = await loadJob(jobArg);
const md = fs.readFileSync(path.join(dir, job.image.recipe), 'utf8');
const blocks = {};
for (const m of md.matchAll(/```([A-Za-z-]*)[^\n]*\n([\s\S]*?)\n```/g)) if (m[1] && !blocks[m[1]]) blocks[m[1]] = m[2];
if (!blocks.dockerfile) fail(`${job.image.recipe} has no fenced block marked dockerfile`);
const repo = repoPath(job);
const ctx = fs.mkdtempSync(path.join(os.tmpdir(), `ut-image-${job.id}-`));
fs.writeFileSync(path.join(ctx, 'Dockerfile'), blocks.dockerfile.replace(/\n*$/, '\n'));
const all = git(repo, ['ls-tree', '-r', '--name-only', job.end]).split('\n').filter(Boolean);
const written = [];
for (const line of (blocks['context-files'] || '').split('\n').map((s) => s.trim()).filter((s) => s && s !== 'DONE')) {
  let list;
  if (line.includes('*')) {
    const re = new RegExp('^' + line.replace(/[.+^${}()|[\]\\]/g, '\\$&').replace(/\*\*/g, '\u0000').replace(/\*/g, '[^/]*').replace(/\u0000/g, '.*') + '$');
    list = all.filter((f) => re.test(f));
  } else list = [line];
  for (const f of list) {
    let data; try { data = git(repo, ['show', `${job.end}:${f}`], { buffer: true }); } catch { fail(`${f} is not in the end commit`); }
    fs.mkdirSync(path.dirname(path.join(ctx, f)), { recursive: true });
    fs.writeFileSync(path.join(ctx, f), data); written.push(f);
  }
}
const cmd = ['docker', 'build', '-t', job.image.tag, ctx];
console.log(`context ${ctx}: Dockerfile and ${written.length} file(s) of the end commit`);
console.log('build with: ' + cmd.join(' '));
if (flags.includes('--build')) {
  const x = spawnSync(cmd[0], cmd.slice(1), { stdio: 'inherit' });
  if (x.status === 0) { fs.rmSync(ctx, { recursive: true, force: true }); console.log(`built ${job.image.tag}`); }
  else fail(`docker build failed (the context is kept at ${ctx})`);
}

var DONE
DONE
