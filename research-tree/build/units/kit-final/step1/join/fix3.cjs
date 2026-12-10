const fs=require('fs');let s=fs.readFileSync('disk.mjs','utf8');
s=s.replace("if(plain.length){chars=plain.reduce((a,x)=>a+c(x),0); basis='plain copy';}",
"if(plain.length){ const main=plain.find(x=>/\/(text|text-full)\.txt$/.test(x.path)); let use=main?[main]:plain; if(!main){const seen=new Set(); use=plain.filter(x=>{const k=c(x); if(seen.has(k))return false; seen.add(k); return true;});} chars=use.reduce((a,x)=>a+c(x),0); basis=main?'plain copy ('+main.path.split('/').pop()+')':'plain copies summed'; }");
fs.writeFileSync('disk.mjs',s);
let t=fs.readFileSync('texts.mjs','utf8');
t=t.replace("else if(k.startsWith('kit/') && named.some(x=>x.ext==='pdf')){ total+=named.filter(x=>x.ext==='pdf').reduce((a,x)=>a+(x.text_chars||0),0); basis.push('named pdf'); }",
"else if(k.startsWith('kit/') && named.some(x=>x.ext==='pdf')){ for(const p of named.filter(x=>x.ext==='pdf')){ const sib=f.files.find(x=>x.path===p.path.replace(/\.pdf$/,'.txt')); total+= sib? sib.text_chars : (p.text_chars||0); } basis.push('named pdf (its plain copy where one exists)'); }");
t=t.replace("export function earlier","export function earlier");
fs.writeFileSync('texts.mjs',t);
let u=fs.readFileSync('umatch.mjs','utf8');
u=u.replace("kit-arch-2026-12-01|kit-design-2026-12-01|kit-algorithm|kit-throughput|kit-speed/","kit-arch-2026-12-01|kit-design-2026-12-01|kit-algorithm|kit-throughput|kit-speed|teaching\/context-tree\/[a-z0-9]/");
u=u.replace("const s=(u.file||'').replace(/\\/g,'/');\n  const out","const s=(u.file||'').replace(/\\/g,'/');\n  const out");
fs.writeFileSync('umatch.mjs',u);
