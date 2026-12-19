import fs from 'fs';
import { rows } from './resolve.mjs';
import { spec as s1 } from './spec1.mjs';
import { spec as s2 } from './spec2.mjs';
import { spec as s3, unknown } from './spec3.mjs';
import { spec as s4 } from './spec4.mjs';

const RUNS = "C:/Users/User/Documents/projects/research-runs/";
const PROJ = "C:/Users/User/Documents/projects/";
const OUT = "C:/Users/User/Documents/projects/harness-engineering/research-tree/build/units/kit-final/";
const spec = { ...s1, ...s2, ...s3, ...s4 };

function abs(f) {
  if (f.startsWith("c1/")) return OUT + f;
  if (f.startsWith("harness-engineering/")) return PROJ + f;
  return RUNS + f;
}
const cache = {};
function lines(f) {
  const p = abs(f);
  if (!cache[p]) cache[p] = fs.readFileSync(p, "utf8").split("\n");
  return cache[p];
}
function inRanges(i, rs) { for (const [a, b] of rs) if (i >= a && i <= b) return true; return false; }
function segTokens(f, a, b, read) {
  const L = lines(f); let ch = 0;
  for (let i = a; i <= Math.min(b, L.length); i++) { if (inRanges(i, read)) continue; ch += L[i - 1].length + 1; }
  return ch / 4;
}
function fileChars(f) { return lines(f).reduce((s, l) => s + l.length + 1, 0); }

const arch = JSON.parse(fs.readFileSync(OUT + "c1/arch.json", "utf8"));
const archRead = { "X-089": ["fireworks", 175000], "X-090": ["toil", 120000], "X-091": ["VFVS", 75000], "X-092": ["fah-client-bastet", 12000] };
const archInfo = {
  "X-089": "archive fireworks.zip (630 members, 13,447,915 bytes); about 175,000 bytes of named files read",
  "X-090": "archive toil.zip (714 members); about 120,000 bytes read",
  "X-091": "archive VFVS.zip (157 members); about 75,000 bytes read",
  "X-092": "archive fah-client-bastet.zip (219 members); about 12,000 bytes of Unit.cpp read (of 38,770)"
};

const out = [];
for (const x of rows) {
  const id = x.id;
  const base = { id, key: x.key, field: x.field, group: x.group };
  let r = { ...base };
  if (spec[id]) {
    const sp = spec[id];
    const read = sp.read || [];
    const segs = [];
    for (const [a, b, c, basis] of sp.segs) segs.push({ lines: a + "-" + b, tokens: Math.round(segTokens(sp.file, a, b, read)), class: c, basis });
    if (sp.extra) for (const e of sp.extra) segs.push({ lines: "whole file " + e.file.split("/").pop(), tokens: Math.round(fileChars(e.file) / 4), class: e.cls, basis: e.basis });
    r.read_part = sp.readText;
    r.unread_part = segs.map(s => (s.lines + " " + s.class)).join("; ") || "none of the text file";
    r.segments = segs; r.copy = sp.file;
    r.unread_tokens = segs.reduce((s, g) => s + g.tokens, 0);
    r.bound = "counted";
    if (sp.note) r.note = sp.note;
  } else if (archRead[id]) {
    const [rep, rd] = archRead[id]; const c = arch[rep].cat; let ic = c.Ic - rd; let ot = c.T + c.D;
    if (id === "X-090") { ic -= 436027; ot += 436027; }
    const segs = [
      { lines: "source and script members not read", tokens: Math.round(ic / 4), class: "I", basis: "architecture code members of the archive (listing.txt member sizes in bytes/4), minus bytes read" },
      { lines: "tests, small data and generated tables", tokens: Math.round(ot / 4), class: "O", basis: "members under test(s)/ dirs, other small files" + (id === "X-090" ? ", generatedEC2Lists.py (436,027 bytes, generated data)" : "") },
      { lines: "documentation members", tokens: Math.round(c.docs / 4), class: "?", basis: "docs / .md / .rst members (built HTML docs included); not part of the code the group purpose names" }];
    r.read_part = archInfo[id]; r.unread_part = "the other members of the archive (text members counted; images, binaries and vendored static files not counted: " + Math.round(c.B) + " bytes)";
    r.segments = segs; r.copy = "listing.txt of the archive"; r.unread_tokens = segs.reduce((s, g) => s + g.tokens, 0); r.bound = "counted (bytes/4 from member sizes; read bytes as the row states them)";
  } else if (unknown[id]) {
    const u = unknown[id]; const ch = fileChars(u.file);
    r.read_part = x.part; r.unread_part = "not told: " + x.state_from.slice(0, 120);
    const mx = Math.round((ch - (u.readChars || 0)) / 4);
    r.unread_tokens = u.readChars ? mx : null; r.unread_tokens_max = mx;
    r.bound = u.readChars ? "approximate (read size given only as a round figure)" : "upper bound only: whole text, read places not given";
    r.segments = [{ lines: "whole text less any read part", tokens: mx, class: u.cls, basis: u.basis }]; r.copy = u.file;
  } else {
    r.read_part = x.part;
    r.segments = []; r.unread_tokens = null; r.bound = "none";
    r.manual = true;
  }
  out.push(r);
}

