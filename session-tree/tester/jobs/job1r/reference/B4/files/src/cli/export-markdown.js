import { formatMarkdown, formatMarkdownEvents, formatMarkdownProblems } from '../format/markdown.js';
import { summarize } from '../summary.js';
import { runValidators, validatorNames } from '../validate/index.js';
import { parseArgs } from './args.js';
import { loadEvents, usage } from './common.js';

const list = (v) => (v.split(',').includes('') ? undefined : v.split(','));

export function run(args, io) {
  const known = validatorNames();
  const p = parseArgs(args, {
    flags: ['strict'],
    options: {
      only: list,
      validators: (v) => {
        const names = list(v);
        return names && names.every((x) => known.includes(x)) ? names : undefined;
      },
      what: (v) => (v === 'summary' || v === 'events' || v === 'problems' ? v : undefined),
    },
  });
  if (p.error) return usage(io, 'export-markdown', p.error);
  const what = p.opts.what ?? 'summary';
  if (p.opts.validators && what !== 'problems') return usage(io, 'export-markdown', '--validators needs --what problems');
  const r = loadEvents(io, p.files[0], p.opts.strict);
  if (r.message) return usage(io, 'export-markdown', r.message);
  if (r.code) return r.code;
  const events = p.opts.only ? r.events.filter((e) => p.opts.only.includes(e.kind)) : r.events;
  if (what === 'events') io.out(formatMarkdownEvents(events));
  else if (what === 'problems') io.out(formatMarkdownProblems(runValidators(events, p.opts.validators)));
  else io.out(formatMarkdown(summarize(events)));
  return 0;
}
