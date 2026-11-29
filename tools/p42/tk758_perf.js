// П-42 TK-758: замер скорости вкладки «Сделки» на :8090 — холодная загрузка до первой строки таблицы, смена сделки (клик → строка выделена, график нарисован) на 5 монетах,
// сетевой водопад (запросы, байты по сети, время), снимок чисел страницы для сверки «до / после» (таблицы всех периодов, свечи / отметки / линии графика 5 сделок, метрики сделки).
// VPS София (node18, playwright-core), НЕ на ПК владельца:
//   PW=/root/arb-settings-test/node_modules/playwright-core CHROME=/usr/bin/google-chrome node tk758_perf.js <url :8090> <каталог выхода> [ширина]
// Выход: <каталог>/perf-<ширина>.json (числа замера), <каталог>/snap-<ширина>.json (снимок для сверки; сравнение — cmp двух файлов).
const {chromium} = require(process.env.PW || 'playwright-core');
const fs = require('fs');
const [url, out, widthArg] = process.argv.slice(2);
const W = +(widthArg || 1280), H = W <= 640 ? 800 : 900;
fs.mkdirSync(out, {recursive: true});
const base = url.split('#')[0];
const ROW = '[data-trt] tbody tr';

async function cold(browser, rep) {
  const ctx = await browser.newContext({viewport: {width: W, height: H}});
  const page = await ctx.newPage(), cdp = await ctx.newCDPSession(page);
  await cdp.send('Network.enable'); await cdp.send('Network.setCacheDisabled', {cacheDisabled: true});
  const req = new Map();
  cdp.on('Network.requestWillBeSent', e => req.set(e.requestId, {url: e.request.url.replace(base, ''), t0: e.timestamp}));
  cdp.on('Network.responseReceived', e => { const r = req.get(e.requestId); if (r) { r.status = e.response.status; r.enc = e.response.headers['Content-Encoding'] || e.response.headers['content-encoding'] || ''; } });
  cdp.on('Network.loadingFinished', e => { const r = req.get(e.requestId); if (r) { r.bytes = e.encodedDataLength; r.t1 = e.timestamp; } });
  await page.goto(base + '#trades/d30/0', {waitUntil: 'commit'});
  const first = await page.waitForFunction(sel => { const r = document.querySelector(sel); return r && r.getBoundingClientRect().height > 0 ? performance.now() : false; }, ROW, {polling: 'raf', timeout: 60000}).then(h => h.jsonValue());
  await page.waitForTimeout(500);
  const ts = [...req.values()].filter(r => r.t1), z = Math.min(...ts.map(r => r.t0));
  rep.cold = {firstRowMs: Math.round(first), requests: ts.length, bytes: ts.reduce((s, r) => s + r.bytes, 0),
    waterfall: ts.sort((a, b) => a.t0 - b.t0).map(r => ({url: r.url.slice(0, 60), status: r.status, enc: r.enc, kb: Math.round(r.bytes / 1024), startMs: Math.round((r.t0 - z) * 1000), durMs: Math.round((r.t1 - r.t0) * 1000)}))};
  rep.cold.rowsDrawn = await page.$$eval(ROW, r => r.length);
  await ctx.close();
}

