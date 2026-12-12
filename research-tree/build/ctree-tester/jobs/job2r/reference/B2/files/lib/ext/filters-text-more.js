'use strict';

// padding, editing and wrapping filters
module.exports = function (Mustache) {
  const f = Mustache.registry.filters;
  const whole = (n, min = 0, max = Infinity) => {
    const x = Number(n);
    return n !== undefined && n !== '' && Number.isInteger(x) && x >= min && x <= max ? x : null;
  };
  const fill = (x) => (x === undefined ? ' ' : x);

  f.padstart = (v, n, ch) => (whole(n) === null ? String(v) : String(v).padStart(whole(n), fill(ch)));
  f.padend = (v, n, ch) => (whole(n) === null ? String(v) : String(v).padEnd(whole(n), fill(ch)));
  f.center = (v, n, ch) => {
    const s = String(v);
    const width = whole(n);
    if (width === null || width <= s.length) return s;
    const left = Math.floor((width - s.length) / 2);
    return ''.padStart(left, fill(ch)) + s + ''.padStart(width - s.length - left, fill(ch));
  };
  f.repeat = (v, n) => (whole(n, 0, 100) === null ? String(v) : String(v).repeat(whole(n, 0, 100)));
  f.indent = (v, n) => (whole(n) === null ? String(v) : String(v).replace(/^(?=.)/gm, ' '.repeat(whole(n))));
  f.replace = (v, from, to) => (from === undefined || from === '' ? String(v) : String(v).split(from).join(to === undefined ? '' : to));
  f.reverse = (v) => Array.from(String(v)).reverse().join('');
  f.striptags = (v) => String(v).replace(/<[^>]*>/g, '');
  f.default = (v, alt) => (String(v) === '' ? (alt === undefined ? '' : alt) : v);
  f.truncatewords = (v, n) => {
    const s = String(v);
    const max = whole(n, 1);
    const list = s.split(/\s+/).filter(Boolean);
    return max === null || list.length <= max ? s : list.slice(0, max).join(' ') + '\u2026';
  };
  f.wrap = (v, n) => {
    const width = whole(n, 1);
    if (width === null) return String(v);
    return String(v).split('\n').map((line) => {
      const out = [];
      let cur = '';
      for (const word of line.split(/ +/).filter(Boolean)) {
        if (cur && cur.length + 1 + word.length > width) { out.push(cur); cur = word; } else cur = cur ? cur + ' ' + word : word;
      }
      if (cur) out.push(cur);
      return out.join('\n');
    }).join('\n');
  };
};
