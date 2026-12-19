// Oracle of unit l2-layout-hooks (see common.mjs): the wall and the hooks (levels 0 to 2), their anchors, the hook boxes and keep; the session anchors at every level.
import { writeGroup } from './common.mjs';
writeGroup('hooks', (L) => (L.run[5] <= 2 ? { prefixes: ['h:', 'wall'], fields: ['anchors.hook', 'anchors.sess', 'boxes|k=h', 'keep'] } : { fields: ['anchors.sess'] }));
