// TK-855 mockup v3 click test + screenshots on Sofia: node tk855_shot2.js <file-url> <out-prefix>; PW = playwright-core path, CHROME = browser.
// 1920: one PNG per chart kind (closed trade / open position / watched level) with the crosshair on, plus a zoomed-out watched chart with the
// most levels; 375: watched chart open. Checks: no JS errors, no horizontal overflow, every row opens and closes a chart (canvas), the default view
// holds the pivots the level was built from and the trade / level, wheel zooms, drag pans back in time, crosshair shows OHLC, «К сделке» returns,
// «Позиция, $» / «Плечо» recompute $, %, drawdown, equity.
const pw = require(process.env.PW);
const ok = (c, m) => { if (!c) { console.error('FAIL ' + m); process.exitCode = 1; } else console.log('ok ' + m); };
(async () => {
  const b = await pw.chromium.launch({executablePath: process.env.CHROME, args: ['--no-sandbox']});
  for (const w of [1920, 375]) {
    const p = await b.newPage({viewport: {width: w, height: w > 1000 ? 1080 : 812}, deviceScaleFactor: w > 1000 ? 1 : 2});
    const errs = []; p.on('pageerror', e => errs.push(String(e))); p.on('console', m => { if (m.type() === 'error') errs.push(m.text()); });
    await p.goto(process.argv[2]);
    const txt = s => p.$eval(s, e => e.textContent);
    const ov = () => p.evaluate(() => document.documentElement.scrollWidth - innerWidth);
    // visible range of the chart in table t (GMT+4 seconds) + the item's key moments
    const rng = t => p.evaluate(t => { const bx = [...document.querySelectorAll(`${t} tr.det *`)].find(e => e.chart); const r = bx.chart.timeScale().getVisibleRange(); return r && {from: r.from, to: r.to}; }, t);
    ok(await ov() <= 0, `${w}: no horizontal overflow`);
    ok(/GMT\+4/.test(await txt('.clock')), `${w}: one clock in the header: ${await txt('.clock')}`);
    let best = [0, -1];
    for (const t of ['#tbClosed', '#tbOpen', '#tbWatch']) {
      const n = await p.$$eval(`${t} tr.row`, r => r.length);
      for (let i = 0; i < n; i++) {
        await p.click(`${t} tr.row >> nth=${i}`);
        const c = await p.$$eval(`${t} tr.det .lw canvas`, r => r.length);
        const lg = await txt(`${t} tr.det .lg`), nl = +((lg.match(/другие уровни монеты \((\d+)\)/) || [])[1] ?? -1);
        ok(c > 0 && /вершины/.test(lg) && nl >= 0, `${w}: ${t} row ${i} opens a chart (${c} canvases, ${nl} other levels)`);
        if (t === '#tbWatch' && nl > best[1]) best = [i, nl];
        if (i === 0 && w > 1000) {
          await p.$eval(`${t} tr.det`, e => e.scrollIntoView({block: 'center'})); await p.waitForTimeout(100);
          const box = await p.$(`${t} tr.det .lw`), bb = await box.boundingBox(), cx = bb.x + bb.width / 2, cy = bb.y + bb.height / 2;
          const r0 = await rng(t);
          await p.mouse.move(cx, cy); for (let k = 0; k < 10; k++) { await p.mouse.wheel(0, 120); await p.waitForTimeout(30); } await p.waitForTimeout(150);
          const r1 = await rng(t);
          ok(r1.to - r1.from > (r0.to - r0.from) * 1.2, `${w}: ${t} wheel zooms out (${Math.round((r0.to - r0.from) / 3600)} h → ${Math.round((r1.to - r1.from) / 3600)} h)`);
          await p.mouse.move(cx - 200, cy); await p.mouse.down(); await p.mouse.move(cx + 200, cy, {steps: 8}); await p.mouse.up(); await p.waitForTimeout(150);
          const r2 = await rng(t);
          ok(r2.from < r1.from, `${w}: ${t} drag pans back in time (${Math.round((r1.from - r2.from) / 3600)} h)`);
          await p.click(`${t} tr.det [data-home]`); await p.waitForTimeout(150);
          const r3 = await rng(t);
          ok(Math.abs(r3.from - r0.from) < 120 && Math.abs(r3.to - r0.to) < 120, `${w}: ${t} «К …» returns to the default view`);
          await p.mouse.move(cx + 40, cy - 30); await p.waitForTimeout(100);
          ok(/откр/.test(await txt(`${t} tr.det .ohlc`)), `${w}: ${t} crosshair shows OHLC`);
          // the default view holds the pivots of the level and the entry / now
          const cov = await p.evaluate(([t, r]) => { const bx = [...document.querySelectorAll(`${t} tr.det *`)].find(e => e.chart), x = bx.item, T = ms => ms / 1000 + 4 * 3600;
            const piv = (x._piv || []).map(q => T(q[0])), key = Math.floor(T(x.state === 'watch' ? D.snapshot : x.entry) / 60) * 60;
            return {n: piv.length, ok: piv.length > 0 && Math.min(...piv) >= r.from && key <= r.to && key >= r.from}; }, [t, r0]);
          ok(cov.ok, `${w}: ${t} default view ${new Date(r0.from * 1e3).toISOString().slice(5, 16)} → ${new Date(r0.to * 1e3).toISOString().slice(5, 16)} (GMT+4) holds ${cov.n} pivots and the entry / now`);
          await p.$eval(`${t} tr.det`, e => e.scrollIntoView({block: 'center'}));
          const bb2 = await box.boundingBox(); await p.mouse.move(bb2.x + bb2.width * 0.6, bb2.y + bb2.height * 0.4); await p.waitForTimeout(150);
          await p.screenshot({path: `${process.argv[3]}-1920-${{'#tbClosed': 'closed', '#tbOpen': 'open', '#tbWatch': 'watch'}[t]}.png`});
        }
        await p.click(`${t} tr.row >> nth=${i}`);
      }
      ok(await p.$$eval(`${t} tr.det`, r => r.length) === 0, `${w}: ${t} rows close`);
    }
    // controls
    const before = {acc: await txt('#tAcc'), dd: await txt('#tDD'), ddp: await txt('#tDDp'), sum: await txt('#hClosed'), pnl: await txt('#tbOpen tbody td:nth-child(6)'), eq: await p.$eval('#eq polyline', e => e.getAttribute('points'))};
    await p.fill('#inM', '1000'); await p.selectOption('#inL', '6');
    const after = {acc: await txt('#tAcc'), dd: await txt('#tDD'), ddp: await txt('#tDDp'), sum: await txt('#hClosed'), pnl: await txt('#tbOpen tbody td:nth-child(6)'), eq: await p.$eval('#eq polyline', e => e.getAttribute('points'))};
    for (const k of ['acc', 'dd', 'ddp', 'sum', 'pnl']) ok(before[k] !== after[k], `${w}: ${k} recomputed`);
    ok((await txt('#effPos')).replace(/\s/g, '') === '6000$', `${w}: position in the trade = 1000 × 6`);
    await p.fill('#inM', '500'); await p.selectOption('#inL', '3');
    ok(await txt('#tAcc') === before.acc && await txt('#tDD') === before.dd, `${w}: back to 500 × 3 restores the numbers`);
    if (w > 1000) {
      // zoomed out: the watched coin with the most levels, 15m candles, three days on screen
      await p.click(`#tbWatch tr.row >> nth=${best[0]}`);
      await p.click('#tbWatch tr.det [data-tf="900"]'); await p.waitForTimeout(100);
      await p.evaluate(() => { const bx = [...document.querySelectorAll('#tbWatch tr.det *')].find(e => e.chart); bx.chart.timeScale().fitContent(); });
      await p.$eval('#tbWatch tr.det', e => e.scrollIntoView({block: 'center'}));
      await p.waitForTimeout(150);
      await p.screenshot({path: `${process.argv[3]}-1920-zoomout.png`});
      console.log(`zoomout: watched row ${best[0]}, ${best[1]} other levels`);
    } else {
      await p.click('#tbWatch tr.row >> nth=0');
      ok(await ov() <= 0, '375: no overflow with a chart open');
      await p.screenshot({path: `${process.argv[3]}-375.png`, fullPage: true});
    }
    ok(errs.length === 0, `${w}: no JS errors ${errs.join(' | ')}`);
    await p.close();
  }
  await b.close();
})().catch(e => { console.error(e); process.exit(1); });
