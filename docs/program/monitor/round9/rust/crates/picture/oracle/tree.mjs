// Oracle of unit l2-layout-tree (see common.mjs): the clock nodes when no session is opened (tm:, aw:, band:, bandt:), rails and the card tags of every layout.
import { writeGroup } from './common.mjs';
writeGroup('tree', (L) => ({ prefixes: L.out.header && L.out.header.focus ? undefined : ['tm:', 'aw:', 'band:', 'bandt:'], fields: ['header.rails', 'header.tags'] }));
