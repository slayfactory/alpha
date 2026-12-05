// TK-862 click test of «Сделки» on :8090 (Sofia): tick timeframes differ from minutes, every trade has its own tick file and chart, no duplicates, 30м button.
//   PW=/root/arb-settings-test/node_modules/playwright-core CHROME=/usr/bin/google-chrome node tk862_click.js <page url> <out dir> [width=1280] [full=1]
// A (data, Node): every trade of the tabs b25 and «База (бот)»: book file 200, its own sym / entry_ms, ticks > 0, minute file own (t0 ≤ entry < t0 + n min); sha1 of the minute data and of
//    the tick data: no two trades share either (436 + 431 trades).
// B (UI, 5 named trades + 3 more): row opens; 1м / 30м / 10с / тики / 1с: bars differ between 1м, 10с, тики; «тиков нет» absent; chart title = the trade's coin and time; 30м = the 1m klines
//    of the trade file aggregated by the UTC clock (:00 / :30, independent recount in Node); 10с = ticks of the book file recounted in Node; тики = every tick of the file inside the window.
// C (UI, every row of both tabs, full=1): tf 1м, then tf 10с: the chart shows the trade's own data (entry inside the bars, coin in the title), hash of the bars is unique per trade, the tick chart
//    has no «тиков нет», 10с ≠ 1м for the same trade; the header (one row at 1280, strip slack ≥ 0) of every opened trade.
// D: no JS errors, no failed requests, no 404 of data files.
const {chromium} = require(process.env.PW || 'playwright-core');
const fs = require('fs'), crypto = require('crypto');
const [url, out, widthArg, fullArg] = process.argv.slice(2);
const W = +(widthArg || 1280), FULL = (fullArg || '1') === '1', H = W <= 640 ? 800 : 900;
fs.mkdirSync(out, {recursive: true});
const base = url.split('#')[0], GMT4 = 14400;
const sha = s => crypto.createHash('sha1').update(s).digest('hex');
const p2 = (n, w = 2) => String(n).padStart(w, '0');
const lab = ms => { const d = new Date(ms + 4 * 3600e3); return `${p2(d.getUTCDate())}.${p2(d.getUTCMonth() + 1)} ${p2(d.getUTCHours())}:${p2(d.getUTCMinutes())}`; };
const rep = {url: base, width: W, checks: 0, fails: [], notes: [], errors: [], clicks: 0};
const ok = (c, m) => { rep.checks++; if (!c) { rep.fails.push(m); console.error('FAIL ' + m); } };
const eq = (a, b, m) => ok(JSON.stringify(a) === JSON.stringify(b), `${m}: ${JSON.stringify(a)} ≠ ${JSON.stringify(b)}`);

function decodeMin(j) {      // as trades-app/src/lib/bars.ts decode()
  const gap = new Set(j.g), step = j.tick / 1e8, bars = new Array(j.n).fill(null); let prev = 0;
  for (let k = 0; k < j.n; k++) {
    if (gap.has(k)) continue;
    const o = prev + j.o[k], c = o + j.c[k], hi = Math.max(o, c) + j.h[k], lo = Math.min(o, c) - j.l[k]; prev = c;
    bars[k] = {time: j.t0 / 1000 + k * 60 + GMT4, open: o * step, high: hi * step, low: lo * step, close: c * step, q: j.q[k] / 100};
  }
  return bars;
}
function agg(bars, tf) {      // clock-aligned buckets of the GMT+4 axis (4 h shift is a multiple of 30 min: the same as UTC)
  const m = new Map();
  for (const b of bars) {
    if (!b) continue; const k = Math.floor(b.time / tf) * tf, a = m.get(k);
    if (!a) m.set(k, {time: k, open: b.open, high: b.high, low: b.low, close: b.close, q: b.q}); else { a.high = Math.max(a.high, b.high); a.low = Math.min(a.low, b.low); a.close = b.close; a.q += b.q; }
  }
  return m;
}
function decodeBook(j) {
  const n = j.tr.n, t = new Float64Array(n), p = new Float64Array(n), q = new Float64Array(n), qk = Math.pow(10, j.tr.qd);
  let tt = j.lo, pp = j.tr.px0;
  for (let i = 0; i < n; i++) { tt += j.tr.t[i]; pp += j.tr.p[i] * j.tr.g; t[i] = tt; p[i] = pp / 1e8; q[i] = j.tr.q[i] / qk; }
  return {n, t, p, q};
}
function secBars(T, tf) {
  const m = new Map();
  for (let i = 0; i < T.n; i++) { const k = Math.floor((T.t[i] / 1000 + GMT4) / tf) * tf, a = m.get(k), px = T.p[i]; if (!a) m.set(k, {open: px, close: px, q: px * T.q[i]}); else { a.close = px; a.q += px * T.q[i]; } }
  return m;
}

