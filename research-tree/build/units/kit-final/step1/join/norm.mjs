import {load} from './load.mjs';
export const FIELD = {
 'FIELD-GENETICS.md':'genetics','FIELD-CHEMISTRY.md':'chemistry','FIELD-PUBLISHED-SYSTEMS.md':'published systems',
 'FIELD-KIT-labsched.md':'laboratory scheduling','FIELD-KIT-learning.md':'learning bank','FIELD-KIT-agents.md':'agent systems','FIELD-KIT-codestruct.md':'structure of code',
 'FIELD-TREE-database.md':'tree: database','FIELD-TREE-barnes-hut.md':'tree: Barnes-Hut','FIELD-TREE-chromatin.md':'tree: chromatin','FIELD-TREE-immune.md':'tree: immune',
 'FIELD-TREE-dentate-ca3.md':'tree: dentate gyrus and CA3','FIELD-TREE-grid-cells.md':'tree: grid cells','FIELD-TREE-hippocampus-cortex.md':'tree: hippocampus and cortex','FIELD-TREE-mushroom-body.md':'tree: mushroom body'};
export const FORCE_RESEMBLES = {'A2-033':'reader wrote law "dropped: no trace"','A2-076':'note: resembles D110, no trace','A9-114':'note: v3 does not name dominance, no trace to IR-D (A9 hand-back)'};
const has = v => !/^\s*(none stated|none\b|n\/a|not given|$)/i.test(v);
const PTR=/named only|label only|label range only|only the label|label names|member list|pointer|kept as (a |an )?(motif )?(name|arrow)|only as a name|as a name only|only (in|inside) the (label )?range|mentions? only|in a list only|only by label|by name only/i;
function cls(h){const s=h.toLowerCase();
 if(s.startsWith('text read in full'))return 'text read in full';
 if(s.startsWith('text read in part')||s.startsWith('read here'))return 'text read in part';
 if(s.startsWith('from another')||s.startsWith('round 2'))return 'from another account or a summary';
 return 'not said';}
function st(v){const m=String(v).trim().toLowerCase().match(/^(carried|changed|dropped|n\/a|absent)/); if(!m)return 'n/a'; return m[1]==='absent'?'n/a':m[1];}
export function mapRows(){
 const conv={dropped_on_absent:0,carried_on_absent:0,changed_on_absent:0,forced:[]};
 return {rows: load('M-').map(x=>{
  const notRead=/^NOT READ/i.test(x.mechanism);
  let v3; let traced=!/^absent/i.test(x.v3.trim());
  if(traced && FORCE_RESEMBLES[x.id]){traced=false; conv.forced.push(x.id);}
  const decs=[...new Set((x.v3.match(/D1[12]\d/g)||[]))];
  if(traced) v3=x.v3;
  else { const res=[...new Set(((x.note+' '+x.v3+' '+x.v3_law).match(/resembl\w*\s+(?:the\s+)?(?:v3\s+)?(?:decision\s+)?(D1[12]\d)/gi)||[]).map(s=>s.match(/D1[12]\d/)[0]))];
    if(!res.length && /resembl|same ruling/i.test(x.note) && !/^resembles transfer/i.test(x.note)){ const d=[...new Set(x.note.match(/D1[12]\d/g)||[])]; if(d.length) res.push(...d); else { const m=x.note.match(/(v3 lines [0-9-]+|section \d+[^,;(]*)/i); if(m) res.push('v3 '+m[1].replace(/^v3 /,'')); } }
    v3 = res.length? 'resembles '+res.join(', ') : 'absent'; }
  const o={id:x.id,field:FIELD[x.account]||x.account,account:x.account,entry:x.entry,lines:x.lines,mechanism:x.mechanism,
   has_law:has(x.law),has_condition:has(x.condition),has_size:has(x.size),how_known:cls(x.how_known),not_read:notRead,
   transfer: /^absent/i.test(x.transfer.trim())? 'absent' : ((PTR.test(x.transfer_note)||PTR.test(x.transfer))?'pointer only: ':'content: ')+x.transfer,
   v3, v3_decisions: traced?decs:[],
   v3_law: traced?st(x.v3_law):'n/a', v3_condition: traced?st(x.v3_condition):'n/a', v3_size: traced?st(x.v3_size):'n/a'};
  if(!traced) for(const k of ['v3_law','v3_condition','v3_size']){const s=st(x[k]); if(s==='dropped')conv.dropped_on_absent++; if(s==='carried')conv.carried_on_absent++; if(s==='changed')conv.changed_on_absent++;}
  return o;}), conv};
}
