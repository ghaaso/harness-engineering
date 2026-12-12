import fs from 'fs'; import path from 'path';
const ROOT='C:/Users/User/.claude/projects/C--Users-User-Documents-projects-harness-engineering';
function files(id){const out=[];const main=path.join(ROOT,id+'.jsonl');if(fs.existsSync(main))out.push(['main',main]);
 const sub=path.join(ROOT,id,'subagents');if(fs.existsSync(sub))for(const f of fs.readdirSync(sub))if(f.endsWith('.jsonl'))out.push(['sub',path.join(sub,f)]);return out;}
function count(f){const seen=new Map();for(const l of fs.readFileSync(f,'utf8').split('\n')){if(!l)continue;let o;try{o=JSON.parse(l)}catch{continue}
 if(o.type!=='assistant'||!o.message?.usage||!o.message.id)continue;const u=o.message.usage;
 seen.set(o.message.id,(u.input_tokens||0)+(u.cache_creation_input_tokens||0)+(u.cache_read_input_tokens||0)+(u.output_tokens||0));}
 let t=0;for(const v of seen.values())t+=v;return [t,seen.size];}
for(const id of process.argv.slice(2)){let m=0,s=0,n=0,calls=0;for(const [k,f] of files(id)){const [t,c]=count(f);if(k==='main'){m+=t;calls+=c}else{s+=t;n++}}
 console.log(id.slice(0,8),'coord',(m/1e6).toFixed(1)+'M','calls',calls,'per call',(m/Math.max(calls,1)/1e3).toFixed(0)+'K','helpers',n,(s/1e6).toFixed(1)+'M','total',((m+s)/1e6).toFixed(1)+'M');}
