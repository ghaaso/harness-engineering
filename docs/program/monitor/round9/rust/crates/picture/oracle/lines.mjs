// Oracle of unit l2-layout-lines (see common.mjs): the you node and the lines: all of them where no later section adds lines, else a leading part.
import { writeGroup } from './common.mjs';
writeGroup('lines', (L) => ({ prefixes: ['you'], lines: L.run[5] === 3 || (L.run[5] === 2 && L.out.header && L.out.header.focus) ? 'prefix' : 'full' }));
