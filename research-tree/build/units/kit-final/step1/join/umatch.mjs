import {load} from './load.mjs';
import {diskFolders, fkey} from './disk.mjs';
export function uKeys(u, F){
  // every disk folder the row's file string names
  const s=(u.file||'').replace(/\\/g,'/');
  const out=new Set();
  const re=/(?:kit-redo-2026-12-07\/)?((?:chemistry|genetics|published-systems|tree|kit)\/[^\s|;,()'"]+)/g;
  let m; while((m=re.exec(s))){ let p=m[1].replace(/\/+$/,''); const k=fkey(p); if(F[k]) out.add(k); else {
      // try folder prefix match on the last segment (separators lost)
      const cand=Object.keys(F).filter(x=>x.startsWith(k)); if(cand.length===1) out.add(cand[0]); } }
  return [...out];
}
export function earlier(u){ return /kit-arch-2026-12-01|kit-design-2026-12-01|kit-algorithm|kit-throughput|kit-speed|teaching\/context-tree\/[a-z0-9]/.test((u.file||'').replace(/\\/g,'/')); }
if (process.argv[2]==='run'){
  const F=diskFolders(); const U=load('U-');
  let n0=0; const used={};
  for(const u of U){const k=uKeys(u,F); k.forEach(x=>(used[x]=used[x]||[]).push(u.id));
    if(!k.length && /^on disk/i.test(u.had)){n0++; console.log('NOKEY',u.id,u.key,'|',(u.file||'').slice(0,140), earlier(u)?'[earlier]':'');}}
  console.log('on-disk rows with no key',n0);
  const unused=Object.keys(F).filter(k=>!used[k]); console.log('disk folders named by no row',unused.length, unused.join(' ; '));
  const multi=Object.entries(used).filter(([k,v])=>v.length>1); console.log('folders named by >1 row',multi.length);
  multi.forEach(([k,v])=>console.log(' ',k,v.join(',')));
}
