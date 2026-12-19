const esc = (s) => s.replaceAll('|', '\\|');

export function formatMarkdown(summary) {
  const names = Object.keys(summary.totals).sort();
  const row = (cells) => `| ${cells.join(' | ')} |\n`;
  let out = row(['kind', 'count', ...names.map(esc)]);
  out += row(['---', '---:', ...names.map(() => '---:')]);
  for (const k of Object.keys(summary.kinds).sort()) {
    const { count, counts } = summary.kinds[k];
    out += row([esc(k), String(count), ...names.map((n) => String(counts[n] ?? 0))]);
  }
  return out + row(['**all**', String(summary.count), ...names.map((n) => String(summary.totals[n]))]);
}
