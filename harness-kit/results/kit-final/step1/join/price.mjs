// Cuts the unread and partly read texts into reader packets and prices step 2.
import fs from 'fs';
const KF='C:/Users/User/Documents/projects/harness-engineering/research-tree/build/units/kit-final/';
const T=fs.readFileSync(KF+'STEP1-TEXTS.jsonl','utf8').trim().split('\n').map(JSON.parse);
const CAP=120000;
const ACC={'genetics':'FIELD-GENETICS.md','chemistry':'FIELD-CHEMISTRY.md','published systems':'FIELD-PUBLISHED-SYSTEMS.md',
 'tree: Barnes-Hut':'FIELD-TREE-barnes-hut.md','tree: chromatin':'FIELD-TREE-chromatin.md','tree: database':'FIELD-TREE-database.md (part 2)',
 'tree: dentate gyrus and CA3':'FIELD-TREE-dentate-ca3.md','tree: grid cells':'FIELD-TREE-grid-cells.md','tree: hippocampus and cortex':'FIELD-TREE-hippocampus-cortex.md',
 'tree: immune':'FIELD-TREE-immune.md','tree: mushroom body':'FIELD-TREE-mushroom-body.md','tree: blood vessels':'FIELD-TREE-vessels.md (new; no account exists)',
 'laboratory scheduling':'FIELD-KIT-labsched.md','agent systems':'FIELD-KIT-agents.md','structure of code':'FIELD-KIT-codestruct.md (holds no entry yet)','learning bank':'FIELD-KIT-learning.md','tree: several fields':'(several)'};
// left out, each with the fact
const OUTR={
 'X-036':'scan with no text layer: 9 characters of text from an 899,667-byte PDF (DISK; INDEX-CHECK line 74)',
 'X-141':'scan with no text layer: 21 characters of text (DISK); manifest flags it a scan',
 'X-177':'scan: text.txt holds the title page only, 1,241 characters (SOURCES-INDEX-TREE line 1474, as U2 quotes it)',
 'X-341':'PostScript of front pages v to x only; the book is not had (U4 row); no text layer counted',
 'X-255':'a double: kit/A-labsched/fireworks2015/paper.pdf has the same bytes as published-systems/fireworks-2015/fireworks.pdf, which is read in full (X-086)',
 'X-335':'a double in the count: the stat of t5-aider sums both pages in X-334',
 'X-017':'no path in the indexes (U1 row: file "not given")',
 'X-192':'a group row of the earlier round (patterns cmu15445-*, ostep-*, ...), no single path or size',
 'X-194':'no name or path given (U2 row)','X-195':'a group row of patterns, no single path or size',
 'X-197':'key and path not given (pattern only)','X-198':'key and path not given (pattern only)','X-199':'key and path not given (pattern only)',
 'X-200':'key and path not given (pattern only)','X-201':'key and path not given (pattern only)'};
const noSize=t=>t.tokens==null;
const inScope=t=> (t.state==='unread'||t.state==='read in part'||(t.field==='structure of code'&&t.state==='read in full')) && t.state!=='not had';
const cand=T.filter(inScope);
const left=[], archives=[], sizeless=[], items=[];
for(const t of cand){
  if(OUTR[t.id]){ left.push({id:t.id,key:t.key,field:t.field,state:t.state,reason:OUTR[t.id]}); continue; }
  if(t.archive){ archives.push(t); continue; }
  if(noSize(t)){ sizeless.push(t); continue; }
  items.push(t);
}
// packets: per field; a text over CAP is cut into consecutive parts of its own
const packets=[]; const byField={};
items.forEach(t=>(byField[t.field]=byField[t.field]||[]).push(t));
for(const [f,list] of Object.entries(byField)){
  list.sort((a,b)=>b.tokens-a.tokens);
  let cur=null;
  for(const t of list){
    if(t.tokens>CAP){ const n=Math.ceil(t.tokens/CAP); for(let i=0;i<n;i++){ const tk=Math.round(t.tokens/n); packets.push({field:f,texts:[{id:t.id,key:t.key,state:t.state,tokens:tk,part:`part ${i+1} of ${n}`}],tokens:tk,unread_tokens:t.state==='unread'?tk:0}); } continue; }
    // first fit into open packets of this field
    let p=packets.find(p=>p.field===f && p.tokens+t.tokens<=CAP && !p.texts.some(x=>x.part));
    if(!p){ p={field:f,texts:[],tokens:0,unread_tokens:0}; packets.push(p); }
    p.texts.push({id:t.id,key:t.key,state:t.state,tokens:t.tokens}); p.tokens+=t.tokens; if(t.state==='unread') p.unread_tokens+=t.tokens;
  }
}
packets.forEach((p,i)=>{p.id='P'+String(i+1).padStart(2,'0'); p.account=ACC[p.field]||p.field;});
// rates (KIT-REDO-STATE.md log): tokens spent per token taken into the window, Opus readers
const RATE_LO=29, RATE_HI=39;
// per-text figures for archives and sizeless texts: 0.94 M (fields reader, 4 archives in part, 3.75 M, log line 362-366) to 1.51 M (Opus per text, log line 232)
const PT_LO=0.94e6, PT_HI=1.51e6;
const sum=(a,f)=>a.reduce((s,x)=>s+f(x),0);
const unreadTok=sum(packets,p=>p.unread_tokens), allTok=sum(packets,p=>p.tokens);
const codeReadTok=sum(packets.filter(p=>p.field==='structure of code'),p=>sum(p.texts.filter(x=>x.state!=='unread'),x=>x.tokens));
const archUnread=archives.filter(a=>a.state==='unread').length;
const sizelessUnread=sizeless.filter(a=>a.state==='unread').length;
const low = RATE_LO*(unreadTok+codeReadTok) + PT_LO*(archUnread+sizelessUnread);
const high = RATE_HI*allTok + PT_HI*(archives.length+sizeless.length);
const out={packets, left, archives:archives.map(a=>({id:a.id,key:a.key,state:a.state,entries:a.archive_entries})), sizeless:sizeless.map(a=>({id:a.id,key:a.key,field:a.field,state:a.state,note:a.size_basis})),
  totals:{packets:packets.length, unreadTok, allTok, codeReadTok, archives:archives.length, archUnread, sizeless:sizeless.length, sizelessUnread, low, high, texts_in_packets:items.length,
  perTextLow: PT_LO*0+1.36e6*(items.filter(t=>t.state==='unread').length), perTextHigh:1.51e6*items.length}};
fs.writeFileSync('C:/Users/User/Documents/projects/harness-engineering/research-tree/build/units/kit-final/step1/join/price.json', JSON.stringify(out,null,1));
console.log(JSON.stringify(out.totals));
packets.forEach(p=>console.log(p.id,p.field.padEnd(28),String(p.tokens).padStart(7),String(p.unread_tokens).padStart(7),p.texts.length,p.texts.map(x=>x.key.slice(0,14)+(x.part?'['+x.part+']':'')).join(', ').slice(0,150)));
