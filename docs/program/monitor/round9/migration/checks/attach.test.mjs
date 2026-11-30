// The attach mode of drive.mjs (step 0.4, second helper; fact F7): with targets.json build.debugPort set and the build as the
// target, the checks start build.exe with WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS=--remote-debugging-port=<port> and drive its own
// window over CDP instead of headless Edge. The program's own server does not exist yet, so this test points the debug exe at
// today's server on 7439 (SESSION_TOOL_URL) and loads today's page in the program's window.
//   node --test docs/program/monitor/round9/migration/checks/attach.test.mjs      (needs the debug exe of targets.json; about 1 min)
// It opens the program's window on the screen for a few seconds. It fails (it does not skip) when the exe is missing.
import test, { after } from 'node:test';
import assert from 'node:assert/strict';
import path from 'node:path';
import { spawn } from 'node:child_process';
import { TOOL, targets, sleep } from './lib.mjs';
import { openEdge, closeAll, busy } from './drive.mjs';
import { PAGE, c062build } from './page.mjs';

const PORT = 7439, URL0 = 'http://127.0.0.1:' + PORT, EXE = (targets().build || {}).exe;
const T = { build: { exe: EXE, args: [], debugPort: 9342, pageUrl: URL0 + '/', env: { SESSION_TOOL_URL: URL0 } } };
const ctxOf = (more = {}) => ({ opts: {}, target: 'build', level: 1, targets: T, ...more });
let server = null;
async function todayOn7439() {
  if (server) return; if (await busy(PORT)) throw new Error('port ' + PORT + ' is in use');
  server = spawn(process.execPath, [path.join(TOOL, 'server.mjs')], { env: { ...process.env, PORT: String(PORT) }, stdio: 'ignore', windowsHide: true });
  for (let i = 0; i < 60 && !(await busy(PORT)); i++) await sleep(250);
}
after(async () => { await closeAll(); if (server) server.kill(); });

test('attach: the checks drive the program\'s own window over CDP, not headless Edge (debug exe, today\'s page from 7439)', async () => {
  await todayOn7439();
  const r = await c062build(ctxOf()), d = await openEdge(ctxOf());
  assert.match(d.mode, /^attach 9342 pid \d+/); assert.equal(d.proc, null);            // no Edge of the checks' own
  assert.equal(await busy(9341), false, 'headless Edge (9341) was started');
  assert.match(await d.js('location.href'), /^http:\/\/127\.0\.0\.1:7439\//);
  assert.equal(r.pass, true, r.value);
  const r9 = await PAGE['C-009'](ctxOf());                                               // real clicks through the window
  console.log('  C-009 through the attach: ' + r9.value);
  assert.equal(r9.pass, true, r9.value);
});
test('attach break-it: a broken page in the program\'s window fails (a table injected)', async () => {
  await todayOn7439();
  const r = await c062build(ctxOf({ inject: '(function(){function a(){document.body.appendChild(document.createElement("table"))}if(document.readyState==="loading")document.addEventListener("DOMContentLoaded",a);else a()})();' }));
  assert.equal(r.pass, false, r.value);
});
test('attach break-it: a program that opens no debugging port fails; the checks never fall back to headless Edge', async () => {
  await todayOn7439(); await closeAll();
  const ctx = ctxOf({ targets: { build: { exe: process.execPath, args: ['-e', 'setTimeout(function(){},20000)'], debugPort: 9343, pageUrl: URL0 + '/', attachWaitMs: 4000 } } });
  await assert.rejects(() => c062build(ctx), /opened no page on its WebView2 debugging port 9343/);
  assert.equal(await busy(9341), false, 'headless Edge (9341) was started');
  await closeAll();
});
