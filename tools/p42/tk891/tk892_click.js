// TK-892: click test — «Сделки» shows only c5n (one pill), «Эквити» picker = c5n only, month / period selection of «Эквити» against an independent recount from data/trades-c5n/index.json ($ = engine × 5, by UTC day of ENTRY)
//   PW=/root/arb-settings-test/node_modules/playwright-core CHROME=/usr/bin/google-chrome node tk892_click.js <page url> <out dir> [width=1280]
const {chromium} = require(process.env.PW || 'playwright-core');
const fs = require('fs');
const [url, out, widthArg] = process.argv.slice(2);
const W = +(widthArg || 1280), H = W <= 640 ? 800 : 900;
fs.mkdirSync(out, {recursive: true});
const base = url.split('#')[0];
let checks = 0; const fails = [], errs = [];
const ok = (c, m) => { checks++; if (!c) { fails.push(m); console.error('FAIL ' + m); } else console.log('ok ' + m); };
const val = s => +String(s).replace(/\s/g, '').replace('−', '-').replace(',', '.').replace(/[^0-9.+-]/g, '');
const DAY = 864e5;
function recount(trades, I, pred, idx = globalThis.IDX) {      // independent: trades whose ENTRY day passes pred(dayMs); $ = engine × 5
  const sel = trades.filter(t => pred(Math.floor(t[I('entry_ms')] / DAY) * DAY));
  const v = sel.map(t => t[I('pnl')] * 5), n = v.length, sum = v.reduce((a, b) => a + b, 0);
  const days = new Map(); sel.forEach((t, i) => { const d = Math.floor(t[I('entry_ms')] / DAY); days.set(d, (days.get(d) || 0) + v[i]); });
  const ds = [...days.keys()].sort((a, b) => a - b); let acc = 500; ds.forEach(d => { acc *= 1 + days.get(d) / 500; });
  const dayList = []; if (sel.length) { const w0 = Date.parse(idx.lo) / DAY, w1 = Date.parse(idx.live_hi && idx.live_hi > idx.hi ? idx.live_hi : idx.hi) / DAY; for (let d = w0; d <= w1; d++) if (pred(d * DAY)) dayList.push(d); }
  // metrics over the SELECTED calendar days of the run window (days without trades count as 0, like the whole-year line)
  let c = 0, pk = 0, dd = 0, hiC = 0, last = -1, gap = 0; const SD = dayList.map(d => days.get(d) || 0);
  SD.forEach((x, i) => { c += x; pk = Math.max(pk, c); dd = Math.max(dd, pk - c); if (c > hiC + 1e-9) { gap = Math.max(gap, i - last); last = i; hiC = c; } }); gap = Math.max(gap, SD.length - 1 - last);
  const mean = SD.reduce((a, b) => a + b, 0) / SD.length, sd = Math.sqrt(SD.reduce((a, x) => a + (x - mean) * (x - mean), 0) / (SD.length - 1)), sharpe = sd > 0 ? mean / sd * Math.sqrt(365) : null;
  const stops = sel.filter(t => t[I('kind')] === 'stop'), w = v.filter(x => x > 0), l = v.filter(x => x < 0);
  return {dd, gap, sharpe, n, sum, comp: (acc / 500 - 1) * 100, stops: stops.length, stopSum: stops.reduce((a, t) => a + t[I('pnl')] * 5, 0), w: w.length, l: l.length, wAvg: w.length ? w.reduce((a, b) => a + b, 0) / w.length : 0, lAvg: l.length ? l.reduce((a, b) => a + b, 0) / l.length : 0};
}
(async () => {
  const b = await chromium.launch({executablePath: process.env.CHROME, args: ['--no-sandbox']});
  const ctx = await b.newContext({viewport: {width: W, height: H}});
  const p = await ctx.newPage();
  p.on('pageerror', e => errs.push('pageerror: ' + e.message));
  p.on('console', m => { if (m.type() === 'error') errs.push('console: ' + m.text()); });
  p.on('requestfailed', r => errs.push('requestfailed: ' + r.url()));
  p.on('response', r => { if (r.status() >= 400) errs.push('HTTP ' + r.status() + ' ' + r.url()); });
  const idx = globalThis.IDX = await (await ctx.request.get(base + "data/trades-c5n/index.json")).json();
  const I = k => idx.cols.indexOf(k), T = idx.trades, ms = (y, m, d) => Date.UTC(y, m - 1, d);
  const rj = await (await ctx.request.get(base + 'data/equity/runs.json')).json();
  ok(rj.length === 1 && rj[0].tag === 'c5n', `runs.json = only c5n (${rj.map(x => x.tag)})`);
  // «Сделки»
  await p.goto(url.split('#')[0] + '#trades', {waitUntil: 'networkidle'}); await p.waitForSelector('[data-trt] tbody tr');
  const tabs = await p.$$eval('#tr-strategy optgroup:last-child option', t => t.map(x => x.textContent));
  ok(tabs.length === 1 && /^База \+ ночь \+ перегретая · 2,5 % · плечо 5 · 01\.01–\d\d\.\d\d · \d+$/.test(tabs[0]), `«Сделки» tabs: ${JSON.stringify(tabs)}`);
  ok(await p.$$eval('[data-trt] tbody tr', r => r.length) === T.length, `«Сделки» rows = index ${T.length}`);
  await p.goto(url.split('#')[0] + '#trades/b25/0', {waitUntil: 'networkidle'}); await p.waitForSelector('[data-trt] tbody tr');
  ok((await p.$$eval('#tr-strategy optgroup:last-child option', t => t.map(x => x.textContent))).length === 1, '«Сделки» stale hash #trades/b25 → still one tab');
  await p.screenshot({path: `${out}/tk892-trades-${W}.png`});
  // «Эквити»
  await p.goto(url.split('#')[0] + '#equity', {waitUntil: 'networkidle'}); await p.waitForSelector('[data-selstats]');
  const pick = await p.$$eval('[data-pick=runs] [role=tab]', t => t.map(x => x.innerText));
  ok(pick.length === 1 && pick[0].startsWith('База + ночь + перегретая'), `«Эквити» picker: ${JSON.stringify(pick)}`);
  const pills = await p.$$eval('[data-pick=period] .tabs [role=tab]', t => t.map(x => x.innerText));
  ok(pills.join(',') === 'Весь год,Янв,Фев,Мар,Апр,Май,Июн,Июл,Авг,Сен,Окт,Ноя,Дек', `period pills: ${pills.join(',')}`);
  const read = async () => {
    const st = await p.$eval('[data-selstats]', e => e.innerText.replace(/\s+/g, ' ')), row = await p.$eval('[data-vtable] tbody tr', tr => Object.fromEntries([...tr.querySelectorAll('[data-f]')].map(td => [td.dataset.f, td.dataset.v])));
    const fin = await p.$$eval('[data-chart="var.c5n"],[data-chart="var.c5n.simple"]', e => e.map(x => +x.dataset.final));
    return {st, row, fin, hash: await p.evaluate(() => location.hash), sub: await p.textContent('#eq-sub'), over: await p.evaluate(() => document.documentElement.scrollWidth > innerWidth + 1)};
  };
  const check = async (name, exp) => {
    await p.waitForTimeout(250);
    const r = await read(), n = +r.row.n, sum = +r.row.sum;
    ok(n === exp.n, `${name}: n ${n} = ${exp.n}`);
    ok(Math.abs(sum - exp.sum) < 0.01, `${name}: Σ ${sum.toFixed(2)} = ${exp.sum.toFixed(2)}`);
    ok(Math.abs(+r.row.comp - exp.comp) < 0.05, `${name}: compounding ${(+r.row.comp).toFixed(2)} % = ${exp.comp.toFixed(2)} %`);
    ok(r.fin.length === 2 && Math.abs(r.fin[0] - exp.sum) < 0.01 || Math.abs(r.fin[1] - exp.sum) < 0.01, `${name}: line ends ${r.fin.map(x => x.toFixed(2))}`);
    ok(r.st.includes('сделок ' + String(n).replace(/\B(?=(\d{3})+(?!\d))/g, ' ')) && r.st.includes(`прибыльных ${exp.w} ·`) && r.st.includes(`убыточных ${exp.l} ·`) && r.st.includes(`стопов ${exp.stops} ·`), `${name}: stats line «${r.st}»`);
    ok(Math.abs(val((r.st.match(/стопов \d+ · ([^$]+)\$/) || [])[1]) - exp.stopSum) < 0.011, `${name}: stops Σ = ${exp.stopSum.toFixed(2)}`);
    ok(r.st.includes('просадка ' + exp.dd.toFixed(2).replace('.', ',') + ' $') && r.st.includes('перехай ' + exp.gap + ' сут.') && (exp.sharpe == null || r.st.includes('Шарп ' + exp.sharpe.toFixed(2).replace('.', ',').replace('-', '−'))), `${name}: dd ${exp.dd.toFixed(2)} gap ${exp.gap} Sharpe ${exp.sharpe && exp.sharpe.toFixed(2)} in the line`);
    ok(!r.over, `${name}: no horizontal overflow`);
    return r;
  };
  const all = recount(T, I, () => true);
  ok(all.n === 329 || all.n > 329, `index n ${all.n}`);
  await check('whole year (default)', all);
  const click = async s => { await p.click(`[data-pick=period] [data-sel=${s}]`); await p.waitForTimeout(300); };
  await click('m03');
  const m3 = recount(T, I, d => d >= ms(2026, 3, 1) && d < ms(2026, 4, 1));
  let r = await check('March', m3); ok(r.hash.includes('?m=03'), `hash ${r.hash}`);
  ok(await p.$eval('[data-sel=m03]', e => e.getAttribute('aria-selected')) === 'true' && await p.$eval('[data-sel=all]', e => e.getAttribute('aria-selected')) === 'false', 'March pill selected');
  await p.screenshot({path: `${out}/tk892-equity-march-${W}.png`});
  await click('m04');
  const m34 = recount(T, I, d => d >= ms(2026, 3, 1) && d < ms(2026, 5, 1));
  r = await check('March + April', m34); ok(r.hash.includes('?m=03,04'), `hash ${r.hash}`);
  await click('m06');
  const m346 = recount(T, I, d => (d >= ms(2026, 3, 1) && d < ms(2026, 5, 1)) || (d >= ms(2026, 6, 1) && d < ms(2026, 7, 1)));
  r = await check('March + April + June (gap May)', m346);
  await p.screenshot({path: `${out}/tk892-equity-gap-${W}.png`});
  await click('m06'); await click('m04'); await click('m03');
  r = await check('all months off = whole year', all); ok(!r.hash.includes('?'), `hash clean ${r.hash}`);
  // custom period
  await click('m05');
  await p.fill('[data-pick=period] [data-sel=from]', '2026-02-27'); await p.waitForTimeout(300);
  await p.fill('[data-pick=period] [data-sel=to]', '2026-04-02'); await p.waitForTimeout(300);
  const cp = recount(T, I, d => d >= ms(2026, 2, 27) && d <= ms(2026, 4, 2));
  r = await check('period 27.02–02.04', cp); ok(r.hash.includes('from=2026-02-27') && r.hash.includes('to=2026-04-02'), `hash ${r.hash}`);
  ok(r.sub.includes('27.02–02.04'), `subtitle «${r.sub}»`);
  ok(await p.$eval('[data-sel=m05]', e => e.getAttribute('aria-selected')) === 'false', 'months cleared while a period is set');
  await p.screenshot({path: `${out}/tk892-equity-period-${W}.png`});
  // reopen by link
  await p.goto(base + '#equity/c5n?from=2026-02-27&to=2026-04-02', {waitUntil: 'networkidle'}); await p.reload({waitUntil: 'networkidle'}); await p.waitForSelector('[data-selstats]');
  await check('link ?from&to reopens', cp);
  await p.goto(base + '#equity/c5n?m=03,04', {waitUntil: 'networkidle'}); await p.reload({waitUntil: 'networkidle'}); await p.waitForSelector('[data-selstats]');
  await check('link ?m=03,04 reopens', m34);
  await click('all');
  r = await check('«Весь год» = current numbers', all); ok(Math.abs(+r.row.sum - 1107.90) < 0.05 || +r.row.n > 329, `whole year Σ ${(+r.row.sum).toFixed(2)} n ${r.row.n} (329 / +1 107,90 at the brief)`);
  await p.screenshot({path: `${out}/tk892-equity-all-${W}.png`});
  // empty month
  await click('m12'); const e = await p.$eval('[data-selstats]', x => x.innerText); console.log('Dec stats:', e.replace(/\s+/g, ' '));
  ok(errs.length === 0, `no JS errors / failed requests (${errs.slice(0, 5).join(' | ')})`);
  console.log(`${checks - fails.length} / ${checks} ok, ${fails.length} fail`);
  await b.close(); process.exit(fails.length ? 1 : 0);
})();
