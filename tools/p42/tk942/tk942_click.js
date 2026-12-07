// TK-942: click test of «Эквити» with the lines c5n (2026), c5n-2025, c5n-2025-26 — picker, each line alone and together, months / period across years, links; 2026 = recount from data/trades-c5n/index.json, 2025 / 2025-26 = recount from the run json (engine net × lev)
//   PW=/root/arb-settings-test/node_modules/playwright-core CHROME=/usr/bin/google-chrome node tk942_click.js <page url> <out dir> [width=1280]
const {chromium} = require(process.env.PW || 'playwright-core');
const fs = require('fs');
const [url, out, widthArg] = process.argv.slice(2);
const W = +(widthArg || 1280), H = W <= 640 ? 800 : 900;
fs.mkdirSync(out, {recursive: true});
const base = url.split('#')[0];
let checks = 0; const fails = [], errs = [];
const ok = (c, m) => { checks++; if (!c) { fails.push(m); console.error('FAIL ' + m); } else console.log('ok ' + m); };
const val = s => +String(s).replace(/\s/g, '').replace('−', '-').replace(',', '.').replace(/[^0-9.+-]/g, '');
const DAY = 864e5, ms = (y, m, d) => Date.UTC(y, m - 1, d);
// rows: [{e: entry day ms, v: $, s: stop}], window [w0, w1] (day ms); metrics over the SELECTED calendar days of the window (days without trades = 0)
function recount(rows, w0, w1, pred) {
  const sel = rows.filter(x => pred(x.e)), v = sel.map(x => x.v), n = v.length, sum = v.reduce((a, b) => a + b, 0);
  const days = new Map(); sel.forEach(x => days.set(x.e, (days.get(x.e) || 0) + x.v));
  let acc = 500; [...days.keys()].sort((a, b) => a - b).forEach(d => { acc *= 1 + days.get(d) / 500; });
  const dl = []; if (n) for (let d = w0; d <= w1; d += DAY) if (pred(d)) dl.push(d);
  let c = 0, pk = 0, dd = 0, hi = 0, last = -1, gap = 0, nh = 0; const SD = dl.map(d => days.get(d) || 0);
  SD.forEach((x, i) => { c += x; pk = Math.max(pk, c); dd = Math.max(dd, pk - c); if (c > hi + 1e-9) { gap = Math.max(gap, i - last); last = i; hi = c; nh++; } }); gap = Math.max(gap, SD.length - 1 - last);
  const mean = SD.reduce((a, b) => a + b, 0) / SD.length, sd = Math.sqrt(SD.reduce((a, x) => a + (x - mean) * (x - mean), 0) / (SD.length - 1));
  const st = sel.filter(x => x.s), w = v.filter(x => x > 0), l = v.filter(x => x < 0);
  return {n, sum, comp: (acc / 500 - 1) * 100, dd, gap, nh, sharpe: sd > 0 ? mean / sd * Math.sqrt(365) : null, stops: st.length, stopSum: st.reduce((a, x) => a + x.v, 0), w: w.length, l: l.length, small: sel.filter(x => !x.s && x.v < 0).length};
}
(async () => {
  const b = await chromium.launch({executablePath: process.env.CHROME, args: ['--no-sandbox']});
  const ctx = await b.newContext({viewport: {width: W, height: H}});
  const p = await ctx.newPage();
  p.on('pageerror', e => errs.push('pageerror: ' + e.message));
  p.on('console', m => { if (m.type() === 'error') errs.push('console: ' + m.text()); });
  p.on('requestfailed', r => errs.push('requestfailed: ' + r.url()));
  p.on('response', r => { if (r.status() >= 400) errs.push('HTTP ' + r.status() + ' ' + r.url()); });
  const get = async u => (await ctx.request.get(base + u)).json();
  const idx = await get('data/trades-c5n/index.json'), I = k => idx.cols.indexOf(k);
  const R26 = idx.trades.map(t => ({e: Math.floor(t[I('entry_ms')] / DAY) * DAY, v: t[I('pnl')] * 5, s: t[I('kind')] === 'stop'}));
  const W26 = [Date.parse(idx.lo), Date.parse(idx.live_hi && idx.live_hi > idx.hi ? idx.live_hi : idx.hi)];
  const rj = await get('data/equity/runs.json');
  ok(rj.map(x => x.tag).join(',') === 'c5n,c5n-2025,c5n-2025-26', `runs.json order ${rj.map(x => x.tag)}`);
  const J = {}; for (const t of ['c5n-2025', 'c5n-2025-26', 'c5n']) J[t] = await get('data/equity/runs/' + t + '.json');
  const fromJ = r => r.t.map((x, i) => ({e: r.start_ms + r.d[i] * DAY, v: r.v[i] * r.lev, s: !!r.s[i]}));
  const R25 = fromJ(J['c5n-2025']), W25 = [ms(2025, 1, 1), ms(2025, 12, 31)], RB = fromJ(J['c5n-2025-26']), WB = [ms(2025, 1, 1), J['c5n-2025-26'].start_ms + (J['c5n-2025-26'].days - 1) * DAY];
  const r26j = recount(fromJ(J.c5n), W26[0], W26[1], () => true), r26 = recount(R26, W26[0], W26[1], () => true);
  ok(r26j.n === r26.n && Math.abs(r26j.sum - r26.sum) < 0.01, `2026 json = index (${r26j.n} / ${r26.sum.toFixed(2)})`);
  ok(RB.length === R25.length + r26.n && Math.abs(recount(RB, WB[0], WB[1], () => true).sum - recount(R25, W25[0], W25[1], () => true).sum - r26.sum) < 0.01, '2025-26 = 2025 + 2026 (n, Σ)');
  const read = async tag => {
    await p.waitForTimeout(300);
    const st = await p.$eval(`[data-selstats="${tag}"]`, e => e.innerText.replace(/\s+/g, ' ')), row = await p.$eval(`[data-vtable] tbody tr[data-line="${tag}"]`, tr => Object.fromEntries([...tr.querySelectorAll('[data-f]')].map(td => [td.dataset.f, td.dataset.v])));
    const fin = await p.$$eval(`[data-chart="var.${tag}"],[data-chart="var.${tag}.simple"]`, e => e.map(x => +x.dataset.final));
    return {st, row, fin, hash: await p.evaluate(() => location.hash), sub: await p.textContent('#eq-sub'), over: await p.evaluate(() => document.documentElement.scrollWidth > innerWidth + 1),
      xt: await p.$$eval('svg text', t => t.map(x => x.textContent).filter(s => /^\d\d\.\d\d(\.\d\d)?$/.test(s)))};
  };
  const check = async (name, tag, exp) => {
    const r = await read(tag), n = +r.row.n, sum = +r.row.sum;
    ok(n === exp.n, `${name}: n ${n} = ${exp.n}`);
    ok(Math.abs(sum - exp.sum) < 0.01, `${name}: Σ ${sum.toFixed(2)} = ${exp.sum.toFixed(2)}`);
    ok(Math.abs(+r.row.comp - exp.comp) < 0.05, `${name}: compounding ${(+r.row.comp).toFixed(2)} % = ${exp.comp.toFixed(2)} %`);
    ok(r.fin.length === 2 && r.fin.some(x => Math.abs(x - exp.sum) < 0.01), `${name}: line ends ${r.fin.map(x => x.toFixed(2))}`);
    ok(r.st.includes(`прибыльных ${exp.w} ·`) && r.st.includes(`убыточных ${exp.l} ·`) && r.st.includes(`стопов ${exp.stops} ·`), `${name}: stats «${r.st}»`);
    ok(Math.abs(val((r.st.match(/стопов \d+ · ([^$]+)\$/) || [])[1]) - exp.stopSum) < 0.011, `${name}: stops Σ ${exp.stopSum.toFixed(2)}`);
    ok(r.st.includes('просадка ' + exp.dd.toFixed(2).replace('.', ',') + ' $') && r.st.includes('перехай ' + exp.gap + ' сут.') && (exp.sharpe == null || r.st.includes('Шарп ' + exp.sharpe.toFixed(2).replace('.', ',').replace('-', '−'))), `${name}: dd ${exp.dd.toFixed(2)} gap ${exp.gap} Sharpe ${exp.sharpe && exp.sharpe.toFixed(2)}`);
    ok(!r.over, `${name}: no horizontal overflow`);
    return r;
  };
  const sel = async () => p.$$eval('[data-pick=runs] [role=tab]', t => t.filter(x => x.getAttribute('aria-selected') === 'true').map(x => x.dataset.var).join(','));
  const pickRun = async t => { await p.click(`[data-pick=runs] [data-var="${t}"]`); await p.waitForTimeout(400); };
  const per = async s => { await p.click(`[data-pick=period] [data-sel=${s}]`); await p.waitForTimeout(400); };
  // «Сделки» unchanged
  await p.goto(base + '#trades', {waitUntil: 'networkidle'}); await p.waitForSelector('[data-trt] tbody tr');
  ok((await p.$$eval('#tr-per [role=tab]', t => t.length)) === 1 && (await p.$$eval('[data-trt] tbody tr', r => r.length)) === idx.trades.length, `«Сделки»: 1 tab, ${idx.trades.length} rows`);
  // «Эквити» default = 2026 alone, unchanged
  await p.goto(base + '#equity', {waitUntil: 'networkidle'}); await p.waitForSelector('[data-selstats]');
  const pick = await p.$$eval('[data-pick=runs] [role=tab]', t => t.map(x => x.innerText));
  ok(pick.length === 3 && /01\.01–\d\d\.\d\d$/.test(pick[0]) && pick[1].endsWith('01.01–31.12.2025') && /01\.01\.2025–\d\d\.\d\d\.2026$/.test(pick[2]), `picker ${JSON.stringify(pick)}`);
  ok(await sel() === 'c5n', `default selection ${await sel()}`);
  let r = await check('2026 default', 'c5n', r26);
  ok(/ · 01\.01–\d\d\.\d\d\.2026$/.test(r.sub) && r.xt.every(s => s.length === 5), `2026 subtitle «${r.sub.slice(-20)}», axis dd.mm`);
  await p.screenshot({path: `${out}/tk942-2026-${W}.png`});
  // + 2025 next to 2026
  await pickRun('c5n-2025'); ok(await sel() === 'c5n,c5n-2025', `2026 + 2025 selected (${await sel()})`);
  const a25 = recount(R25, W25[0], W25[1], () => true);
  await check('2025 beside 2026', 'c5n-2025', a25); r = await check('2026 beside 2025', 'c5n', r26);
  ok(/01\.01\.2025–\d\d\.\d\d\.2026$/.test(r.sub) && r.xt.some(s => s.endsWith('.25')) && r.xt.some(s => s.endsWith('.26')), `both: subtitle «${r.sub.slice(-24)}», axis ${r.xt.slice(0, 3)}…`);
  await p.screenshot({path: `${out}/tk942-both-${W}.png`});
  // 2025 alone
  await pickRun('c5n'); ok(await sel() === 'c5n-2025', `2025 alone (${await sel()})`);
  r = await check('2025 whole year', 'c5n-2025', a25);
  ok(r.sub.endsWith('01.01–31.12.2025') && r.xt.every(s => s.length === 5) && r.hash.startsWith('#equity/c5n-2025'), `2025 subtitle «${r.sub.slice(-18)}», hash ${r.hash}`);
  ok(a25.n === 450 && Math.abs(a25.sum - 346.88) < 0.01, `2025 = TK-928 K5N base 450 / +346,88 (${a25.n} / ${a25.sum.toFixed(2)})`);
  await p.screenshot({path: `${out}/tk942-2025-${W}.png`});
  await per('m11'); await check('2025 November', 'c5n-2025', recount(R25, W25[0], W25[1], d => d >= ms(2025, 11, 1) && d < ms(2025, 12, 1)));
  ok(await p.$eval('[data-sel=from]', e => e.min + '/' + e.max) === '2025-01-01/2025-12-31', 'date inputs 2025');
  await per('all');
  // 2025 + 2026 in one line alone
  await pickRun('c5n-2025-26'); await pickRun('c5n-2025'); ok(await sel() === 'c5n-2025-26', `2025-26 alone (${await sel()})`);
  r = await check('2025-26 whole', 'c5n-2025-26', recount(RB, WB[0], WB[1], () => true));
  ok(/01\.01\.2025–\d\d\.\d\d\.2026$/.test(r.sub) && r.xt.some(s => s.endsWith('.25')) && r.xt.some(s => s.endsWith('.26')), `2025-26 subtitle, axis with years`);
  await p.screenshot({path: `${out}/tk942-2025-26-${W}.png`});
  await per('m03'); r = await check('2025-26 March (both years)', 'c5n-2025-26', recount(RB, WB[0], WB[1], d => (d >= ms(2025, 3, 1) && d < ms(2025, 4, 1)) || (d >= ms(2026, 3, 1) && d < ms(2026, 4, 1))));
  ok(r.hash.includes('?m=03'), `hash ${r.hash}`);
  ok(await p.$eval('[data-sel=from]', e => e.min + '/' + e.max) === '2025-01-01/2026-12-31', 'date inputs 2025–2026');
  await p.fill('[data-pick=period] [data-sel=from]', '2025-11-15'); await p.waitForTimeout(300);
  await p.fill('[data-pick=period] [data-sel=to]', '2026-01-15'); await p.waitForTimeout(300);
  const cp = recount(RB, WB[0], WB[1], d => d >= ms(2025, 11, 15) && d <= ms(2026, 1, 15));
  r = await check('2025-26 period 15.11.2025–15.01.2026', 'c5n-2025-26', cp); ok(r.sub.endsWith('15.11.2025–15.01.2026'), `subtitle «${r.sub.slice(-22)}»`);
  await p.screenshot({path: `${out}/tk942-2025-26-period-${W}.png`});
  // links reopen
  await p.goto(base + '#equity/c5n-2025-26?from=2025-11-15&to=2026-01-15', {waitUntil: 'networkidle'}); await p.reload({waitUntil: 'networkidle'}); await p.waitForSelector('[data-selstats]');
  await check('link 2025-26 period', 'c5n-2025-26', cp);
  await p.goto(base + '#equity/c5n-2025', {waitUntil: 'networkidle'}); await p.reload({waitUntil: 'networkidle'}); await p.waitForSelector('[data-selstats]');
  await check('link 2025', 'c5n-2025', a25);
  await p.goto(base + '#equity/c5n?m=03,04', {waitUntil: 'networkidle'}); await p.reload({waitUntil: 'networkidle'}); await p.waitForSelector('[data-selstats]');
  await check('link 2026 ?m=03,04', 'c5n', recount(R26, W26[0], W26[1], d => d >= ms(2026, 3, 1) && d < ms(2026, 5, 1)));
  ok(errs.length === 0, `no JS errors / failed requests (${errs.slice(0, 5).join(' | ')})`);
  for (const [k, x] of [['2025', a25], ['2026', r26], ['2025-26', recount(RB, WB[0], WB[1], () => true)]]) console.log(`STATS ${k}: n ${x.n} Σ ${x.sum.toFixed(2)} comp ${x.comp.toFixed(1)} % dd ${x.dd.toFixed(2)} new highs ${x.nh} longest ${x.gap} stops ${x.stops} ${x.stopSum.toFixed(2)} small ${x.small} wins ${x.w} Sharpe ${x.sharpe.toFixed(2)}`);
  console.log(`${checks - fails.length} / ${checks} ok, ${fails.length} fail`);
  await b.close(); process.exit(fails.length ? 1 : 0);
})();
