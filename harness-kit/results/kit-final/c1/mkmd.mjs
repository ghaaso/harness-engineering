import fs from 'fs';
const O="C:/Users/User/Documents/projects/harness-engineering/research-tree/build/units/kit-final/";
const r=fs.readFileSync(O+"STEP2-PARTLY-READ.jsonl","utf8").trim().split("\n").map(JSON.parse);
const cls=["R","O","I","?"];
const fmt=n=>n==null?"-":n.toLocaleString("en-US");
const tot={},rowc={},fld={};
for(const x of r){rowc[x.class]=(rowc[x.class]||0)+1;
 const f=(fld[x.field]=fld[x.field]||{rows:0,R:0,O:0,I:0,"?":0,unk:0,max:0});f.rows++;
 for(const s of x.segments){if(s.tokens==null){f.unk++;continue}tot[s.class]=(tot[s.class]||0)+s.tokens;f[s.class]+=s.tokens}
 if(x.unread_tokens==null&&x.unread_tokens_max)f.max+=x.unread_tokens_max}
// upper-bound rows counted in segments already (segments carry max); separate exact vs bound
const ex={},ub={};
for(const x of r){for(const s of x.segments){if(s.tokens==null)continue;const t=x.bound.startsWith("counted")||x.bound.startsWith("glossary")?ex:ub;t[s.class]=(t[s.class]||0)+s.tokens}}
let md=`# Step 2, reader C1: the partly read texts, a map (10 December 2026)

A map, not a reading and not a judgment. Rows: the ${r.length} rows of \`STEP1-TEXTS.jsonl\` whose state is "read in part". Machine-readable: \`STEP2-PARTLY-READ.jsonl\` (one row per text; its \`segments\` list gives each unread stretch with its class and its heading basis). Scripts: \`c1/\` beside this file (\`build.mjs\` builds the rows from the line ranges in \`c1/spec*.mjs\`; \`c1/resolve.mjs\`, \`c1/arch.mjs\`, \`c1/mkmd.mjs\`).

## How the numbers were made

- Tokens = characters of the unread lines of the plain copy divided by 4 (a line counts its characters plus one). Counting only; no unread text was read, only its headings were searched.
- Line numbers: the earlier readers worked on the \`text.squeezed.txt\` (or \`squeezed.txt\`) copy where there is one (checked: the headings the index names fall at its line numbers, e.g. X-001 References at 602, X-008 Michaelis-Menten at 282, X-029 4 Regeneration at 2377, X-073 appendix at 793), and on \`text.txt\` elsewhere. For X-124 and X-127 the "squeezed copy" does not exist on disk; it equals the plain copy with blank lines taken out (checked at lines 22, 111, 319 of X-124), so that copy was made in \`c1/nb/\`.
- Class from headings alone: \`R\` reference list, acknowledgements, front or back matter; \`O\` outside the purpose the text was fetched for; \`I\` inside it; \`?\` the headings do not tell (also: no headings at all in the stretch). The purpose is the \`fetched_for\` of the row. Where the text has few or no headings the stretch is \`?\`.
- Row class = the class holding most unread tokens in that row; where a row has only an upper bound or only pictures, the class of its one stretch.
- Where the places read are not given by the index (the "passages only" rows and the twelve Claude Code pages), the unread part is an upper bound: the whole text. These are marked \`upper bound\` in \`bound\` and are kept out of the exact totals below.
- Archives (X-089 to X-092): tokens from the member sizes of \`listing.txt\` in bytes divided by 4, over text-type members only; images, binaries and vendored static files are not counted. "Read" bytes are the figures the row gives (about 175,000; 120,000; 75,000; 12,000).

## Totals per class

| class | rows (row class) | unread tokens, counted exactly or by size rule | unread tokens, upper bounds only |
|---|---|---|---|
`;
for(const c of cls)md+=`| ${c} | ${rowc[c]||0} | ${fmt(ex[c]||0)} | ${fmt(ub[c]||0)} |\n`;
md+=`| all | ${r.length} | ${fmt(cls.reduce((s,c)=>s+(ex[c]||0),0))} | ${fmt(cls.reduce((s,c)=>s+(ub[c]||0),0))} |\n`;
md+=`
Token figures are by stretch (a row with a large reference list and a body counts each stretch in its own class), the row count by the row's main class.

## Totals per field

| field | rows | R | O | I | ? | stretches not countable |
|---|---|---|---|---|---|---|
`;
for(const [k,f] of Object.entries(fld))md+=`| ${k} | ${f.rows} | ${fmt(f.R)} | ${fmt(f.O)} | ${fmt(f.I)} | ${fmt(f["?"])} | ${f.unk} |\n`;
md+=`
(Token columns include the upper-bound rows of that field; the previous table separates them.)

## What could not be told

`;
for(const x of r.filter(x=>x.unread_tokens==null||/upper|cannot|inferred|approx|not counted/.test(x.bound)))md+=`- ${x.id} ${x.key}: ${x.bound}${x.unread_tokens_max?" (upper bound "+fmt(x.unread_tokens_max)+" tokens)":""}.\n`;
md+=`
Other limits:
- X-038: the index says the passages "on the reaction and its running" were passed over but gives no lines; they were taken as 2.1 and 3.1 by heading.
- X-165: chapter edges of the Frank book (chapters 4 and 6) were placed by the first numbered section, plus or minus about 70 lines.
- X-055: the index gives lines 80 to 116 (laboratory assays) for \`text-from-xml.txt\`; its other note (Methods lines 60 to 164 unread) differs and is not used.
- X-151: the index says section 8 at text lines 239 to 417, but the reference list begins at line 400 of the plain copy; only the reference list is taken as unread.
- X-237: the two index files disagree (not read / read); the whole text is taken as unread.
- X-339: the whole course textbook (1,392,675 characters) is also unread and is not counted in the row.
- X-346: the plain copy is 299,154 characters while the row says about 70 KB was extracted; the unread part is given as the difference, approximately.
- Classes \`I\` and \`O\` follow the purpose line of the row only; for the tree rows that is a lost-item code (for example BH-4, DB-3), read from \`LOST-INVENTORY-TREE.md\`. No judgment of any design is made.

## The rows

| id | field | unread tokens | class | bound |
|---|---|---|---|---|
`;
for(const x of r)md+=`| ${x.id} ${x.key.slice(0,38)} | ${x.field.slice(0,22)} | ${x.unread_tokens==null?(x.unread_tokens_max?"<= "+fmt(x.unread_tokens_max):"-"):fmt(x.unread_tokens)} | ${x.class} | ${x.bound.slice(0,40)} |\n`;
md+=`\nDONE C1 rows=${r.length}\n`;
fs.writeFileSync(O+"STEP2-PARTLY-READ.md",md);
console.log(md.split("## Totals per class")[1].split("## What")[0]);
