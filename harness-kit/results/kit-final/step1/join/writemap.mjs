import fs from 'fs'; import {mapRows} from './norm.mjs';
const {rows,conv}=mapRows();
fs.writeFileSync('C:/Users/User/Documents/projects/harness-engineering/research-tree/build/units/kit-final/STEP1-MAP.jsonl', rows.map(r=>JSON.stringify(r)).join('\n')+'\n');
console.log(rows.length, JSON.stringify(conv));
const c={}; rows.forEach(r=>{const k=r.v3.startsWith('resembles')?'resembles':(r.v3==='absent'?'absent':'traced'); c[k]=(c[k]||0)+1}); console.log(c);
const t={}; rows.forEach(r=>{const k=r.transfer.split(':')[0]; t[k]=(t[k]||0)+1}); console.log(t);
