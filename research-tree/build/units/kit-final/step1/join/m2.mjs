import {load} from './load.mjs';
const r=load('M-');
const nonabs=r.filter(x=>!/^absent/i.test(x.v3));
console.log('nonabsent v3', nonabs.length);
nonabs.forEach(x=>console.log(x.id,'|',x.v3.slice(0,140),'|L',x.v3_law.slice(0,25),'|C',x.v3_condition.slice(0,25),'|S',x.v3_size.slice(0,25)));
console.log('--- how_known odd');
r.filter(x=>/^(round 2|read here)/i.test(x.how_known)).slice(0,6).forEach(x=>console.log(x.id,x.how_known.slice(0,200)));