(async () => {
  const browser = await chromium.launch({executablePath: process.env.CHROME, args: ['--no-sandbox']});
  const ctx = await browser.newContext({viewport: {width: W, height: H}, hasTouch: W <= 640});
  const page = await ctx.newPage();
  page.on('pageerror', e => rep.errors.push('pageerror: ' + e.message));
  page.on('console', m => { if (m.type() === 'error') rep.errors.push('console: ' + m.text()); });
  page.on('requestfailed', r => rep.errors.push('requestfailed: ' + r.url()));
  page.on('response', r => { if (r.status() >= 400) rep.errors.push(`HTTP ${r.status()}: ${r.url()}`); });
  const get = async p => { const r = await ctx.request.get(base + p); return {st: r.status(), text: r.status() === 200 ? await r.text() : null}; };
  await page.goto(base + '#trades'); await page.waitForSelector('table[data-trt] tbody tr', {timeout: 30000});
  eq(await page.getAttribute('#tr-per [data-state="active"]', 'data-per'), 'b25', 'default tab');
  const tabs = {b25: 'data/trades-b25', base: 'data/trades-base'}, IDX = {};
  for (const [tab, dir] of Object.entries(tabs)) {
    const r = await get(dir + '/index.json'); ok(r.st === 200, `${tab}: index.json ${r.st}`);
    const j = JSON.parse(r.text); IDX[tab] = {dir, v: j.v, T: j.trades.map(a => Object.fromEntries(j.cols.map((c, k) => [c, a[k]])))};
  }

  // ── A: data of every trade of both tabs
  const MIN = {};      // dir/i → decoded minute bars (kept for the trades used in B)
  for (const [tab, X] of Object.entries(IDX)) {
    const hm = new Map(), ht = new Map(); let noFile = 0, bad = 0, noTicks = 0, dupM = 0, dupT = 0, minBad = 0;
    for (const r of X.T) {
      const bf = await get(`data/book/${encodeURIComponent(r.sym)}-${r.entry_ms}.json`);
      if (bf.st !== 200) { noFile++; continue; }
      const b = JSON.parse(bf.text), mf = await get(`${X.dir}/${r.i}.json`), m = JSON.parse(mf.text);
      if (!(b.sym === r.sym && b.entry_ms === r.entry_ms && b.lo <= r.entry_ms && b.hi >= r.exit_ms)) bad++;
      if (!(b.tr.n > 0)) noTicks++;
      if (!(m.t0 <= r.entry_ms && r.entry_ms < m.t0 + m.n * 60000)) minBad++;
      const k1 = sha(JSON.stringify([m.t0, m.n, m.o, m.h, m.l, m.c, m.q])), k2 = sha(JSON.stringify(b.tr));
      if (hm.has(k1)) { dupM++; rep.notes.push(`${tab}: minute data of #${r.i} = #${hm.get(k1)}`); } hm.set(k1, r.i);
      if (ht.has(k2)) { dupT++; rep.notes.push(`${tab}: tick data of #${r.i} = #${ht.get(k2)}`); } ht.set(k2, r.i);
    }
    ok(noFile === 0, `${tab}: every one of ${X.T.length} trades has a tick file (missing ${noFile})`);
    ok(bad === 0, `${tab}: every tick file is its trade's own (sym, entry, window; bad ${bad})`);
    ok(noTicks === 0, `${tab}: every tick file has ticks (empty ${noTicks})`);
    ok(minBad === 0, `${tab}: every minute file contains its trade's entry (bad ${minBad})`);
    ok(dupM === 0 && dupT === 0, `${tab}: no two trades share minute data (${hm.size} distinct) or tick data (${ht.size} distinct); duplicates ${dupM} / ${dupT}`);
    rep.notes.push(`${tab}: ${X.T.length} trades, ${hm.size} distinct minute charts, ${ht.size} distinct tick charts`);
  }

  // ── helpers for the UI
  const dbg = () => page.evaluate(() => window.P42Trades.debug());
  const click = sel => W <= 640 ? page.tap(sel) : page.click(sel);
  const rowSel = i => `table[data-trt] tbody tr[data-i="${i}"]`;
  const waitTf = (i, tf) => page.waitForFunction(([i, tf]) => {
    const d = document.querySelector(`#tr-detail[data-i="${i}"]`), c = d && d.querySelector('[data-chart="trade"]'); if (!c || c.dataset.ready !== '1') return false;
    const st = d.querySelector('[data-f="book-status"]');
    return c.dataset.tf === tf || (st && /тиков нет|не загрузились/.test(st.innerText));
  }, [i, tf], {timeout: 40000});
  const openRow = async (i, tf) => { await click(rowSel(i)); rep.clicks++; await waitTf(i, tf); };
  const TICK = ['1s', '10s', 'tk'];
  const setTf = async tf => {
    if (TICK.includes(tf)) { await click('#tr-detail button[data-tf-group]'); await page.waitForSelector('#tr-detail [data-f="tfmenu"]', {timeout: 5000}); }
    await click(`#tr-detail button[data-tf="${tf}"]`); rep.clicks++;
  };
  const snap = async () => {
    const d = await dbg(), st = await page.evaluate(() => { const e = document.querySelector('#tr-detail [data-f="book-status"]'); return e ? e.innerText : null; });
    const title = await page.evaluate(() => (document.querySelector('#tr-detail [data-f="title"]') || document.querySelector('#tr-detail')).innerText.replace(/\s+/g, ' ').slice(0, 80));
    const bars = (d.bars || []).filter(b => b);
    return {tf: d.tf, nb: bars.length, bars, first: bars.length ? bars[0].time : null, last: bars.length ? bars[bars.length - 1].time : null, status: st, book: d.book, title, h: sha(JSON.stringify(bars.map(b => [b.time, b.open, b.high, b.low, b.close, b.q]))).slice(0, 12)};
  };
  const hdr = () => page.evaluate(() => {
    const st = document.querySelector('#tr-detail [data-f=strip]'), l = st.lastElementChild.getBoundingClientRect(), b = st.getBoundingClientRect();
    const ys = [...document.querySelectorAll('#tr-detail [data-f=toolbar] > :not(.tr-x):not([class*="basis-full"])')].map(e => { const t = e.getBoundingClientRect(); return t.top + t.height / 2; }).sort((x, y) => x - y);
    let n = 0, last = -1e9; for (const y of ys) { if (y - last > 10) n++; last = y; }
    return {rows: n, slack: Math.round(b.right - l.right), over: document.documentElement.scrollWidth - document.documentElement.clientWidth, tfs: [...document.querySelectorAll('#tr-detail button[data-tf]')].map(x => x.dataset.tf)};
  });

  // ── B: named trades
  const b25 = IDX.b25;
  const find = (sym, label) => b25.T.find(r => r.sym === sym && lab(r.entry_ms) === label);
  const named = [['USELESSUSDT', '04.12 22:02'], ['USELESSUSDT', '05.12 00:03'], ['AGTUSDT', '04.12 09:34'], ['BILLUSDT', '03.12 09:30']].map(([s, l]) => [find(s, l), `${s} ${l}`]);
  named.forEach(([r, n]) => ok(!!r, `b25 has ${n}`));
  const extra = [b25.T[99], b25.T[Math.floor(b25.T.length / 2)], b25.T[b25.T.length - 8]].filter(Boolean);
  const hashes = new Map();
  for (const r of [...named.map(x => x[0]).filter(Boolean), ...extra]) {
    const tag = `#${r.i} ${r.sym} ${lab(r.entry_ms)}`;
    await openRow(r.i, '1m'); if (await page.evaluate(() => document.querySelector('#tr-detail [data-f="tfmenu"]'))) await page.keyboard.press('Escape');
    await setTf('1m'); await waitTf(r.i, '1m'); await page.waitForTimeout(200);
    const s1 = await snap(); eq(s1.tf, '1m', `${tag}: 1м`); ok(s1.title.includes(r.sym.replace('USDT', '')), `${tag}: title «${s1.title}» has the coin`);
    const mj = JSON.parse((await get(`${b25.dir}/${r.i}.json`)).text), mbars = decodeMin(mj);
    const hd = await hdr(); eq(hd.tfs, ['1m', '5m', '15m', '30m', '1h', '4h'], `${tag}: timeframe buttons`); ok(W > 640 ? hd.rows === 1 && hd.slack >= 0 : hd.rows <= 2, `${tag}: header rows ${hd.rows}, slack ${hd.slack} at ${W}`);
    // 30м
    await setTf('30m'); await waitTf(r.i, '30m'); await page.waitForTimeout(200);
    const s30 = await snap(), want30 = agg(mbars, 1800);
    eq(s30.tf, '30m', `${tag}: 30м selected`); eq(s30.nb, want30.size, `${tag}: 30м candles = recount from the 1m klines`);
    ok(s30.bars.every(b => b.time % 1800 === 0), `${tag}: every 30м candle starts at :00 / :30`);
    const bad30 = s30.bars.filter(b => { const w = want30.get(b.time); return !w || Math.abs(w.open - b.open) > 1e-9 * w.open || Math.abs(w.high - b.high) > 1e-9 * w.high || Math.abs(w.low - b.low) > 1e-9 * w.low || Math.abs(w.close - b.close) > 1e-9 * w.close || Math.abs(w.q - b.q) > 1e-6 * Math.max(1, w.q); }).length;
    ok(bad30 === 0, `${tag}: 30м O/H/L/C/оборот = recount (bad ${bad30})`);
    ok(s30.nb < s1.nb, `${tag}: 30м has fewer candles than 1м (${s30.nb} < ${s1.nb})`);
    // 10с, тики, 1с
    const bk = JSON.parse((await get(`data/book/${encodeURIComponent(r.sym)}-${r.entry_ms}.json`)).text), T = decodeBook(bk);
    await setTf('10s'); await waitTf(r.i, '10s'); await page.waitForTimeout(250);
    const s10 = await snap(), w10 = secBars(T, 10);
    eq(s10.tf, '10s', `${tag}: 10с selected (no silent fallback)`); ok(s10.status === null, `${tag}: 10с — no «тиков нет» line (${s10.status})`);
    eq(s10.nb, w10.size, `${tag}: 10с candles = recount from the tick file`);
    ok(Math.abs(s10.bars.reduce((a, b) => a + b.q, 0) - [...w10.values()].reduce((a, b) => a + b.q, 0)) <= 1e-6 * [...w10.values()].reduce((a, b) => a + b.q, 1), `${tag}: 10с turnover = tick file`);
    await setTf('tk'); await waitTf(r.i, 'tk'); await page.waitForTimeout(250);
    const stk = await snap(); eq(stk.tf, 'tk', `${tag}: тики selected`); eq(stk.book.n, T.n, `${tag}: тики — ${T.n} trades of the tick file loaded`); ok(stk.book.tick === true, `${tag}: тики drawn from the tape`);
    await setTf('1s'); await waitTf(r.i, '1s'); await page.waitForTimeout(250);
    const s1s = await snap(); eq(s1s.tf, '1s', `${tag}: 1с selected`);
    ok(new Set([s1.h, s10.h, stk.h, s30.h]).size === 4, `${tag}: 1м / 30м / 10с / тики are four different pictures (${s1.nb} / ${s30.nb} / ${s10.nb} / ${stk.nb} candles)`);
    ok(s10.nb !== s1.nb && s10.first !== s1.first, `${tag}: 10с ≠ 1м (${s10.nb} vs ${s1.nb} candles, window ${s10.first}..${s10.last} vs ${s1.first}..${s1.last})`);
    const ent = r.entry_ms / 1000 + GMT4; ok(s10.first <= ent && ent <= s10.last, `${tag}: 10с bars contain the entry`);
    hashes.set(r.i, [s1.h, s10.h]);
    rep.notes.push(`${tag}: 1м ${s1.nb} · 30м ${s30.nb} · 10с ${s10.nb} · тики ${stk.nb} (${T.n} ticks) · 1с ${s1s.nb}`);
    await page.screenshot({path: `${out}/b-${r.i}-10s.png`});
    await setTf('1m');
  }

  // ── C: every row of both tabs, 1м then 10с
  if (FULL) {
    for (const tab of ['b25', 'base']) {
      if (tab === 'base') { await page.click('#tr-per [data-per="base"]'); await page.waitForSelector(`table[data-trt] tbody tr`); await page.waitForTimeout(500); }
      const X = IDX[tab], seen = {'1m': new Map(), '10s': new Map()}; let dupe = 0, off = 0, hdrBad = 0, tickMiss = 0, same = 0, n = 0;
      const h1 = new Map();
      for (const tf of ['1m', '10s']) {
        for (const r of X.T) {
          const sel = rowSel(r.i);
          if (!(await page.$(sel))) { ok(false, `${tab}: row #${r.i} not in the table`); continue; }
          await click(sel); rep.clicks++;
          if (r === X.T[0]) { await waitTf(r.i, '1m'); if (tf !== '1m') await setTf(tf); }      // the timeframe survives the next rows (module variable of the page)
          await waitTf(r.i, tf).catch(() => { ok(false, `${tab} #${r.i} ${r.sym}: chart not ready at ${tf}`); });
          const s = await snap(), ent = r.entry_ms / 1000 + GMT4; n++;
          if (tf === '10s' && s.tf !== '10s') { tickMiss++; ok(false, `${tab} #${r.i} ${r.sym} ${lab(r.entry_ms)}: 10с shows ${s.tf} («${s.status}»)`); continue; }
          if (!(s.first <= ent && ent <= s.last) || !s.title.includes(r.sym.replace('USDT', ''))) { off++; ok(false, `${tab} #${r.i} ${r.sym}: chart is not the trade's own at ${tf} (title «${s.title}», bars ${s.first}..${s.last}, entry ${ent})`); }
          if (seen[tf].has(s.h)) { dupe++; ok(false, `${tab} ${tf}: #${r.i} ${r.sym} shows the same picture as #${seen[tf].get(s.h)}`); } seen[tf].set(s.h, r.i);
          if (tf === '1m') h1.set(r.i, s.h); else if (h1.get(r.i) === s.h) { same++; ok(false, `${tab} #${r.i}: 10с = 1м`); }
          if (tf === '10s') { const hd = await hdr(); if (W > 640 ? !(hd.rows === 1 && hd.slack >= 0) : hd.rows > 2) { hdrBad++; rep.notes.push(`${tab} #${r.i} ${r.sym}: header rows ${hd.rows}, slack ${hd.slack}`); } }
        }
        await page.click('#tr-detail button[data-tf-group]').catch(() => {}); await page.click('#tr-detail button[data-tf="1m"]').catch(() => {}); await page.waitForTimeout(300);
        if (tf === '1m') { /* next pass: switch to 10с on the first row */ }
      }
      ok(dupe === 0, `${tab}: no duplicated chart across ${X.T.length} trades at 1м and 10с (duplicates ${dupe}; distinct ${seen['1m'].size} / ${seen['10s'].size})`);
      ok(off === 0, `${tab}: every chart is its trade's own coin and time (off ${off})`);
      ok(tickMiss === 0 && same === 0, `${tab}: 10с differs from 1м and never falls back (fallback ${tickMiss}, same ${same})`);
      ok(hdrBad === 0, `${tab}: header at ${W}: one row, no overflow, on every trade (bad ${hdrBad})`);
      rep.notes.push(`${tab}: UI pass ${X.T.length} trades × (1м, 10с): ${seen['1m'].size} / ${seen['10s'].size} distinct pictures`);
    }
  }

  ok(rep.errors.length === 0, `no JS errors / failed requests / 404 (${rep.errors.length}: ${rep.errors.slice(0, 5).join(' | ')})`);
  fs.writeFileSync(`${out}/report.json`, JSON.stringify(rep, null, 1));
  console.log(JSON.stringify({checks: rep.checks, fails: rep.fails.length, clicks: rep.clicks, errors: rep.errors.length, notes: rep.notes.slice(0, 40)}, null, 1));
  if (rep.fails.length) console.log('FAILS:\n' + rep.fails.slice(0, 40).join('\n'));
  await browser.close();
  process.exit(rep.fails.length ? 1 : 0);
})();
