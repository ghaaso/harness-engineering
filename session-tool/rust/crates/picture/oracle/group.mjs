// Oracle of unit l2-layout-group (see common.mjs): level 2 with several sessions opened together: the relation, helper rows, shared parts.
import { writeGroup } from './common.mjs';
writeGroup('group', (L) => (L.run[5] === 2 && L.out.header && L.out.header.group ? { prefixes: ['lab:rel', 'lab:helpers', 'hg:', 'lab:parts', 'p:'], fields: ['header.rel'] } : null));
