// Oracle of unit l2-layout-tracks (see common.mjs): level 3: the link lines (over), the title, fold button, line note and limits, and r.sel.
import { writeGroup } from './common.mjs';
writeGroup('tracks', (L) => (L.run[5] === 3 ? { prefixes: ['lab:files', 'fx:fold', 'lab:lines', 'lab:limits'], fields: ['header.sel'], over: true } : null));
