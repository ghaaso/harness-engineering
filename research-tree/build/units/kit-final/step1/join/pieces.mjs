import fs from 'fs'; import {load} from './load.mjs';
const KF='C:/Users/User/Documents/projects/harness-engineering/research-tree/build/units/kit-final/';
const MAP=fs.readFileSync(KF+'STEP1-MAP.jsonl','utf8').trim().split('\n').map(JSON.parse);
const raw=Object.fromEntries(load('M-').map(x=>[x.id,x]));
const T=load('T-');
export const PIECES=[
 ['group 9','a fixed store that is allocated: the working set and its recency rule',['tree: database'],/working.set|recency|LRU|least.recently|ARC|replacement|buffer pool/i],
 ['group 9','the immune repertoire (a fixed store allocated)',['tree: immune'],/repertoire|allocat|clone|breadth/i],
 ['group 9','replay',['tree: hippocampus and cortex'],/replay/i],
 ['group 9',"tags that keep likeness: the fly's circuit",['tree: mushroom body'],/expan|Kenyon|random|likeness|hash|sparse/i],
 ['group 9','tags that keep likeness: dentate gyrus and CA3',['tree: dentate gyrus and CA3'],/separat|sparse|complet|tag/i],
 ['group 9','a read-out of novelty',['tree: mushroom body','tree: dentate gyrus and CA3','tree: hippocampus and cortex'],/novel/i],
 ['group 9','the fold (chromatin)',['tree: chromatin'],/fold|extru|loop|domain|compartment/i],
 ['group 9','a few modules that address a large range (grid cells)',['tree: grid cells'],/module|range|remainder|residue|period/i],
 ['group 9','the two learners (hippocampus and cortex)',['tree: hippocampus and cortex'],/two (stores|learners)|cortex|complementary|consolidat|interleav/i],
 ['laboratory scheduling','waiting by events, never by polling',['laboratory scheduling'],/event|poll|callback|future|notif/i],
 ['laboratory scheduling','a place not started in a slice of the window too short for it',['laboratory scheduling'],/too short|slice|wall.?time|remaining time|backfill|time left|drain/i],
 ['laboratory scheduling','lost work queued again after missed heartbeats',['laboratory scheduling'],/heartbeat|missed|lost work|resubmit|requeue|re-?queue/i],
 ['laboratory scheduling','a crash limit',['laboratory scheduling'],/crash|retr(y|ies)|max.?fail|failure limit|limit of failures/i],
 ['laboratory scheduling','a manager kept hungry',['laboratory scheduling'],/hungry|starv|idle worker|keep.*busy/i],
 ['laboratory scheduling','schedulers nested in schedulers',['laboratory scheduling'],/nest|hierarch|scheduler.*inside|pilot/i],
 ['learning bank','the hedging point (a stock of ready work ahead of free slots)',['learning bank'],/hedg|buffer|stock|inventory|ready work/i],
 ['learning bank','variety against scale',['learning bank'],/variet|scale/i],
 ['learning bank','the bulkhead',['learning bank'],/bulkhead/i],
 ['learning bank','use, queue and errors read for every resource',['learning bank'],/\bUSE\b|utili[sz]ation|saturation|errors/i],
];
export function piecesRows(){
 return PIECES.map(([grp,name,fields,re])=>{
  const rows=MAP.filter(r=>fields.includes(r.field)&&!r.not_read&&re.test(r.mechanism+' '+r.entry+' '+raw[r.id].law));
  const tr=T.filter(t=>re.test(t.statement)&&(grp!=='group 9'||/^9|group 9/i.test(t.label)||/tree|immune|mushroom|grid|hippocampus|dentate|chromatin|database|replay/i.test(JSON.stringify(t.fields))));
  return {grp,name,rows,tr};
 });
}
if(process.argv[2]==='run'){
 for(const p of piecesRows()){
  console.log('##',p.grp,'|',p.name,'| M rows',p.rows.length,'| T rows',p.tr.map(t=>t.id+'('+t.lines+';v3 '+String(t.v3).slice(0,25)+')').join(' '));
  p.rows.slice(0,8).forEach(r=>console.log('   ',r.id,r.entry.slice(0,40),'|',r.mechanism.slice(0,70),'| T:',r.transfer.slice(0,40),'| v3:',r.v3.slice(0,40)));
 }
}
