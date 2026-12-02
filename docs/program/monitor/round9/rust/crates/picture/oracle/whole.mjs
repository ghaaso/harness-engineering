// Oracle of unit l2-layout-whole (see common.mjs): everything draw.js returns, every layout, in order: the parity of the whole layout once all units have landed.
import { writeGroup } from './common.mjs';
writeGroup('whole', () => ({ prefixes: ['*'], fields: ['bb', 'anchors', 'boxes', 'keep', 'header'], lines: 'full', over: true }));
