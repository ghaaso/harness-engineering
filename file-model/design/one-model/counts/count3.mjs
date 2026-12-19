// Count 3: cost for an agent to find a file by itself. Processor only, streams transcripts, prints counts only.
// usage: node count3.mjs [maxSeconds]   (resumable: per-session results are cached in CACHE; rerun until it prints the result)
import fs from 'fs'; import path from 'path'; import rl from 'readline';
const ROOT='C:/Users/User/.claude/projects';
const OUT=path.dirname(new URL(import.meta.url).pathname.replace(/^\//,''));
const CACHE=(process.env.TEMP||'.')+'/count3-cache.json';
const MAXS=+(process.argv[2]||100), T0=Date.now(), LIMIT=150;
const EXCL=/harness-ideas|knowledge-store-research|harness-engineering/;
const INCL=/EMS-workshop1|FixFlow|Clinic-Workshop/i;
const folders=fs.readdirSync(ROOT).filter(d=>INCL.test(d)&&!EXCL.test(d));
const cache=fs.existsSync(CACHE)?JSON.parse(fs.readFileSync(CACHE,'utf8')):{};
const cand=[];
for(const d of folders)for(const f of fs.readdirSync(path.join(ROOT,d)))if(f.endsWith('.jsonl')){const p=path.join(ROOT,d,f);cand.push({d,id:f.slice(0,-6),p,m:fs.statSync(p).mtimeMs});}
cand.sort((a,b)=>b.m-a.m);
const SEARCH=/(^|[|;&(]\s*|&&\s*)(grep|rg|find|ls|cat|head|tail|sed\s+-n|git\s+grep|git\s+log|git\s+show)\b/;
const isSearchBash=c=>SEARCH.test(c||'');
const norm=p=>String(p||'').replace(/\\/g,'/').toLowerCase();
function resText(c){if(typeof c==='string')return c.length;if(Array.isArray(c))return c.reduce((s,b)=>s+(b.type==='text'?(b.text||'').length:0),0);return 0}
async function parse(p){
  const ev=[];const calls=new Map();
  const r=rl.createInterface({input:fs.createReadStream(p),crlfDelay:Infinity});
  for await(const l of r){
    if(!(l.includes('"type":"user"')||l.includes('"type":"assistant"')))continue;
    let o;try{o=JSON.parse(l)}catch{continue}
    const ts=Date.parse(o.timestamp)||0;
    if(o.type==='assistant'&&o.message){const id=o.message.id||o.uuid;const c=o.message.content;
      if(!Array.isArray(c)){ev.push({k:'a',ts,id});continue}
      let any=false;
      for(const b of c)if(b.type==='tool_use'){any=true;const i=b.input||{};
        const e={k:'u',ts,id,tid:b.id,n:b.name,ic:JSON.stringify(i).length,f:norm(i.file_path||i.path||i.notebook_path),cmd:b.name==='Bash'?isSearchBash(i.command):false};
        ev.push(e);calls.set(b.id,e);}
      if(!any)ev.push({k:'a',ts,id});
    } else if(o.type==='user'&&o.message){const c=o.message.content;
      if(Array.isArray(c)&&c.some(b=>b.type==='tool_result')){
        for(const b of c)if(b.type==='tool_result'){const e=calls.get(b.tool_use_id);if(e){e.rc=resText(b.content);e.err=!!b.is_error}}
        continue}
      if(o.isMeta||o.isSidechain)continue;
      if(o.origin&&o.origin.kind&&o.origin.kind!=='human')continue;
      if(o.promptSource==='host_synthetic'||(o.turnOrigin&&['task_notification','peer','host_synthetic'].includes(o.turnOrigin)))continue;
      let t=typeof c==='string'?c:Array.isArray(c)?c.filter(b=>b.type==='text').map(b=>b.text).join('\n'):'';
      const s=t.trimStart();
      if(!s||/^<(command-|local-command|system-reminder|task-notification|bash-|user-prompt|ide_)/.test(s)||s.startsWith('[Request interrupted')||s.startsWith('Caveat:'))continue;
      ev.push({k:'p',ts,t:t.slice(0,30000).toLowerCase()});
    }
  }
  return ev;
}
const hasEdit=async p=>{const r=rl.createInterface({input:fs.createReadStream(p)});for await(const l of r)if(l.includes('"name":"Edit"')){r.close();return true}return false};
const pct=(a,q)=>{if(!a.length)return null;const s=[...a].sort((x,y)=>x-y),i=(s.length-1)*q,lo=Math.floor(i),hi=Math.ceil(i);return s[lo]+(s[hi]-s[lo])*(i-lo)};
const callCost=e=>((e.ic||0)+(e.rc||0))/4;
const searchy=(e,needed)=>e.k==='u'&&(e.n==='Grep'||e.n==='Glob'||(e.n==='Bash'&&e.cmd)||(e.n==='Read'&&!needed.has(e.f)));
async function session(c){
  const main=await parse(c.p);
  const subDir=path.join(ROOT,c.d,c.id,'subagents');let subs=[];
  if(fs.existsSync(subDir))for(const f of fs.readdirSync(subDir))if(f.endsWith('.jsonl'))subs.push(await parse(path.join(subDir,f)));
  const pidx=[];main.forEach((e,i)=>{if(e.k==='p')pidx.push(i)});
  const rows=[];
  for(let q=0;q<pidx.length;q++){
    const a=pidx[q],b=q+1<pidx.length?pidx[q+1]:main.length;const seg=main.slice(a,b);const prompt=seg[0];
    const okEdits=seg.filter(e=>e.k==='u'&&e.n==='Edit'&&e.f&&!e.err&&e.rc!==undefined);
    if(!okEdits.length)continue;
    const needed=new Set(okEdits.map(e=>e.f));
    const first=new Map();seg.forEach((e,i)=>{if(e.k==='u'&&(e.n==='Read'||e.n==='Edit')&&needed.has(e.f)&&!first.has(e.f))first.set(e.f,i)});
    const cut=Math.max(...first.values());const cutTs=seg[cut].ts;
    let tok=0,calls=0;const turns=new Set();
    for(let i=0;i<=cut;i++){const e=seg[i];if(e.id)turns.add(e.id);if(searchy(e,needed)){calls++;tok+=callCost(e)}}
    let hTok=0,hCalls=0,hTurns=0,nh=0;
    const tEnd=q+1<pidx.length?main[pidx[q+1]].ts:Infinity;
    for(const s of subs){const t0=(s.find(e=>e.ts)||{}).ts;if(!(t0>=prompt.ts&&t0<tEnd))continue;nh++;const ids=new Set();
      for(const e of s){if(e.ts>cutTs)break;if(e.id)ids.add(e.id);if(searchy(e,needed)){hCalls++;hTok+=callCost(e)}}hTurns+=ids.size}
    const fr=[];for(const f of needed){const r=seg.find(e=>e.k==='u'&&e.n==='Read'&&e.f===f&&e.rc!==undefined);if(r)fr.push(r.rc/4)}
    const names=[...needed].map(f=>f.split('/').pop());
    const named=names.filter(n=>n&&prompt.t.includes(n)).length;
    rows.push({nf:needed.size,tok:Math.round(tok),calls,turns:turns.size,hTok:Math.round(hTok),hCalls,hTurns,nh,named,fr:fr.map(Math.round)});
  }
  return {rows,ptasks:pidx.length};
}
let done=true,scanned=0;const used=[];
for(const c of cand){
  const key=c.d+'/'+c.id;
  if(cache[key]===undefined){
    if(Date.now()-T0>MAXS*1000){done=false;break}
    scanned++;
    if(!(await hasEdit(c.p))){cache[key]={noedit:true};continue}
    cache[key]=await session(c);
  }
  if(!cache[key].noedit){used.push({key,d:c.d,r:cache[key]});if(used.length>=LIMIT)break}
}
fs.writeFileSync(CACHE,JSON.stringify(cache));
if(!done&&used.length<LIMIT){console.log('not done; scanned this run',scanned,'sessions with edit so far',used.length);process.exit(0)}
const rows=used.flatMap(u=>u.r.rows);
const stat=a=>({n:a.length,median:pct(a,.5),mean:a.length?a.reduce((x,y)=>x+y,0)/a.length:null,p25:pct(a,.25),p75:pct(a,.75)});
const grp=(rs,h)=>{const T=r=>r.tok+(h?r.hTok:0),C=r=>r.calls+(h?r.hCalls:0),U=r=>r.turns+(h?r.hTurns:0);
 return {search_tokens:stat(rs.map(T)),search_calls:stat(rs.map(C)),model_turns:stat(rs.map(U)),
 tokens_per_file:stat(rs.map(r=>T(r)/r.nf)),calls_per_file:stat(rs.map(r=>C(r)/r.nf)),turns_per_file:stat(rs.map(r=>U(r)/r.nf))}};
const none=rows.filter(r=>r.named===0),anyN=rows.filter(r=>r.named>0),allN=rows.filter(r=>r.named===r.nf);
const fr=rows.flatMap(r=>r.fr);
const byFolder={};for(const u of used){const k=u.d.replace(/^C--Users-User-/,'').replace(/^C--Bilal-Migration-User-Downloads-20-PROJECTS-/,'').slice(0,70);byFolder[k]=byFolder[k]||{sessions:0,tasks:0};byFolder[k].sessions++;byFolder[k].tasks+=u.r.rows.length}
const res={definition_note:'tokens = (input chars + result chars)/4; turns = distinct assistant message ids from prompt to the turn of the last-needed-file first touch',
 sessions_read:used.length,sessions_in_cache:Object.keys(cache).length,tasks_counted:rows.length,tasks_with_helper_transcript:rows.filter(r=>r.nh>0).length,
 by_folder:byFolder,
 main_only:{all:grp(rows),prompt_names_no_file:grp(none),prompt_names_some_file:grp(anyN),prompt_names_all_files:grp(allN)},
 with_helpers:{all:grp(rows,1),prompt_names_no_file:grp(none,1)},
 first_read_tokens:stat(fr),needed_files_per_task:stat(rows.map(r=>r.nf)),
 C_tokens_per_needed_file_prompt_names_no_file:grp(none).tokens_per_file,
 reliable:none.length>=30,
 tasks:rows.map(r=>({needed_files:r.nf,search_tokens:r.tok,search_calls:r.calls,model_turns:r.turns,helper_tokens:r.hTok,helper_calls:r.hCalls,helper_turns:r.hTurns,helpers:r.nh,files_named_in_prompt:r.named,first_read_tokens:r.fr}))};
fs.writeFileSync(OUT+'/count3.json',JSON.stringify(res,null,1));
console.log(JSON.stringify({...res,tasks:undefined},null,1));
