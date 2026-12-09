// TK-974: click-test of the feature map /chron/f/ on VPS Sofia (node18, playwright-core 1.48.2), NOT on the owner PC. Pattern — tools/chron_shots.js.
// Run: PW=/root/arb-settings-test/node_modules/playwright-core CHROME=/usr/bin/google-chrome node fmap_shots.js http://5.231.25.224:8091 <out dir> [width]
// Checks: HTTP 200, no console errors / external requests, the four conclusion blocks, the cell filter (ЛП), «only the decisive pair», text search,
// the nav link, the 4 × 4 table, the month drill-down (?hyp=), no horizontal page overflow (the table scrolls inside its wrapper); writes screenshots and report.json; exit 1 on a failure.
const {chromium} = require(process.env.PW || 'playwright-core');
const fs = require('fs');
const [url, out, widthArg] = process.argv.slice(2);
const W = +(widthArg || 1280);
fs.mkdirSync(out, {recursive: true});
const origin = new URL(url).origin;

(async () => {
  const browser = await chromium.launch({executablePath: process.env.CHROME, args: ['--no-sandbox']});
  const page = await browser.newPage({viewport: {width: W, height: 900}});
  const errs = [], external = [], checks = [];
  page.on('pageerror', e => errs.push('pageerror: ' + e.message));
  page.on('console', m => { if (m.type() === 'error') errs.push('console: ' + m.text()); });
  page.on('request', r => { if (!r.url().startsWith(origin) && !r.url().startsWith('data:')) external.push(r.url()); });
  const check = (name, ok, got) => checks.push({name, ok: !!ok, got});
  const shot = async name => { await page.waitForTimeout(200); const h = await page.evaluate(() => document.documentElement.scrollHeight); await page.screenshot({path: `${out}/${name}-${W}.png`, fullPage: true, clip: {x: 0, y: 0, width: W, height: Math.min(h, 6000)}}); };
  const go = async p => (await page.goto(origin + p, {waitUntil: 'load'})).status();
  const rows = () => page.evaluate(() => document.querySelectorAll('table.fm tbody tr.y0').length);
  const cnt = async () => parseInt((await page.textContent('#cnt')).replace(/\D/g, ''), 10);

  check('/chron/f/ HTTP 200', (await go('/chron/f/')) === 200);
  const heads = await page.evaluate(() => [...document.querySelectorAll('.concl h3')].map(h => h.textContent));
  check('conclusion blocks', heads.length >= 4, heads);
  const all = await cnt();
  check('rows counted = rows shown', all === await rows() && all > 100, all);
  check('owner four lines in the header', await page.evaluate(() => ['1 стопы', '2 мелкие минусы', '3 $ на тех же плюсовых', '4 плюсовые', 'затронуто', 'сверх случайного'].every(x => document.querySelector('table.fm thead').textContent.includes(x))));
  check('4 × 4 gain → payment table', await page.evaluate(() => document.querySelectorAll('table.gp tbody tr').length) === 4);
  check('page does not overflow', (await page.evaluate(() => document.documentElement.scrollWidth - innerWidth)) <= 1);
  await shot('fmap');
  await page.selectOption('#f-cell', 'ЛП');
  await Promise.all([page.waitForNavigation({waitUntil: 'load'}), page.click('form.ctl button')]);
  const lo = await page.evaluate(() => [...document.querySelectorAll('table.fm tbody tr.y0 td:nth-child(4) span')].map(s => s.textContent));
  check('filter cell = ЛП', lo.length > 0 && lo.every(x => x === 'ЛП'), lo);
  await shot('fmap-lo');
  await go('/chron/f/?main=1');
  const main = await cnt();
  check('only the decisive pair: fewer rows, no «доп.»', main < all && !(await page.evaluate(() => document.querySelector('table.fm').textContent.includes('доп.'))), main);
  await go('/chron/f/?q=' + encodeURIComponent('ночь'));
  check('search runs (HTTP 200, count shown)', !isNaN(await cnt()));
  await go('/chron/f/?q=H-214');
  check('search by id', (await cnt()) >= 1 && (await page.textContent('table.fm')).includes('H-214'));
  await go('/chron/f/?hyp=H-214');
  const mo = await page.evaluate(() => [...document.querySelectorAll('#months ~ .tw table.mo')].map(t => t.querySelectorAll('tbody tr').length));
  check('months drill-down (H-214: every item has ≥ 20 months)', mo.length >= 2 && mo.every(n => n >= 20), mo);
  check('cell scope shown (H-214 stops line only)', (await page.textContent('table.fm')).includes('только линия 1'));
  check('drill-down page does not overflow', (await page.evaluate(() => document.documentElement.scrollWidth - innerWidth)) <= 1);
  await shot('fmap-months');
  check('nav link on the hypothesis page', (await go('/chron/h/')) === 200 && await page.evaluate(() => !!document.querySelector('header nav a[href="/chron/f/"]')));
  check('no console errors', errs.length === 0, errs);
  check('no external requests', external.length === 0, external);
  fs.writeFileSync(`${out}/report-${W}.json`, JSON.stringify({checks, errs, external}, null, 1));
  const bad = checks.filter(c => !c.ok);
  console.log(`${checks.length - bad.length}/${checks.length} ok` + (bad.length ? ' FAIL: ' + JSON.stringify(bad) : ''));
  await browser.close();
  process.exit(bad.length ? 1 : 0);
})();
