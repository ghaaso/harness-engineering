function numbers(values) {
  if (!Array.isArray(values) || values.some((v) => typeof v !== 'number' || !Number.isFinite(v))) throw new TypeError('values must be an array of finite numbers');
  return values;
}

export function sum(values) {
  return numbers(values).reduce((a, b) => a + b, 0);
}

export function mean(values) {
  return numbers(values).length === 0 ? null : sum(values) / values.length;
}

function sorted(values) {
  return [...numbers(values)].sort((a, b) => a - b);
}

export function median(values) {
  const s = sorted(values);
  if (s.length === 0) return null;
  const mid = s.length >> 1;
  return s.length % 2 === 1 ? s[mid] : (s[mid - 1] + s[mid]) / 2;
}

export function percentile(values, p) {
  if (!Number.isInteger(p) || p < 0 || p > 100) throw new RangeError('p must be an integer from 0 to 100');
  const s = sorted(values);
  if (s.length === 0) return null;
  return s[Math.max(1, Math.ceil((p / 100) * s.length)) - 1];
}

export function variance(values) {
  const m = mean(values);
  return m === null ? null : values.reduce((a, v) => a + (v - m) ** 2, 0) / values.length;
}

export function stddev(values) {
  const v = variance(values);
  return v === null ? null : Math.sqrt(v);
}

export function minMax(values) {
  const s = sorted(values);
  return s.length === 0 ? null : { max: s[s.length - 1], min: s[0] };
}

export function describe(values) {
  const mm = minMax(values);
  return { count: values.length, max: mm ? mm.max : null, mean: mean(values), median: median(values), min: mm ? mm.min : null };
}
