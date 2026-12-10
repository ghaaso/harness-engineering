import fs from 'fs';
import path from 'path';
export const OUT = 'C:/Users/User/Documents/projects/harness-engineering/research-tree/build/units/kit-final/step1';
export function load(prefix){
  const files = fs.readdirSync(OUT).filter(f=>f.startsWith(prefix) && f.endsWith('.jsonl')).sort();
  const rows=[];
  for(const f of files){ fs.readFileSync(path.join(OUT,f),'utf8').split('\n').filter(l=>l.trim()).forEach((l,i)=>{const r=JSON.parse(l); r._file=f; r._line=i+1; rows.push(r);}); }
  return rows;
}
