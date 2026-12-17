// TK-1125 wick page check (run on Sofia: playwright-core + the system chrome; nothing runs on the owner's PC).
// usage: node page_check.js <base url, e.g. http://5.231.25.224:8090> <out dir> [<episode ids, comma separated>]
// Loads the page, counts the trades under the filters, opens a coin page and episodes, clicks a trade row (zoom), wheel-zooms, pans, double-click resets; saves screenshots and the tables of the episodes (result.json).
const { chromium } = require('playwright-core');
(async () => {
  const base = process.argv[2], out = process.argv[3];
  const b = await chromium.launch({ executablePath: '/usr/bin/google-chrome', args: ['--no-sandbox'] });
  const pg = await b.newPage({ viewport: { width: 1500, height: 1250 } });
  const errs = [];
  pg.on('pageerror', e => errs.push('pageerror ' + e.message));
  pg.on('console', m => { if (m.type() === 'error') errs.push('console ' + m.text()); });
  const res = {};
  await pg.goto(base + '/wick/'); await pg.waitForSelector('tr.fill');
  res.home_count = await pg.textContent('#cnt');
  res.home_rows_shown = await pg.locator('tr.fill').count();
  const cb = i => pg.locator('#filters input[type=checkbox]').nth(i), sel = i => pg.locator('#filters select').nth(i);
  await cb(0).check(); res.pm_count = await pg.textContent('#cnt'); await cb(0).uncheck();
  await cb(1).check(); res.wick_count = await pg.textContent('#cnt'); await cb(1).uncheck();
  await sel(3).selectOption('0'); res.clsA_count = await pg.textContent('#cnt');
  await sel(3).selectOption('out'); res.out_count = await pg.textContent('#cnt');
  await sel(3).selectOption('');
  await sel(2).selectOption('loss'); res.loss_count = await pg.textContent('#cnt'); await sel(2).selectOption('');
  await pg.screenshot({ path: out + '/home.png' });
  await pg.goto(base + '/wick/#/c/AINUSDT'); await pg.waitForSelector('.eph');
  res.coin_head = await pg.textContent('.sub'); res.coin_episodes = await pg.locator('.eph').count();
  await pg.screenshot({ path: out + '/coin.png' });
  const eps = [];
  for (const id of (process.argv[4] || '0,5,40').split(',')) {
    await pg.goto(base + '/wick/#/e/' + id); await pg.waitForSelector('.u-over', { timeout: 30000 });
    await pg.waitForTimeout(500);
    const r = { id, title: await pg.textContent('h1') };
    r.scale0 = await pg.evaluate(() => window.__wick.S.chart.scale());
    const rows = await pg.locator('tbody tr.fill').count(); r.rows = rows;
    await pg.locator('tbody tr.fill').nth(Math.min(1, rows - 1)).click(); await pg.waitForTimeout(400);
    r.scale_sel = await pg.evaluate(() => window.__wick.S.chart.scale()); r.info = await pg.textContent('.info');
    await pg.screenshot({ path: out + `/ep${id}-sel.png` });
    const box = await pg.locator('.u-over').boundingBox();
    await pg.mouse.move(box.x + box.width / 2, box.y + box.height / 2); await pg.mouse.wheel(0, 300); await pg.waitForTimeout(300);
    r.scale_wheel = await pg.evaluate(() => window.__wick.S.chart.scale());
    await pg.mouse.down(); await pg.mouse.move(box.x + box.width / 2 + 120, box.y + box.height / 2, { steps: 5 }); await pg.mouse.up(); await pg.waitForTimeout(300);
    r.scale_pan = await pg.evaluate(() => window.__wick.S.chart.scale());
    await pg.locator('.u-over').dblclick(); await pg.waitForTimeout(300);
    r.scale_full = await pg.evaluate(() => window.__wick.S.chart.scale());
    r.table = await pg.locator('tbody tr.fill').evaluateAll(trs => trs.map(t => [...t.children].map(td => td.textContent)));
    eps.push(r);
  }
  res.eps = eps; res.errors = errs;
  require('fs').writeFileSync(out + '/result.json', JSON.stringify(res, null, 1));
  console.log(JSON.stringify({ ...res, eps: res.eps.map(e => ({ ...e, table: e.table.length + ' rows' })) }, null, 1));
  await b.close();
})();
