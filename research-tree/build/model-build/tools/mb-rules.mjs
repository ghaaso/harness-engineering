// mb-rules.mjs: the rule a row test command of the model build must meet before the landing check runs it
// (mb-lander.mjs check). Returns null when the command may run, else the reason it is refused.
export const IMAGE = /^d2-embed-gpu:\d+$/;

export function refusal(cmd) {
  if (typeof cmd !== 'string' || !cmd.trim()) return 'not a command string';
  if (/[;&|`<>\n\r]|\$\(/.test(cmd)) return 'holds a shell operator (; & | ` < > $( or a new line): one docker run per command';
  const w = cmd.trim().split(/\s+/);
  if (w[0] !== 'docker' || w[1] !== 'run') return 'does not start with "docker run"';
  if (w.some(x => /^--privileged/.test(x))) return 'uses --privileged';
  const net = [];
  for (let i = 2; i < w.length; i++) {
    const m = /^--net(?:work)?(?:=(.*))?$/.exec(w[i]);
    if (m) net.push(m[1] !== undefined ? m[1] : (w[i + 1] || ''));
  }
  if (net.length !== 1 || net[0] !== 'none') return `network options ${JSON.stringify(net)}: exactly one, and it must be "--network none"`;
  if (!w.some(x => IMAGE.test(x))) return 'names no image d2-embed-gpu:<n>';
  return null;
}
