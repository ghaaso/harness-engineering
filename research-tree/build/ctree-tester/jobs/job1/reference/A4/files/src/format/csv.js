function quote(s) {
  return /[",\r\n]/.test(s) ? `"${s.replaceAll('"', '""')}"` : s;
}

export function formatCsv(summary) {
  const names = Object.keys(summary.totals).sort();
  const row = (label, count, source) =>
    `${[quote(label), String(count), ...names.map((n) => String(source[n] ?? 0))].join(',')}\n`;
  let out = `${['kind', 'count', ...names].map(quote).join(',')}\n`;
  for (const k of Object.keys(summary.kinds).sort()) out += row(k, summary.kinds[k].count, summary.kinds[k].counts);
  return out + row('*', summary.count, summary.totals);
}
