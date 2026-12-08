// tr-FX: rewrite fixture.json of a remade fixture after its files were adjusted. node rewrite-manifest.mjs <dir>
import fs from 'node:fs';
import path from 'node:path';
const CK = 'C:/Users/User/Documents/projects/harness-engineering/docs/program/monitor/round9/migration/checks/';
const { writeManifest } = await import('file:///' + CK + 'make-fixture.mjs');
const dir = path.resolve(process.argv[2]), old = JSON.parse(fs.readFileSync(path.join(dir, 'fixture.json'), 'utf8'));
const { files, made, ...rest } = old; const r = writeManifest(dir, rest); console.log(r.files.length + ' files listed');
