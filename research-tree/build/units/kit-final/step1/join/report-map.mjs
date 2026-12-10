// Writes STEP1-MAP.md and STEP1-V3-PLACES.jsonl
import fs from 'fs'; import {load} from './load.mjs'; import {mapRows} from './norm.mjs';
const KF='C:/Users/User/Documents/projects/harness-engineering/research-tree/build/units/kit-final/';
const MAP=fs.readFileSync(KF+'STEP1-MAP.jsonl','utf8').trim().split('\n').map(JSON.parse);
const {conv}=mapRows();
const T=load('T-'), TC=load('TC-'), TM=load('TM-'), V=load('V-'), VM=load('VM-'), VN=load('VN-'), TN=load('TN-');
const FIELDS=['genetics','chemistry','published systems','laboratory scheduling','agent systems','structure of code','learning bank','tree: database','tree: Barnes-Hut','tree: chromatin','tree: immune','tree: dentate gyrus and CA3','tree: grid cells','tree: hippocampus and cortex','tree: mushroom body'];
const DEC=['D110','D111','D112','D113','D114','D115','D116','D117','D118','D119','D120','D121','D122','D123','D124'];
const cut=(s,n)=>{s=String(s??'').replace(/\|/g,'/').replace(/\s+/g,' ').trim(); return s.length>n? s.slice(0,n-1)+'…':s;};
const L=[]; const w=s=>L.push(s);
// field of a T or V row by keywords
function fieldsOf(s){ s=String(s).toLowerCase(); const f=new Set();
 const R=[['genetics',/genetic|dna|replication|proofreading|cell cycle|origins|\bb\d{1,2}\b|\be\d{1,2}\b|audit h/],['chemistry',/chemi|\bk\d{1,2}\b|pinch|numbering|process (control|safety|integration)|plant|reactor|\bf\d{1,2}\b/],
  ['published systems',/published|genom|ai research|ai agent systems|workflow (engines|systems)|volunteer|molecular|virtual screen|synthesis planning|\bc\d{1,2}\b|\ba[1-4]\b|map-reduce|halvade|churchill|folding/],
  ['laboratory scheduling',/laborator|job (software|running)|queueing theory|\ba(1[0-9]|2[0-6]|[5-9])\b/],['agent systems',/agent systems|multi-agent|parallact|storm|caid|practitioner|\bb[1-5] to|claim plane/],
  ['structure of code',/structure of code|code structure|software (architecture|engineering)|build engine|slicing|reachability|large-scale-change/],
  ['learning bank',/learning bank|\bd\d{1,2}\b|optimisation|design research|judgment|control theory|production-line|designers' bank/],
  ['tree: database',/database|\bdb-/],['tree: Barnes-Hut',/barnes|tree code|\bbt-|n-body/],['tree: chromatin',/chromatin|\bcr-/],['tree: immune',/immune|repertoire|\bir-/],
  ['tree: dentate gyrus and CA3',/dentate|\bdc-/],['tree: grid cells',/grid cells|\bgc-/],['tree: hippocampus and cortex',/hippocampus|replay|\bhp-/],['tree: mushroom body',/mushroom|\bmb-/]];
 for(const [n,re] of R) if(re.test(s)) f.add(n); return [...f]; }
const ocls=o=>{o=String(o).toLowerCase(); if(/^not said/.test(o)) return 'not said'; if(/^yes/.test(o)) return /\bno\b|\[account\]/.test(o)?'mixed':'opened'; if(/^no/.test(o)) return /yes/.test(o)?'mixed':'account'; if(/^read and not/.test(o)) return 'opened'; return 'not said';};

w('# Step 1 of the kit\'s final-design round: the map (joined by J1, 10 December 2026)');
w('');
w('A map, not a judgment. Built by scripts in `step1/join/` from the nineteen readers\' row files. Machine-readable rows: `STEP1-MAP.jsonl` (1,009 rows, one per mechanism row of the accounts), `STEP1-V3-PLACES.jsonl`, `STEP1-TEXTS.jsonl`. The texts and the price: `STEP1-READING-LIST.md`, `STEP1-PRICE.md`.');
w('');
w('## Normal form: the rules used');
w('');
w('- `field`: from the account file the row came from (15 fields; the structure of code has one row, a NOT READ row).');
w('- `has_law`, `has_condition`, `has_size`: false where the reader wrote `none stated`, `none`, `n/a` or `not given`; true otherwise.');
w('- `how_known`: the first words of the reader\'s cell, brought to four classes. A9\'s 26 rows beginning "round 2 figures …" are counted `from another account or a summary`; its 2 rows beginning "read here for …" are counted `text read in part`; 5 rows of A2/A3 beginning "from another account: \'partly …\'" are counted `from another account or a summary`.');
w('- `transfer`: `absent` where the reader wrote absent; `pointer only` where the reader\'s transfer cell or note says the record names the entry by label, label range, member list, "kept as a motif name" or "kept as an arrow", with no statement of the mechanism; `content` otherwise. Each keeps the reader\'s line numbers.');
w(`- \`v3\`: the reader's decision ids and lines where v3 traces the mechanism to this field or source. Three rows that name a decision but whose reader says there is no trace are set to \`resembles\` (${Object.keys(conv.forced).length?conv.forced.join(', '):''}: A2-033 law cell "dropped: no trace"; A2-076 note "resembles D110, no trace"; A9-114, A9's hand-back: "marked as no trace"). An absent row whose note says "resembles <decision>" or "same ruling as <decision>" is \`resembles <decision>\`; else \`absent\`.`);
w(`- \`v3_law\`, \`v3_condition\`, \`v3_size\`: the first word of the reader's cell (carried, changed, dropped, n/a; a cell reading \`absent\` is n/a). Where \`v3\` is absent or resembles, all three are \`n/a\`: "dropped" is a statement about what a carrying decision lost, and there is no carrying decision. ${conv.dropped_on_absent} cells on such rows read "dropped" (A2 and A3 wrote "dropped" where the account states a law, condition or size and v3 has no trace; A7 wrote "n/a: v3 absent"); all are n/a here.`);
w('');
// (a)
w('## (a) Per field');
w('');
w('Mechanisms = rows that are not `NOT READ`. Transfer: in the transfer record with content / as a pointer only / absent. v3 traced = a decision of v3 traces it to this field or text; law, condition and size are counted over the traced rows: carried / changed / dropped (n/a not shown). Likeness = v3 states a like rule with no trace.');
w('');
w('| field | mechanisms | transfer: content | pointer only | absent | v3 traced | law c/ch/d | condition c/ch/d | size c/ch/d | likeness, no trace | absent from v3 (no trace) | NOT READ rows |');
w('|---|---|---|---|---|---|---|---|---|---|---|---|');
const tot={m:0,tc:0,tp:0,ta:0,v:0,res:0,abs:0,nr:0,l:[0,0,0],c:[0,0,0],s:[0,0,0]};
const perField={};
for(const f of FIELDS){
 const rows=MAP.filter(r=>r.field===f); const m=rows.filter(r=>!r.not_read); const nr=rows.length-m.length;
 const tc=m.filter(r=>r.transfer.startsWith('content')).length, tp=m.filter(r=>r.transfer.startsWith('pointer')).length, ta=m.filter(r=>r.transfer==='absent').length;
 const tr=m.filter(r=>r.v3_decisions.length||(!r.v3.startsWith('resembles')&&r.v3!=='absent'));
 const res=m.filter(r=>r.v3.startsWith('resembles')).length; const abs=m.length-tr.length;
 const cnt=k=>['carried','changed','dropped'].map(x=>tr.filter(r=>r[k]===x).length);
 const l=cnt('v3_law'), c=cnt('v3_condition'), s=cnt('v3_size');
 perField[f]={m:m.length,tr:tr.length,abs,res};
 w(`| ${f} | ${m.length} | ${tc} | ${tp} | ${ta} | ${tr.length} | ${l.join('/')} | ${c.join('/')} | ${s.join('/')} | ${res} | ${abs} | ${nr} |`);
 tot.m+=m.length; tot.tc+=tc; tot.tp+=tp; tot.ta+=ta; tot.v+=tr.length; tot.res+=res; tot.abs+=abs; tot.nr+=nr; [0,1,2].forEach(i=>{tot.l[i]+=l[i];tot.c[i]+=c[i];tot.s[i]+=s[i];});
}
w(`| **all** | ${tot.m} | ${tot.tc} | ${tot.tp} | ${tot.ta} | ${tot.v} | ${tot.l.join('/')} | ${tot.c.join('/')} | ${tot.s.join('/')} | ${tot.res} | ${tot.abs} | ${tot.nr} |`);
w('');
w('"Absent from v3" counts likeness rows too (they carry no trace). The split of an account section into rows is each reader\'s (A9 and A10 say another reader may split differently; A10\'s round-2 table rows repeat sizes of its entries), so counts compare fields only roughly.');
w('');
fs.writeFileSync(KF+'step1/join/perfield.json',JSON.stringify(perField));
// (b)
w('## (b) Per decision');
w('');
w('Mechanism rows traced into each decision, by field, with the state of law / condition / size (carried, changed, dropped, n/a). Then how v3 knows what the decision rests on, from the V rows (`V-V1`): opened the text itself, rests on an account or the record, or not said (assumptions, the library, the bank).');
w('');
for(const d of DEC){
 const rows=MAP.filter(r=>r.v3_decisions.includes(d)&&!r.not_read);
 const nr=MAP.filter(r=>r.v3_decisions.includes(d)&&r.not_read);
 const vr=V.filter(v=>v.decision===d);
 const oc={opened:0,account:0,mixed:0,'not said':0}; vr.forEach(v=>oc[ocls(v.opened)]++);
 w(`### ${d}`);
 w('');
 w(`Traced mechanism rows: ${rows.length}${nr.length?`; NOT READ rows pointing here: ${nr.map(r=>r.id).join(', ')}`:''}. V rows: ${vr.length} (opened ${oc.opened}, mixed ${oc.mixed}, account ${oc.account}, not said ${oc['not said']}).`);
 w('');
 if(rows.length){
  w('| field | rows | law c/ch/d/na | condition c/ch/d/na | size c/ch/d/na | ids |'); w('|---|---|---|---|---|---|');
  const byF={}; rows.forEach(r=>(byF[r.field]=byF[r.field]||[]).push(r));
  for(const [f,rs] of Object.entries(byF)){ const c=k=>['carried','changed','dropped','n/a'].map(x=>rs.filter(r=>r[k]===x).length).join('/');
   w(`| ${f} | ${rs.length} | ${c('v3_law')} | ${c('v3_condition')} | ${c('v3_size')} | ${rs.map(r=>r.id).join(', ')} |`); }
  w('');
 }
 if(vr.length){ w('| V row | lines | what v3 rests on (field named) | opened |'); w('|---|---|---|---|');
  vr.forEach(v=>w(`| ${v.id} | ${v.lines} | ${cut(v.field,70)} | ${cut(v.opened,90)} |`)); w(''); }
}
// (c)
w('## (c) Item D of the state file, piece by piece');
w('');
w('Each piece named in item D (state file lines 56 to 69), with the mechanism rows that state it (picked by the joiner from the map; ids open the rows), where the transfer record carries it, and v3.');
w('');
const raw=Object.fromEntries(MAP.map(r=>[r.id,r]));
const PIECES=[
 ['group 9','a fixed store that is allocated: the database\'s working set and its recency rule',['A9-031','A9-023','A9-025','A9-027','A9-030'],['T3-054']],
 ['group 9','a fixed store that is allocated: the immune repertoire',['A9-120','A9-122','A9-124','A9-125','A9-128'],['T2-030','T1-031']],
 ['group 9','replay (as a fixed amount)',['A10-047','A10-048','A10-049','A10-050','A10-051'],['T2-029']],
 ['group 9','tags that keep likeness: the fly\'s circuit',['A10-084','A10-085','A10-086','A10-087','A10-094'],['T2-026']],
 ['group 9','tags that keep likeness: dentate gyrus and CA3',['A10-001','A10-002','A10-003','A10-004','A10-005','A10-006'],['T2-026','T3-056']],
 ['group 9','a read-out of novelty',['A10-088','A10-096'],['T2-026']],
 ['group 9','the fold (chromatin)',['A9-076','A9-077','A9-078','A9-079','A9-080','A9-082','A9-083','A9-084'],['T2-027']],
 ['group 9','a few modules that address a large range (grid cells)',['A10-019','A10-020','A10-023','A10-029','A10-032'],['T2-028','T2-025']],
 ['group 9','replay and the two learners (hippocampus and cortex)',['A10-053','A10-054','A10-060','A10-061'],['T3-055']],
 ['laboratory scheduling','waiting by events and never by polling',['A7-011','A7-013','A7-028'],['T3-064']],
 ['laboratory scheduling','a place not started in a slice of the window too short for it',['A7-047'],['T3-069']],
 ['laboratory scheduling','lost work queued again after missed heartbeats',['A7-014'],['T3-064']],
 ['laboratory scheduling','a crash limit',['A7-005','A7-010','A7-048'],[]],
 ['laboratory scheduling','a manager kept hungry',['A7-005'],['T3-062','T1-040']],
 ['laboratory scheduling','schedulers nested in schedulers',['A7-043','A7-018','A7-019'],['T3-068','T1-036']],
 ['learning bank','the hedging point (a stock of ready work held ahead of free slots)',['A8-011','A8-007','A8-008'],['T3-072']],
 ['learning bank','variety against scale',['A8-023'],['T3-075']],
 ['learning bank','the bulkhead',['A8-042'],['T3-077']],
 ['learning bank','use, queue and errors read for every resource (the USE method)',['A8-044'],['T3-077']],
];
const Tby=Object.fromEntries(T.map(t=>[t.id,t]));
w('| part | piece | mechanism rows: transfer / v3 | transfer statements (T rows): lines, v3 |'); w('|---|---|---|---|');
for(const [g,p,ids,tids] of PIECES){
 const mr=ids.filter(i=>raw[i]).map(i=>`${i}: ${raw[i].transfer.startsWith('content')?'content '+cut(raw[i].transfer.replace(/^content: /,''),28):raw[i].transfer.startsWith('pointer')?'pointer '+cut(raw[i].transfer.replace(/^pointer only: /,''),22):'absent'} / ${cut(raw[i].v3,30)}`).join('; ');
 const tr=tids.filter(i=>Tby[i]).map(i=>`${i} (${Tby[i].lines}): ${cut(Tby[i].v3,50)}`).join('; ')||'none found';
 w(`| ${g} | ${p} | ${mr} | ${tr} |`);
}
w('');
w('Group 9 as a whole in the T rows (the record\'s section 3, lines 895 to 962 as T2 rows it):');
w('');
w('| T row | lines | label | statement | v3 |'); w('|---|---|---|---|---|');
T.filter(t=>/^9|group 9/i.test(t.label)).forEach(t=>w(`| ${t.id} | ${t.lines} | ${cut(t.label,30)} | ${cut(t.statement,110)} | ${cut(t.v3,80)} |`));
w('');
w('### The eleven places where two mechanisms compete (TC, the record\'s section 5)');
w('');
w('| TC row | lines | place | mechanism a | mechanism b | the record\'s ruling | v3 |'); w('|---|---|---|---|---|---|---|');
TC.forEach(t=>w(`| ${t.id} | ${t.lines} | ${cut(t.place,60)} | ${cut(t.mechanism_a,70)} | ${cut(t.mechanism_b,70)} | ${cut(t.record_ruling,70)} | ${cut(t.v3,110)} |`));
const tcSettled=TC.filter(t=>!/^not settled/i.test(t.v3)).length; const tcPart=TC.filter(t=>!/^not settled/i.test(t.v3)&&/not settled|not named|left open|not stated|unsettled|no rule/i.test(t.v3)).map(t=>t.id);
w('');
w(`Every one of the ${TC.length} places has a v3 decision line that the reader T3 sets against it (${tcSettled} of ${TC.length}; \`not settled in v3\`: ${TC.length-tcSettled}). In ${tcPart.length} of them (${tcPart.join(', ')}) the reader's cell says a part of the competition is not named or not settled in v3; read the cell.`);
w('');
w('### The record\'s measurements and quantities (TM) against v3\'s section 11 (VM)');
w('');
w('| TM row | lines | what | order | in v3 section 11 | elsewhere in v3 |'); w('|---|---|---|---|---|---|');
TM.forEach(t=>w(`| ${t.id} | ${t.lines} | ${cut(t.what,90)} | ${cut(t.order,30)} | ${cut(t.v3_s11,50)} | ${cut(t.v3_elsewhere,50)} |`));
const tmIn=TM.filter(t=>!/^absent/i.test(t.v3_s11)).length, tmElse=TM.filter(t=>/^absent/i.test(t.v3_s11)&&!/^absent/i.test(t.v3_elsewhere)).length;
w('');
w(`Of ${TM.length} TM rows: kept in v3's section 11 ${tmIn}; not in section 11 but named elsewhere in v3 ${tmElse}; in neither ${TM.length-tmIn-tmElse}.`);
w('');
w('v3\'s section 11 itself (VM rows):');
w('');
w('| VM row | lines | what | order | decisions |'); w('|---|---|---|---|---|');
VM.forEach(t=>w(`| ${t.id} | ${t.lines} | ${cut(t.what,100)} | ${cut(t.order,20)} | ${cut(t.decisions,40)} |`));
w('');
// (d)
w('## (d) Item C: opened or resting on an account');
w('');
w('Transfer statements (T rows, 167) counted by `opened` per field named in the `fields` cell of the row (a row naming several fields counts in each; "mixed" = the row says part opened, part account). Then v3\'s rests-on (V rows, 56) the same way, by the field v3 names in the `field` cell.');
w('');
const tcount={}; const tFieldless={opened:0,account:0,mixed:0,'not said':0};
T.forEach(t=>{const fs_=fieldsOf(Array.isArray(t.fields)?t.fields.join('; '):t.fields); const c=ocls(t.opened); if(!fs_.length) tFieldless[c]++; fs_.forEach(f=>{tcount[f]=tcount[f]||{opened:0,account:0,mixed:0,'not said':0}; tcount[f][c]++;});});
const all={opened:0,account:0,mixed:0,'not said':0}; T.forEach(t=>all[ocls(t.opened)]++);
w('| field | opened | mixed | account | not said |'); w('|---|---|---|---|---|');
FIELDS.forEach(f=>{const c=tcount[f]||{opened:0,account:0,mixed:0,'not said':0}; w(`| ${f} | ${c.opened} | ${c.mixed} | ${c.account} | ${c['not said']} |`);});
w(`| no field (the kit's side, v2 parts, method) | ${tFieldless.opened} | ${tFieldless.mixed} | ${tFieldless.account} | ${tFieldless['not said']} |`);
w(`| **all T rows, each once** | ${all.opened} | ${all.mixed} | ${all.account} | ${all['not said']} |`);
w('');
const vcount={}; V.forEach(v=>{const fs_=fieldsOf(v.field); const k=fs_.length?fs_.join(' + '):(/none named/i.test(v.field)?'none named':'other'); vcount[k]=vcount[k]||{opened:0,account:0,mixed:0,'not said':0}; vcount[k][ocls(v.opened)]++;});
const vall={opened:0,account:0,mixed:0,'not said':0}; V.forEach(v=>vall[ocls(v.opened)]++);
w('| v3: field named | opened | mixed | account | not said |'); w('|---|---|---|---|---|');
Object.entries(vcount).sort().forEach(([k,c])=>w(`| ${k} | ${c.opened} | ${c.mixed} | ${c.account} | ${c['not said']} |`));
w(`| **all V rows** | ${vall.opened} | ${vall.mixed} | ${vall.account} | ${vall['not said']} |`);
w('');
w('"Not said" in V is mostly a decision\'s own assumption line, the library or the designers\' bank (V1 marks them). The field of a T or V row is assigned by keywords in its `fields`/`field` and `rests_on` cells; a few rows name a field only by an entry code and may be missed.');
w('');
// (e) places
const places=[];
for(const v of V){
 if(!/^yes|^read and/i.test(v.opened)) continue;
 const parts=String(v.rests_on).split(/;\s*/).filter(p=>/line|squeezed|\.txt|lines/i.test(p)&&!/\[account\]|^assumption|^record:|^bank|^library/i.test(p.trim()));
 for(const p of parts){ const m=p.match(/^(.*?)(?:,\s*|\s+)((?:review |squeezed |course text |text )?lines? [\d][^()]*)/i);
  places.push({id:'VP-'+String(places.length+1).padStart(3,'0'), decision:v.decision, v_row:v.id, v3_lines:v.lines, text:(m?m[1]:p).trim(), place:(m?m[2]:'as cited').trim(), cited_as:p.trim(), opened:v.opened, v3_law:v.law, v3_condition:v.condition, v3_size:v.size}); }
}
fs.writeFileSync(KF+'STEP1-V3-PLACES.jsonl', places.map(p=>JSON.stringify(p)).join('\n')+'\n');
w('## (e) The places v3 quotes or cites');
w('');
w(`\`STEP1-V3-PLACES.jsonl\`: ${places.length} rows, one per text place named in a V row that v3 marks opened (a V row naming three texts gives three rows). Each carries the decision, the text, the place, v3's own lines, and v3's law, condition and size at that decision as V1 copied them. ${V.filter(v=>!/^yes|^read and/i.test(v.opened)).length} V rows are not places (assumptions, the library, the bank, accounts); the accounts v3 rests on at those rows are in (b). Where v3 does not name the text a line belongs to (V1-008, V1-015, V1-029, V1-035, V1-050, V1-053, V1-056), the row says so in \`text\`.`);
w('');
// (f)
w('## (f) What the readers could not do, and the disagreements they flagged');
w('');
const F=[
 'No M or T reader opened a fetched text (the brief limits them to the account, the transfer record and v3). Every `source`, page and line in M rows is the account\'s own; A6 notes the account\'s line numbers for `text.txt` files were not checked.',
 'A1: account B6 lines 364-366 hold passages "read, not recorded": no row. The "On disk and not read" table (lines 261-271) is one row (A1-118), because lines 754-760 say five of its entries were read later.',
 'A2: the "added" entries of K1, K2, K5, K7 lie outside lines 1-534; statements resting on them appear in `transfer_note` only (A3 rows them). Two K11 source ranges are given without a file.',
 'A3: the sizes-owed table (lines 1077-1100) is nine NOT READ rows; its closing paragraph is not rowed; "what it cannot do" items are folded into other rows.',
 'A4: could not tell from its part which entries C4 to C12 rest on the seven texts sought and not had.',
 'A6, A7, A4: rows were generated by scripts holding hand-typed content (a difference in method from the brief\'s Write tool). U1, U2, U4 did the same.',
 'A7: `LOST-INVENTORY-KIT.md` section A and `FETCH-KIT-STATE.md`, named by the account as holding owed items, were not in its part.',
 'A8: `FIELD-KIT-codestruct.md` holds no mechanism: one NOT READ row. The account and the transfer record differ on which sections of Crilly and Cardoso were read (account lines 162-163: whole to the references; transfer lines 81-84: sections 1, 2.7, 2.8 not read): A8-076.',
 'A9: entries holding several mechanisms were split by its reading. The Barnes-Hut account cites G2 entries 5, 7, 8 while its header (lines 7-8) says G2 was read only in sections 3, 3.1-3.1.3, 4.2 and lines 82-83 list sections 5 and 7 unread: not resolved (A9-054, A9-062, A9-074). Its v3 search was one grep plus the full read.',
 'A10: `SOURCES-INDEX-TREE.md` was not in its part, so how_known for the dentate and mushroom-body rows is `not said` for the extent of reading of OM, KH, SH, DS, CT.',
 'T1, T2: the field-law bullets of each group are folded into the law, condition and size of the kit-side rows, not rows of their own. T2-025: v3 cells hold "absent" where n/a was meant.',
 'T3: sections 1.2 to 1.4 (method) are not rows; v3 line citations "may be off by a line"; the record predates v3, so TN `bears_on` is `not said`.',
 'V1: one sentence of v3 (a direction to a fresh reader, lines 949-950) is named by its lines, not copied. Where v3 does not name the text a line belongs to, the V row says so.',
 'U1: `SOURCES-INDEX.md` and `SOURCES-INDEX-GENETICS-B.md` differ on six genetics texts (14.5, 8.1, qbio-0611046, the two MDPI reviews, 2111.01189); `SOURCES-INDEX.md` has "not read" rows replaced by 8 December rows for fireworks-2015, gatk-2010, gatk-spark-2018, parabricks-bmc-2023, adshcspark-2019. Chemistry rows carry no per-text link (links are in `_found-A..D.md`, not in its part). Two sizes for published-systems texts (index bytes against manifest bytes). The four "sought and not got" tables are four group rows, not one row per item.',
 'U2: index line 22 says "89 folders"; Part 1 lists 81: not reconciled in the index. Line 1 of `SOURCES-INDEX-TREE.md` carries a stray repeated fragment. Five titles come from the inventory because Part 3 omits them. The round-2 database set: index line 156 says passages or none, the inventory says whole by the first refuter (X-192).',
 'U3: its files say nothing about reading state for 75 texts (all covered by U2 rows; merged here). Index B and the manifest differ on the year of mirny-dekker-2021 (2021 against 2022).',
 'U4: `KIT-V3-BUILD-STATE.md` has no list under "structure of code"; the 24 texts were taken from the hand-over files it points to. `SOURCES-INDEX-KIT.md` line 22 says the Work Queue factory page was not read, line 32 says read whole; B2 and B5 are listed both as read and as still to be read; the inventory\'s "state now" says "read" for A10 to A12, A16 to A22, B6 to B9, B14, B15 that the index lists as still to be read; `TRANSFER.md` line 1401 (8 December) says nothing of C8 to C10 was read, the hand-over (10 December) says C8 and C9b were read at stated lines; the figure texts of C11 are assigned to different courses (index line 63, inventory line 87); the GPTSwarm PDF is 634,960 bytes by the index and 626,688 by stat. Line ranges for t3-skyframe, t4-impact, t4-swegoogle are given as "around".',
 'D1: `pdfinfo` is not installed, so no page counts; sizes are characters. `tree/vessels/murray1926-I/orig.pdf` (1,817 bytes) gave no text: a challenge page, not a text (INDEX-CHECK line 77).',
];
F.forEach(x=>w('- '+x));
w('');
w('Cases where two files give different reading states for one text, as settled in `STEP1-TEXTS.jsonl` (the rule: the reader\'s own settlement where one reader saw both files, which in every case here is the later file; between U2 and U3 the file that states a value, since U3\'s files are silent on 75 of the 81 shared texts and no shared text has two different stated values):');
w('');
const meta=JSON.parse(fs.readFileSync(KF+'step1/join/texts-meta.json','utf8'));
meta.diffs.forEach(d=>w(`- ${cut(d.text,45)}: ${cut(d.values.join(' / '),260)}; taken: ${cut(d.taken,90)}`));
w('');
w('The readers\' flagged words: A1, A2, A5, A7, A8, T1 and others replaced the four words the brief bars from rows by paraphrase in quotations; those cells are not verbatim (each hand-back names them).');
fs.writeFileSync(KF+'STEP1-MAP.md', L.join('\n')+'\n');
console.log('map.md lines',L.length,'places',places.length, JSON.stringify(tot));
