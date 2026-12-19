// Reads (read-only) the head and tail of every session file of this project, cut at the reading of data.json,
// and writes scan.json: who started each session, when it began, its last record, its last report, its plan.
import fs from 'fs'; import path from 'path';
const here=path.dirname(new URL(import.meta.url).pathname.replace(/^\/([A-Za-z]:)/,'$1'));
const READ=JSON.parse(fs.readFileSync(path.join(here,'data.json'),'utf8')).madeMs;
const dir='C:/Users/User/.claude/projects/C--Users-User-Documents-projects-harness-engineering';
const HEAD=300e3, TAIL=700e3; const out=[];
const part=(fd,pos,len)=>{const b=Buffer.alloc(len);const n=fs.readSync(fd,b,0,len,pos);return b.slice(0,n).toString('utf8');};
const txt=c=>(typeof c==='string'?c:(Array.isArray(c)?c.filter(b=>b.type==='text').map(b=>b.text).join(' '):'')).replace(/<system-reminder>[\s\S]*?<\/system-reminder>/g,'').replace(/<pasted_content[\s\S]*?<\/pasted_content>/g,'').trim();
for(const f of fs.readdirSync(dir).filter(x=>x.endsWith('.jsonl'))){
  const p=path.join(dir,f), st=fs.statSync(p), id=f.slice(0,8), full=f.replace('.jsonl','');
  const fd=fs.openSync(p,'r'); const head=part(fd,0,Math.min(HEAD,st.size)); const tail=st.size>HEAD?part(fd,Math.max(0,st.size-TAIL),Math.min(TAIL,st.size)):head; fs.closeSync(fd);
  const s={id,size:st.size,title:null,parent:null,via:null,origin:null,first:null,start:null,last:null,recap:null,recapTs:null,ask:null,plan:null};
  for(const l of head.split('\n')){ let r; try{r=JSON.parse(l)}catch{continue}
    if(r.type==='derived-from'&&!s.via){ const own=(r.sessions||[]).filter(x=>x.started===full||x.started==null); const la=own.filter(x=>x.via==='launch'); if(la.length===1){s.parent=la[0].id.slice(0,8);s.via='launch';} else if(la.length>1){s.via='launch-many';s.parents=la.map(x=>x.id.slice(0,8));} else if(own[0]){s.via=own[0].via;s.from=own[0].id.slice(0,8);} }
    if(r.timestamp&&!s.start) s.start=r.timestamp;
    if(r.type==='custom-title'&&!s.title) s.title=r.customTitle||r.title;
    if(r.type==='user'&&r.message&&!s.origin){ const t=txt(r.message.content); if(t){ s.origin=r.turnOrigin||null; s.first=t.slice(0,400); } }
  }
  for(const l of tail.split('\n')){ let r; try{r=JSON.parse(l)}catch{continue}
    if(r.timestamp&&Date.parse(r.timestamp)>READ) continue;
    if(r.timestamp) s.last=r.timestamp;
    if(r.type==='custom-title') s.title=r.customTitle||r.title||s.title;
    const c=r.message&&Array.isArray(r.message.content)?r.message.content:[];
    for(const b of c) if(b.type==='tool_use'){ if(/wrap_up$/.test(b.name)){s.recap=(b.input||{}).recap||null;s.ask=(b.input||{}).ask||null;s.recapTs=r.timestamp;}
      if(/update_plan$/.test(b.name)&&(b.input||{}).items) s.plan=b.input.items.map(i=>i.status==='completed'?'c':i.status==='in_progress'?'p':'n').join(''); }
  }
  if(s.start&&Date.parse(s.start)<=READ) out.push(s);
}
const by=Object.fromEntries(out.map(s=>[s.id,s]));
for(const s of out){ s.starter = s.parent ? (by[s.parent]?'session':'session-not-read') : (s.via==='launch-many'?'not known':(s.origin==='human'&&(!s.via||s.via==='compact')?'you':(s.via==='fork'||s.via==='clear'?'continues':'not known'))); }
const kids={}; for(const s of out) if(s.parent) (kids[s.parent]=kids[s.parent]||[]).push(s.id);
const desc=id=>{let n=0,dp=0;for(const k of kids[id]||[]){const r=desc(k);n+=1+r[0];dp=Math.max(dp,1+r[1]);}return [n,dp];};
for(const s of out){ const [n,dp]=desc(s.id); s.under=n; s.depth=dp; let lastAny=Date.parse(s.last||s.start); const walk=id=>{for(const k of kids[id]||[]){lastAny=Math.max(lastAny,Date.parse(by[k].last||by[k].start));walk(k);}}; walk(s.id); s.lastAny=new Date(lastAny).toISOString(); }
fs.writeFileSync(path.join(here,'scan.json'),JSON.stringify({read:new Date(READ).toISOString(),sessions:out},null,0));
const d5=t=>new Date(Date.parse(t)+5*3600e3).toISOString().slice(5,16).replace('T',' ');
const c={};for(const s of out)c[s.starter]=(c[s.starter]||0)+1; console.log('sessions',out.length,JSON.stringify(c));
const tops=out.filter(s=>s.starter==='you').sort((a,b)=>Date.parse(b.lastAny)-Date.parse(a.lastAny));
console.log('started by you',tops.length);
for(const s of tops.slice(0,24)) console.log(s.id,'|',(s.title||'(no title)').slice(0,58),'| began',d5(s.start),'| last',d5(s.last),'| tree last',d5(s.lastAny),'| under',s.under,'depth',s.depth,'| plan',s.plan||'-','|',s.recap?'report':'no report');
console.log('not known',out.filter(s=>s.starter==='not known').length,'continues',out.filter(s=>s.starter==='continues').map(s=>s.id+':'+s.via+'<'+s.from).slice(0,12).join(' '));
