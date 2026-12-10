import fs from 'fs';
const B="C:/Users/User/Documents/projects/research-runs/kit-redo-2026-12-07/published-systems/repos/";
const cfg={fireworks:{read:175000,total:13447915},toil:{read:120000},VFVS:{read:75000},"fah-client-bastet":{read:12000}};
const out={};
for(const r of Object.keys(cfg)){
 const L=fs.readFileSync(B+r+"/listing.txt","utf8").split("\n");
 const cat={I:0,Ic:0,T:0,D:0,B:0,docs:0};const ex={I:[],docs:[]};
 for(const l of L){const m=l.match(/^\s*(\d+)\s+\d{4}-\d\d-\d\d\s+\d\d:\d\d\s+(.*)$/);if(!m)continue;const sz=+m[1],n=m[2];if(n.endsWith("/"))continue;
  const ext=(n.match(/\.([A-Za-z0-9]+)$/)||[])[1]||"";const code=/^(py|c|cc|cpp|h|hpp|sh|ctrl|slurm|java|js|yml|yaml|json|cfg|toml|in|mk|scons|wdl|cwl|txt|cmake|ps1|bat|pl|rb|go|rs|xml|html|css|sconstruct)$/i.test(ext)||/Makefile|Dockerfile|SConscript|SConstruct/.test(n);
  const isTest=/\/(tests?|test)\//i.test(n)||/test_|_test\./i.test(n);
  const isDoc=/\/(docs?|docs_rst|attic)\//i.test(n)||/\.(md|rst)$/i.test(n);
  const isStatic=/\/(static|_static|_images|assets|install|Resources|images|bin|fonts)\//i.test(n)||/\.(png|jpg|gif|ico|svg|pdf|zip|gz|jar|exe|dll|so|a|woff2?|ttf|eot|icns|rtf|bz2|lib|xz|whl)$/i.test(ext?"."+ext:"");
  if(isStatic){cat.B+=sz}else if(isTest){cat.T+=sz}else if(isDoc&&!/.(md|rst)$/i.test(n)){cat.B+=sz}else if(isDoc){cat.docs+=sz;ex.docs.push(n)}else if(code){cat.Ic+=sz;ex.I.push([sz,n])}else cat.D+=sz;}
 ex.I.sort((a,b)=>b[0]-a[0]);
 out[r]={cat,topI:ex.I.slice(0,6)};
 console.log(r,JSON.stringify(cat),"\n  topI",JSON.stringify(ex.I.slice(0,8)));
}
fs.writeFileSync("c1/arch.json",JSON.stringify(out));
