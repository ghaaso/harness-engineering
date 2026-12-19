import {load} from './load.mjs';
for (const p of ['M-','T-','TC-','TM-','TN-','V-','VM-','VN-','U-','DISK']) {
  const r=load(p); const keys={}; r.forEach(x=>Object.keys(x).forEach(k=>keys[k]=(keys[k]||0)+1));
  console.log(p, r.length, JSON.stringify(keys));
}
