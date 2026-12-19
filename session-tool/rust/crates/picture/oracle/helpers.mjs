// Oracle of unit l2-layout-helpers (see common.mjs): level 2 with one session opened: helpers, parts, their labels, and all lines.
import { writeGroup } from './common.mjs';
writeGroup('helpers', (L) => (L.run[5] === 2 && L.out.header && L.out.header.focus ? { prefixes: ['hp:', 'lab:helpers', 'lab:parts', 'p:'], lines: 'full' } : null));
