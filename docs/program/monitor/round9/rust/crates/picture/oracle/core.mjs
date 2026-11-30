// Oracle of unit l2-layout-core (see common.mjs): the header facts of every layout, and the three top-level helpers on the whole day (expected/core-day.json).
import fs from 'node:fs';
import path from 'node:path';
import { D, partIsFile, partHasFile, quietGaps, OUT, writeGroup } from './common.mjs';
writeGroup('core', () => ({ fields: ['header.clock', 'header.day', 'header.working', 'header.helpers', 'header.waitingTags', 'header.failHooks', 'header.failTags', 'header.fails', 'header.focus', 'header.focusState', 'header.group'] }));
const ids = Object.keys(D.partById).concat(['no-such-part']);
delete D._quiet; const gaps = quietGaps(D, 30);
fs.writeFileSync(path.join(OUT, 'core-day.json'), JSON.stringify({ isFile: ids.filter((k) => partIsFile(D.partById[k])), hasFile: ids.filter((k) => partHasFile(D.partById[k])), ids, quiet: { gaps, end: D._quietEnd } }));
