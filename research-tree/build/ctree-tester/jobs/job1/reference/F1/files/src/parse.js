const TIME_RE = /^(\d{4})-(\d{2})-(\d{2})T(\d{2}):(\d{2}):(\d{2})(?:\.(\d{1,3}))?Z$/;

function parseTime(text) {
  const m = TIME_RE.exec(text);
  if (!m) return null;
  const [y, mo, d, h, mi, s] = m.slice(1, 7).map(Number);
  const ms = m[7] ? Number(m[7].padEnd(3, '0')) : 0;
  if (h > 23 || mi > 59 || s > 59) return null;
  const t = Date.UTC(y, mo - 1, d, h, mi, s, ms);
  const back = new Date(t);
  if (back.getUTCFullYear() !== y || back.getUTCMonth() !== mo - 1 || back.getUTCDate() !== d) return null;
  return t;
}

function sortedObject(o) {
  return Object.fromEntries(Object.keys(o).sort().map((k) => [k, o[k]]));
}

function validCounts(c) {
  if (c === null || typeof c !== 'object' || Array.isArray(c)) return false;
  return Object.values(c).every((v) => Number.isSafeInteger(v) && v >= 0);
}

export function parseLog(text) {
  const events = [];
  const errors = [];
  String(text).split('\n').forEach((raw, i) => {
    const line = i + 1;
    const s = raw.endsWith('\r') ? raw.slice(0, -1) : raw;
    if (s.trim() === '') return;
    let v;
    try {
      v = JSON.parse(s);
    } catch {
      errors.push({ code: 'bad-json', line });
      return;
    }
    if (v === null || typeof v !== 'object' || Array.isArray(v)) {
      errors.push({ code: 'bad-json', line });
      return;
    }
    for (const f of ['id', 'time', 'kind']) {
      if (typeof v[f] !== 'string' || v[f] === '') {
        errors.push({ code: 'missing-field', line });
        return;
      }
    }
    const t = parseTime(v.time);
    if (t === null) {
      errors.push({ code: 'bad-time', line });
      return;
    }
    const counts = v.counts === undefined ? {} : v.counts;
    if (!validCounts(counts)) {
      errors.push({ code: 'bad-counts', line });
      return;
    }
    events.push({ counts: sortedObject(counts), id: v.id, kind: v.kind, line, t, time: v.time });
  });
  return { errors, events };
}
