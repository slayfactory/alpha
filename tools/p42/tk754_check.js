// П-42 TK-754: клик-тест интерактивной «Воронки» (конструктор набора правил) — VPS София (node18, playwright-core 1.48.2), НЕ на ПК владельца.
// Запуск: PW=/root/arb-settings-test/node_modules/playwright-core CHROME=/usr/bin/google-chrome node tk754_check.js <url страницы> <каталог выхода> [ширина] [--engine]
// Делает (ширина 1280 или 390): #funnel → конструктор на месте; пресет «база v1-own» = строке g1 гейта 2.4 (38 сделок, 23,23 $); лесенка по признаку, клик по строке ставит порог; клик по гистограмме ставит порог;
// пресеты «NATR выкл.» (708 сд. = g2) и «всё выкл.»; 📌 закрепляет; «сделки (N)» открывает список, клик — график сетапа; срез TK-749 под раскрывашкой; «раньше» по кнопке; --engine — «пересчитать движком».
const {chromium} = require(process.env.PW || 'playwright-core');
const fs = require('fs');
const args = process.argv.slice(2).filter(a => !a.startsWith('--'));
const [url, out, widthArg] = args;
const ENGINE = process.argv.includes('--engine');
const W = +(widthArg || 1280);
fs.mkdirSync(out, {recursive: true});
const base = url.split('#')[0];
const bad = [];
const ok = (c, m) => { if (!c) { bad.push(m); console.log('✗ ' + m); } else console.log('✓ ' + m); };
const n = s => +String(s).replace(/[−–]/g, '-').replace(/\s/g, '').replace(',', '.').replace(/[^0-9.\-]/g, '') || 0;
const totals = async pg => {   // «сетапов → сделок» и Σ $ из блока итога
  const t = await pg.locator('[data-fn=totals]').innerText();
  const m = t.replace(/ /g, ' ').match(/сетапов → сделок\s+([\d\s]+)→\s*([\d\s]+)/);
  const s = t.replace(/ /g, ' ').match(/Σ \$ \(ставка[^)]*\), ([\d\s]+) сд\.\s+([−+\-]?[\d\s]+[.,]\d+)/);
  return {setups: m ? n(m[1]) : -1, trades: m ? n(m[2]) : -1, n2: s ? n(s[1]) : -1, sum: s ? n(s[2]) : NaN, text: t};
};
const preset = (pg, name) => pg.locator('[data-fn=presets] button', {hasText: name}).first().click();

