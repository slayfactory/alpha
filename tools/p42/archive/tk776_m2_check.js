// П-42 TK-776 M2: клик-тест пробных прогонов «Конструктора» (design-776v2 §11, пункты 5 и 7). VPS София (node18, playwright-core), НЕ на ПК владельца и НЕ на :8090.
// Запуск: PW=/root/arb-settings-test/node_modules/playwright-core CHROME=/usr/bin/google-chrome node tk776_m2_check.js <url песочницы> <каталог страницы> <каталог выхода> [<ширина>]
// Песочница: ml_page_server.py ветки на своём порту, CTOR_* — в свой каталог, CTOR_RUNNER — поддельный прогон (те же выходы, что у ctor_run.sh), P42_BIN — поддельный `graph lower`
// (как graph.rs: fa = null — отказ «не того типа»). Прогоны идут по-настоящему через очередь и насос ctor_api.py (systemd-run юнитами rv-run-<метка>).
// 5a: ▶ без правки → прогон → готов; блок «Фильтр по признаку» вкл → выкл (fa = null на странице) → ▶ — тот же прогон из кэша < 2 с (пустые значения не уходят движку) ·
// 5b: правка значения → ▶ → «считает N с из ~E · шаг i из n»; вторая вкладка с другой правкой — «в очереди: 1-й»; готов — полоса итогов = eqStats(data/equity/runs/<метка>.json),
//     подпись — «осн.»; «Сделки» Основного не тронуты (mtime data/trades/index.json); «Сделки» прогона (#trades/<метка>/0) — его сделки ·
// 7: «Сделать основным» → «Сделки» = сделки прогона, «основной <метка>» в командной строке · нет ошибок консоли.
const {chromium} = require(process.env.PW || 'playwright-core');
const fs = require('fs');
const [url, pageDir, out, widthArg] = process.argv.slice(2);
const W = +(widthArg || 1280), H = 1000;
fs.mkdirSync(out, {recursive: true});
const res = [];
const ok = (name, cond, info) => { res.push({name, ok: !!cond, info}); console.log((cond ? 'PASS ' : 'FAIL ') + name + (info != null ? ' — ' + JSON.stringify(info).slice(0, 300) : '')); };
// формат и сводка — как на странице (lib/fmt.ts, Ctor.tsx eqStats)
const num = (v, d = 3, sign = false) => { if (v == null || v !== v) return '—'; const s = Math.abs(v).toFixed(d).replace('.', ','), z = +s.replace(',', '.') === 0; return (v < 0 && !z ? '−' : sign && !z ? '+' : '') + s; };
const ints = n => String(n).replace(/\B(?=(\d{3})+(?!\d))/g, ' ');
function eqStats(e) {
  const day = new Array(e.days).fill(0);
  e.d.forEach((d, i) => { day[d] += e.v[i]; });
  const m = day.reduce((a, b) => a + b, 0) / day.length, sd = Math.sqrt(day.reduce((a, b) => a + (b - m) ** 2, 0) / Math.max(1, day.length - 1));
  let cum = 0, peak = 0, dd = 0, lastHi = e.start_ms, flat = 0;
  e.t.forEach((t, i) => { cum += e.v[i]; if (cum > peak) { flat = Math.max(flat, t - lastHi); peak = cum; lastHi = t; } dd = Math.max(dd, peak - cum); });
  flat = Math.max(flat, e.start_ms + e.days * 864e5 - lastHi);
  return {sharpe: sd > 0 ? (m / sd) * Math.sqrt(365) : null, dd, flat: flat / 864e5};
}
const TIX = pageDir + '/data/trades/index.json';
(async () => {
  const b = await chromium.launch(process.env.CHROME ? {executablePath: process.env.CHROME, args: ['--no-sandbox']} : {});
  const ctx = await b.newContext({viewport: {width: W, height: H}});
  const errs = [];
  const open = async () => {
    const pg = await ctx.newPage();
    pg.on('pageerror', e => errs.push(String(e)));
    pg.on('console', m => { if (m.type() === 'error') errs.push(m.text()); });
    pg.on('dialog', d => d.accept());
    pg.on('response', r => { if (r.status() >= 400 && !/\/api\/ctor\/run$/.test(r.url())) errs.push(r.status() + ' ' + r.url()); });
    await pg.goto(url + '#ctor', {waitUntil: 'networkidle'});
    await pg.waitForSelector('#ctor-root .runb');
    return pg;
  };
  const pg = await open();
  const shot = async (n, p = pg) => { await p.bringToFront(); await p.screenshot({path: `${out}/m2-${W}-${n}.png`, timeout: 15e3}).catch(e => console.log('shot ' + n + ': ' + e.message.split(/\r?\n/)[0])); };      // вкладка — на передний план: у фоновой кадр не рисуется
  const chip = (p, st) => p.locator(`#ctor-root .chip[data-run-state="${st}"]`);
  const done = async (p, ms) => { await chip(p, 'done').waitFor({timeout: ms}); return (await chip(p, 'done').textContent()) || ''; };
  const runTag = async p => (await p.locator('#ctor-root .chip.done a[data-trades]').getAttribute('data-trades')) || '';
  const live0 = fs.statSync(TIX).mtimeMs;

  // 5a: без правки — прогон, затем тот же граф (фильтр по признаку вкл → выкл) — из кэша
  await pg.click('#ctor-root .runb');
  const t1 = await done(pg, 60e3), tagA = await runTag(pg);
  ok('5a ▶ без правки → прогон готов', tagA && /сд\., Σ/.test(t1), {tagA, t1});
  const ft = pg.locator('#ctor-root [data-b="feature"] [data-tg]');
  await ft.click(); await ft.click();
  ok('5a фильтр по признаку вкл → выкл: правок нет', (await pg.locator('#ctor-root [data-changed]').count()) === 0 && (await pg.locator('#ctor-root [data-b="feature"]').getAttribute('data-on')) === '0');
  const tc = Date.now();
  await pg.click('#ctor-root .runb');
  await pg.waitForFunction(a => { const c = document.querySelector('#ctor-root .chip.done'); return c && /из кэша/.test(c.textContent || ''); }, tagA, {timeout: 10e3}).catch(() => {});
  const dc = Date.now() - tc, t2 = (await chip(pg, 'done').textContent().catch(() => '')) || '';
  ok('5a тот же граф → из кэша < 2 с, та же метка', /из кэша/.test(t2) && dc < 2000 && (await runTag(pg)) === tagA, {ms: dc, t2, err: await pg.locator('#ctor-root .chip.err').textContent().catch(() => null)});

  // 5b: правка → прогон с ходом; вторая вкладка — очередь
  const edit = async (p, nth) => {
    const all = p.locator('#ctor-root .blk.sens[data-on="1"] .kv .val'), vs = await all.evaluateAll(xs => xs.map(x => x.getAttribute('data-v') || ''));
    const idx = vs.map((x, i) => (/^-?\d+(,\d+)?$/.test(x) ? i : -1)).filter(i => i >= 0)[nth];
    const v = all.nth(idx), old = vs[idx];
    await v.click();
    const nv = String(+old.replace(',', '.') + 1).replace('.', ',');
    await p.fill('#ctor-root input.vin', nv);
    await p.press('#ctor-root input.vin', 'Enter');
    return [old, nv];
  };
  const e1 = await edit(pg, 0);
  ok('5b правка → «не прогнан»', (await pg.locator('#ctor-root [data-stale]').count()) === 1, e1);
  await pg.click('#ctor-root .runb');
  await chip(pg, 'running').waitFor({timeout: 10e3});
  const pg2 = await open();
  await edit(pg2, 1);
  await pg2.click('#ctor-root .runb');
  await chip(pg2, 'queued').waitFor({timeout: 10e3}).catch(() => {});
  const q = await chip(pg2, 'queued').count() ? [await chip(pg2, 'queued').getAttribute('data-queue'), await chip(pg2, 'queued').textContent()] : null;
  ok('5b вторая вкладка во время прогона → «в очереди: 1-й»', q && q[0] === '1' && /в очереди: 1-й/.test(q[1]), q);
  await shot('queued', pg2);
  await pg.waitForFunction(() => /шаг [1-9]/.test(document.querySelector('#ctor-root .chip[data-run-state="running"]')?.textContent || ''), null, {timeout: 20e3}).catch(() => {});
  const pr = (await chip(pg, 'running').textContent().catch(() => '')) || '';
  ok('5b ход: «считает N с из ~E · шаг i из n»', /считает \d+ с из ~\d+ · шаг [1-9]\d* из \d+/.test(pr), pr);
  await shot('running');
  const t3 = await done(pg, 60e3), tagB = await runTag(pg);
  const eq = await (await ctx.request.get(url + `data/equity/runs/${tagB}.json`)).json(), s = eqStats(eq);
  const want = {n: ints(eq.n), sum: num(eq.sum, 2, true) + ' $', sharpe: num(s.sharpe, 2), dd: num(s.dd, 2) + ' $', flat: num(s.flat, 1) + ' дн'};
  const got = {}, of = {};
  for (const k of Object.keys(want)) { got[k] = (await pg.locator(`#ctor-root [data-cell="${k}"] .v`).textContent() || '').trim(); of[k] = await pg.locator(`#ctor-root [data-cell="${k}"]`).getAttribute('data-of'); }
  ok('5b готов → новая метка, полоса = eqStats(«Эквити» прогона)', tagB && tagB !== tagA && JSON.stringify(got) === JSON.stringify(want) && Object.values(of).every(x => x === tagB), {tagB, got, want, t3});
  ok('5b подпись полосы — «осн.»', /^осн\. /.test((await pg.locator('#ctor-root [data-cell="n"] .b').textContent()) || ''));
  ok('5b «Сделки» Основного не тронуты (mtime)', fs.statSync(TIX).mtimeMs === live0);
  await shot('done');
  await pg.click('#ctor-root .chip.done a[data-trades]');
  await pg.waitForSelector('#tr-run', {timeout: 10e3}).catch(() => {});
  const rcnt = (await pg.locator('#tr-cnt').textContent().catch(() => '')) || '';
  ok('5b «Сделки» прогона: #trades/<метка> — его сделки', (await pg.locator('#tr-run').getAttribute('data-run').catch(() => null)) === tagB && rcnt === `${ints(eq.n)} сделок`, rcnt);
  await pg.goBack();
  await chip(pg, 'done').waitFor({timeout: 5e3});
  await done(pg2, 60e3);
  ok('5b очередь прошла: вторая вкладка — свой прогон', !!(await runTag(pg2)) && (await runTag(pg2)) !== tagB, await runTag(pg2));

  // 7: «Сделать основным»
  await pg.click(`#ctor-root [data-promote="${tagB}"]`);
  await pg.waitForFunction(t => [...document.querySelectorAll('#ctor-root .chip')].some(c => (c.textContent || '').trim() === 'основной ' + t), tagB, {timeout: 15e3}).catch(() => {});
  const badge = await pg.locator('#ctor-root .chip', {hasText: 'основной ' + tagB}).count();
  const ix = JSON.parse(fs.readFileSync(TIX, 'utf8'));
  ok('7 «Сделать основным» → метка «основной» переехала', badge === 1 && (await pg.locator('#ctor-root .vsel').textContent()) === tagB && (await pg.locator('#ctor-root [data-badge="live"]').count()) === 1);
  ok('7 data/trades = сделки прогона', fs.statSync(TIX).mtimeMs !== live0 && ix.trades.length === eq.n, {n: ix.trades.length});
  await shot('promoted');
  const pg3 = await ctx.newPage();
  pg3.on('pageerror', e => errs.push(String(e)));
  await pg3.goto(url + '#trades', {waitUntil: 'networkidle'});
  await pg3.waitForSelector('#tr-cnt', {timeout: 15e3});
  ok('7 «Сделки» показывают прогон', (await pg3.locator('#tr-cnt').textContent()) === `${ints(eq.n)} сделок` && (await pg3.locator('#tr-run').count()) === 0, await pg3.locator('#tr-cnt').textContent());
  ok('10 нет ошибок консоли', errs.length === 0, errs.slice(0, 5));
  fs.writeFileSync(`${out}/m2-${W}.json`, JSON.stringify(res, null, 1));
  await b.close();
  console.log(`${res.filter(x => x.ok).length}/${res.length}`);
  process.exit(res.every(x => x.ok) ? 0 : 1);
})().catch(e => { console.error(e); process.exit(2); });
