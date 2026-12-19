import fs from 'fs'; import path from 'path'; import {spawnSync} from 'child_process';
const R='C:/Users/User/Documents/projects/research-runs/';
const T=R+'kit-redo-2026-12-07/';
const out=[];const fails=[];
function walk(d){for(const e of fs.readdirSync(d,{withFileTypes:true})){const p=path.join(d,e.name);if(e.isDirectory())walk(p);else if(e.isFile())out.push(p);}}
walk(T);
const rows=[];
const txt=new Set(['txt','md','html','tex','json']);
for(const f of out){
 const rel=path.relative(T,f).split(path.sep).join('/');const bytes=fs.statSync(f).size;
 const ext=path.extname(f).slice(1).toLowerCase();
 let pages=null,tc=null,entries=null;
 if(ext==='pdf'){const r=spawnSync('pdftotext',[f,'-'],{maxBuffer:1<<29,encoding:'utf8',timeout:60000});
  if(r.status===0)tc=r.stdout.length;else fails.push(rel+' pdftotext');}
 else if(txt.has(ext))tc=bytes;
 else if(ext==='zip'){const r=spawnSync('unzip',['-Z1',f],{encoding:'utf8',maxBuffer:1<<28,timeout:60000});
  if(r.status===0)entries=r.stdout.split('\n').filter(Boolean).length;else fails.push(rel+' unzip-list');}
 rows.push({path:rel,bytes,ext,pages,text_chars:tc,entries});
}
fs.writeFileSync('DISK.part1.jsonl',rows.map(r=>JSON.stringify(r)).join('\n')+'\n');
fs.writeFileSync('disk-fails.json',JSON.stringify(fails));
// summary
const g={};
for(const r of rows){const p=r.path.split('/');const k=p.length>1?p[0]:'(root)';const k2=p.length>2?p[0]+'/'+p[1]:k;
 for(const key of new Set([k,k2])){const a=g[key]??={files:0,bytes:0,pdfs:0,pdf_chars:0,txt_chars:0,zips:0};a.files++;a.bytes+=r.bytes;
  if(r.ext==='pdf'){a.pdfs++;a.pdf_chars+=r.text_chars||0;}else a.txt_chars+=r.text_chars||0;if(r.ext==='zip')a.zips++;}}
let s='# DISK-SUMMARY (D1)\n\nTexts directory: kit-redo-2026-12-07. Pages are null for every PDF: pdfinfo is not installed (pdftotext is). Text chars: PDF = pdftotext output length; txt/md/html/tex/json = bytes.\n\n| directory | files | bytes | PDFs | PDF text chars | other text chars | zips |\n|---|---|---|---|---|---|---|\n';
for(const k of Object.keys(g).sort()){const a=g[k];s+=`| ${k} | ${a.files} | ${a.bytes} | ${a.pdfs} | ${a.pdf_chars} | ${a.txt_chars} | ${a.zips} |\n`;}
s+=`\nTotal rows: ${rows.length}\n\nNot counted: ${fails.length?fails.join('; '):'none'}. Files with ext other than pdf/txt/md/html/tex/json/zip have null text_chars (xml, rst, ps).\n\n## Other directories under research-runs\n\n`;
for(const d of fs.readdirSync(R,{withFileTypes:true})){if(!d.isDirectory()||d.name==='kit-redo-2026-12-07')continue;let n=0,b=0;const st=[R+d.name];while(st.length){const x=st.pop();for(const e of fs.readdirSync(x,{withFileTypes:true})){const p=x+'/'+e.name;if(e.isDirectory())st.push(p);else if(e.isFile()){n++;b+=fs.statSync(p).size;}}}s+=`- ${d.name}: ${n} files, ${b} bytes\n`;}
s+=`\nDONE D1 rows=${rows.length}\n`;
fs.writeFileSync('DISK-SUMMARY.md',s);
