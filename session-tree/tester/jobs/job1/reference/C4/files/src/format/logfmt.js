function value(s) {
  return s === '' || /[\s="]/.test(s) ? `"${s.replaceAll('\\', '\\\\').replaceAll('"', '\\"')}"` : s;
}

function line(label, count, counts) {
  const parts = [`kind=${label}`, `count=${count}`];
  for (const n of Object.keys(counts).sort()) parts.push(`${n}=${counts[n]}`);
  return `${parts.join(' ')}\n`;
}

export function formatLogfmt(summary) {
  let out = '';
  for (const k of Object.keys(summary.kinds).sort()) out += line(value(k), summary.kinds[k].count, summary.kinds[k].counts);
  return out + line('*', summary.count, summary.totals);
}