// hand rows
function setManual(id, o) { const r = out.find(z => z.id === id); Object.assign(r, o); delete r.manual; }
const TC = "C:/Users/User/Documents/projects/harness-engineering/research-tree/build/teaching/context-tree/";
const sz = f => fs.statSync(TC + f).size;
setManual("X-192", { unread_part: "not told (index says 'passages or none'; inventory says read in full by the first refuter)", unread_tokens: null, unread_tokens_max: Math.round(341000 / 4), bound: "upper bound only: 341 KB of text named by LOST-INVENTORY-TREE line 26; no file path, no places",
  segments: [{ lines: "whole set", tokens: Math.round(341000 / 4), class: "I", basis: "purpose DB-1: the whole database teaching set (course notes on storage, buffer pool, indexes, logging, recovery, distributed; OS chapters; range-partitioned store project)" }] });
setManual("X-196", { unread_part: "chapter 9 of Rolls (about 140 pages, per inventory HC-8) except 9.2.8.4-5; B.4.6-B.4.9", unread_tokens: null, unread_tokens_max: null, bound: "cannot tell: only the pdf (src.pdf, 33,919,019 bytes, a whole book) is on disk; no plain copy of chapter 9 and no page range for it",
  segments: [{ lines: "chapter 9 about 140 pages", tokens: null, class: "I", basis: "purpose HC-8 and DG-1: Rolls chapter 9 (hippocampus) and B.4.6-B.4.9" }] });
const wf = sz("gridcells-wei2015/text.full.txt") - sz("gridcells-wei2015/text.txt");
setManual("X-197", { unread_part: "Wei 2015 methods and appendix (derivation sections), inferred as the tail of text.full.txt not in text.txt", unread_tokens: Math.round(wf / 4), bound: "inferred: gridcells-wei2015/text.txt (59,692 chars) is a prefix of text.full.txt (82,041); the index names no file or lines",
  segments: [{ lines: "text.full.txt beyond text.txt", tokens: Math.round(wf / 4), class: "I", basis: "purpose GC-5: derivation sections, Wei 2015 methods and appendix" }] });
const lf = sz("mushroombody-litwinkumar2017/text.full.txt") - sz("mushroombody-litwinkumar2017/text.txt");
setManual("X-198", { unread_part: "Litwin-Kumar 2017 methods (derivations), inferred as the difference of text.full.txt and text.txt", unread_tokens: Math.round(lf / 4), bound: "inferred by size difference only (81,107 vs 56,133 chars; the two files differ from the first character, so not a prefix); no file or lines named",
  segments: [{ lines: "size difference", tokens: Math.round(lf / 4), class: "I", basis: "purpose MB-6: derivations, Litwin-Kumar 2017 methods" }] });
