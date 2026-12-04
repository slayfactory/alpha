// TK-862 probe: on the live «Сделки» default tab, open given trades (by index i), switch 1m → 10с → тики, print what the chart really shows.
// PW=/root/arb-settings-test/node_modules/playwright-core CHROME=/usr/bin/google-chrome node tk862_probe.js <page url> <out dir> <i,i,i,...>
const {chromium} = require(process.env.PW || 'playwright-core');
const fs = require('fs'), crypto = require('crypto');
const [url, out, list] = process.argv.slice(2);
fs.mkdirSync(out, {recursive: true});
const base = url.split('#')[0], ids = list.split(',').map(Number);
const md5 = o => crypto.createHash('md5').update(JSON.stringify(o)).digest('hex').slice(0, 10);
(async () => {
  const browser = await chromium.launch({executablePath: process.env.CHROME, args: ['--no-sandbox']});
  const ctx = await browser.newContext({viewport: {width: 1280, height: 900}});
  const page = await ctx.newPage(), errs = [];
  page.on('pageerror', e => errs.push('pageerror: ' + e.message));
  page.on('console', m => { if (m.type() === 'error') errs.push('console: ' + m.text()); });
  await page.goto(base + '#trades'); await page.waitForSelector('#tr-per button', {timeout: 20000});
  await page.waitForSelector('table[data-trt] tbody tr', {timeout: 20000});
  console.log('tab:', (await page.textContent('#tr-per [data-state="active"]')).trim());
  const dbg = () => page.evaluate(() => window.P42Trades.debug());
  const ready = () => page.waitForFunction(() => { const c = document.querySelector('#tr-detail [data-chart="trade"]'); return c && c.dataset.ready === '1'; }, null, {timeout: 30000});
  for (const i of ids) {
    await page.click(`table[data-trt] tbody tr[data-i="${i}"]`); await ready();
    const rowTxt = (await page.textContent(`table[data-trt] tbody tr[data-i="${i}"]`)).replace(/\s+/g, ' ').slice(0, 70);
    const head = (await page.textContent('#tr-detail')).replace(/\s+/g, ' ').slice(0, 90);
    const res = {i, row: rowTxt};
    for (const tf of ['1m', '10s', 'tk']) {
      if (tf !== '1m') { await page.click('#tr-detail button[data-tf-group]'); await page.waitForSelector('#tr-detail [data-f="tfmenu"]'); await page.click(`#tr-detail button[data-tf="${tf}"]`); await page.waitForTimeout(2500); }
      const d = await dbg(), st = await page.evaluate(() => { const e = document.querySelector('#tr-detail [data-f="book-status"]'); return e ? e.innerText : null; });
      const b = (d.bars || []).filter(x => x);
      res[tf] = {tf: d.tf, nb: b.length, first: b[0] && b[0].time, last: b.length && b[b.length - 1].time, h: md5(b.map(x => [x.time, x.open, x.high, x.low, x.close, x.q])), book: d.book, status: st};
    }
    await page.screenshot({path: `${out}/t${i}.png`});
    console.log(JSON.stringify(res));
    await page.click('#tr-detail button[data-tf="1m"]');
  }
  console.log('errors', JSON.stringify(errs));
  await browser.close();
})();
