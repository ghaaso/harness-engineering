import {load} from './load.mjs';
const r=load('M-');
const pre=(s,n=3)=>String(s).toLowerCase().replace(/[^a-z0-9/ :;,()-]/g,'').split(/\s+/).slice(0,n).join(' ');
for(const k of ['how_known','transfer','v3','v3_law','v3_condition','v3_size']){
  const c={}; r.forEach(x=>{const p=k==='transfer'||k==='v3'?pre(x[k],1):pre(x[k],2); c[p]=(c[p]||0)+1;});
  console.log('==',k, JSON.stringify(Object.entries(c).sort((a,b)=>b[1]-a[1]).slice(0,40)));
}
const acc={}; r.forEach(x=>acc[x.account]=(acc[x.account]||0)+1); console.log(acc);