setManual("X-199", { unread_part: "sections II.A-C, IV, V, VII.A, B, D, glossary, methods of Altan-Bonnet, Mora, Walczak", unread_tokens: null, unread_tokens_max: null, bound: "cannot tell: immune-altan-bonnet-2019/text.txt (101,100 chars) holds I, II.D, III, VI, VII.C, VIII under their headings; the named sections IV and V and II.A-C are not found in it by heading, so their size is not in the plain copy",
  segments: [{ lines: "named sections", tokens: null, class: "I", basis: "purpose IM-4: the sections named as unread are the purpose" }] });
setManual("X-200", { read_part: "Kumaran 2016 boxes and text; owed: Box 10 and the glossary", unread_part: "Box 10 (not in the plain copy of the boxes file, which ends with Box 9) and the glossary (lines 428-480 of hippocampus-kumaran2016-boxes/text.txt)", unread_tokens: Math.round(lines("harness-engineering/research-tree/build/teaching/context-tree/hippocampus-kumaran2016-boxes/text.txt").slice(427).join("\n").length / 4), bound: "glossary counted; Box 10 not counted (not in the plain copy)",
  segments: [{ lines: "428-480", tokens: Math.round(lines("harness-engineering/research-tree/build/teaching/context-tree/hippocampus-kumaran2016-boxes/text.txt").slice(427).join("\n").length / 4), class: "R", basis: "Glossary (back matter)" }, { lines: "Box 10", tokens: null, class: "I", basis: "purpose DG-5: Kumaran 2016 box 10; not in the plain copy" }] });
setManual("X-201", { unread_part: "the error-bound formula page(s) of Warren and Salmon 1993, which came out garbled; on disk as pictures", unread_tokens: null, unread_tokens_max: null, bound: "cannot tell: pdf pictures (barneshut-warren-salmon-hashed-oct-tree/src.pdf); plain copy text.txt is 42,500 chars and holds the formula garbled",
  segments: [{ lines: "formula pages", tokens: null, class: "I", basis: "purpose BH-6: the error-bound formula" }] });
for (const [id, pp] of [["X-324", "pp. 2 to 3 (scheduling.pdf)"], ["X-325", "slides 16 and 21 (L9.pdf)"], ["X-326", "slides 59 to 66 (lec11.pdf)"]]) {
  const r = out.find(z => z.id === id);
  setManual(id, { read_part: "text of the plain copy read; " + pp + " never seen as pictures", unread_part: "figures " + pp + " (pictures)", unread_tokens: null, unread_tokens_max: null, bound: "cannot tell: figures are pictures; the text layer has them garbled and the plain copy is counted whole elsewhere",
    segments: [{ lines: "figures", tokens: null, class: "?", basis: "figures garbled as text (LOST-INVENTORY-KIT line 87); no headings to class by" }] });
}
// class per row
for (const r of out) {
  const by = {}; for (const s of r.segments) by[s.class] = (by[s.class] || 0) + (s.tokens || 0);
  let best = "?", m = -1; for (const [c, t] of Object.entries(by)) if (t > m) { m = t; best = c; }
  if (r.segments.length && r.segments.every(s => s.tokens == null)) best = r.segments[0].class;
  r.class = best;
  r.basis = r.segments.map(s => s.class + " " + s.lines + ": " + s.basis).join(" | ");
}
const missing = out.filter(r => r.manual); if (missing.length) console.log("MISSING", missing.map(r => r.id));
fs.writeFileSync(OUT + "STEP2-PARTLY-READ.jsonl", out.map(r => JSON.stringify({ id: r.id, key: r.key, field: r.field, group: r.group, read_part: r.read_part, unread_part: r.unread_part, unread_tokens: r.unread_tokens, unread_tokens_max: r.unread_tokens_max ?? null, class: r.class, bound: r.bound, basis: r.basis, segments: r.segments, note: r.note })).join("\n") + "\n");
fs.writeFileSync(OUT + "c1/out.json", JSON.stringify(out));
console.log(out.length, "rows");
