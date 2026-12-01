// П-42 TK-802 (В-238): клик-тест «позиция 1 500 $ (маржа 500 $ × плечо 3)» — $ страницы = $ движка × 3, % — от маржи 500 $, компаундинг от депозита 500 $.
// VPS София (node18, playwright-core), НЕ на ПК владельца. Запуск:
//   PW=/root/arb-settings-test/node_modules/playwright-core CHROME=/usr/bin/google-chrome node tk802_check.js <url> <каталог выхода> <ширина> [<каталог подмены>]
// <каталог подмены> (до выкладки): index.html и trades-app/* берутся оттуда, данные — с живой страницы.
// Проверки: window.P42_POS; «Сделки» — Σ «Все кластеры» = Σ pnl index.json × 3, P&L сделки и «Исполнения» сходятся; «Эквити» — Сумма = Σ прогона × 3, Просадка % = $ / 500,
// Компаунд % = счёт от 500 $ по суткам; «Конструктор» — Σ полосы = summary.sum × 3, % = / 500; «Конфиг» — строка «позиция» 1500 $; подписи с «позиция 1 500 $»; нет ошибок консоли.
const {chromium} = require(process.env.PW || 'playwright-core');
const fs = require('fs');
const path = require('path');
const [url, out, widthArg, over] = process.argv.slice(2);
const W = +(widthArg || 1280), H = W <= 640 ? 800 : 900;
fs.mkdirSync(out, {recursive: true});
const res = [];
const ok = (name, cond, info) => { res.push({name, ok: !!cond, info}); console.log((cond ? 'PASS ' : 'FAIL ') + name + (info != null ? ' — ' + JSON.stringify(info).slice(0, 300) : '')); };
const val = s => +String(s).replace(/\s/g, '').replace('−', '-').replace(',', '.').replace(/[^0-9.+-]/g, '');
const LABEL = 'позиция 1 500 $ (маржа 500 $ × плечо 3)', SC = 3, MG = 500;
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
  await pg.goto(base + '#trades', {waitUntil: 'networkidle'});
  const pos = await pg.evaluate(() => window.P42_POS);
  ok('window.P42_POS: 1500 / 500 / ×3', pos && pos.pos === 1500 && pos.margin === 500 && pos.scale === 3 && pos.label === LABEL, pos);
  // «Сделки»
  const idx = await get('data/trades/index.json'), pi = idx.cols.indexOf('pnl'), eng = idx.trades.reduce((s, a) => s + a[pi], 0);
  await pg.waitForSelector('[data-trs] tr[data-cl="0"] [data-f="sum"]', {timeout: 20000});
  const trSum = val(await pg.textContent('[data-trs] tr[data-cl="0"] [data-f="sum"]'));
  ok('«Сделки»: Σ всех = Σ движка × 3', Math.abs(trSum - eng * SC) <= 0.011, {page: trSum, engine: eng, x3: eng * SC});
  ok('«Сделки»: подпись', (await pg.textContent('#tr-sub')).includes(LABEL));
  const row = pg.locator('[data-trt] tbody tr[data-i]').first(), i = +(await row.getAttribute('data-i'));
  const rpnl = idx.trades.find(a => a[0] === i)[pi];
  ok('«Сделки»: $ строки = pnl × 3', Math.abs(val(await row.locator('[data-f="pnl"]').textContent()) - rpnl * SC) <= 0.011, {i, page: await row.locator('[data-f="pnl"]').textContent(), engine: rpnl});
  await row.click();
  await pg.waitForSelector('[data-f="fills"]', {timeout: 20000});
  const fl = await pg.$eval('[data-f="fills"]', e => [e.dataset.ok, +e.dataset.sum]);
  ok('«Исполнения»: Σ частей = P&L сделки × 3', fl[0] === '1' && Math.abs(fl[1] - rpnl * SC) <= 0.03, {fl, x3: rpnl * SC});
  const tile = await pg.$$eval('[data-f="metrics"] [data-f="pnl"] [data-v]', a => a.map(x => x.textContent));
  ok('плитка P&L: $ × 3 и % от 500 $', Math.abs(val(tile[0]) - rpnl * SC) <= 0.011 && Math.abs(val(tile[1]) - rpnl * SC / MG * 100) <= 0.011, {tile});
  await pg.screenshot({path: `${out}/p${W}-trades.png`});
  // «Эквити»
  await pg.click('#toptabs button[data-tab="equity"]');
  await pg.waitForSelector('#eq-view table[data-vtable] tr[data-line]', {timeout: 20000});
  const lst = await get('data/equity/runs.json'), tag = await pg.$eval('#eq-view tr[data-line]', e => e.dataset.line);
  const r = await get('data/equity/runs/' + tag + '.json');
  const S = new Array(r.days).fill(0); r.d.forEach((d, k) => { S[d] += r.v[k] * SC; });
  let c = 0, pk = 0, dd = 0, acc = MG; S.forEach(x => { c += x; pk = Math.max(pk, c); dd = Math.max(dd, pk - c); acc *= 1 + x / MG; });
  const cell = f => pg.$eval(`#eq-view tr[data-line="${tag}"] td[data-f="${f}"]`, e => +e.dataset.v);
  const eq = {sum: await cell('sum'), sump: await cell('sump'), comp: await cell('comp'), dd: await cell('dd'), ddp: await cell('ddp')};
  ok('«Эквити»: Сумма = Σ прогона × 3', Math.abs(eq.sum - r.sum * SC) < 1e-6, {tag, eq, engine: r.sum, of: lst.length});
  ok('«Эквити»: Сумма % = / 500', Math.abs(eq.sump - r.sum * SC / MG * 100) < 1e-6);
  ok('«Эквити»: просадка $ и % от 500 $', Math.abs(eq.dd - dd) < 1e-6 && Math.abs(eq.ddp - dd / MG * 100) < 1e-6, {dd});
  ok('«Эквити»: компаунд от депозита 500 $', Math.abs(eq.comp - (acc / MG - 1) * 100) < 1e-6, {want: (acc / MG - 1) * 100});
  const fin = await pg.$eval(`#eq-view path[data-chart="var.${tag}.simple"]`, e => +e.dataset.final), finc = await pg.$eval(`#eq-view path[data-chart="var.${tag}"]`, e => +e.dataset.final);
  ok('«Эквити»: линия без реинвеста = Σ × 3, сплошная = компаунд', Math.abs(fin - r.sum * SC) < 1e-6 && Math.abs(finc - (acc - MG)) < 1e-6, {fin, finc, comp$: acc - MG});
  ok('«Эквити»: ось % справа', (await pg.$$('#eq-view svg text[data-pct]')).length >= 3);
  ok('«Эквити»: подпись', (await pg.textContent('#eq-sub')).includes(LABEL));
  await pg.screenshot({path: `${out}/p${W}-equity.png`, fullPage: true});
  // «Конструктор»
  const live = await get('api/ctor/live');
  await pg.click('#toptabs button[data-tab="ctor"]');
  await pg.waitForSelector('[data-cell="sum"] .v', {timeout: 30000});
  const cs = await pg.textContent('[data-cell="sum"] .v'), cl = await pg.textContent('[data-cell="sum"] .l');
  const m = /^([^$]+)\$\s*([^%]+)%/.exec(cs.replace(/ /g, ' '));
  ok('«Конструктор»: Σ = summary.sum × 3, % от 500 $', m && Math.abs(val(m[1]) - live.summary.sum * SC) <= 0.011 && Math.abs(val(m[2]) - live.summary.sum * SC / MG * 100) <= 0.051, {cs, engine: live.summary.sum});
  ok('«Конструктор»: подпись Σ', /позиция 1 500 \$ · % от маржи 500 \$/.test(cl), cl);
  await pg.screenshot({path: `${out}/p${W}-ctor.png`});
  // «Конфиг»
  await pg.goto(base + '#config', {waitUntil: 'networkidle'});
  await pg.waitForSelector('#config .cf-t tr', {timeout: 15000});
  const pr = await pg.$eval('#config tr[data-key="позиция"] .cf-val', e => e.textContent).catch(() => null);
  ok('«Конфиг»: позиция 1500 $ (данные — eq_config.py publish)', /^1500 \$$/.test(pr || ''), pr);
  ok('нет ошибок консоли', errs.length === 0, errs.slice(0, 3));
  await b.close();
  fs.writeFileSync(`${out}/p${W}.json`, JSON.stringify(res, null, 1));
  console.log(`ИТОГ tk802 ${W}: ${res.filter(x => x.ok).length}/${res.length}`);
  process.exit(res.every(x => x.ok) ? 0 : 1);
})().catch(e => { console.error(e); process.exit(2); });
