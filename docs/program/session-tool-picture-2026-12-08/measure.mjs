// Reads (read-only) the session files, the hook logs and the project folders behind data.json,
// and writes measured.json: what the tool's own data does not carry but the records hold.
import fs from 'fs'; import path from 'path';
const here=path.dirname(new URL(import.meta.url).pathname.replace(/^\/([A-Za-z]:)/,'$1'));
const d=JSON.parse(fs.readFileSync(path.join(here,'data.json'),'utf8'));
const home='C:/Users/User';
const projRoot=home+'/.claude/projects';
const dir=projRoot+'/C--Users-User-Documents-projects-harness-engineering';
const repo='C:/Users/User/Documents/projects/harness-engineering';
const readAt=d.madeMs;
const rel=p=>String(p||'').replace(/\\/g,'/').replace(repo+'/','');
const out={readAt,readAtIso:new Date(readAt).toISOString(),sessions:{},hooks:[],projects:[],meter:null};
const files=fs.readdirSync(dir);
for(const s of d.sessions){
  const f=files.find(x=>x.startsWith(s.id)&&x.endsWith('.jsonl'));
  const m={id:s.id,file:f||null,title:null,appName:null,cap:null,briefFirst:null,wraps:[],lastText:null,lastTs:null,
    written:{},commits:[],tests:[],agents:[],asks:[],denied:[],pending:null,usage:null,turnOrigins:{}};
  out.sessions[s.id]=m; if(!f) continue;
  const lines=fs.readFileSync(path.join(dir,f),'utf8').split('\n');
  const uses=new Map(); const results=new Set();
  for(let i=0;i<lines.length;i++){ const l=lines[i]; if(!l) continue; let r; try{r=JSON.parse(l)}catch{continue}
    if(r.timestamp && Date.parse(r.timestamp)>readAt) continue;       // nothing after the reading
    if(r.type==='custom-title') m.title=r.customTitle||r.title||m.title;
    if(r.type==='agent-name') m.appName=r.agentName||r.name||m.appName;
    if(r.timestamp) m.lastTs=r.timestamp;
    const msg=r.message; if(!msg) continue;
    if(r.type==='user'){
      if(r.turnOrigin) m.turnOrigins[r.turnOrigin]=(m.turnOrigins[r.turnOrigin]||0)+1;
      const txt=typeof msg.content==='string'?msg.content:(Array.isArray(msg.content)?msg.content.filter(b=>b.type==='text').map(b=>b.text).join('\n'):'');
      if(txt && !m.briefFirst && /Your name:|Task:/.test(txt)){ const k=txt.indexOf('Your name:'); m.briefFirst=txt.slice(k<0?0:k,(k<0?0:k)+400);
        const c=txt.match(/token limit[^0-9]{0,12}(\d+(?:\.\d+)?)\s*M/i); if(c) m.cap={m:+c[1],line:i+1}; }
      if(Array.isArray(msg.content)) for(const b of msg.content){ if(b.type==='tool_result'){ results.add(b.tool_use_id);
          const u=uses.get(b.tool_use_id); const text=typeof b.content==='string'?b.content:(Array.isArray(b.content)?b.content.filter(x=>x.type==='text').map(x=>x.text).join('\n'):'');
          if(u&&u.kind==='commit'){ const h=text.match(/\[([\w\/.-]+) ([0-9a-f]{7,})\]\s*(.*)/); if(h) m.commits.push({ts:r.timestamp,branch:h[1],hash:h[2],subject:h[3].slice(0,120),line:i+1}); }
          if(u&&u.kind==='test'){ const ok=/# fail 0\b|test result: ok|\b0 failed/.test(text), bad=/# fail [1-9]|test result: FAILED|[1-9]\d* failed|not ok /.test(text);
            m.tests.push({ts:r.timestamp,cmd:u.cmd.slice(0,140),outcome:bad?'failed':ok?'passed':'not read',line:i+1}); }
          if(u&&u.kind==='usage'){ m.usage={ts:r.timestamp,text:text.slice(0,700),line:i+1}; }
          if(u&&u.kind==='ask'){ u.ref.answered=true; u.ref.answer=text.slice(0,300); }
          if(b.is_error && /hook|gate/i.test(text)) m.denied.push({ts:r.timestamp,tool:u?u.name:null,why:text.slice(0,260),line:i+1});
      }}
    }
    if(r.type==='assistant' && Array.isArray(msg.content)) for(const b of msg.content){
      if(b.type==='text' && b.text && b.text.trim()) m.lastText={ts:r.timestamp,text:b.text.trim().slice(0,700),line:i+1};
      if(b.type==='tool_use'){ const inp=b.input||{}; const u={name:b.name,kind:null,ts:r.timestamp,line:i+1}; uses.set(b.id,u);
        if(/wrap_up$/.test(b.name)) m.wraps.push({ts:r.timestamp,recap:inp.recap||null,ask:inp.ask||null,actions:(inp.actions||[]).map(a=>a.label||a.action),blocked:!!inp.blocked,line:i+1});
        if(b.name==='Write'||b.name==='Edit'){ const p=rel(inp.file_path); m.written[p]=(m.written[p]||0)+1; }
        if(b.name==='Bash'||b.name==='PowerShell'){ const c=String(inp.command||''); u.cmd=c;
          if(/git\b[^|;&]*\bcommit\b/.test(c)) u.kind='commit'; else if(/node --test|cargo (test|nextest)|npm test|\.test\.mjs/.test(c)) u.kind='test'; }
        if(/get_usage$/.test(b.name)) u.kind='usage';
        if(b.name==='Agent') m.agents.push({ts:r.timestamp,label:inp.description||null,type:inp.subagent_type||null,model:inp.model||null,line:i+1});
        if(b.name==='AskUserQuestion'){ const q={ts:r.timestamp,questions:(inp.questions||[]).map(x=>({q:x.question,options:(x.options||[]).map(o=>o.label)})),answered:false,line:i+1}; m.asks.push(q); u.kind='ask'; u.ref=q; }
      }
    }
  }
  const open=[...uses.entries()].filter(([id])=>!results.has(id)).map(([,u])=>u).pop();
  if(open) m.pending={name:open.name,ts:open.ts,cmd:(open.cmd||'').slice(0,140),line:open.line};
  m.writtenCount=Object.keys(m.written).length;
}
// hook logs: refusals in the 24 h before the reading, with the hook's own words
const logDir=repo+'/.claude/logs';
for(const f of fs.readdirSync(logDir).filter(x=>x.endsWith('.jsonl'))){
  for(const l of fs.readFileSync(path.join(logDir,f),'utf8').split('\n')){ if(!l) continue; let r; try{r=JSON.parse(l)}catch{continue}
    const t=typeof r.t==='number'?r.t:Date.parse(r.t); if(!(t<=readAt && t>readAt-24*3600e3)) continue;
    if(r.decision && r.decision!=='allow') out.hooks.push({hook:f.replace('.jsonl',''),t,session:r.session,decision:r.decision,what:r.what||r.event||r.tool||null,label:r.label||null,why:(r.why||r.reason||'').slice(0,400),found:r.found||null,figures:r.figures==null?null:r.figures});
  }}
