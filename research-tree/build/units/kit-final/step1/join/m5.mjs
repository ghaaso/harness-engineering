import {load} from './load.mjs';
const r=load('M-');
r.filter(x=>!/^absent/i.test(x.v3)).filter(x=>/no trace|other (text|source|field)|traced to (a|an)? ?(different|another)|not from this/i.test([x.v3,x.v3_law,x.v3_condition,x.v3_size,x.note].join(' '))).forEach(x=>console.log(x.id,'| v3:',x.v3.slice(0,60),'| L:',x.v3_law.slice(0,80),'| note:',x.note.slice(0,160)));
