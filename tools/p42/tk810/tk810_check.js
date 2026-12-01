// П-42 TK-810: клик-тест «Сделки» :8090 — линия «выход (ср.)» на графике = цена выхода по исполнениям (fill_px.py), число и Σ сделок не изменились.
// VPS София (node18, playwright-core), НЕ на ПК владельца:
//   PW=/root/arb-settings-test/node_modules/playwright-core CHROME=/usr/bin/google-chrome node tk810_check.js <url> <каталог выхода> <ширина> [<dist приложения>]
// <dist приложения> (до выкладки publish.sh): trades-app/* берутся оттуда (сборка trades-app/build.sh), страница и данные — живые.
// Линия безубытка проверяется с <dist приложения> или BE=1 (после выкладки приложения publish.sh).
// Безубыток (столбец `be`): Σ usd_части · (1 − x / вход части) = комиссии; комиссии — из прежнего be_px (вход × (1 − комиссии / 500 $)).
// Ожидаемые цены — из журнала заявок q3-tk805 (wa/7450001-orders.csv, события fill): Σ монет × цена / Σ монет, монеты = size_u / цена входа своей части.
const {chromium} = require(process.env.PW || 'playwright-core');
const fs = require('fs');
const path = require('path');
const [url, out, widthArg, over] = process.argv.slice(2);
const W = +(widthArg || 1280), H = W <= 640 ? 800 : 900;
fs.mkdirSync(out, {recursive: true});
const res = [];
const ok = (name, cond, info) => { res.push({name, ok: !!cond, info}); console.log((cond ? 'PASS ' : 'FAIL ') + name + (info != null ? ' — ' + JSON.stringify(info).slice(0, 300) : '')); };
const near = (a, b, rel = 1e-9) => Math.abs(a - b) <= rel * Math.abs(b) + 5e-9;      // index.json — 8 знаков (tk741_pagedata r(x, 8))
// i → [что, ожидаемая цена выхода, прежняя (вход × (1 − gross / 500)), цены входа вошедших частей (по 250 $)]
const CASES = {
  1007: ['одна часть, тейк + возврат к уровню (OGN)', (15625000 * 0.01788243 + 234375000 * 0.01787178) / 250000000, 0.0179403228082484, [0.0180082]],
  1000: ['две части, возврат к уровню (ALLO)', 0.2510551, 0.25135562060849154, [0.25119488, 0.25059494]],
  1076: ['одна часть, стоп (ETHFI)', 0.63686368, 0.6250511749749657, [0.61323867]],
};
const beWant = (ents, fees) => (ents.length * 250 - fees) / ents.reduce((z, e) => z + 250 / e, 0);
const SUM = {q3: [135, 49.900569], d30: [74, 30.635789]};      // $ движка до правки (index.json до TK-810)
(async () => {
  const b = await chromium.launch(process.env.CHROME ? {executablePath: process.env.CHROME, args: ['--no-sandbox']} : {});
  const ctx = await b.newContext({viewport: {width: W, height: H}});
  const base = url.split('#')[0];
  if (over) await ctx.route(u => new URL(u).pathname.startsWith('/trades-app/'), r => {
    const f = path.join(over, new URL(r.request().url()).pathname.slice('/trades-app/'.length));
    r.fulfill({status: 200, contentType: f.endsWith('.js') ? 'text/javascript' : 'text/css', body: fs.readFileSync(f)});
  });
  const pg = await ctx.newPage();
  const errs = [];
  pg.on('pageerror', e => errs.push(String(e)));
  pg.on('console', m => { if (m.type() === 'error') errs.push(m.text()); });
  const get = async u => (await ctx.request.get(base + u)).json();
  const rowsOf = j => j.trades.map(a => Object.fromEntries(j.cols.map((c, k) => [c, a[k]])));
  for (const [per, dir] of [['q3', 'trades-q3'], ['d30', 'trades']]) {
    const R = rowsOf(await get(`data/${dir}/index.json`));
    const s = R.reduce((z, x) => z + x.pnl, 0);
    ok(`${per}: index.json — сделок ${SUM[per][0]}, Σ $ движка не изменилась`, R.length === SUM[per][0] && Math.abs(s - SUM[per][1]) < 1e-6, {n: R.length, sum: s});
    await pg.goto(base + `#trades/${per}/0`, {waitUntil: 'networkidle'});
    await pg.waitForFunction(() => document.querySelector('[data-f="flt-sum"]') && document.querySelectorAll('[data-trt] tbody tr[data-i]').length > 0, null, {timeout: 30000});
    const v = await pg.evaluate(() => { const e = document.querySelector('[data-f="flt-sum"]'); return {n: +e.dataset.n, sum: +e.dataset.sum, rows: document.querySelectorAll('[data-trt] tbody tr[data-i]').length}; });
    ok(`${per}: страница — ${SUM[per][0]} строк, Σ == ${(SUM[per][1] * 3).toFixed(2)} $ на позицию`, v.n === SUM[per][0] && v.rows === SUM[per][0] && Math.abs(v.sum - SUM[per][1] * 3) < 0.01, v);
    if (per !== 'q3') continue;
    const byI = Object.fromEntries(R.map(x => [x.i, x]));
    for (const [i, [what, want, old, ents]] of Object.entries(CASES)) {
      await pg.goto(base + `#trades/q3/0/${i}`, {waitUntil: 'networkidle'});
      await pg.waitForFunction(() => { const d = window.P42Trades && window.P42Trades.debug(); return d && d.ready && d.lines && d.lines.length; }, null, {timeout: 30000});
      const d = await pg.evaluate(() => window.P42Trades.debug());
      const ex = d.lines.find(l => l.k === 'exit').price, en = d.lines.find(l => l.k === 'entry').price, lv = d.lines.find(l => l.k === 'level').price;
      ok(`№ ${i} ${what}: линия выхода = цена по исполнениям`, near(ex, want) && near(byI[i].exit_px, want) && !near(ex, old, 1e-6),
         {line: ex, want, old, index: byI[i].exit_px, entry: en, lvl: lv, move_pct: +((ex / en - 1) * 100).toFixed(3), old_move_pct: +((old / en - 1) * 100).toFixed(3)});
      const bl = d.lines.find(l => l.k === 'breakeven').price, fees = (1 - byI[i].be_px / byI[i].entry_px) * 500, bw = beWant(ents, fees);
      // допуск 2e-6: комиссии выведены из be_px, округлённого до 8 знаков (у OGN 0,018 — 3e-7 доли цены)
      if (over || process.env.BE) ok(`№ ${i} ${what}: линия безубытка = по вошедшим частям`, near(bl, bw, 2e-6) && near(byI[i].be, bw, 2e-6) && (ents.length > 1 || !near(bl, byI[i].be_px, 1e-6)),
                   {line: bl, want: bw, index_be: byI[i].be, old_be_px: byI[i].be_px, fees, be_move_pct: +((bl / en - 1) * 100).toFixed(4), old_move_pct: +((byI[i].be_px / en - 1) * 100).toFixed(4)});
      await pg.screenshot({path: `${out}/tk810-${W}-${i}.png`, fullPage: false});
    }
  }
  ok('нет ошибок консоли', errs.length === 0, errs.slice(0, 5));
  await b.close();
  const nok = res.filter(r => !r.ok).length;
  console.log(`ИТОГ ${W}: ${res.length - nok}/${res.length}`);
  fs.writeFileSync(`${out}/tk810-${W}.json`, JSON.stringify(res, null, 1));
  process.exit(nok ? 1 : 0);
})().catch(e => { console.error(e); process.exit(2); });
