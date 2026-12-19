import {diskFolders} from './disk.mjs';
const F=diskFolders(); const v=Object.values(F);
console.log('folders',v.length);
const by={};v.forEach(f=>{const t=f.key.split('/').slice(0,f.key.startsWith('tree')||f.key.startsWith('kit')?2:1).join('/');by[t]=(by[t]||0)+1});console.log(by);
v.filter(f=>f.key.startsWith('kit/')||f.key.includes('repos')).forEach(f=>console.log(f.key,f.files.length,f.chars,f.basis));
const names={};v.forEach(f=>f.files.forEach(x=>{const b=x.path.split('/').pop();if(!/^orig\.pdf$|^text\.txt$/.test(b)) names[b.replace(/[0-9]/g,'')]=(names[b.replace(/[0-9]/g,'')]||0)+1}));
console.log(JSON.stringify(Object.entries(names).sort((a,b)=>b[1]-a[1]).slice(0,30)));
