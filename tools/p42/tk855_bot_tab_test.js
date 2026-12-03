// TK-855: click test of the live «Бот» tab of :8090 (Sofia): node tk855_bot_tab_test.js <page url> <png>; PW = playwright-core path, CHROME = browser.
// Checks: the tab exists and opens bot.html in its frame, the bot's data is loaded (snapshot ≤ 10 min old), tables filled, a row opens a canvas chart,
// no JS errors. One screenshot at 1920 with the first watched chart open.
const pw = require(process.env.PW);
const ok = (c, m) => { if (!c) { console.error('FAIL ' + m); process.exitCode = 1; } else console.log('ok ' + m); };
(async () => {
  const b = await pw.chromium.launch({executablePath: process.env.CHROME, args: ['--no-sandbox']});
  const p = await b.newPage({viewport: {width: 1920, height: 1080}});
  const errs = []; p.on('pageerror', e => errs.push(String(e)));
  await p.goto(process.argv[2] + '#bot', {waitUntil: 'networkidle'});
  ok(await p.$('#toptabs button[data-tab="bot"]') !== null, 'tab «Бот» in the top bar');
  const fr = await (await p.waitForSelector('#botfr')).contentFrame();
  await fr.waitForFunction(() => typeof D !== 'undefined' && D && document.querySelectorAll('#tbWatch tr.row').length > 0, null, {timeout: 30000});
  const s = await fr.evaluate(() => ({snap: D.snapshot, closed: D.items.filter(x => x.state === 'closed').length, open: D.items.filter(x => x.state === 'open').length,
    watch: D.watched.length, active: D.checked_active, clock: document.querySelector('.clock').textContent}));
  console.log(JSON.stringify(s));
  ok(Date.now() - s.snap < 10 * 60e3, `data fresh: snapshot ${new Date(s.snap).toISOString()}`);
  ok(s.closed > 0 && s.watch > 0, `closed ${s.closed}, open ${s.open}, watched ${s.watch} (active coins ${s.active})`);
  await fr.click('#tbWatch tr.row >> nth=0');
  ok((await fr.$$('#tbWatch tr.det .lw canvas')).length > 0, 'a watched row opens a chart');
  await fr.$eval('#tbWatch tr.det', e => e.scrollIntoView({block: 'center'}));
  await p.waitForTimeout(300);
  await p.screenshot({path: process.argv[3]});
  ok(errs.length === 0, 'no JS errors ' + errs.join(' | '));
  await b.close();
})().catch(e => { console.error(e); process.exit(1); });
