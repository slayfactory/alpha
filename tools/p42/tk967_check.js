// TK-967 click-test of the page «Памп — промежуточно» (:8090/pump/) on Sofia: node tk967_check.js <url> <width> [shot.png]
// env PW = playwright-core module path, CHROME = browser binary (memory sofia-click-tests). Prints «N checks, M failures»; exit 1 on a failure.
const { chromium } = require(process.env.PW || 'playwright-core');
const [url, width, shot] = [process.argv[2], +process.argv[3] || 1280, process.argv[4]];
let n = 0, bad = 0;
const ok = (c, msg) => { n++; if (!c) { bad++; console.log('FAIL ' + msg); } };
const usd = (v) => { const s = Math.round(Math.abs(v)).toLocaleString('ru-RU'); return (v < 0 ? '−' : v > 0 ? '+' : '') + '$' + s; };
(async () => {
  const b = await chromium.launch({ executablePath: process.env.CHROME, args: ['--no-sandbox'] });
  const p = await b.newPage({ viewport: { width, height: 900 } });
  const errs = [];
  p.on('pageerror', (e) => errs.push(String(e)));
  p.on('console', (m) => { if (m.type() === 'error') errs.push(m.text()); });
  await p.goto(url, { waitUntil: 'networkidle' });
  const D = await (await p.request.get(new URL('data.json', url).href)).json();
  await p.waitForSelector(D.waiting ? '#body .card' : '#eq svg', { timeout: 15000 });
  ok((await p.textContent('#badge')).includes('промежуточно, не вердикт'), 'badge');
  ok((await p.textContent('#meta')).includes('обновлено'), 'meta updated');
  const histRows = await p.$$eval('section:last-of-type tbody tr', (r) => r.length);
  ok(histRows === D.history.length, `history rows ${histRows} vs ${D.history.length}`);
  if (!D.waiting) {
    const tiles = await p.$$eval('.tile .v', (e) => e.map((x) => x.textContent));
    ok(tiles.length === 4, 'tiles 4');
    ok(tiles[0] === usd(D.means.rl.usd), `RL tile ${tiles[0]} vs ${usd(D.means.rl.usd)}`);
    ok(tiles[1] === usd(D.means.pl.usd), `PL tile ${tiles[1]} vs ${usd(D.means.pl.usd)}`);
    ok(tiles[2] === usd(D.hold.usd), `HOLD tile ${tiles[2]} vs ${usd(D.hold.usd)}`);
    const seedRows = await p.$$eval('section:nth-of-type(3) tbody tr', (r) => r.map((x) => [...x.cells].map((c) => c.textContent)));
    ok(seedRows.length === D.arms.length + 2, `seed rows ${seedRows.length}`);
    for (const a of D.arms) {
      const r = seedRows.find((x) => x[0] === (a.pre === 'rl' ? 'RL ' : 'PLACEBO ') + a.seed);
      ok(r && r[1] === usd(a.usd) && r[3] === Math.round(a.n).toLocaleString('ru-RU'), `seed row ${a.name}`);
      ok(r && r[7].startsWith(Math.round(a.stop[0]).toLocaleString('ru-RU') + ' · ') && r[7].endsWith(usd(a.stop[1])), `stops ${a.name}: ${r && r[7]}`);
      ok(r && r[9].endsWith(usd(a.small[1])), `small losses ${a.name}`);
    }
    const kindRows = await p.$$eval('section:nth-of-type(4) tbody tr', (r) => r.length);
    ok(kindRows === D.arms.length + 2, `kind rows ${kindRows}`);
    const paths = await p.$$eval('#eq svg path', (e) => e.map((x) => x.getAttribute('d').length));
    ok(paths.length === 3 && paths.every((l) => l > 20), 'three equity lines');
    const bb = await p.$eval('#eq-hit', (e) => { const r = e.getBoundingClientRect(); return { x: r.x, y: r.y, w: r.width, h: r.height }; });
    await p.mouse.move(bb.x + bb.w - 0.2, bb.y + bb.h / 2);
    const tip = await p.$eval('#tip', (e) => ({ vis: getComputedStyle(e).display, rows: e.querySelectorAll('.r').length, txt: e.textContent }));
    ok(tip.vis === 'block' && tip.rows === 3, 'tooltip on hover');
    const last = D.equity.rl.length - 1;
    ok(tip.txt.includes(usd(D.equity.rl[last])) && tip.txt.includes(usd(D.equity.hold[last])), `tooltip last point ${tip.txt}`);
    ok(Math.abs(D.equity.hold[last] - D.hold.usd) < 0.01, 'HOLD line end = HOLD tile');
    const tw = await p.$eval('#tip', (e) => e.getBoundingClientRect().right);
    ok(tw <= width, 'tooltip inside the viewport');
  }
  ok(await p.evaluate(() => document.documentElement.scrollWidth <= window.innerWidth), 'no horizontal page scroll');
  const dark0 = await p.evaluate(() => document.documentElement.classList.contains('dark'));
  await p.click('#theme-toggle');
  ok(dark0 !== await p.evaluate(() => document.documentElement.classList.contains('dark')), 'theme toggle');
  await p.click('#theme-toggle');
  ok(errs.length === 0, 'console errors: ' + errs.join(' | '));
  if (shot) await p.screenshot({ path: shot, fullPage: true });
  console.log(`${width}: ${n} checks, ${bad} failures`);
  await b.close();
  process.exit(bad ? 1 : 0);
})().catch((e) => { console.log('ERROR ' + e); process.exit(2); });
