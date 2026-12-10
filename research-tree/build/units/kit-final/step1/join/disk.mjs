import {load} from './load.mjs';
// folder key for a disk path (relative to the texts root)
export function fkey(p){
  const s=p.replace(/\\/g,'/').split('/').filter(Boolean);
  if(s[0]==='tree'||s[0]==='kit') return s.slice(0,3).join('/');
  if(s[0]==='published-systems'&&s[1]==='repos') return s.slice(0,3).join('/');
  return s.slice(0,2).join('/');
}
// Rule for one count per text: plain copies (text.txt and other .txt/.md/.rst, not the squeezed copy, the archive
// listing, the source note, manifests or fetch notes) count; a PDF counts only where no plain copy exists; html, tex,
// json only where neither exists.
const SKIP=/(^|\/)(text\.squeezed\.txt|squeezed\.txt|listing\.txt|source\.txt|MANIFEST\.md|_found-[A-Z]\.md|_download-log\.txt)$/i;
export function diskFolders(){
  const D=load('DISK'); const F={};
  for(const d of D){const k=fkey(d.path); (F[k]=F[k]||{key:k,files:[]}).files.push(d);}
  for(const f of Object.values(F)){
    const plain=f.files.filter(x=>['txt','md','rst'].includes(x.ext)&&!SKIP.test(x.path));
    const pdf=f.files.filter(x=>x.ext==='pdf');
    const html=f.files.filter(x=>['html','tex','json'].includes(x.ext));
    let chars=0, basis;
    const c=x=>x.text_chars!=null?x.text_chars:(x.ext==='rst'?x.bytes:0);
    if(plain.length){ const main=plain.find(x=>/\/(text|text-full)\.txt$/.test(x.path)); let use=main?[main]:plain; if(!main){const seen=new Set(); use=plain.filter(x=>{const k=c(x); if(seen.has(k))return false; seen.add(k); return true;});} chars=use.reduce((a,x)=>a+c(x),0); basis=main?'plain copy ('+main.path.split('/').pop()+')':'plain copies summed'; }
    else if(pdf.length){chars=pdf.reduce((a,x)=>a+(x.text_chars||0),0); basis='pdf text layer';}
    else if(html.length){chars=html.reduce((a,x)=>a+(x.text_chars||0),0); basis='html/tex/json';}
    else {basis='no text counted ('+[...new Set(f.files.map(x=>x.ext))].join(',')+')';}
    const zip=f.files.filter(x=>x.ext==='zip');
    f.chars=chars; f.basis=basis; f.pdfChars=pdf.reduce((a,x)=>a+(x.text_chars||0),0);
    f.bytes=f.files.reduce((a,x)=>a+x.bytes,0); f.zipEntries=zip.reduce((a,x)=>a+(x.entries||0),0); f.nzip=zip.length;
    f.manifestOnly=f.files.every(x=>SKIP.test(x.path));
  }
  return F;
}
