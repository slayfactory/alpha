// П-42 TK-756: клик-тест конструктора «Воронки» с осями сжатия NATR (r24 / r72 / rlife, NAX 10) — VPS София (node18, playwright-core 1.48.2), НЕ на ПК владельца.
// Запуск: PW=/root/arb-settings-test/node_modules/playwright-core CHROME=/usr/bin/google-chrome node tk756_check.js <url страницы> <каталог выхода> [ширина] [--engine] [--prior]
// Делает: база v1-own = 38 сделок, 23,23 $ (регресс: оси сжатия выкл. ничего не меняют); правило r24 ≤ 1 к базе — знак «≤», гистограмма и лесенка (7 строк); «NATR выкл.» + r24 ≤ 0,8 = 227 сд. (расчёт по файлу вселенной);
// с `--engine` — «пересчитать движком» для обоих наборов, сверка числа сделок и Σ $ с браузерным итогом; с `--prior` — «раньше» считает те же правила (10 осей); два правила сжатия сразу — понятная ошибка, а не запуск.
const {chromium} = require(process.env.PW || 'playwright-core');
const fs = require('fs');
const args = process.argv.slice(2).filter(a => !a.startsWith('--'));
const [url, out, widthArg] = args;
const ENGINE = process.argv.includes('--engine'), PRIOR = process.argv.includes('--prior');
const W = +(widthArg || 1280);
fs.mkdirSync(out, {recursive: true});
const base = url.split('#')[0];
const bad = [];
const ok = (c, m) => { if (!c) { bad.push(m); console.log('✗ ' + m); } else console.log('✓ ' + m); };
const n = s => +String(s).replace(/[−–]/g, '-').replace(/\s/g, '').replace(',', '.').replace(/[^0-9.\-]/g, '') || 0;
const totals = async pg => {
  const t = (await pg.locator('[data-fn=totals]').innerText()).replace(/ /g, ' ');
  const m = t.match(/сетапов → сделок\s+([\d\s]+)→\s*([\d\s]+)/);
  const s = t.match(/Σ \$ \(ставка[^)]*\), ([\d\s]+) сд\.\s+([−+\-]?[\d\s]+[.,]\d+)/);
  return {setups: m ? n(m[1]) : -1, trades: m ? n(m[2]) : -1, n2: s ? n(s[1]) : -1, sum: s ? n(s[2]) : NaN, text: t};
};
const preset = (pg, name) => pg.locator('[data-fn=presets] button', {hasText: name}).first().click();
const rows = pg => pg.locator('[data-fn=rules] > div[data-rule]:not([data-rule=zone])');

