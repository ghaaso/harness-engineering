// Real screenshots of screens/*.html with headless Edge (its own profile folder), one process at a time.
// Pass 1 reads the page's own height, pass 2 takes the picture at that height. Usage: node shoot.mjs [name-part]
import fs from 'fs'; import path from 'path'; import os from 'os'; import { execFileSync } from 'child_process';
const here = path.dirname(new URL(import.meta.url).pathname.replace(/^\/([A-Za-z]:)/, '$1'));
const edge = 'C:/Program Files (x86)/Microsoft/Edge/Application/msedge.exe';
const prof = path.join(os.tmpdir(), 'tool-picture-edge-profile');
fs.mkdirSync(path.join(here, 'shots'), { recursive: true });
const only = process.argv[2];
for (const f of fs.readdirSync(path.join(here, 'screens')).filter(x => x.endsWith('.html') && (!only || x.includes(only)))) {
  const url = 'file:///' + path.join(here, 'screens', f).replace(/\\/g, '/');
  const w = (fs.readFileSync(path.join(here, 'screens', f), 'utf8').match(/body\{width:(\d+)px\}/) || [0, 1870])[1];
  const base = ['--headless=new', '--disable-gpu', '--hide-scrollbars', '--no-first-run', '--user-data-dir=' + prof, '--virtual-time-budget=3000'];
  const dom = execFileSync(edge, [...base, `--window-size=${w},800`, '--dump-dom', url], { encoding: 'utf8', stdio: ['ignore', 'pipe', 'ignore'] });
  const h = Math.max(300, +(dom.match(/data-h="(\d+)"/) || [0, 900])[1]);
  const out = path.join(here, 'shots', f.replace('.html', '.png'));
  execFileSync(edge, [...base, `--window-size=${w},${h}`, '--screenshot=' + out, url], { stdio: 'ignore' });
  console.log(f, w + 'x' + h, fs.statSync(out).size);
}
