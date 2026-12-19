import {load} from './load.mjs';
const r=load('M-');
for(const k of ['law','condition','size']){const c={}; r.forEach(x=>{const p=x[k].toLowerCase().slice(0,14); c[p]=(c[p]||0)+1}); console.log(k,JSON.stringify(Object.entries(c).filter(e=>e[1]>3).sort((a,b)=>b[1]-a[1])));}
const nr=r.filter(x=>/^NOT READ/i.test(x.mechanism)); console.log('notread',nr.length);
const nr2=r.filter(x=>/not read/i.test(x.mechanism.slice(0,20))&&!/^NOT READ/.test(x.mechanism)); console.log('nr-like',nr2.map(x=>x.id+':'+x.mechanism.slice(0,50)));
