// Builds STEP1-TEXTS.jsonl from the U rows, the DISK listing and the map.
import fs from 'fs';
import {load, OUT} from './load.mjs';
import {diskFolders} from './disk.mjs';
import {uKeys, earlier} from './umatch.mjs';
import {earlierStat} from './earlier.mjs';
import {FIELD} from './norm.mjs';

const KF='C:/Users/User/Documents/projects/harness-engineering/research-tree/build/units/kit-final/';
const F=diskFolders(); const U=load('U-'); const M=load('M-');
const MAP=fs.readFileSync(KF+'STEP1-MAP.jsonl','utf8').trim().split('\n').map(JSON.parse);
const mapById=Object.fromEntries(MAP.map(r=>[r.id,r]));

const TREE={'barnes-hut':'tree: Barnes-Hut',chromatin:'tree: chromatin',database:'tree: database','dentate-ca3':'tree: dentate gyrus and CA3','grid-cells':'tree: grid cells','hippocampus-cortex':'tree: hippocampus and cortex',immune:'tree: immune','mushroom-body':'tree: mushroom body',vessels:'tree: blood vessels'};
const PFX={DB:'database',BH:'barnes-hut',GC:'grid-cells',HC:'hippocampus-cortex',HP:'hippocampus-cortex',DG:'dentate-ca3',MB:'mushroom-body',CH:'chromatin',IM:'immune',VS:'vessels',VE:'vessels'};
function field(u, keys){
  const f=u.field;
  if(f==='genetics'||f==='chemistry') return f;
  if(f==='published-systems') return 'published systems';
  if(TREE[f]) return TREE[f];
  if(['laboratory scheduling','agent systems','structure of code','learning bank'].includes(f)) return f;
  if(keys.length){const k=keys[0].split('/'); if(k[0]==='tree') return TREE[k[1]];}
  const m=(u.fetched_for||'').match(/\b(DB|BH|GC|HC|HP|DG|MB|CH|IM|VS|VE)-/); if(m) return TREE[PFX[m[1]]];
  if(/dentate-ca3 and hippocampus/.test(f)) return 'tree: dentate gyrus and CA3';
  return 'tree: several fields';
}
const GROUP=f=> ['genetics','chemistry','published systems'].includes(f)?'genetics, chemistry, the published systems':(f.startsWith('tree')?"the session tree's nine fields":"the kit's own four fields");

function nstate(s){ s=(s||'').trim(); const l=s.toLowerCase();
  if(l.startsWith('read in full')) return {v:'read in full',part:''};
  if(l.startsWith('read in part')) return {v:'read in part',part:s.replace(/^read in part:?\s*/i,'')};
  if(l.startsWith('unread')) return {v:'unread',part:''};
  return {v:'not said',part:''}; }

// chars for a row
function rowChars(u, keys){
  if(keys.length){
    let total=0, basis=[];
    for(const k of keys){ const f=F[k];
      const named=f.files.filter(x=>{const b=x.path.split('/').pop(); return b.length>4 && (u.file||'').includes(b) && !/squeezed|listing/.test(b);});
      const plainNamed=named.filter(x=>['txt','md','rst'].includes(x.ext));
      if(k.startsWith('kit/') && plainNamed.length){ total+=plainNamed.reduce((a,x)=>a+x.text_chars,0); basis.push('named files'); }
      else if(k.startsWith('kit/') && named.some(x=>x.ext==='pdf')){ for(const p of named.filter(x=>x.ext==='pdf')){ const sib=f.files.find(x=>x.path===p.path.replace(/.pdf$/,'.txt')); total+= sib? sib.text_chars : (p.text_chars||0); } basis.push('named pdf (its plain copy where one exists)'); }
      else { total+=f.chars; basis.push(f.basis); }
    }
    return {chars:total, basis:'DISK: '+[...new Set(basis)].join(', ')};
  }
  if(earlier(u)){ const st=earlierStat(u); if(st&&st.exists&&st.plainBytes) return {chars:st.plainBytes, basis:'stat of earlier-round folder (plain copy bytes)', exists:true};
    if(st&&st.exists) return {chars:null, basis:'earlier-round folder, no plain copy', exists:true};
    if(st) return {chars:null, basis:'earlier-round path not found', exists:false}; }
  const m=(u.size||'').replace(/,/g,'').match(/(\d{3,})\s*(characters|chars|bytes)?/); if(m) return {chars:+m[1], basis:'row size as written'};
  return {chars:null, basis:'not given'};
}

