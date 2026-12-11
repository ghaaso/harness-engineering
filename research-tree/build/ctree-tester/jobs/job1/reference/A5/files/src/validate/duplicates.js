export function checkDuplicates(events) {
  const seen = new Set();
  const problems = [];
  for (const e of events) {
    if (seen.has(e.id)) problems.push({ code: 'duplicate-id', id: e.id, line: e.line });
    seen.add(e.id);
  }
  return problems;
}