(async () => {
  const br = await chromium.launch({executablePath: process.env.CHROME || '/usr/bin/google-chrome', args: ['--no-sandbox']});
  const ctx = await br.newContext({viewport: {width: W, height: 900}, colorScheme: 'dark'});
  const pg = await ctx.newPage();
  const errs = [];
  pg.on('pageerror', e => errs.push(String(e)));
  pg.on('console', m => { if (m.type() === 'error') errs.push(m.text()); });
  const t0 = Date.now();
  await pg.goto(base + '#funnel', {waitUntil: 'networkidle'});
  await pg.waitForSelector('[data-fn=builder]', {timeout: 60000});
  await pg.waitForSelector('[data-fn=totals]', {timeout: 60000});
  console.log(`загрузка вкладки: ${((Date.now() - t0) / 1000).toFixed(1)} с`);
  ok(await pg.locator('#toptabs button[aria-selected=true]').innerText() === 'Воронка', 'вкладка «Воронка» выбрана');
  for (const k of ['label', 'presets', 'rules', 'result', 'totals', 'engine', 'seen', 'prior', 'shell'])
    ok(await pg.locator(`[data-fn=${k}]`).count() > 0, `раздел ${k}`);
  ok((await pg.locator('[data-fn=label]').innerText()).includes('26.10'), 'метка «найдено на этих данных» с периодом: ' + (await pg.locator('[data-fn=label]').innerText()).slice(0, 80));
  ok(/найдено на этих данных/.test(await pg.locator('[data-fn=seen]').innerText()), 'над итогом — «найдено на этих данных · наборов проверено»');

  // база v1-own = строке g1 гейта 2.4 (движок busy=0: 38 сделок, 23,23 $)
  await preset(pg, 'база v1-own');
  let t = await totals(pg);
  ok(t.trades === 38 && Math.abs(t.sum - 23.23) < 0.02, `база: ${t.trades} сд., ${t.sum} $ (g1: 38 сд., 23,23 $); сетапов ${t.setups}`);
  ok(t.n2 === t.trades, 'n рядом с Σ $ совпадает с числом сделок: ' + t.n2);
  // «NATR выкл.» = g2 (708 сд., 80,71 $)
  await preset(pg, 'NATR выкл.');
  t = await totals(pg);
  ok(t.trades === 708 && Math.abs(t.sum - 80.71) < 0.02, `«NATR выкл.»: ${t.trades} сд., ${t.sum} $ (g2: 708 сд., 80,71 $)`);
  const hashAfter = await pg.evaluate(() => location.hash);
  ok(/^#funnel\/.+/.test(hashAfter), 'набор в адресе: ' + hashAfter.slice(0, 60));
  // лесенка по NATR: клик по строке ставит порог (g4: NATR ≥ 0,30 % = 94 сд.)
  await preset(pg, 'база v1-own');
  const natrRow = pg.locator('[data-fn=rules] > div[data-rule]').first();
  await natrRow.locator('[data-fn=ladder-btn]').click();
  await pg.waitForSelector('[data-fn=ladder] tbody tr', {timeout: 5000});
  const lrows = await pg.locator('[data-fn=ladder] tbody tr').count();
  ok(lrows >= 20, `лесенка NATR: ${lrows} ступеней`);
  const row03 = pg.locator('[data-fn=ladder] tbody tr', {hasText: /≥ 0[.,]3 %/}).first();
  ok(await row03.count() > 0, 'в лесенке есть «≥ 0.3 %»');
  const ladTxt = (await row03.innerText()).replace(/\s+/g, ' ');
  await row03.click();
  await pg.waitForTimeout(200);
  t = await totals(pg);
  ok(t.trades === 94 && Math.abs(t.sum - 9.46) < 0.02, `клик по ступени NATR ≥ 0,30 → ${t.trades} сд., ${t.sum} $ (g4: 94 сд., 9,46 $); строка лесенки: ${ladTxt.slice(0, 70)}`);
  await pg.screenshot({path: `${out}/builder-${W}-ladder.png`, fullPage: false});
  // клик по гистограмме ставит порог (правая часть шкалы — порог растёт, итог меняется)
  const before = t.trades;
  const hist = natrRow.locator('[data-fn=hist] svg');
  const bb = await hist.boundingBox();
  await pg.mouse.click(bb.x + bb.width * 0.75, bb.y + bb.height * 0.5);
  await pg.waitForTimeout(250);
  t = await totals(pg);
  ok(t.trades !== before && t.trades >= 0, `клик по гистограмме NATR сдвинул порог: ${before} → ${t.trades} сд.`);
  // «+ И правило» и «×»
  await preset(pg, 'всё выкл.');
  t = await totals(pg);
  ok(t.trades > 700, `«всё выкл.»: ${t.trades} сд.`);
  await pg.locator('[data-fn=add]').click();
  ok(await pg.locator('[data-fn=rules] > div[data-rule]').count() >= 1, '«+ И правило» добавляет строку');
  // зона
  await preset(pg, 'база v1-own');
  const zsel = pg.locator('[data-fn=zone]');
  const z0 = await zsel.inputValue();
  await zsel.selectOption({index: 7});
  await pg.waitForTimeout(150);
  t = await totals(pg);
  ok(t.trades >= 0 && (await zsel.inputValue()) !== z0, `зона меняется: ${t.trades} сд.`);
  await preset(pg, 'база v1-own');
  // 📌
  await pg.locator('[data-fn=pin]').click();
  await pg.locator('[data-fn=pins]').waitFor({timeout: 3000});
  ok((await pg.locator('[data-fn=pins]').innerText()).length > 20, '📌 закрепил набор в таблице сравнения');
  // сделки (N)
  const nTr = (await totals(pg)).trades;
  await pg.locator('[data-fn=trades-btn]').click();
  await pg.waitForSelector('[data-fn=trades] table tbody tr', {timeout: 5000});
  const nrows = await pg.locator('[data-fn=trades] table tbody tr').count();
  ok(nrows === Math.min(50, nTr), `«сделки (${nTr})»: строк на странице ${nrows}`);
  await pg.locator('[data-fn=trades] table tbody tr').first().click();
  await pg.waitForSelector('[data-fn=trades] canvas, [data-fn=trades] svg', {timeout: 15000});
  ok(true, 'клик по сделке открыл график сетапа');
  await pg.screenshot({path: `${out}/builder-${W}-trade.png`, fullPage: false});
  // срез TK-749 — под раскрывашкой «База»
  const det = pg.locator('[data-fn=base]');
  ok(await det.count() === 1, 'срез TK-749 под раскрывашкой');
  await det.locator('summary').first().click();
  await pg.waitForSelector('[data-fn=base] [data-fn=rules] [data-rule]', {timeout: 20000});
  ok(await pg.locator('[data-fn=base] [data-fn=rules] [data-rule]').count() > 0, 'срез: список правил показан');
  await det.locator('summary').first().click();
  // «раньше» — по кнопке
  const pl = pg.locator('[data-fn=prior-load]');
  ok(await pl.count() === 1, '«раньше»: кнопка загрузки (файл не грузится сам)');
  const tp = Date.now();
  await pl.click();
  await pg.waitForFunction(() => /раньше \(проверка, [^)]*\)/.test(document.querySelector('[data-fn=prior]').innerText), null, {timeout: 120000});
  console.log(`«раньше» загружено за ${((Date.now() - tp) / 1000).toFixed(1)} с`);
  ok(true, '«раньше»: ' + (await pg.locator('[data-fn=prior]').innerText()).replace(/\s+/g, ' ').slice(0, 130));
  if (ENGINE) {
    await preset(pg, process.env.ENGINE_PRESET || 'база v1-own');
    await pg.locator('[data-fn=recalc]').click();
    await pg.waitForSelector('[data-fn=eng-line]', {timeout: 240000});
    const el = (await pg.locator('[data-fn=eng-line]').innerText()).replace(/\s+/g, ' ');
    ok(/движок: \d+ сд\./.test(el), '«пересчитать движком»: ' + el.slice(0, 160));
  }
  const over = await pg.evaluate(() => document.documentElement.scrollWidth - document.documentElement.clientWidth);
  ok(over <= 1, `нет горизонтальной прокрутки страницы (${over} px)`);
  await pg.screenshot({path: `${out}/builder-${W}-full.png`, fullPage: true});
  ok(errs.length === 0, 'ошибок консоли нет' + (errs.length ? ': ' + errs.slice(0, 3).join(' | ') : ''));
  await br.close();
  fs.writeFileSync(`${out}/result-${W}.json`, JSON.stringify({bad, w: W}));
  console.log(bad.length ? `ПРОВАЛ: ${bad.length}` : 'ВСЁ ЗЕЛЁНОЕ');
  process.exit(bad.length ? 1 : 0);
})().catch(e => { console.error(e); process.exit(2); });
