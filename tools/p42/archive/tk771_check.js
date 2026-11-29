// П-42 TK-771: клик-тест «Исполнения» сделки: таблица исполнений (Σ $ = P&L ± 0,01), подписи исполнений на графике, линия стопа. София (node18, playwright-core), НЕ на ПК владельца; живая :8090.
// PW=/root/arb-settings-test/node_modules/playwright-core CHROME=/usr/bin/google-chrome node tk771_check.js <url> <каталог выхода> <ширина>
const {chromium} = require(process.env.PW || 'playwright-core');
const fs = require('fs');
const [url, out, widthArg] = process.argv.slice(2);
const W = +(widthArg || 1280), H = W <= 640 ? 900 : 1000, base = url.split('#')[0];
fs.mkdirSync(out, {recursive: true});
let fail = 0;
const ok = (name, cond, info) => { if (!cond) fail++; console.log((cond ? 'PASS ' : 'FAIL ') + name + (info != null ? ' — ' + JSON.stringify(info) : '')); };
const TRADES = [1016, 1000, 1002, 1004];      // 1016 — пример владельца (rt, тейки, стоп не задет); 1000 / 1002 / 1004 — выход по трейлу
(async () => {
  const b = await chromium.launch(process.env.CHROME ? {executablePath: process.env.CHROME, args: ['--no-sandbox']} : {});
  const pg = await b.newPage({viewport: {width: W, height: H}});
  const errs = [];
  pg.on('pageerror', e => errs.push(String(e)));
  pg.on('console', m => { if (m.type() === 'error') errs.push(m.text()); });
  await pg.goto(base + '#trades', {waitUntil: 'networkidle'});
  await pg.waitForSelector('tr[data-i]', {timeout: 20000});
  for (const i of TRADES) {
    await pg.evaluate(i => document.querySelector(`tr[data-i="${i}"]`).click(), i);
    await pg.waitForSelector(`#tr-detail[data-i="${i}"] [data-chart="trade"][data-ready="1"]`, {timeout: 20000});
    await pg.waitForSelector('#tr-detail [data-f="fills"]', {timeout: 5000});
    await pg.waitForTimeout(500);
    const d = await pg.evaluate(() => {
      const f = document.querySelector('[data-f="fills"]'), pn = document.querySelector('[data-f="pnl"] [data-v="1"]').textContent.replace(/[^\d,−+-]/g, '').replace('−', '-').replace(',', '.');
      const rows = [...f.querySelectorAll('tr[data-fill]')].map(r => [...r.cells].map(c => c.textContent));
      const usd = [...f.querySelectorAll('tr[data-fill="out"] [data-v="usd"]')].map(c => +c.textContent.replace('−', '-').replace(',', '.'));
      const doc = document.documentElement, card = document.getElementById('tr-detail').getBoundingClientRect();
      return {rows, ok: f.dataset.ok, sum: +f.dataset.sum, pnl: +pn, usdSum: usd.reduce((a, c) => a + c, 0), stop: (f.querySelector('[data-f="stop-line"]') || {}).textContent, over: doc.scrollWidth > doc.clientWidth + 1, cw: card.width, hdr: [...f.querySelectorAll('th')].map(t => t.textContent), foot: f.querySelector('[data-f="fills-sum"]').textContent};
    });
    ok(`${i}: Σ исполнений == P&L ± 0,01`, d.ok === '1' && Math.abs(d.sum - d.pnl) <= 0.0101, {sum: d.sum, pnl: d.pnl});
    ok(`${i}: сумма видимых строк «$» (3 знака) = итог ± 0,006`, Math.abs(d.usdSum - d.sum) <= 0.006, {usdSum: d.usdSum, sum: d.sum});
    ok(`${i}: колонки и итог`, d.hdr.join('|') === 'Время (GMT+4)|Что|Цена|Доля, %|$' && /^Итого/.test(d.foot), d.hdr);
    ok(`${i}: строка стопа с исходом`, /^Стоп: .*(не сработал|сработал)/.test(d.stop || ''), d.stop);
    ok(`${i}: без горизонтального перелива страницы`, !d.over, d.over);
    if (i === 1016) {
      ok('1016: вход 50 %, тейк 1, тейк 2, возврат за уровень 43,8 %', d.rows.length === 4 && d.rows[0][1] === 'вход' && d.rows[0][3] === '50,0' && d.rows[1][1] === 'тейк 1' && d.rows[2][1] === 'тейк 2' && d.rows[3][1] === 'возврат за уровень' && d.rows[3][3] === '43,8', d.rows);
      ok('1016: стоп 0,0205275 — не сработал', /0,0205275 — не сработал/.test(d.stop), d.stop);
      ok('1016: P&L −0,37', Math.abs(d.pnl + 0.37) < 0.006, d.pnl);
    }
    console.log('  ' + i, JSON.stringify(d.rows));
    if (i === 1016 || i === TRADES[1]) await pg.screenshot({path: `${out}/trade-${i}-${W}.png`, fullPage: true});
  }
  // единственная метка «средняя цена выхода» с графика убрана; линия ср. выхода в легенде осталась
  // крупный план графика сделки 1016 на 10 с (если у неё есть тики): подписи исполнений
  await pg.evaluate(() => document.querySelector('tr[data-i="1016"]').click());
  await pg.waitForSelector('#tr-detail[data-i="1016"] [data-chart="trade"][data-ready="1"]');
  await pg.click('[data-tf-group="tick"]'); await pg.click('[data-f="tfmenu"] [data-tf="10s"]');
  await pg.waitForSelector('[data-chart="trade"][data-tf="10s"]', {timeout: 20000}).catch(() => {}); await pg.waitForTimeout(800);
  await (await pg.$('[data-chart="trade"]')).screenshot({path: `${out}/chart-1016-10s-${W}.png`});
  ok('ошибок консоли 0', errs.length === 0, errs.slice(0, 5));
  await b.close();
  console.log(fail ? `FAIL ${fail}` : 'ALL PASS');
  process.exit(fail ? 1 : 0);
})();
