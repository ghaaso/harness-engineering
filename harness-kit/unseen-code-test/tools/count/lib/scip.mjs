// Minimal reader of a SCIP index (protobuf wire format). Reads only what the count needs:
// per document: path, occurrences (range, symbol, roles, enclosing range) and symbol information (symbol, kind).
// Field numbers are from scip.proto (Index.documents=2; Document.relative_path=1, occurrences=2, symbols=3;
// Occurrence.range=1, symbol=2, symbol_roles=3, enclosing_range=7; SymbolInformation.symbol=1, kind=5, display_name=6).
import fs from 'node:fs';

function readVarint(buf, pos) {
  let result = 0, shift = 0, b;
  do {
    b = buf[pos++];
    result += (b & 0x7f) * 2 ** shift;
    shift += 7;
  } while (b & 0x80);
  return [result, pos];
}

function* fields(buf, start, end) {
  let pos = start;
  while (pos < end) {
    let tag;
    [tag, pos] = readVarint(buf, pos);
    const fn = tag >>> 3, wt = tag & 7;
    if (wt === 0) { let v; [v, pos] = readVarint(buf, pos); yield [fn, wt, v, 0, 0]; }
    else if (wt === 2) { let len; [len, pos] = readVarint(buf, pos); yield [fn, wt, null, pos, pos + len]; pos += len; }
    else if (wt === 1) { yield [fn, wt, null, pos, pos + 8]; pos += 8; }
    else if (wt === 5) { yield [fn, wt, null, pos, pos + 4]; pos += 4; }
    else throw new Error('bad wire type ' + wt);
  }
}

function packedInts(buf, s, e) {
  const out = []; let pos = s, v;
  while (pos < e) { [v, pos] = readVarint(buf, pos); out.push(v | 0); }
  return out;
}

export function readScip(file) {
  const buf = fs.readFileSync(file);
  const docs = [];
  for (const [fn, wt, , s, e] of fields(buf, 0, buf.length)) {
    if (fn !== 2 || wt !== 2) continue;
    const doc = { path: '', occ: [], syms: new Map() };
    for (const [f2, w2, v2, s2, e2] of fields(buf, s, e)) {
      if (f2 === 1 && w2 === 2) doc.path = buf.toString('utf8', s2, e2);
      else if (f2 === 2 && w2 === 2) {
        const o = { r: null, sym: '', roles: 0, enc: null };
        for (const [f3, w3, v3, s3, e3] of fields(buf, s2, e2)) {
          if (f3 === 1 && w3 === 2) o.r = packedInts(buf, s3, e3);
          else if (f3 === 1 && w3 === 0) (o.r ||= []).push(v3 | 0);
          else if (f3 === 2 && w3 === 2) o.sym = buf.toString('utf8', s3, e3);
          else if (f3 === 3 && w3 === 0) o.roles = v3;
          else if (f3 === 7 && w3 === 2) o.enc = packedInts(buf, s3, e3);
          else if (f3 === 7 && w3 === 0) (o.enc ||= []).push(v3 | 0);
        }
        doc.occ.push(o);
      } else if (f2 === 3 && w2 === 2) {
        let sym = '', kind = 0, name = '';
        for (const [f3, w3, v3, s3, e3] of fields(buf, s2, e2)) {
          if (f3 === 1 && w3 === 2) sym = buf.toString('utf8', s3, e3);
          else if (f3 === 5 && w3 === 0) kind = v3;
          else if (f3 === 6 && w3 === 2) name = buf.toString('utf8', s3, e3);
        }
        doc.syms.set(sym, { kind, name });
      }
    }
    docs.push(doc);
  }
  return docs;
}

// Range -> {sl, sc, el, ec} (0-based lines).
export function rng(r) {
  if (!r) return null;
  return r.length === 3 ? { sl: r[0], sc: r[1], el: r[0], ec: r[2] } : { sl: r[0], sc: r[1], el: r[2], ec: r[3] };
}

export const ROLE = { Definition: 1, Import: 2, Write: 4, Read: 8, Generated: 16, Test: 32, Forward: 64 };

// The last descriptor of a symbol string tells what it is: '#' a type, '().' a function or method, '.' a term
// (variable, field, constant), ')' a parameter. 'local N' symbols belong to one document.
export function symKind(sym) {
  if (sym.startsWith('local ')) return 'local';
  if (sym.endsWith('#')) return 'type';
  if (sym.endsWith(').')) return 'func';
  if (sym.endsWith('.')) return 'term';
  if (sym.endsWith(')')) return 'param';
  if (sym.endsWith(']')) return 'typeparam';
  if (sym.endsWith('/')) return 'module';
  return 'other';
}
var DONE
DONE
