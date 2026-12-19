// Stat only (no file is opened): existence and byte sizes of texts that lie in earlier rounds' folders.
import fs from 'fs'; import path from 'path';
const RR='C:/Users/User/Documents/projects/research-runs/';
const HE='C:/Users/User/Documents/projects/harness-engineering/';
export function earlierStat(u){
  const s=(u.file||'').replace(/\\/g,'/');
  const m=s.match(/(kit-(?:arch|algorithm|design|throughput|speed-fork)-2026-12-01\/[^\s(,;]+)/) || s.match(/(research-tree\/build\/teaching\/[^\s(,;*<]+)/) || s.match(/(research-tree\/build\/[^\s(,;]+)/) || s.match(/(units\/kit-speed\/[^\s(,;]+)/);
  if(!m) return null;
  let p=m[1]; let abs = p.startsWith('kit-')? RR+p : (p.startsWith('units/')? HE+'research-tree/build/'+p : HE+p);
  abs=abs.replace(/\/+$/,'');
  if(!fs.existsSync(abs)) return {abs, exists:false};
  const st=fs.statSync(abs);
  if(st.isFile()) {
    const ext=path.extname(abs).slice(1).toLowerCase();
    let pb=['txt','md','rst','mdx'].includes(ext)?st.size:0; if(!pb){ const sib=[path.dirname(abs)+'/text.txt', abs.replace(/\.[a-z]+$/i,'.txt')].find(q=>fs.existsSync(q)); if(sib) pb=fs.statSync(sib).size; }
    return {abs, exists:true, files:[{name:path.basename(abs),bytes:st.size,ext}], plainBytes:pb};
  }
  const files=fs.readdirSync(abs).map(n=>{const q=abs+'/'+n; const t=fs.statSync(q); return {name:n,bytes:t.isFile()?t.size:0,ext:path.extname(n).slice(1).toLowerCase(),dir:t.isDirectory()};});
  const plain=files.filter(f=>['txt','md','rst','mdx'].includes(f.ext)&&!/squeezed|listing|source\.txt|meta|manifest/i.test(f.name));
  return {abs, exists:true, files, plainBytes:plain.reduce((a,f)=>a+f.bytes,0)};
}
