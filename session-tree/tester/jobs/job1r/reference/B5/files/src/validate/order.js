function list(v) {
  if (!Array.isArray(v)) throw new TypeError('events must be an array');
  return v;
}

export function checkOrder(events) {
  const problems = [];
  list(events).forEach((e, i) => {
    if (i > 0 && e.t < events[i - 1].t) problems.push({ code: 'out-of-order', id: e.id, line: e.line });
  });
  return problems.sort((a, b) => a.line - b.line);
}

export function sortEvents(events) {
  return list(events)
    .map((e, i) => [e, i])
    .sort((a, b) => a[0].t - b[0].t || a[1] - b[1])
    .map(([e]) => e);
}

export function orderedRuns(events) {
  const runs = [];
  list(events).forEach((e, i) => {
    if (i === 0 || e.t < events[i - 1].t) runs.push({ from: e.line, to: e.line });
    else runs[runs.length - 1].to = e.line;
  });
  return runs;
}

export function longestRun(events) {
  let best = 0;
  let run = 0;
  list(events).forEach((e, i) => {
    run = i > 0 && e.t >= events[i - 1].t ? run + 1 : 1;
    best = Math.max(best, run);
  });
  return best;
}

export function maxLateness(events) {
  let latest = -Infinity;
  let worst = 0;
  for (const e of list(events)) {
    worst = Math.max(worst, latest - e.t);
    latest = Math.max(latest, e.t);
  }
  return worst;
}

export function isOrdered(events) {
  return checkOrder(events).length === 0;
}
