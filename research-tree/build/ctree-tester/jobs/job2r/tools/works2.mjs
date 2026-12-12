// The new "works" checks of job two r, merged from tools/w/*.mjs (foundation F, sets A, B, C).
import { WA } from './w/A.mjs';
import { WB } from './w/B.mjs';
import { WC } from './w/C.mjs';
import { WF } from './w/F.mjs';
export const WORKS2 = { ...WF, ...WA, ...WB, ...WC };