async function switching(browser, rep, snap) {
  const ctx = await browser.newContext({viewport: {width: W, height: H}});
  const page = await ctx.newPage(), cdp = await ctx.newCDPSession(page);
  await cdp.send('Network.enable');
  const got = [];
  cdp.on('Network.loadingFinished', e => got.push(e.encodedDataLength));
  await page.goto(base + '#trades/d30/0');
  await page.waitForSelector(ROW, {timeout: 60000});
  // снимок таблиц всех периодов (сводка по кластерам + все строки)
  snap.tables = {};
  for (const p of ['d30', 'main', 'JAN', 'N1', 'all']) {
    await page.click(`[data-per="${p}"]`); await page.waitForTimeout(300);
    snap.tables[p] = {sum: await page.$eval('[data-trs]', e => e.innerText), rows: await page.$eval('[data-trt]', e => e.innerText), cnt: await page.$eval('#tr-cnt', e => e.innerText)};
  }
  await page.click('[data-per="d30"]'); await page.waitForTimeout(300);
  // 5 разных монет по порядку таблицы
  const pick = await page.$$eval(ROW, rs => { const seen = new Set(), o = []; for (const r of rs) { const s = r.querySelector('[data-f="sym"]').innerText; if (!seen.has(s)) { seen.add(s); o.push({i: +r.dataset.i, sym: s}); } if (o.length === 5) break; } return o; });
  rep.switch = []; snap.trades = {};
  for (const {i, sym} of pick) {
    const n0 = got.length;
    const t = await page.evaluate(i => new Promise(res => {
      const tr = document.querySelector(`[data-trt] tbody tr[data-i="${i}"]`), t0 = performance.now(); let sel = null;
      tr.click();
      const f = () => {
        const now = performance.now(), row = document.querySelector(`[data-trt] tbody tr[data-i="${i}"]`);
        if (sel == null && row && row.classList.contains('sel')) sel = now - t0;
        const c = document.querySelector(`#tr-detail[data-i="${i}"] [data-chart="trade"]`);
        if (c && c.dataset.ready === '1' && sel != null) res({selMs: Math.round(sel), chartMs: Math.round(now - t0)});
        else if (now - t0 > 30000) res({timeout: true}); else requestAnimationFrame(f);
      };
      requestAnimationFrame(f);
    }), i);
    await page.waitForTimeout(400);
    const kb = Math.round(got.slice(n0).reduce((s, b) => s + b, 0) / 1024);
    rep.switch.push({i, sym, ...t, kb});
    snap.trades[i] = {dbg: await page.evaluate(() => { const d = window.P42Trades.debug(); return {tf: d.tf, bars: d.bars, markers: d.markers, lines: d.lines, ov: d.ov, nat: d.nat.values, sig: d.nat.sig}; }), detail: await page.$eval('#tr-detail', e => e.innerText)};
  }
  // «далёкие» сделки: строки через 6 с конца таблицы (не соседи предыдущей — заранее не качались), клик без наведения
  const far = await page.$$eval(ROW, rs => rs.map(r => +r.dataset.i).reverse().filter((_, k) => k % 6 === 0).slice(0, 5));
  rep.far = [];
  for (const i of far) {
    const n0 = got.length;
    const t = await page.evaluate(i => new Promise(res => {
      const t0 = performance.now(); document.querySelector(`[data-trt] tbody tr[data-i="${i}"]`).click();
      const f = () => { const c = document.querySelector(`#tr-detail[data-i="${i}"] [data-chart="trade"]`); if (c && c.dataset.ready === '1') res({chartMs: Math.round(performance.now() - t0)}); else if (performance.now() - t0 > 30000) res({timeout: true}); else requestAnimationFrame(f); };
      requestAnimationFrame(f);
    }), i);
    await page.waitForTimeout(400);
    rep.far.push({i, ...t, kb: Math.round(got.slice(n0).reduce((s, b) => s + b, 0) / 1024)});
  }
  // повторное открытие уже открытой монеты (данные в памяти)
  const back = pick[0].i;
  rep.reopen = await page.evaluate(i => new Promise(res => {
    const tr = document.querySelector(`[data-trt] tbody tr[data-i="${i}"]`), t0 = performance.now(); tr.click();
    const f = () => { const c = document.querySelector(`#tr-detail[data-i="${i}"] [data-chart="trade"]`); if (c && c.dataset.ready === '1') res({i, chartMs: Math.round(performance.now() - t0)}); else requestAnimationFrame(f); };
    requestAnimationFrame(f);
  }), back);
  await ctx.close();
}

(async () => {
  const browser = await chromium.launch({executablePath: process.env.CHROME || '/usr/bin/google-chrome', args: ['--no-sandbox']});
  const rep = {url: base, width: W, at: new Date().toISOString()}, snap = {};
  await cold(browser, rep);
  await switching(browser, rep, snap);
  await browser.close();
  fs.writeFileSync(`${out}/perf-${W}.json`, JSON.stringify(rep, null, 1));
  fs.writeFileSync(`${out}/snap-${W}.json`, JSON.stringify(snap));
  console.log(JSON.stringify({w: W, firstRowMs: rep.cold.firstRowMs, req: rep.cold.requests, kb: Math.round(rep.cold.bytes / 1024), rows: rep.cold.rowsDrawn, switch: rep.switch.map(s => `${s.sym} sel ${s.selMs} chart ${s.chartMs} ${s.kb}KB`), far: rep.far.map(s => `${s.i} ${s.chartMs} ${s.kb}KB`), reopen: rep.reopen.chartMs}));
  console.log(rep.cold.waterfall.map(r => `${r.startMs}+${r.durMs} ${r.kb}KB ${r.enc} ${r.url}`).join('\n'));
})().catch(e => { console.error(e); process.exit(1); });
