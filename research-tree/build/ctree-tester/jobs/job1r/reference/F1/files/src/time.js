const TIME_RE = /^(\d{4})-(\d{2})-(\d{2})T(\d{2}):(\d{2}):(\d{2})(?:\.(\d{1,3}))?Z$/;
const DURATION_RE = /^(?:(\d+)d)?(?:(\d+)h)?(?:(\d+)m)?(?:(\d+)s)?(?:(\d+)ms)?$/;
const UNIT_MS = { day: 86400000, hour: 3600000, minute: 60000 };

export function parseTime(text) {
  if (typeof text !== 'string') return null;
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

export function formatTime(ms) {
  if (!Number.isSafeInteger(ms)) throw new TypeError('formatTime needs a safe integer');
  const d = new Date(ms);
  if (Number.isNaN(d.getTime()) || d.getUTCFullYear() < 0 || d.getUTCFullYear() > 9999) throw new RangeError('time out of range');
  const iso = d.toISOString();
  return ms % 1000 === 0 ? `${iso.slice(0, 19)}Z` : `${iso.slice(0, 23)}Z`;
}

export function floorTo(ms, unit) {
  const size = UNIT_MS[unit];
  if (size === undefined || !Object.hasOwn(UNIT_MS, unit)) throw new RangeError(`unknown unit ${unit}`);
  return Math.floor(ms / size) * size;
}

export function parseDuration(text) {
  if (typeof text !== 'string' || text === '') return null;
  const m = DURATION_RE.exec(text);
  if (!m) return null;
  const [d = 0, h = 0, mi = 0, s = 0, ms = 0] = m.slice(1).map((v) => (v === undefined ? 0 : Number(v)));
  return ((d * 24 + h) * 60 + mi) * 60000 + s * 1000 + ms;
}
