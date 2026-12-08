// TK-967 click-test of the page «Памп — промежуточно» (:8090/pump/, PS-1265 per-seed view) on Sofia: node tk967_check.js <url> <width> [shot.png]
// env PW = playwright-core module path, CHROME = browser binary (memory sofia-click-tests). Prints «N checks, M failures»; exit 1 on a failure.
const { chromium } = require(process.env.PW || 'playwright-core');
const [url, width, shot] = [process.argv[2], +process.argv[3] || 1280, process.argv[4]];
let n = 0, bad = 0;
const ok = (c, msg) => { n++; if (!c) { bad++; console.log('FAIL ' + msg); } };
const usd = (v) => { const r = Math.round(v), s = Math.abs(r).toLocaleString('ru-RU'); return (r < 0 ? '−' : r > 0 ? '+' : '') + '$' + s; };
const int = (v) => Math.round(v).toLocaleString('ru-RU');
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
  const leg = await p.textContent('.legend-card');
  for (const w of ['Сид', 'Плацебо', 'лучший', 'Смерть', 'ликвидация изолированной позиции', '1 500 $', 'Промежуточно, не вердикт', 'POWER']) ok(leg.includes(w), 'legend: ' + w);
  ok(await p.evaluate(() => document.querySelector('#body > section').classList.contains('legend-card')), 'legend on top');
  const histRows = await p.$$eval('#body > section:last-of-type tbody tr', (r) => r.length);
  ok(histRows === D.history.length, `history rows ${histRows} vs ${D.history.length}`);
  if (!D.waiting) {
    const A = Object.fromEntries(D.arms.map((a) => [a.name, a]));
    const pls = D.arms.filter((a) => a.pre === 'pl'), rls = D.arms.filter((a) => a.pre === 'rl');
    const bp = A['pl_' + D.best_pl];
    ok(pls.every((a) => a.marked <= bp.marked), 'best placebo = max placebo marked');
    ok(D.rank.rl.every((s, i) => i === 0 || A['rl_' + D.rank.rl[i - 1]].marked >= A['rl_' + s].marked), 'RL ranked best first');
    ok(D.nbeat === rls.filter((a) => a.marked > bp.marked).length, 'nbeat');
    // per-seed table — the second section, the first after the legend
    const rows = await p.$$eval('#body > section:nth-of-type(2) > .card-b > .scroll tbody tr', (r) => r.map((x) => ({ c: [...x.cells].map((c) => c.textContent.trim()), k: x.className })));
    ok(rows.length === rls.length + 2, `seed rows ${rows.length}`);
    D.rank.rl.forEach((s, i) => {
      const a = A['rl_' + s], r = rows[i];
      ok(r && r.c[0].includes('№' + (i + 1) + ' · RL ' + s), `row ${i + 1} = RL ${s}: ${r && r.c[0]}`);
      ok(r && r.c[1] === usd(a.marked), `RL ${s} $ ${r && r.c[1]} vs ${usd(a.marked)}`);
      ok(r && r.c[2] === usd(a.marked - bp.marked), `RL ${s} vs best placebo`);
      ok(r && r.c[3] === (a.beat ? 'да' : 'нет') && a.beat === (a.marked > bp.marked), `RL ${s} beat flag`);
      ok(r && r.c[4] === int(a.n) && r.c[7].endsWith(usd(a.stop[1])) && r.c[8].endsWith(usd(a.small[1])), `RL ${s} trades / stops / small`);
    });
    const br = rows[rls.length];
    ok(br && br.k.includes('bar') && br.c[0].replace(/\s+/g, ' ').includes('лучшее плацебо ' + D.best_pl) && br.c[1] === usd(bp.marked), 'best placebo row');
    const gr = rows[rls.length + 1];
    ok(gr && gr.k.includes('grey') && gr.c[0].includes('не критерий') && gr.c[1] === usd(D.means.rl.marked), 'grey mean row last');
    ok((await p.textContent('#body > section:nth-of-type(2) .card-h')).includes(D.nbeat + ' из ' + D.seeds.length), 'nbeat in header');
    const others = await p.$$eval('#others tbody tr', (r) => r.length);
    ok(others === pls.length - 1, 'other placebo seeds in details');
    // 6-h blocks
    const B = D.blocks;
    const brows = await p.$$eval('#body > section:nth-of-type(3) tbody tr', (r) => r.map((x) => [...x.cells].map((c) => c.textContent.trim())));
    ok(brows.length === B.t0.length && brows.every((r) => r.length === rls.length + 3), `block rows ${brows.length} x ${brows[0] && brows[0].length}`);
    const lastEq = D.equity.t.length - 1;
    for (const nm of D.rank.rl.map((s) => 'rl_' + s).concat(['pl_' + D.best_pl])) {
      const s = B.arms[nm].usd.reduce((x, y) => x + y, 0);
      ok(Math.abs(s - D.equity.arms[nm][lastEq]) < 0.05 && Math.abs(s - A[nm].marked) < 0.05, `blocks sum = equity end = marked ${nm}`);
      ok(B.arms[nm].deaths.reduce((x, y) => x + y, 0) === A[nm].deaths, `blocks deaths sum ${nm}`);
    }
    ok(Math.abs(B.hold.reduce((x, y) => x + y, 0) - D.hold.usd) < 0.05, 'HOLD blocks sum = HOLD');
    ok(brows[0] && brows[0][1].startsWith(usd(B.arms['rl_' + D.rank.rl[0]].usd[0])), 'first block cell');
    // equity
    const paths = await p.$$eval('#eq svg path', (e) => e.map((x) => ({ n: x.dataset.n, l: x.getAttribute('d').length, w: x.getAttribute('stroke-width') })));
    ok(paths.length === rls.length + 2 && paths.every((x) => x.l > 20), `equity lines ${paths.length}`);
    ok(paths.find((x) => x.n === 'rl_' + D.rank.rl[0]).w === '3.5' && paths.filter((x) => x.w === '3.5').length === 1, 'best RL seed bold');
    ok(paths.some((x) => x.n === 'pl_' + D.best_pl) && paths.some((x) => x.n === 'hold'), 'best placebo + HOLD lines');
    await p.$eval('#eq-hit', (e) => e.scrollIntoView({ block: 'center' }));      // the chart is below the fold now (legend, seeds, blocks first)
    const bb = await p.$eval('#eq-hit', (e) => { const r = e.getBoundingClientRect(); return { x: r.x, y: r.y, w: r.width, h: r.height }; });
    await p.mouse.move(bb.x + bb.w - 0.2, bb.y + bb.h / 2);
    const tip = await p.$eval('#tip', (e) => ({ vis: getComputedStyle(e).display, rows: e.querySelectorAll('.r').length, txt: e.textContent, right: e.getBoundingClientRect().right }));
    ok(tip.vis === 'block' && tip.rows === rls.length + 2, 'tooltip rows');
    ok(tip.txt.includes(usd(D.equity.arms['pl_' + D.best_pl][lastEq])) && tip.txt.includes(usd(D.hold.usd)), `tooltip last point ${tip.txt}`);
    ok(tip.right <= width, 'tooltip inside the viewport');
    ok(Math.abs(D.equity.hold[lastEq] - D.hold.usd) < 0.01, 'HOLD line end = HOLD');
    const kr = await p.$$eval('#body > section:nth-of-type(5) tbody tr', (r) => r.length);
    ok(kr === rls.length + 2, `kinds rows ${kr}`);
  }
  ok(await p.evaluate(() => document.documentElement.scrollWidth <= window.innerWidth), 'no horizontal page scroll');
  if (width >= 1280 && !D.waiting) ok(await p.$eval('table.seeds', (t) => t.parentElement.scrollWidth <= t.parentElement.clientWidth + 1), 'seed table fits at 1280 (no inner scroll)');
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