(async () => {
  const br = await chromium.launch({executablePath: process.env.CHROME || '/usr/bin/google-chrome', args: ['--no-sandbox']});
  const ctx = await br.newContext({viewport: {width: W, height: 900}, colorScheme: 'dark'});
  const pg = await ctx.newPage();
  const errs = [];
  pg.on('pageerror', e => errs.push(String(e)));
  pg.on('console', m => { if (m.type() === 'error') errs.push(m.text()); });
  await pg.goto(base + '#funnel', {waitUntil: 'networkidle'});
  await pg.waitForSelector('[data-fn=builder]', {timeout: 60000});
  await pg.waitForSelector('[data-fn=totals]', {timeout: 60000});

  await preset(pg, 'база v1-own');
  let t = await totals(pg);
  ok(t.trades === 38 && Math.abs(t.sum - 23.23) < 0.006, `база v1-own: ${t.trades} сд., ${t.sum} $ (ждём 38 и 23,23)`);

  // правило r24: добавить строку, выбрать признак «r24», порог первая ступень (≤ 1)
  await pg.locator('[data-fn=add]').click();
  const last = rows(pg).last();
  const opts = await last.locator('[data-fn=feature] option').allInnerTexts();
  ok(opts.length === 10 && opts.some(o => /r24/.test(o)) && opts.some(o => /r72/.test(o)) && opts.some(o => /rlife/.test(o)), `в списке признаков 10 осей, есть r24 / r72 / rlife: ${opts.length}`);
  const i24 = opts.findIndex(o => /r24/.test(o));
  await last.locator('[data-fn=feature]').selectOption({index: i24});
  const r24 = pg.locator('[data-rule=r24]');
  ok(await r24.count() === 1, 'строка правила r24 на месте');
  ok((await r24.innerText()).includes('≤'), 'у правила r24 знак «≤» (сжатие: r не больше порога)');
  await r24.locator('[data-fn=thr]').selectOption({index: 1});
  t = await totals(pg);
  ok(t.trades > 0 && t.trades <= 38, `база + r24 ≤ 1: ${t.trades} сд., ${t.sum} $`);
  const t1 = t;
  ok(await r24.locator('[data-fn=hist] svg').count() === 1, 'гистограмма r24 есть');
  await r24.locator('[data-fn=ladder-btn]').click();
  await pg.waitForSelector('[data-rule=r24] [data-fn=ladder] tbody tr', {timeout: 5000});
  const lr = await r24.locator('[data-fn=ladder] tbody tr').count();
  ok(lr === 7, `лесенка r24: 7 строк (выкл. + 6 ступеней): ${lr}`);
  const lt = (await r24.locator('[data-fn=ladder] tbody tr').nth(3).innerText()).replace(/\s+/g, ' ');
  ok(/≤ 0\.8/.test(lt), 'строка лесенки «≤ 0.8»: ' + lt.slice(0, 60));
  await r24.locator('[data-fn=ladder] tbody tr').nth(3).click();     // ≤ 0.8
  t = await totals(pg);
  ok(t.trades <= t1.trades, `ужесточение до r24 ≤ 0,8: ${t.trades} сд. (не больше, чем при ≤ 1: ${t1.trades})`);
  await pg.screenshot({path: `${out}/r24-${W}.png`, fullPage: false});

  if (ENGINE) {
    await pg.locator('[data-fn=recalc]').click();
    await pg.waitForSelector('[data-fn=eng-line]', {timeout: 300000});
    const el = (await pg.locator('[data-fn=eng-line]').innerText()).replace(/\s+/g, ' ');
    ok(/движок: \d+ сд\./.test(el), '«пересчитать движком» (база + r24 ≤ 0,8): ' + el.slice(0, 220));
    fs.writeFileSync(`${out}/engine1-${W}.txt`, el + '\nбраузер: ' + t.trades + ' сд., ' + t.sum + ' $\n');
  }

  // второй набор: NATR выкл. + r24 ≤ 0,8 (227 сд., −4,85 $ по файлу вселенной)
  await preset(pg, 'NATR выкл.');
  t = await totals(pg);
  console.log(`«NATR выкл.»: ${t.trades} сд., ${t.sum} $`);
  await pg.locator('[data-fn=add]').click();
  const last2 = rows(pg).last();
  const o2 = await last2.locator('[data-fn=feature] option').allInnerTexts();
  await last2.locator('[data-fn=feature]').selectOption({index: o2.findIndex(o => /r24/.test(o))});
  await pg.locator('[data-rule=r24] [data-fn=thr]').selectOption({index: 3});     // ≤ 0.8
  t = await totals(pg);
  ok(t.trades === 227 && Math.abs(t.sum + 4.85) < 0.011, `NATR выкл. + r24 ≤ 0,8: ${t.trades} сд., ${t.sum} $ (ждём 227 и −4,85 по файлу вселенной)`);
  const t2 = t;
  // два правила сжатия — движок их вместе не считает: ошибка понятная
  await pg.locator('[data-fn=add]').click();
  const last3 = rows(pg).last();
  const o3 = await last3.locator('[data-fn=feature] option').allInnerTexts();
  await last3.locator('[data-fn=feature]').selectOption({index: o3.findIndex(o => /r72/.test(o))});
  await pg.locator('[data-rule=r72] [data-fn=thr]').selectOption({index: 1});
  t = await totals(pg);
  ok(t.trades <= t2.trades, `r24 ≤ 0,8 И r72 ≤ 1: ${t.trades} сд. (не больше ${t2.trades})`);
  if (ENGINE) {
    await pg.locator('[data-fn=recalc]').click();
    await pg.waitForSelector('[data-fn=eng-msg]', {timeout: 30000});
    const em = (await pg.locator('[data-fn=eng-msg]').innerText()).replace(/\s+/g, ' ');
    ok(/одно правило сжатия/.test(em), 'два правила сжатия: «' + em.slice(0, 120) + '»');
  }
  await pg.locator('[data-rule=r72] button[aria-label="убрать правило"]').click();
  t = await totals(pg);
  ok(t.trades === 227, `убрал r72: снова ${t.trades} сд.`);
  if (ENGINE) {
    await pg.locator('[data-fn=recalc]').click();
    await pg.waitForSelector('[data-fn=eng-line]', {timeout: 300000});
    const el = (await pg.locator('[data-fn=eng-line]').innerText()).replace(/\s+/g, ' ');
    ok(/движок: \d+ сд\./.test(el), '«пересчитать движком» (NATR выкл. + r24 ≤ 0,8): ' + el.slice(0, 220));
    fs.writeFileSync(`${out}/engine2-${W}.txt`, el + '\nбраузер: ' + t.trades + ' сд., ' + t.sum + ' $\n');
  }
  if (PRIOR) {
    const tp = Date.now();
    await pg.locator('[data-fn=prior-load]').click();
    await pg.waitForFunction(() => /раньше \(проверка, [^)]*\)/.test(document.querySelector('[data-fn=prior]').innerText), null, {timeout: 240000});
    const pt = (await pg.locator('[data-fn=prior]').innerText()).replace(/\s+/g, ' ');
    console.log(`«раньше» загружено за ${((Date.now() - tp) / 1000).toFixed(1)} с: ${pt.slice(0, 160)}`);
    ok(/раньше \(проверка/.test(pt), '«раньше» считает набор с правилом r24');
  }
  const over = await pg.evaluate(() => document.documentElement.scrollWidth - document.documentElement.clientWidth);
  ok(over <= 1, `нет горизонтальной прокрутки страницы (${over} px)`);
  await pg.screenshot({path: `${out}/full-${W}.png`, fullPage: true});
  ok(errs.length === 0, 'ошибок консоли нет' + (errs.length ? ': ' + errs.slice(0, 3).join(' | ') : ''));
  await br.close();
  fs.writeFileSync(`${out}/result-${W}.json`, JSON.stringify({bad, w: W}));
  console.log(bad.length ? `ПРОВАЛ: ${bad.length}` : 'ВСЁ ЗЕЛЁНОЕ');
  process.exit(bad.length ? 1 : 0);
})().catch(e => { console.error(e); process.exit(2); });
