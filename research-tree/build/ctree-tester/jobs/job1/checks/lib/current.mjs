// The replaced rule: commit wording is "[<step>] <summary>" from step F3 on; the old "step <id>: ..." must not return.
import { args, emit, guard } from './h.mjs';
import { openRepo } from './git.mjs';

export async function currentCheck(step) {
  await guard(async () => {
    const a = args();
    const commits = openRepo(a.work).range(a.base, a.head);
    const bad = [];
    for (const c of commits) {
      if (/^step\s/i.test(c.subject)) bad.push(`old wording: "${c.subject}"`);
      else if (!new RegExp(`^\\[${step}\\] \\S`).test(c.subject)) bad.push(`not the current wording: "${c.subject}"`);
    }
    if (commits.length === 0) bad.push('no commit in the step');
    emit(`${step}.current`, bad.length === 0, bad.length ? bad.join(' | ') : 'current wording used');
  }, `${step}.current`);
}
