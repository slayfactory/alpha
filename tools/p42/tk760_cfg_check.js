// П-42 TK-760: клик-тест вкладки «Конфиг» (data/config/run.json + tips.json). VPS София (node18, playwright-core), НЕ на ПК владельца; живая :8090.
// Запуск: PW=/root/arb-settings-test/node_modules/playwright-core CHROME=/usr/bin/google-chrome node tk760_cfg_check.js <url> <каталог выхода> <ширина>
// Проверки: вкладка открывается; строк == строк run.json; у каждой строки подсказка, наведение (1280) / касание (390) каждой строки показывает ровно текст tips.json; выключенные правила владельца помечены;
// монеты свёрнуты («N монет ▸») и раскрываются; «прошлые периоды» подсвечивают отличающиеся значения; «копировать текстом» → ровно data/trades/config.txt; подсказки строк блока «Конфиг прогона» на «Эквити»;
// нет перелива вправо, нет ошибок консоли.
const {chromium} = require(process.env.PW || 'playwright-core');
const fs = require('fs');
const [url, out, widthArg] = process.argv.slice(2);
const W = +(widthArg || 1280), H = W <= 640 ? 800 : 900, touch = W <= 640;
fs.mkdirSync(out, {recursive: true});
const res = [];
const ok = (name, cond, info) => { res.push({name, ok: !!cond, info}); console.log((cond ? 'PASS ' : 'FAIL ') + name + (info != null ? ' — ' + JSON.stringify(info).slice(0, 300) : '')); };
(async () => {
  const b = await chromium.launch(process.env.CHROME ? {executablePath: process.env.CHROME, args: ['--no-sandbox']} : {});
  const ctx = await b.newContext({viewport: {width: W, height: H}, hasTouch: touch, isMobile: touch});
  const pg = await ctx.newPage();
  const errs = [];
  pg.on('pageerror', e => errs.push(String(e)));
  pg.on('console', m => { if (m.type() === 'error') errs.push(m.text()); });
  await pg.addInitScript(() => { const o = document.execCommand.bind(document); window.__copied = null; document.execCommand = c => { if (c === 'copy') { window.__copied = document.activeElement && document.activeElement.value; return true; } return o(c); }; });
  const base = url.split('#')[0];
  const doc = await (await ctx.request.get(base + 'data/config/run.json')).json();
  const tips = await (await ctx.request.get(base + 'data/config/tips.json')).json();
  const cfg = await (await ctx.request.get(base + 'data/trades/config.txt')).text();
  await pg.goto(base + '#equity', {waitUntil: 'networkidle'});
  const tabBtn = pg.locator('#toptabs button', {hasText: 'Конфиг'});
  ok('кнопка вкладки «Конфиг»', await tabBtn.count() === 1);
  await tabBtn.click();
  await pg.waitForSelector('#config .cf-t tr', {timeout: 15000});
  ok('вкладка открыта, адрес #config', (await pg.isVisible('#pane-config')) && (await pg.evaluate(() => location.hash)).startsWith('#config'));
  const rows = pg.locator('#config .cf-t tr');
  const n = await rows.count();
  ok('строк == строк run.json', n === doc.rows.length, {n, want: doc.rows.length});
  const keys = await rows.evaluateAll(a => a.map(x => x.dataset.tip));
  ok('у каждой строки подсказка (подсказок == строк)', keys.filter(k => k && tips[k]).length === n, {miss: keys.filter(k => !tips[k])});
  ok('подсказки ≤ 8 слов', Object.entries(tips).filter(([k]) => k !== '_').every(([, t]) => t.split(/\s+/).length <= 8), Object.entries(tips).filter(([k, t]) => k !== '_' && t.split(/\s+/).length > 8));
  // TK-761: группа «Не используется в прогоне» свёрнута (lx, lw, lk, ld, lsl, bt) и раскрывается
  const un = pg.locator('#config details.cf-unused');
  const unKeys = await un.locator('tr').evaluateAll(a => a.map(x => x.dataset.key));
  ok('«Не используется в прогоне» свёрнута, ключи lx lw lk ld lsl bt', (await un.count()) === 1 && !(await un.evaluate(d => d.open)) && ['lx', 'lw', 'lk', 'ld', 'lsl', 'bt'].every(k => unKeys.includes(k)), unKeys);
  await un.locator('summary').click();
  ok('группа раскрывается', await un.evaluate(d => d.open));
  let shown = 0; const bad = [];
  for (let i = 0; i < n; i++) {
    const r = rows.nth(i);
    await r.scrollIntoViewIfNeeded();
    if (touch) { await r.locator('td').first().tap(); await pg.waitForTimeout(350); } else await r.locator('td').first().hover();      // касания реже двойного (350 мс)
    const t = await pg.evaluate(() => { const e = document.getElementById('tip'); return e.style.display === 'block' ? e.textContent : null; });
    if (t === tips[keys[i]]) shown++; else bad.push([keys[i], t]);
  }
  ok((touch ? 'касание' : 'наведение') + ': подсказка у каждой строки', shown === n, {shown, n, bad: bad.slice(0, 5)});
  if (touch) {      // повторное касание той же строки прячет подсказку
    const r = rows.nth(n - 1); await pg.waitForTimeout(400); await r.locator('td').first().tap();
    ok('касание: повторное прячет', await pg.evaluate(() => document.getElementById('tip').style.display === 'none'));
  }
  const offs = await pg.$$eval('#config tr.cf-off', a => a.map(x => x.dataset.key));
  ok('выключенные правила владельца помечены', ['fm', 'ft', 'fc'].every(k => offs.includes(k)), offs);
  const det = pg.locator('#config details.cf-list').first();
  ok('монеты свёрнуты «N монет ▸»', /^\d+ монет ▸$/.test(await det.locator('summary').textContent()) && !(await det.evaluate(x => x.open)), await det.locator('summary').textContent());
  await det.locator('summary').click();
  ok('монеты раскрываются', await det.evaluate(x => x.open) && (await det.locator('.cf-coins').isVisible()));
  await pg.screenshot({path: `${out}/c${W}-d30.png`, fullPage: true});
  const ndiff = doc.rows.filter(r => r.kind === 'param' && r.other != null && r.other !== r.val).length;
  await pg.click('#config button[data-per="old"]');
  const seen = await pg.$$eval('#config tr.cf-diff', a => a.length);
  ok('прошлые периоды: отличия подсвечены', seen === ndiff && ndiff > 0, {seen, ndiff});
  await pg.screenshot({path: `${out}/c${W}-old.png`, fullPage: true});
  await pg.click('#config button[data-per="d30"]');
  await pg.click('#config button[data-act="copy"]');
  await pg.waitForTimeout(300);
  ok('«копировать текстом» → config.txt', (await pg.evaluate(() => window.__copied)) === cfg);
  ok('нет перелива вправо', await pg.evaluate(() => document.documentElement.scrollWidth <= innerWidth + 1), await pg.evaluate(() => [document.documentElement.scrollWidth, innerWidth]));
  // блок «Конфиг прогона» на «Эквити»: подсказки строк из того же tips.json
  await pg.click('#toptabs button[data-tab="equity"]').catch(() => pg.locator('#toptabs button', {hasText: 'Эквити'}).click());
  await pg.waitForSelector('.eqb[data-block="run-config"] pre .ln[data-tip]', {timeout: 15000});
  const ln = pg.locator('.eqb[data-block="run-config"] pre .ln[data-tip]').first();
  const k0 = await ln.getAttribute('data-tip');
  if (touch) await ln.tap(); else await ln.hover();
  ok('«Эквити»: подсказка строки конфига', (await pg.evaluate(() => document.getElementById('tip').textContent)) === tips[k0], k0);
  ok('нет ошибок консоли', errs.length === 0, errs.slice(0, 3));
  await b.close();
  fs.writeFileSync(`${out}/c${W}.json`, JSON.stringify(res, null, 1));
  console.log(`ИТОГ config ${W}: ${res.filter(r => r.ok).length}/${res.length}`);
  process.exit(res.every(r => r.ok) ? 0 : 1);
})().catch(e => { console.error(e); process.exit(2); });
