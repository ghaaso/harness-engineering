import {load} from './load.mjs';
const T=load('T-');
const c={};T.forEach(x=>{const k=String(x.opened).toLowerCase().slice(0,22);c[k]=(c[k]||0)+1});console.log(JSON.stringify(Object.entries(c).sort((a,b)=>b[1]-a[1])));
const f={};T.forEach(x=>{const v=Array.isArray(x.fields)?x.fields:[x.fields];v.forEach(y=>f[y]=(f[y]||0)+1)});console.log(JSON.stringify(f));
console.log(typeof T[0].fields, T.slice(0,2).map(x=>JSON.stringify(x.fields)));
const V=load('V-');
const o={};V.forEach(x=>{const k=String(x.opened).toLowerCase().slice(0,14);o[k]=(o[k]||0)+1});console.log('V opened',o);
const vf={};V.forEach(x=>vf[x.field]=(vf[x.field]||0)+1);console.log('V field',JSON.stringify(vf));
