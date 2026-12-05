// TK-855: click test of the live «Бот» tab of :8090 (Sofia): node tk855_bot_tab_test.js <page url> <png>; PW = playwright-core path, CHROME = browser.
// Checks: the tab exists and opens bot.html in its frame, the bot's data is loaded (snapshot ≤ 10 min old), tables filled, a row opens a canvas chart,
// no JS errors. v2 (owner 04.12): no inner scroll (the frame is as tall as its page, no block scrolls), no version line on the tab, watched = only
// levels below the price with «↓» distances, tiles = sums of the closed-trades table (at two position / leverage settings), МПП / МПУ columns filled.
// One screenshot at 1920 with the first watched chart open.
// v3 (verifier 04.12): the status reads the data age (green «Работает», «Возраст данных N мин», «Монет» from the data); argv[4] = a copy of bot.html
// whose bot.json snapshot is 30+ min old → red «Данные устарели: N мин» (1920 and 375, no JS errors on load).
// v4 (coordinator 04.12): argv[4] copy also has status.json with a 30+ min old heartbeat (red); argv[5] = a copy with old data but a fresh heartbeat
// and last = skipped → amber «Пропущен цикл: идёт другой прогон», not red.
const pw = require(process.env.PW);
const ok = (c, m) => { if (!c) { console.error('FAIL ' + m); process.exitCode = 1; } else console.log('ok ' + m); };
(async () => {
  const b = await pw.chromium.launch({executablePath: process.env.CHROME, args: ['--no-sandbox']});
  const p = await b.newPage({viewport: {width: 1920, height: 1080}});
  const errs = []; p.on('pageerror', e => errs.push(String(e)));
  await p.goto(process.argv[2] + '#bot', {waitUntil: 'networkidle'});
  ok(await p.$('#toptabs button[data-tab="bot"]') !== null, 'tab «Бот» in the top bar');
  const fr = await (await p.waitForSelector('#botfr')).contentFrame();
  await fr.waitForFunction(() => typeof D !== 'undefined' && D && document.querySelectorAll('#tbWatch tr.row').length > 0, null, {timeout: 30000});
  const s = await fr.evaluate(() => ({snap: D.snapshot, closed: D.items.filter(x => x.state === 'closed').length, open: D.items.filter(x => x.state === 'open').length,
    watch: D.watched.length, active: D.checked_active, clock: document.querySelector('.clock').textContent}));
  console.log(JSON.stringify(s));
  ok(Date.now() - s.snap < 10 * 60e3, `data fresh: snapshot ${new Date(s.snap).toISOString()}`);
  const st = await fr.evaluate(() => ({txt: document.querySelector('.st-main').textContent, red: document.querySelector('.status').classList.contains('stale'),
    age: document.getElementById('dataAge').textContent, coins: document.getElementById('coins').textContent, dc: D.coins}));
  ok(!st.red && /^(Работает · без ордеров|Пропущен цикл: идёт другой прогон)$/.test(st.txt) && /^\d+ мин$/.test(st.age) && st.coins === String(st.dc) && st.dc > 0, `status green «${st.txt}», age ${st.age}, coins ${st.coins} (data ${st.dc})`);
  ok(s.closed > 0 && s.watch > 0, `closed ${s.closed}, open ${s.open}, watched ${s.watch} (active coins ${s.active})`);
  const sc = await fr.evaluate(() => {
    const de = document.documentElement, fe = window.frameElement, bad = [];
    for (const e of document.querySelectorAll('body *')) { const o = getComputedStyle(e).overflowY; if ((o === 'auto' || o === 'scroll') && e.scrollHeight > e.clientHeight + 1) bad.push(e.className || e.tagName); }
    return {fh: fe.getBoundingClientRect().height, bh: document.body.getBoundingClientRect().height, inner: de.scrollHeight - de.clientHeight, bad};
  });
  ok(Math.abs(sc.fh - sc.bh) <= 2 && sc.inner <= 1 && sc.bad.length === 0, `no inner scroll: frame ${sc.fh} px = page ${sc.bh} px, frame overflow ${sc.inner}, scrolling blocks [${sc.bad}]`);
  ok(await p.evaluate(() => { const v = document.getElementById('page-version'); return !v || getComputedStyle(v).display === 'none'; }), 'no version / engine line on the tab');
  const w = await fr.evaluate(() => ({n: D.watched.length, above: D.watched.filter(x => !(x.close > x.level)).length, rows: document.querySelectorAll('#tbWatch tr.row').length,
    cells: [...document.querySelectorAll('#tbWatch tr.row')].map(r => [r.children[3].textContent, r.children[4].textContent, r.children[4].querySelector('[title]')?.title || ''])}));
  ok(w.above === 0 && w.rows === w.n && w.cells.every(([z, l, t]) => (z.startsWith('↓') || /зоне|позиции/.test(z)) && l.startsWith('↓') && t.startsWith('цена должна опуститься на')), `watched: ${w.rows} rows, all levels below the price, distances «↓», tooltip «цена должна опуститься на …»`);
  for (const [m, lev] of [[500, 3], [1000, 5]]) {
    const t = await fr.evaluate(async ([m, lev]) => {
      const i = document.getElementById('inM'); i.value = m; i.dispatchEvent(new Event('input'));
      const l = document.getElementById('inL'); l.value = lev; l.dispatchEvent(new Event('change'));
      const num = q => parseFloat(q.replace(/\s/g, '').replace('−', '-').replace(',', '.'));
      const rows = [...document.querySelectorAll('#tbClosed tbody tr.row')], usd = rows.map(r => num(r.children[6].textContent)), pct = rows.map(r => num(r.children[7].textContent));
      const kinds = rows.map(r => r.children[5].textContent), sm = a => a.reduce((x, y) => x + y, 0);
      const win = usd.filter((u, i) => u > 0 && kinds[i] !== 'стоп'), loss = usd.filter((u, i) => u < 0 || kinds[i] === 'стоп');
      return {sum: sm(usd), sp: sm(pct), n: rows.length, w: win.length, l: loss.length, aw: sm(win) / win.length, al: sm(loss) / loss.length,
        tPnl: num(document.getElementById('tPnl').textContent), tPnlP: num(document.getElementById('tPnlP').textContent), tWr: document.getElementById('tWrS').textContent,
        tRr: num(document.getElementById('tRr').textContent), tRrS: document.getElementById('tRrS').textContent, mf: [...document.querySelectorAll('#tbClosed tbody tr.row')].every(r => /\$/.test(r.children[8].textContent) && /\$/.test(r.children[9].textContent)),
        sh: document.getElementById('tShT').title, shv: document.getElementById('tSh').textContent};
    }, [m, lev]);
    console.log(JSON.stringify(t));
    ok(Math.abs(t.tPnl - t.sum) < 0.015 * t.n && Math.abs(t.tPnlP - t.sp) < 0.15, `${m} $ × ${lev}: tile P&L ${t.tPnl} $ / ${t.tPnlP} % = table sum ${t.sum.toFixed(2)} $ / ${t.sp.toFixed(1)} %`);
    ok(t.tWr.includes(`${t.w} из ${t.n}`) && Math.abs(t.tRr - t.aw / Math.abs(t.al)) < 0.02 && t.tRrS.includes(`минус ${t.l}`), `win rate ${t.tWr}; R:R ${t.tRr} = ${(t.aw / Math.abs(t.al)).toFixed(2)} (wins ${t.w}, losses ${t.l})`);
    ok(t.mf && (t.n >= 30 || t.sh.startsWith('мало сделок: ' + t.n)), `МПП / МПУ cells filled; Sharpe ${t.shv}, tooltip «${t.sh.slice(0, 20)}…»`);
  }
  await fr.evaluate(() => { const i = document.getElementById('inM'); i.value = 500; i.dispatchEvent(new Event('input')); const l = document.getElementById('inL'); l.value = 3; l.dispatchEvent(new Event('change')); });
  await fr.click('#tbWatch tr.row >> nth=0');
  ok((await fr.$$('#tbWatch tr.det .lw canvas')).length > 0, 'a watched row opens a chart');
  await fr.$eval('#tbWatch tr.det', e => e.scrollIntoView({block: 'center'}));
  await p.waitForTimeout(300);
  await p.screenshot({path: process.argv[3]});
  ok(errs.length === 0, 'no JS errors ' + errs.join(' | '));
  if (process.argv[4]) {
    for (const [w, h] of [[1920, 1080], [375, 812]]) {
      const q = await b.newPage({viewport: {width: w, height: h}}); const e2 = []; q.on('pageerror', e => e2.push(String(e)));
      await q.goto(process.argv[4], {waitUntil: 'networkidle'});
      await q.waitForFunction(() => typeof D !== 'undefined' && D, null, {timeout: 30000});
      const r = await q.evaluate(() => ({txt: document.querySelector('.st-main').textContent, red: document.querySelector('.status').classList.contains('stale'),
        dot: getComputedStyle(document.querySelector('.dot')).backgroundColor, age: Math.floor((Date.now() - D.snapshot) / 60e3)}));
      ok(r.red && /^Данные устарели: \d+ мин$/.test(r.txt) && Math.abs(parseInt(r.txt.split(': ')[1]) - r.age) <= 1 && r.age >= 30 && r.dot === 'rgb(239, 68, 68)', `${w}: stale copy → «${r.txt}», dot ${r.dot}`);
      ok(e2.length === 0, `${w}: no JS errors on load ` + e2.join(' | '));
      if (w === 375) await q.screenshot({path: process.argv[3].replace('.png', '-stale-375.png')});
      await q.close();
    }
  }
  if (process.argv[5]) {
    const q = await b.newPage({viewport: {width: 1920, height: 1080}}); const e3 = []; q.on('pageerror', e => e3.push(String(e)));
    await q.goto(process.argv[5], {waitUntil: 'networkidle'});
    await q.waitForFunction(() => typeof D !== 'undefined' && D && HB, null, {timeout: 30000});
    const r = await q.evaluate(() => ({txt: document.querySelector('.st-main').textContent, red: document.querySelector('.status').classList.contains('stale'),
      dot: getComputedStyle(document.querySelector('.dot')).backgroundColor, age: document.getElementById('dataAge').textContent}));
    ok(!r.red && r.txt === 'Пропущен цикл: идёт другой прогон' && r.dot === 'rgb(245, 158, 11)', `skipped copy (data age ${r.age}, fresh heartbeat) → amber «${r.txt}», dot ${r.dot}`);
    ok(e3.length === 0, 'skipped copy: no JS errors ' + e3.join(' | '));
    await q.close();
  }
  await b.close();
})().catch(e => { console.error(e); process.exit(1); });