out.hooks.sort((a,b)=>a.t-b.t);
// other project folders: session files written in the 24 h before the reading
for(const p of fs.readdirSync(projRoot)){ let n=0,last=0; let list=[]; try{list=fs.readdirSync(path.join(projRoot,p))}catch{continue}
  for(const f of list){ if(!f.endsWith('.jsonl')) continue; const st=fs.statSync(path.join(projRoot,p,f)); if(st.mtimeMs>readAt-24*3600e3){n++; last=Math.max(last,st.mtimeMs);} }
  if(n) out.projects.push({folder:p,files24h:n,lastWrite:new Date(last).toISOString()}); }
fs.writeFileSync(path.join(here,'measured.json'),JSON.stringify(out,null,1));
// digest
const hh=ts=>ts?new Date(Date.parse(ts)+5*3600e3).toISOString().slice(5,16).replace('T',' '):'-';
for(const s of d.sessions){ const m=out.sessions[s.id]; const w=m.wraps[m.wraps.length-1];
  console.log(`\n== ${s.id} ${s.tag} | title=${m.title} | app=${m.appName} | cap=${m.cap?m.cap.m:'-'} | last ${hh(m.lastTs)} | wraps ${m.wraps.length} | wrote ${m.writtenCount} | commits ${m.commits.length} | tests ${m.tests.length} | agents ${m.agents.length} | asks ${m.asks.length} | denied ${m.denied.length} | origins ${JSON.stringify(m.turnOrigins)}`);
  if(w) console.log(`  WRAP ${hh(w.ts)} blocked=${w.blocked} ask=${JSON.stringify(w.ask)} actions=${JSON.stringify(w.actions)}\n   recap=${w.recap}`);
  if(m.lastText) console.log(`  LAST ${hh(m.lastText.ts)} ${m.lastText.text.slice(0,330).replace(/\n/g,' / ')}`);
  if(m.pending) console.log('  PENDING',JSON.stringify(m.pending));
  if(m.commits.length) console.log('  COMMITS',m.commits.map(c=>c.hash+' '+c.subject).join(' | ').slice(0,300));
  if(m.tests.length) console.log('  TESTS',m.tests.slice(-2).map(c=>c.outcome+' '+c.cmd.slice(0,60)).join(' | '));
  if(m.agents.length) console.log('  AGENTS',m.agents.map(a=>`${a.label} [${a.type}/${a.model}]`).join(' | ').slice(0,500));
  if(m.asks.length) console.log('  ASKS',JSON.stringify(m.asks.slice(-2)).slice(0,500));
  console.log('  WROTE',Object.keys(m.written).slice(0,8).join(' , ').slice(0,420));
}
console.log('\nPROJECTS',JSON.stringify(out.projects));
console.log('HOOK refusals 24h',out.hooks.length);
const g={};for(const h of out.hooks){const k=h.hook+'|'+h.session+'|'+h.decision;(g[k]=g[k]||[]).push(h)}
for(const k in g) console.log(' ',k,g[k].length,'|',g[k][g[k].length-1].label||'','|',g[k][g[k].length-1].why.slice(0,170));
