// TK-862: header-only sweep of «Сделки» (Sofia): every trade of one tab, chart ready (minutes loaded, legend drawn), the header must be one row with slack > 0 (> 640 px) or ≤ 2 rows (≤ 640 px).
//   PW=/root/arb-settings-test/node_modules/playwright-core CHROME=/usr/bin/google-chrome node tk862_hdr_all.js <page url> <b25|base> [width=1280]
const {chromium} = require(process.env.PW || 'playwright-core');
const [url, tab, widthArg] = process.argv.slice(2);
const W = +(widthArg || 1280), H = W <= 640 ? 800 : 900, base = url.split('#')[0];
(async () => {
  const browser = await chromium.launch({executablePath: process.env.CHROME, args: ['--no-sandbox']});
  const ctx = await browser.newContext({viewport: {width: W, height: H}, hasTouch: W <= 640});
  const page = await ctx.newPage(), errs = [];
  page.on('pageerror', e => errs.push('pageerror: ' + e.message));
  page.on('requestfailed', r => errs.push('requestfailed: ' + r.url()));
  page.on('response', r => { if (r.status() >= 400) errs.push(`HTTP ${r.status()}: ${r.url()}`); });
  await page.goto(base + '#trades'); await page.waitForSelector('table[data-trt] tbody tr', {timeout: 30000});
  if (tab === 'base') { await page.click('#tr-per [data-per="base"]'); await page.waitForSelector('table[data-trt] tbody tr'); await page.waitForTimeout(500); }
  const dir = tab === 'base' ? 'data/trades-base' : 'data/trades-b25';
  const j = JSON.parse(await (await ctx.request.get(`${base}${dir}/index.json`)).text());
  const T = j.trades.map(a => Object.fromEntries(j.cols.map((c, k) => [c, a[k]])));
  const click = sel => W <= 640 ? page.tap(sel) : page.click(sel);
  const hdr = () => page.evaluate(() => {
    const st = document.querySelector('#tr-detail [data-f=strip]'), l = st.lastElementChild.getBoundingClientRect(), b = st.getBoundingClientRect();
    const ys = [...document.querySelectorAll('#tr-detail [data-f=toolbar] > :not(.tr-x):not([class*="basis-full"])')].map(e => { const t = e.getBoundingClientRect(); return t.top + t.height / 2; }).sort((x, y) => x - y);
    let n = 0, last = -1e9; for (const y of ys) { if (y - last > 10) n++; last = y; }
    return {rows: n, slack: Math.round(b.right - l.right), sw: st.scrollWidth, cw: st.clientWidth, over: document.documentElement.scrollWidth - document.documentElement.clientWidth};
  });
  let bad = [], min = 1e9, minId = null, n = 0, notReady = 0;
  for (const r of T) {
    const sel = `table[data-trt] tbody tr[data-i="${r.i}"]`;
    if (!(await page.$(sel))) { bad.push(`#${r.i} ${r.sym}: row not in the table`); continue; }
    await click(sel);
    try {
      await page.waitForFunction(i => { const d = document.querySelector(`#tr-detail[data-i="${i}"]`), c = d && d.querySelector('[data-chart="trade"]'); return c && c.dataset.ready === '1'; }, r.i, {timeout: 40000});
    } catch (e) { notReady++; bad.push(`#${r.i} ${r.sym}: chart not ready`); continue; }
    await page.waitForTimeout(60);
    const h = await hdr(); n++;
    if (h.slack < min) { min = h.slack; minId = `#${r.i} ${r.sym}`; }
    if (W > 640 ? !(h.rows === 1 && h.slack > 0 && h.sw <= h.cw) : h.rows > 2) bad.push(`#${r.i} ${r.sym}: rows ${h.rows}, slack ${h.slack}, sw ${h.sw}, cw ${h.cw}`);
  }
  console.log(JSON.stringify({tab, width: W, trades: T.length, measured: n, notReady, minSlack: min, minAt: minId, bad: bad.length, badList: bad.slice(0, 30), errors: errs.length, errList: errs.slice(0, 5)}, null, 1));
  await browser.close();
})();
