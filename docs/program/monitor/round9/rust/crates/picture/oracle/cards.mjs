// Oracle of unit l2-layout-cards (see common.mjs): the session nodes and actions (s:, op:), the opened session's times (tm:), the session boxes.
import { writeGroup } from './common.mjs';
writeGroup('cards', (L) => ({ prefixes: L.out.header && L.out.header.focus ? ['s:', 'op:', 'tm:'] : ['s:', 'op:'], fields: ['boxes|k=s'] }));
