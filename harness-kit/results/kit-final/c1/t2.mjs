import fs from 'fs';import {rows,resolve} from "./resolve.mjs";
for(const x of rows){const {p}=resolve(x);if(!fs.existsSync(p)||!fs.statSync(p).isDirectory())continue;
 for(const n of ["text.squeezed.txt","squeezed.txt"]){const f=p+"/"+n;if(fs.existsSync(f)){const t=fs.readFileSync(f,"utf8");console.log(x.id,n,t.split("\n").length+"L",t.length+"c")}}}
