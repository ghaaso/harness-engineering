import { parseLog } from '../parse.js';

function byTimeThenId(a, b) {
  return a.t - b.t || (a.id < b.id ? -1 : a.id > b.id ? 1 : 0);
}

export function readBuilds(text) {
  const parsed = parseLog(text);
  const errors = [...parsed.errors];
  const records = [];
  for (const e of parsed.events) {
    if (e.kind !== 'build') continue;
    const targets = e.counts.targets;
    const cached = e.counts.cached ?? 0;
    if (targets === undefined || targets < 1 || cached > targets) {
      errors.push({ code: 'bad-counts', line: e.line });
      continue;
    }
    records.push({
      built: targets - cached,
      cached,
      id: e.id,
      rate: Math.round((cached / targets) * 1000) / 1000,
      t: e.t,
      targets,
      time: e.time,
    });
  }
  records.sort(byTimeThenId);
  errors.sort((a, b) => a.line - b.line);
  return { errors, records };
}

export function describeBuild(r) {
  return `${r.id}: ${r.built} built, ${r.cached} cached (${(r.rate * 100).toFixed(1)}% hit)`;
}
