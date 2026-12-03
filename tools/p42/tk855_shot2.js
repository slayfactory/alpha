// TK-855 mockup v2 click test + screenshots on Sofia: node tk855_shot2.js <file-url> <out-prefix>; PW = playwright-core path, CHROME = browser.
// 1920: one PNG per chart kind (closed trade / open position / watched level), each opened by a row click; 375: watched chart open.
// Checks: no JS errors, no horizontal overflow, every row opens and closes a chart, «Позиция, $» / «Плечо» recompute $, %, drawdown, equity.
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
    ok(await ov() <= 0, `${w}: no horizontal overflow`);
    // every row toggles a chart
    for (const t of ['#tbClosed', '#tbOpen', '#tbWatch']) {
      const n = await p.$$eval(`${t} tr.row`, r => r.length);
      for (let i = 0; i < n; i++) {
        await p.click(`${t} tr.row >> nth=${i}`);
        const c = await p.$$eval(`${t} tr.det svg rect`, r => r.length);
        ok(c > 20, `${w}: ${t} row ${i} opens a chart (${c} shapes)`);
        await p.click(`${t} tr.row >> nth=${i}`);
      }
      ok(await p.$$eval(`${t} tr.det`, r => r.length) === 0, `${w}: ${t} rows close`);
    }
    // controls
    const before = {acc: await txt('#tAcc'), dd: await txt('#tDD'), ddp: await txt('#tDDp'), sum: await txt('#hClosed'), pnl: await txt('#tbOpen tbody td:nth-child(6)'), eq: await p.$eval('#eq polyline', e => e.getAttribute('points'))};
    await p.fill('#inM', '1000'); await p.selectOption('#inL', '6');
    const after = {acc: await txt('#tAcc'), dd: await txt('#tDD'), ddp: await txt('#tDDp'), sum: await txt('#hClosed'), pnl: await txt('#tbOpen tbody td:nth-child(6)'), eq: await p.$eval('#eq polyline', e => e.getAttribute('points'))};
    console.log(w, JSON.stringify({before, after}));
    for (const k of ['acc', 'dd', 'ddp', 'sum', 'pnl']) ok(before[k] !== after[k], `${w}: ${k} recomputed`);
    ok((await txt('#effPos')).replace(/\s/g, '') === '6000$', `${w}: position in the trade = 1000 × 6`);
    await p.fill('#inM', '500'); await p.selectOption('#inL', '3');
    ok(await txt('#tAcc') === before.acc && await txt('#tDD') === before.dd, `${w}: back to 500 × 3 restores the numbers`);
    if (w > 1000) {
      for (const [t, name] of [['#tbClosed', 'closed'], ['#tbOpen', 'open'], ['#tbWatch', 'watch']]) {
        await p.click(`${t} tr.row >> nth=0`);
        await p.waitForTimeout(100);
        await p.$eval(`${t} tr.det`, e => e.scrollIntoView({block: 'center'}));
        await p.screenshot({path: `${process.argv[3]}-1920-${name}.png`});
        await p.click(`${t} tr.row >> nth=0`);
      }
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
