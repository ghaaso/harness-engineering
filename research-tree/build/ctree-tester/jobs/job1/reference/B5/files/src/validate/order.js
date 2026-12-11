export function checkOrder(events) {
  const problems = [];
  let prev = null;
  for (const e of events) {
    if (prev !== null && e.t < prev) problems.push({ code: 'out-of-order', id: e.id, line: e.line });
    prev = e.t;
  }
  return problems;
}
