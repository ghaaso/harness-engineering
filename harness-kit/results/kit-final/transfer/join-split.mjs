import fs from 'fs'; import path from 'path';
const T = path.dirname(new URL(import.meta.url).pathname.replace(/^\/(\w:)/,'$1'));
const codes='S1 S2 S3a S3b S4a S4b S5a S5b S6a S6b S7 S8a S8b'.split(' ');
const exp={S1:50,S2:42,S3a:56,S3b:56,S4a:43,S4b:38,S5a:54,S5b:38,S6a:40,S6b:47,S7:30,S8a:25,S8b:39};
for(const f of fs.readdirSync(T))if(/^GROUP-.*\.md$/.test(f))fs.unlinkSync(path.join(T,f));
const W=(f,s)=>fs.writeFileSync(path.join(T,f),s);
const lvl=l=>{const m=/^(#{1,6}) /.exec(l);return m?m[1].length:0};
const blocks=[],lists={a:{},b:{},c:{},d:{},e:{}},pre={},done={},bad=[],missing=[];
let inBytes=0;
for(const c of codes){
  const raw=fs.readFileSync(path.join(T,`CARRY-${c}.md`),'utf8');
  const L=raw.split(/(?<=\n)/);
  const h=L.findIndex(l=>/^## /.test(l)); pre[c]=L.slice(0,h<0?L.length:h).join('');
  const hd=new RegExp(`^### ${c}-(\\d+)\\. (.*)$`);
  for(let i=0;i<L.length;i++){
    const m=hd.exec(L[i].replace(/\r?\n$/,'')); if(!m) continue;
    let j=i+1; while(j<L.length&&!(lvl(L[j])>=1&&lvl(L[j])<=3)) j++;
    const text=L.slice(i,j).join(''); inBytes+=Buffer.byteLength(text);
    const lines=text.split(/\r?\n/);
    const g=lines.filter(x=>/^- Group:/.test(x));
    const get=k=>{const x=lines.find(y=>y.startsWith(`- ${k}:`));return x?x.slice(k.length+3).trim():''};
    const b={code:c,n:+m[1],id:`${c}-${m[1]}`,name:m[2].trim(),line:i+1,text,law:get('Law carried'),cond:get('Condition carried'),size:get('Size carried'),opened:get('Opened')};
    if(g.length!==1){bad.push(`${b.id}: ${g.length} Group lines`);b.primary='UNPLACED';b.rest='';}
    else{
      const s=g[0].slice(8).trim(); let mm;
      if((mm=/^(\d+)\b\s*(.*)$/.exec(s))){b.primary=String(+mm[1]);b.rest=mm[2];}
      else if((mm=/^`?new:\s*(.*)$/i.exec(s))){
        let r=mm[1]; let name=r.replace(/`/g,'');
        const k=name.search(/\s*[\(\[]|\s+[—–-]\s|[;,]|\.(\s|$)/); let rest='';
        const rest0=name;
        if(k>=0){rest=name.slice(k).trim();name=name.slice(0,k);}
        b.primary='new: '+name.trim().toLowerCase().replace(/\.$/,'');b.rest=rest;
      } else {bad.push(`${b.id}: Group form not understood: ${s}`);b.primary='UNPLACED';b.rest=s;}
    }
    blocks.push(b);
  }
  // lists
  let last=null;
  for(let i=0;i<L.length;i++){
    const m=/^(#{1,3}) \(([a-e])\)/.exec(L[i]); if(!m) continue;
    const lv=m[1].length; let j=i+1; while(j<L.length&&!(lvl(L[j])>=1&&lvl(L[j])<=lv)) j++;
    if(lists[m[2]][c]) bad.push(`${c}: list (${m[2]}) found twice`);
    lists[m[2]][c]=L.slice(i,j).join('');
  }
  for(const k of 'abcde') if(!lists[k][c]) missing.push(`${c} (${k})`);
  const hb=path.join(T,`CARRY-${c}-HANDBACK.md`);
  if(fs.existsSync(hb)){const t=fs.readFileSync(hb,'utf8').split(/\r?\n/).filter(x=>x.trim());done[c]=[...t].reverse().find(x=>/^DONE /.test(x))||t[t.length-1]||'(empty)';}
  else done[c]='(no hand-back file)';
}
const slug=s=>s.replace(/^new: /,'').replace(/[^a-z0-9]+/g,'-').replace(/^-|-$/g,'');
const gkey=b=>b.primary;
const gfile=p=>/^\d+$/.test(p)?`GROUP-${p.padStart(2,'0')}.md`:p==='UNPLACED'?'GROUP-UNPLACED.md':`GROUP-new-${slug(p)}.md`;
const groups=new Map(); for(let i=1;i<=10;i++)groups.set(String(i),[]);
for(const b of blocks){if(!groups.has(b.primary))groups.set(b.primary,[]);groups.get(b.primary).push(b);}
let outBytes=0; const grows=[];
for(const [p,bs] of groups){
  if(!bs.length&&!/^\d+$/.test(p)) continue;
  const cs=[...new Set(bs.map(b=>b.code))];
  const title=/^\d+$/.test(p)?`# Group ${p}`:`# Group ${p}`;
  let s=`${title}\n\n${bs.length} blocks, from: ${cs.join(' ')||'none'}\n\n`+bs.map(b=>b.text).join('');
  for(const b of bs)outBytes+=Buffer.byteLength(b.text);
  W(gfile(p),s); grows.push([p,bs.length,cs.join(' '),gfile(p)]);
}
const esc=s=>String(s).replace(/\|/g,'\\|').replace(/\r?\n/g,' ');
const t70=s=>esc(s.slice(0,70));
let ix=`# INDEX of the blocks\n\n## Groups\n\n| group | blocks | codes | file |\n|---|---|---|---|\n`+grows.map(r=>`| ${esc(r[0])} | ${r[1]} | ${r[2]} | ${r[3]} |`).join('\n')+`\n\n## Blocks\n\n| id | name | primary group | rest of Group line | Law carried (70) | Condition carried (70) | Size carried (70) | opened | source |\n|---|---|---|---|---|---|---|---|---|\n`;
ix+=blocks.map(b=>`| ${b.id} | ${esc(b.name)} | ${esc(b.primary)} | ${esc(b.rest)} | ${t70(b.law)} | ${t70(b.cond)} | ${t70(b.size)} | ${/^account only/i.test(b.opened)?'account only':(/^opened/i.test(b.opened)?'opened':'opened')} | CARRY-${b.code}.md:${b.line} |`).join('\n')+'\n';
W('INDEX.md',ix);
for(const k of 'abcde'){W(`LISTS-${k}.md`,`# Lists (${k}), all files\n\n`+codes.map(c=>`## ${c}\n\n${lists[k][c]??'(not located)\n'}\n`).join(''));}
W('PREAMBLES.md','# Preambles\n\n'+codes.map(c=>`## ${c}\n\n${pre[c]}\n`).join(''));
const cnt={};for(const b of blocks)cnt[b.code]=(cnt[b.code]||0)+1;
let jc=`# JOIN-COUNTS\n\n## Blocks per file\n\n| code | found | expected | ok |\n|---|---|---|---|\n`+codes.map(c=>`| ${c} | ${cnt[c]||0} | ${exp[c]} | ${(cnt[c]||0)===exp[c]?'yes':'NO'} |`).join('\n')+`\n| total | ${blocks.length} | 558 | ${blocks.length===558?'yes':'NO'} |\n\n## Blocks per group file\n\n| file | blocks |\n|---|---|\n`+grows.map(r=>`| ${r[3]} | ${r[1]} |`).join('\n')+`\n| sum | ${grows.reduce((a,r)=>a+r[1],0)} |\n\nBytes of blocks in inputs: ${inBytes}; in group files: ${outBytes}; equal: ${inBytes===outBytes}\n\n## Blocks without exactly one Group line, or unplaced\n\n${bad.length?bad.map(x=>'- '+x).join('\n'):'none'}\n\n## Lists not located\n\n${missing.length?missing.map(x=>'- '+x).join('\n'):'none'}\n\n## DONE lines\n\n`+codes.map(c=>`- ${c}: ${done[c]}`).join('\n')+'\n';
W('JOIN-COUNTS.md',jc);
console.log(jc);
