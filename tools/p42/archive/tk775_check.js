// П-42 TK-775: клик-тест переключателей правил входа «Сделок» — VPS София (node18, playwright-core), НЕ на ПК владельца.
// Запуск: PW=/root/arb-settings-test/node_modules/playwright-core CHROME=/usr/bin/google-chrome node tk775_check.js <url страницы> <каталог выхода> <ожидания JSON> [ширина]
//   ожидания: {"live": [n, sum], "cases": [{"fw":..,"fx":..,"ra":..,"raw":..,"fq":..,"n":..,"sum":..}, …]} — числа движка (прогоны review_loop.sh на тех же ключах)
// Делает: #trades → строка переключателей на месте, итог = набор прогона; каждое значение переключателей вводится в поля → итог, таблица сделок, линия эквити — как у движка, время пересчёта;
// «как в прогоне» возвращает набор; без горизонтальной прокрутки, консоль чистая.
const {chromium} = require(process.env.PW || 'playwright-core');
const fs = require('fs');
const [url, out, expArg, widthArg] = process.argv.slice(2);
const E = JSON.parse(expArg), W = +(widthArg || 1280);
fs.mkdirSync(out, {recursive: true});
const bad = [];
const ok = (c, m) => { if (!c) { bad.push(m); console.log('✗ ' + m); } else console.log('✓ ' + m); };
const n = s => +String(s).replace(/[−–]/g, '-').replace(/\s/g, '').replace(',', '.').replace(/[^0-9.\-]/g, '') || 0;

(async () => {
  const br = await chromium.launch({executablePath: process.env.CHROME || '/usr/bin/google-chrome', args: ['--no-sandbox']});
  const pg = await br.newPage({viewport: {width: W, height: 900}});
  const errs = [];
  pg.on('console', m => { if (m.type() === 'error') errs.push(m.text()); });
  pg.on('pageerror', e => errs.push(String(e)));
  await pg.goto(url.split('#')[0] + '#trades', {waitUntil: 'networkidle'});
  await pg.waitForSelector('[data-f=sw]', {timeout: 30000});
  const sum = async () => { const t = await pg.locator('[data-f=sw-sum] b').allInnerTexts(); return [n(t[0]), n(t[1])]; };
  const rowsN = async () => pg.locator('[data-trt] tbody tr').count();
  let [a, s] = await sum();
  ok(a === E.live[0] && Math.abs(s - E.live[1]) < 0.006, `значения прогона: ${a} сд. ${s} $ = движок ${E.live[0]} / ${E.live[1]}`);
  ok(await rowsN() === E.live[0], `таблица сделок: ${await rowsN()} строк`);
  await pg.screenshot({path: `${out}/sw-live-${W}.png`, fullPage: false});
  const setNum = async (k, v) => { const el = pg.locator(`[data-sw=${k}]`); await el.fill(v ? String(v) : ''); };
  for (const c of E.cases) {
    const t0 = Date.now();
    await setNum('fw', c.fw); await setNum('fx', c.fx); await setNum('fq', c.fq);
    const on = await pg.locator('[data-sw=ra-on]').isChecked();
    if (!!c.ra !== on) await pg.locator('[data-sw=ra-on]').click();
    if (c.ra) { await pg.locator('[data-sw=raw]').selectOption(String(c.raw)); await setNum('ra', c.ra); }
    [a, s] = await sum();
    const ms = Date.now() - t0;
    ok(a === c.n && Math.abs(s - c.sum) < 0.006, `fw ${c.fw} fx ${c.fx} ra ${c.ra}/${c.raw} fq ${c.fq}: ${a} сд. ${s} $ = движок ${c.n} / ${c.sum} (${ms} мс на ввод)`);
    ok(await rowsN() === c.n, `  таблица: ${await rowsN()} строк`);
    ok(await pg.locator('[data-f=sw-eq] polyline').count() >= (c.n ? 1 : 0), '  линия эквити на месте');
  }
  await pg.screenshot({path: `${out}/sw-case-${W}.png`, fullPage: false});
  await pg.locator('[data-sw=reset]').click();
  [a, s] = await sum();
  ok(a === E.live[0] && Math.abs(s - E.live[1]) < 0.006, `«как в прогоне»: ${a} сд. ${s} $`);
  const sw = await pg.evaluate(() => document.documentElement.scrollWidth - document.documentElement.clientWidth);
  ok(sw <= 0, `без горизонтальной прокрутки (${sw})`);
  ok(!errs.length, `консоль чистая${errs.length ? ': ' + errs.slice(0, 3).join(' | ') : ''}`);
  await br.close();
  console.log(bad.length ? `КЛИК-ТЕСТ: FAIL (${bad.length})` : 'КЛИК-ТЕСТ: PASS');
  process.exit(bad.length ? 1 : 0);
})().catch(e => { console.error(e); process.exit(2); });