// 1. per row facts
const R=U.map(u=>{ const keys=uKeys(u,F);
  if(u.id==='U4-118'){ keys.push('kit/D-learning/D4-6-mit2852-shi_b','kit/D-learning/D4-6-mit2852-shi_c'); }
  const had=/^not had/i.test(u.had)?'not had':'on disk';
  return {u, keys:[...new Set(keys)], had, st:nstate(u.state), fld:field(u,keys)}; });

// 2. merge doubles: same disk-key set (U2 with U3), or same key text within the tree files
const groups=[]; const byKey={};
for(const r of R){
  const k = r.keys.length ? 'disk:'+r.keys.slice().sort().join('+') : null;
  if(k && byKey[k] && /^U[23]/.test(r.u.id) && byKey[k].rows.every(x=>/^U[23]/.test(x.u.id)) && !byKey[k].rows.some(x=>x.u.id.slice(0,2)===r.u.id.slice(0,2))){ byKey[k].rows.push(r); continue; }
  const g={rows:[r]}; groups.push(g); if(k && !byKey[k]) byKey[k]=g;
}
// same key with no disk path (U2 not-had vs U3), by key text
const merged=groups.filter(g=>g.rows.length>1).length;

// 3. trace decisions: map rows whose source names the text's key or folder, and map rows of the account entry
const srcIdx=M.map(x=>({id:x.id, s:(x.source+' '+x.how_known).toLowerCase()}));
function decisionsFor(g, fld){
  const ids=new Set();
  const names=new Set(); g.rows.forEach(r=>{ if(r.u.key && r.u.key.length>5) names.add(r.u.key.toLowerCase().replace(/\s*\(.*$/,'')); r.keys.forEach(k=>names.add(k.split('/').pop().toLowerCase())); });
  for(const x of srcIdx) for(const n of names) if(n.length>5 && x.s.includes(n)) ids.add(x.id);
  // account entry codes
  for(const r of g.rows){ const ae=r.u.account_entry||''; if(/^none/i.test(ae)) continue;
    const codes=(ae.match(/\b([A-Z]{1,2}\d{1,2})\b/g)||[]);
    for(const c of codes) for(const m of MAP) if(m.field===fld && new RegExp('^'+c+'\\b').test(m.entry)) ids.add(m.id); }
  const rows=[...ids].map(i=>mapById[i]).filter(Boolean);
  const dec=new Set(); rows.forEach(m=>m.v3_decisions.forEach(d=>dec.add(d)));
  return {mapRows:rows.map(m=>m.id), decisions:[...dec].sort()};
}

const DIFF=[]; const texts=[];
for(const g of groups){
  const r0=g.rows[0]; const fld=g.rows.map(r=>r.fld).find(f=>!/several/.test(f))||r0.fld;
  const keys=[...new Set(g.rows.flatMap(r=>r.keys))];
  const had=g.rows.some(r=>r.had==='on disk')?'on disk':'not had';
  // state rule
  const definite=g.rows.filter(r=>r.st.v!=='not said');
  let st, rule='';
  if(!definite.length){ st={v:'not said',part:''}; }
  else if(new Set(definite.map(r=>r.st.v+'|'+r.st.part)).size===1 || definite.length===1){ st=definite[0].st; if(g.rows.length>1&&definite.length<g.rows.length) rule='one file says, the other is silent: the stated value kept'; }
  else { // differ: the later file wins (U3's files: index B and the B state, 8 December, after part 1 of the tree index)
    const later=definite.find(r=>/^U3/.test(r.u.id))||definite[definite.length-1]; st=later.st; rule='files differ: the later file is taken ('+later.u.id+')';
    DIFF.push({text:r0.u.key, values:definite.map(r=>r.u.id+': '+r.u.state.slice(0,90)), taken:later.u.id}); }
  // within-row differences flagged by readers
  for(const r of g.rows){ if(/differ|replace|but |while |later|both/i.test(r.u.state_from+' '+r.u.note) && /;/.test(r.u.state_from)) DIFF.push({text:r.u.key, values:[r.u.id+' state_from: '+r.u.state_from.slice(0,220)], taken:r.u.id+' (as the reader settled it: '+r.u.state.slice(0,50)+')'}); }
  let final=st.v;
  const fk0=keys.map(k=>F[k]);
  if(fk0.length && fk0.every(f=>f.files.length===1 && f.files[0].ext==='pdf' && f.files[0].text_chars==null && f.files[0].bytes<5000)){ final='not had'; rule='the folder holds one PDF of under 5 KB with no text layer (a challenge page, INDEX-CHECK line 77): not a text'; }
  else if(had==='not had') final='not had';
  else if(final==='not said'){ final='unread'; rule=(rule?rule+'; ':'')+'no file records a reading: counted unread'; }
  const c=rowChars(r0.u, keys);
  const chars = keys.length ? c.chars : (g.rows.map(r=>rowChars(r.u,r.keys).chars).find(x=>x!=null) ?? null);
  const tr=decisionsFor(g, fld);
  const fk = keys.length? keys.map(k=>F[k]) : [];
  texts.push({
    id:'X-'+String(texts.length+1).padStart(3,'0'), rows:g.rows.map(r=>r.u.id), field:fld, group:GROUP(fld),
    key:[...new Set(g.rows.map(r=>r.u.key))].join(' / '), title:r0.u.title,
    path: keys.length? keys.map(k=>'kit-redo-2026-12-07/'+k).join(' + ') : (r0.u.file||''),
    on_disk: had==='on disk' ? (/[*]|not given/.test(r0.u.file||'') && !keys.length ? 'as the index says; no single path given (a pattern or no name)' : keys.length? 'yes (DISK)' : (c.exists===true?'yes (earlier-round folder, stat)': (c.exists===false?'no: path not found':'as the index says; not in DISK'))) : 'no',
    had_note: had==='not had'? g.rows.map(r=>r.u.had).join(' | ') : '',
    chars, tokens: chars!=null? Math.round(chars/4) : null, size_basis: keys.length? c.basis : (c.basis||''),
    pdf_only: fk.length>0 && fk.every(f=>f.basis==='pdf text layer'), archive: fk.some(f=>f.nzip>0), archive_entries: fk.reduce((a,f)=>a+f.zipEntries,0)||null,
    state: final, part: final==='read in part'? st.part : '', state_rule: rule,
    state_from: g.rows.map(r=>r.u.id+': '+r.u.state_from).join(' || '),
    fetched_for: g.rows.map(r=>r.u.fetched_for).filter(x=>x&&!/^not given$/i.test(x)).join(' || ') || 'not given',
    account_entry: g.rows.map(r=>r.u.account_entry).filter(x=>x&&!/^none/i.test(x)).join(' || ') || 'none',
    map_rows: tr.mapRows, decisions: tr.decisions.length? tr.decisions : 'none traced',
    note: g.rows.map(r=>r.u.note).filter(Boolean).join(' || ')
  });
}
// disk folders named by no row (other than manifests and logs)
const named=new Set(texts.flatMap(t=>t.path.split(' + ').map(p=>p.replace('kit-redo-2026-12-07/',''))));
const orphan=Object.values(F).filter(f=>!named.has(f.key)&&!f.manifestOnly);
fs.writeFileSync(KF+'STEP1-TEXTS.jsonl', texts.map(t=>JSON.stringify(t)).join('\n')+'\n');
fs.writeFileSync(OUT+'/join/texts-meta.json', JSON.stringify({merged, diffs:DIFF, orphan:orphan.map(f=>({key:f.key,chars:f.chars,basis:f.basis}))},null,1));
console.log('texts',texts.length,'merged groups',merged,'diffs',DIFF.length,'orphans',orphan.map(f=>f.key));
