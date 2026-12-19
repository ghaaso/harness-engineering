// tr-FX: remake a frozen fixture as the files stood at a moment (the lines dated later are left out), by the
// protected make-fixture.mjs functions, imported and not changed. node mk-fixture.mjs <out> <nowMs> [--apps]
import fs from 'node:fs';
import os from 'node:os';
import path from 'node:path';
const CK = 'C:/Users/User/Documents/projects/harness-engineering/docs/program/monitor/round9/migration/checks/';
const { makeMain, writeManifest, appRecordDirs } = await import('file:///' + CK + 'make-fixture.mjs');
const [out, nowS, ...flags] = process.argv.slice(2), now = Number(nowS);
const rec = makeMain({ out: path.resolve(out), now, home: os.homedir(), kind: 'main', upTo: true });
let profiles = [], records = 0;
if (flags.includes('--apps')) {                       // the app's records: only those created by then; they hold their latest state only
  for (const { profile, dir } of appRecordDirs(os.homedir())) {
    let n = 0;
    const go = (d) => { for (const e of fs.readdirSync(d, { withFileTypes: true })) { const f = path.join(d, e.name); if (e.isDirectory()) { go(f); continue; }
      if (!/^local_.*\.json$/.test(e.name)) continue;
      let o; try { o = JSON.parse(fs.readFileSync(f, 'utf8')); } catch { continue; }
      if (!(o.createdAt && o.createdAt <= now)) continue;
      const dst = path.join(path.resolve(out), 'home', 'AppData', 'Local', 'Claude-Data', profile, 'claude-code-sessions', path.relative(dir, f));
      fs.mkdirSync(path.dirname(dst), { recursive: true }); fs.copyFileSync(f, dst); const st = fs.statSync(f); fs.utimesSync(dst, st.atime, st.mtime); n++; } };
    go(dir); if (n) { profiles.push(profile); records += n; }
  }
}
const { files, made, ...extra } = rec;
const fin = writeManifest(path.resolve(out), { ...extra, appProfiles: profiles, appRecords: records, note: rec.note + '; remade 2026-12-08 by tr-FX from the files as they stand now, lines dated after now left out' });
console.log(JSON.stringify({ files: fin.files.length, now: new Date(now).toISOString(), folders: fin.folders, appProfiles: profiles, appRecords: records }));
