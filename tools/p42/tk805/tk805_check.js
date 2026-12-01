// П-42 TK-805: клик-тест «Сделки» :8090 — период 01.07–30.09 (data/trades-q3) с «Разбором» и фильтрами.
// VPS София (node18, playwright-core), НЕ на ПК владельца. Запуск:
//   PW=/root/arb-settings-test/node_modules/playwright-core CHROME=/usr/bin/google-chrome node tk805_check.js <url> <каталог выхода> <ширина> [<каталог подмены>]
// <каталог подмены> (до выкладки): index.html и trades-app/* берутся оттуда, данные — с живой страницы.
// Проверки: две вкладки периода (подписи «даты · число» по index.json обоих наборов); q3 — 135 строк, у каждой текст «Разбора» == review.json; Σ под фильтром == Σ index.json × 3,
// % == Σ / 500; фильтры месяц / итог / выход / класс / монета (и их сочетание) — число строк, Σ и счётчики кнопок == счёт по index.json + review.json; открытая сделка —
// полный текст над графиком; переход на d30 — без «Разбора», фильтры работают; хеши; нет ошибок консоли; снимки.
const {chromium} = require(process.env.PW || 'playwright-core');
const fs = require('fs');
const path = require('path');
const [url, out, widthArg, over] = process.argv.slice(2);
const W = +(widthArg || 1280), H = W <= 640 ? 800 : 900;
fs.mkdirSync(out, {recursive: true});
const res = [];
const ok = (name, cond, info) => { res.push({name, ok: !!cond, info}); console.log((cond ? 'PASS ' : 'FAIL ') + name + (info != null ? ' — ' + JSON.stringify(info).slice(0, 300) : '')); };
const SC = 3, MG = 500;
const ddmm = ms => new Date(ms + 4 * 3600000).toISOString().slice(5, 10).split('-').reverse().join('.');
(async () => {
  const b = await chromium.launch(process.env.CHROME ? {executablePath: process.env.CHROME, args: ['--no-sandbox']} : {});
  const ctx = await b.newContext({viewport: {width: W, height: H}});
  const base = url.split('#')[0];
  if (over) await ctx.route(u => { const p = new URL(u).pathname; return p === '/' || p === '/index.html' || p.startsWith('/trades-app/'); }, r => {
    const p = new URL(r.request().url()).pathname, f = path.join(over, p === '/' ? 'index.html' : p.slice(1));
    r.fulfill({status: 200, contentType: f.endsWith('.js') ? 'text/javascript' : f.endsWith('.css') ? 'text/css' : 'text/html; charset=utf-8', body: fs.readFileSync(f)});
  });
  const pg = await ctx.newPage();
  const errs = [];
  pg.on('pageerror', e => errs.push(String(e)));
  pg.on('console', m => { if (m.type() === 'error') errs.push(m.text()); });
  const get = async u => (await ctx.request.get(base + u)).json();
  const rowsOf = j => j.trades.map(a => Object.fromEntries(j.cols.map((c, k) => [c, a[k]])));
  const Q = rowsOf(await get('data/trades-q3/index.json')), D = rowsOf(await get('data/trades/index.json')), RV = await get('data/trades-q3/review.json');
  const lab = rs => `${ddmm(Math.min(...rs.map(x => x.entry_ms)))}–${ddmm(Math.max(...rs.map(x => x.entry_ms)))} · ${rs.length}`;
  const view = async () => pg.evaluate(() => ({
    hash: location.hash,
    per: [...document.querySelectorAll('#tr-per button')].map(b => ({k: b.dataset.per, sel: b.getAttribute('aria-selected') === 'true', t: b.textContent})),
    n: +(document.querySelector('[data-f="flt-sum"]') || {dataset: {}}).dataset.n, sum: +(document.querySelector('[data-f="flt-sum"]') || {dataset: {}}).dataset.sum,
    sumTxt: (document.querySelector('[data-f="flt-sum"]') || {}).textContent,
    rows: [...document.querySelectorAll('[data-trt] tbody tr[data-i]')].map(r => ({i: +r.dataset.i, rv: r.dataset.rv === '1', t: (r.querySelector('[data-f="rv"]') || {}).textContent || ''})),
    btn: Object.fromEntries([...document.querySelectorAll('[data-flt] button[data-v]')].map(b => [b.closest('[data-flt]').dataset.flt + ':' + b.dataset.v, {on: b.getAttribute('aria-pressed') === 'true', t: b.textContent}])),
    sw: (document.querySelector('[data-trt] thead') || {}).textContent,
  }));
  const settle = () => pg.waitForTimeout(250);
  const near = (a, b2) => Math.abs(a - b2) <= 0.011;
  const expect = (rs, f) => { const s = rs.filter(f); return {n: s.length, sum: s.reduce((z, x) => z + x.pnl * SC, 0)}; };
  const rvOf = x => RV.trades[String(x.i)];
  const checkSet = async (name, f) => {
    const v = await view(), e = expect(Q, f);
    ok(`${name}: строк и Σ $ == index.json × 3`, v.n === e.n && v.rows.length === e.n && near(v.sum, e.sum), {page: [v.n, v.rows.length, v.sum], want: e});
    return v;
  };
  // q3
  await pg.goto(base + '#trades/q3/0', {waitUntil: 'networkidle'});
  await pg.waitForSelector('[data-trt] tbody tr[data-rv]', {timeout: 30000});
  await pg.waitForFunction(() => [...document.querySelectorAll('#tr-per button')].every(b => /·/.test(b.textContent)), null, {timeout: 15000});
  let v = await view();
  ok('две вкладки периода, q3 выбран', JSON.stringify(v.per.map(p => [p.k, p.sel])) === JSON.stringify([['d30', false], ['q3', true]]), v.per);
  ok('подписи вкладок: даты · число', v.per[0].t === lab(D) && v.per[1].t === lab(Q), {page: v.per.map(p => p.t), want: [lab(D), lab(Q)]});
  ok('хеш #trades/q3/0', v.hash === '#trades/q3/0', v.hash);
  ok('135 сделок q3', Q.length === 135 && Object.keys(RV.trades).length === 135, Q.length);
  ok('у каждой строки «Разбор» == review.json', v.rows.length === 135 && v.rows.every(r => r.rv && r.t.length > 20 && r.t === RV.trades[String(r.i)].t), v.rows.filter(r => !r.rv || r.t !== (RV.trades[String(r.i)] || {}).t).slice(0, 3));
  await checkSet('без фильтра', () => true);
  const all = expect(Q, () => true);
  ok('Σ q3 = +149,70 $ и % = Σ / 500', near(all.sum, 149.70) && v.sumTxt.includes((all.sum / MG * 100).toFixed(2).replace('.', ',') + ' %'), {sum: all.sum, txt: v.sumTxt});
  // счётчики кнопок месяца при прочих «все»
  for (const m of [7, 8, 9]) ok(`кнопка «${m}» месяц: число`, (v.btn['m:' + m] || {}).t && (v.btn['m:' + m].t.endsWith(' ' + Q.filter(x => rvOf(x).m === m).length) || v.btn['m:' + m].t.endsWith(String(Q.filter(x => rvOf(x).m === m).length))), v.btn['m:' + m]);
  // месяц август
  await pg.click('[data-flt="m"] button[data-v="8"]'); await settle();
  await checkSet('месяц август', x => rvOf(x).m === 8);
  ok('хеш не сброшен фильтром', (await view()).hash === '#trades/q3/0');
  // + итог минус
  await pg.click('[data-flt="s"] button[data-v="-"]'); await settle();
  v = await checkSet('август + минус', x => rvOf(x).m === 8 && x.pnl < 0);
  ok('счётчик «июль» при минусе == минусовые июля', (v.btn['m:7'].t.match(/\d+$/) || [])[0] == Q.filter(x => rvOf(x).m === 7 && x.pnl < 0).length, v.btn['m:7']);
  await pg.click('[data-flt="reset"]'); await settle();
  await checkSet('сброс', () => true);
  for (const k of ['stop', 'rt', 'trail', 'take']) {
    if (!(await pg.$(`[data-flt="x"] button[data-v="${k}"]`))) { ok(`выход ${k}: кнопка`, !Q.some(x => rvOf(x).xk === k)); continue; }
    await pg.click(`[data-flt="x"] button[data-v="${k}"]`); await settle();
    await checkSet('выход ' + k, x => rvOf(x).xk === k);
  }
  await pg.click('[data-flt="x"] button[data-v=""]'); await settle();
  for (const c of ['S1', 'R2', '+']) {
    await pg.selectOption('select[data-flt="c"]', c); await settle();
    await checkSet('класс ' + c, x => (rvOf(x).cls || '+') === c);
  }
  await pg.selectOption('select[data-flt="c"]', ''); await settle();
  const sym = Q[0].sym.replace(/USDT$/, '');
  await pg.fill('input[data-flt="q"]', sym.toLowerCase()); await settle();
  await checkSet('монета ' + sym, x => x.sym.includes(sym));
  await pg.fill('input[data-flt="q"]', ''); await settle();
  // сочетание: сентябрь + rt
  await pg.click('[data-flt="m"] button[data-v="9"]'); await pg.click('[data-flt="x"] button[data-v="rt"]'); await settle();
  await checkSet('сентябрь + rt', x => rvOf(x).m === 9 && rvOf(x).xk === 'rt');
  await pg.screenshot({path: `${out}/q${W}-filtered.png`, fullPage: false});
  await pg.click('[data-flt="reset"]'); await settle();
  // открытая сделка: полный текст над графиком
  const r0 = pg.locator('[data-trt] tbody tr[data-i]').nth(3), i0 = +(await r0.getAttribute('data-i'));
  await r0.click();
  await pg.waitForSelector('#tr-detail [data-f="rv-text"]', {timeout: 20000});
  const dt = await pg.$eval('#tr-detail [data-f="rv-text"]', e => e.textContent);
  ok('открытая сделка: полный текст «Разбора»', dt.includes(RV.trades[String(i0)].t), {i0, dt: dt.slice(0, 120)});
  ok('хеш открытой сделки', (await view()).hash === `#trades/q3/0/${i0}`);
  await pg.waitForSelector('#tr-detail [data-f="fills"]', {timeout: 20000});
  const above = await pg.evaluate(() => { const a = document.querySelector('#tr-detail [data-f="rv-text"]').getBoundingClientRect(), c = document.querySelector('#tr-detail canvas, #tr-detail [data-f="chart"]'); return c ? a.bottom <= c.getBoundingClientRect().top + 1 : null; });
  ok('текст над графиком', above === true, above);
  await pg.screenshot({path: `${out}/q${W}-open.png`, fullPage: false});
  // d30
  await pg.click('#tr-per button[data-per="d30"]');
  await pg.waitForFunction(() => location.hash === '#trades/d30/0' && document.querySelectorAll('[data-trt] tbody tr[data-i]').length > 0 && !document.querySelector('[data-trt] tbody tr[data-rv]'), null, {timeout: 20000});
  v = await view();
  const dAll = D.reduce((z, x) => z + x.pnl * SC, 0);
  ok('d30: без «Разбора», все строки, Σ == index.json × 3', v.rows.length === D.length && v.n === D.length && near(v.sum, dAll) && !v.rows.some(r => r.rv), {rows: v.rows.length, n: v.n, sum: v.sum, want: [D.length, dAll]});
  ok('d30: подписи вкладок', v.per[0].t === lab(D) && v.per[1].t === lab(Q) && v.per[0].sel, v.per.map(p => p.t));
  await pg.click('[data-flt="s"] button[data-v="+"]'); await settle();
  v = await view();
  const dp = D.filter(x => x.pnl >= 0);
  ok('d30: фильтр «+»', v.n === dp.length && v.rows.length === dp.length && near(v.sum, dp.reduce((z, x) => z + x.pnl * SC, 0)), {n: v.n, want: dp.length});
  ok('d30: класса нет', !(await pg.$('select[data-flt="c"]')));
  await pg.click('#tr-per button[data-per="q3"]');
  await pg.waitForSelector('[data-trt] tbody tr[data-rv]', {timeout: 20000});
  v = await view();
  ok('назад на q3: фильтры сброшены, 135', v.n === 135 && v.rows.length === 135 && v.hash === '#trades/q3/0', {n: v.n, hash: v.hash});
  await pg.screenshot({path: `${out}/q${W}-q3.png`, fullPage: false});
  ok('нет ошибок консоли', errs.length === 0, errs.slice(0, 3));
  await b.close();
  fs.writeFileSync(`${out}/q${W}.json`, JSON.stringify(res, null, 1));
  console.log(`ИТОГ tk805 ${W}: ${res.filter(x => x.ok).length}/${res.length}`);
  process.exit(res.every(x => x.ok) ? 0 : 1);
})().catch(e => { console.error(e); process.exit(2); });
