// П-42 TK-769: клик-тест «Эквити» после уборки. София (node18, playwright-core), НЕ на ПК владельца; живая :8090.
// PW=/root/arb-settings-test/node_modules/playwright-core CHROME=/usr/bin/google-chrome node tk769_check.js <url> <каталог выхода> <ширина>
const {chromium} = require(process.env.PW || 'playwright-core');
const fs = require('fs');
const [url, out, widthArg] = process.argv.slice(2);
const W = +(widthArg || 1280), H = W <= 640 ? 800 : 900, base = url.split('#')[0];
fs.mkdirSync(out, {recursive: true});
let fail = 0;
const ok = (name, cond, info) => { if (!cond) fail++; console.log((cond ? 'PASS ' : 'FAIL ') + name + (info != null ? ' — ' + JSON.stringify(info) : '')); };
(async () => {
  const b = await chromium.launch(process.env.CHROME ? {executablePath: process.env.CHROME, args: ['--no-sandbox']} : {});
  const pg = await b.newPage({viewport: {width: W, height: H}});
  const errs = [];
  pg.on('pageerror', e => errs.push(String(e)));
  pg.on('console', m => { if (m.type() === 'error') errs.push(m.text()); });
  await pg.goto(base + '#equity', {waitUntil: 'networkidle'});
  await pg.waitForSelector('#eq-blocks .eqb', {timeout: 15000});
  const ids = await pg.$$eval('#eq-blocks .eqb', a => a.map(x => x.dataset.block));
  ok('на «Эквити» один блок tk761-approach', ids.length === 1 && ids[0] === 'tk761-approach', ids);
  ok('график и таблица линий на месте', await pg.evaluate(() => !!document.querySelector('#eq-view svg') && !!document.querySelector('#eq-view table')));
  const t = await pg.$eval('.eqb table', tb => ({hr: tb.tHead.rows.length, rows: tb.tBodies[0].rows.length, grp: [...tb.tHead.rows[0].cells].map(c => c.textContent), cols: tb.tHead.rows[1].cells.length,
    sub: document.querySelector('.eqb .card-h .sub').textContent, notes: document.querySelectorAll('.eqb .note').length, wrap: [tb.parentElement.scrollWidth, tb.parentElement.clientWidth],
    pos: [...tb.querySelectorAll('td.pos')].length, neg: [...tb.querySelectorAll('td.neg')].length, floats: [...tb.querySelectorAll('td')].filter(c => /^\d+,0+$/.test(c.textContent)).length,
    colored: [...tb.querySelectorAll('td.pos,td.neg')].every(c => c.cellIndex === 2 || c.cellIndex === 6)}));
  ok('шапка 2 строки, 8 строк, 9 столбцов', t.hr === 2 && t.rows === 8 && t.cols === 9, t);
  ok('групповая шапка: за 15 мин / за 60 мин', t.grp.includes('за 15 мин') && t.grp.includes('за 60 мин'), t.grp);
  ok("цвет только у «Σ $»", t.pos + t.neg === 16 && t.colored, {pos: t.pos, neg: t.neg});
  ok('нет примечаний, есть серая подпись', t.notes === 0 && /241/.test(t.sub), t.sub);
  ok('целые без «,00»', t.floats === 0);
  if (W > 640) ok('таблица не обрезана (scrollWidth ≤ clientWidth)', t.wrap[0] <= t.wrap[1] + 1, t.wrap);
  const ov = await pg.evaluate(() => ({sw: document.documentElement.scrollWidth, iw: innerWidth}));
  ok('нет горизонтального перелива страницы', ov.sw <= ov.iw + 1, ov);
  if (W <= 640) {
    const sticky = await pg.$eval('.eqb td:first-child', c => getComputedStyle(c).position);
    ok('липкий первый столбец', sticky === 'sticky', sticky);
  }
  await pg.screenshot({path: `${out}/eq-${W}.png`, fullPage: true});
  for (const [k, sel] of [['trades', '#view-trades, #tr-app, [data-view=trades]'], ['funnel', null], ['features', null], ['config', null], ['equity', null]]) {
    await pg.click(`[data-tab="${k}"]`);
    await pg.waitForTimeout(1500);
    const vis = await pg.evaluate(k => { const bs = [...document.querySelectorAll('[role=tab]')]; const sel = bs.find(b => b.dataset.tab === k); return {sel: sel && sel.getAttribute('aria-selected'), h: document.body.innerText.length, hash: location.hash}; }, k);
    ok('вкладка «' + k + '» жива', vis.sel === 'true' && vis.h > 500, vis);
    await pg.screenshot({path: `${out}/tab-${k}-${W}.png`, fullPage: false});
  }
  const ov2 = await pg.evaluate(() => ({sw: document.documentElement.scrollWidth, iw: innerWidth}));
  ok('после обхода вкладок нет перелива', ov2.sw <= ov2.iw + 1, ov2);
  ok('ошибок консоли 0', errs.length === 0, errs.slice(0, 5));
  await b.close();
  console.log(fail ? 'FAIL ' + fail : 'ALL PASS');
  process.exit(fail ? 1 : 0);
})().catch(e => { console.log('CRASH', e); process.exit(2); });
