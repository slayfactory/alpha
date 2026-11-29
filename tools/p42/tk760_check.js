// П-42 TK-760: клик-тест блоков «Эквити» (data/equity/blocks, eq_block.py). VPS София (node18, playwright-core), НЕ на ПК владельца; живая :8090 (без стенда).
// Запуск: PW=/root/arb-settings-test/node_modules/playwright-core CHROME=/usr/bin/google-chrome node tk760_check.js <url> <каталог выхода> <ширина> <фаза with|gone>
// with — на странице блоки run-config + test-table + test-chart (выложены eq_block.py push): конфиг свёрнут (заголовок + строки с «!»), «показать всё» → все строки config.txt, «свернуть»,
//        «копировать» → в буфер ровно config.txt; таблица: числа вправо, $ по знаку цветом; график: SVG с линиями рядов, база пунктиром; «Варианты» эквити на месте; нет перелива вправо; нет ошибок консоли.
// gone — после eq_block.py rm: test-* нет, run-config на месте.
const {chromium} = require(process.env.PW || 'playwright-core');
const fs = require('fs');
const [url, out, widthArg, phase] = process.argv.slice(2);
const W = +(widthArg || 1280), H = W <= 640 ? 800 : 900;
fs.mkdirSync(out, {recursive: true});
const res = [];
const ok = (name, cond, info) => { res.push({name, ok: !!cond, info}); console.log((cond ? 'PASS ' : 'FAIL ') + name + (info != null ? ' — ' + JSON.stringify(info) : '')); };
(async () => {
  const b = await chromium.launch(process.env.CHROME ? {executablePath: process.env.CHROME, args: ['--no-sandbox']} : {});
  const pg = await b.newPage({viewport: {width: W, height: H}});
  const errs = [];
  pg.on('pageerror', e => errs.push(String(e)));
  pg.on('console', m => { if (m.type() === 'error') errs.push(m.text()); });
  await pg.addInitScript(() => { const o = document.execCommand.bind(document); window.__copied = null; document.execCommand = c => { if (c === 'copy') { window.__copied = document.activeElement && document.activeElement.value; return true; } return o(c); }; });
  await pg.goto(url.split('#')[0] + '#equity', {waitUntil: 'networkidle'});
  await pg.waitForSelector('#eq-blocks .eqb[data-block="run-config"]', {timeout: 15000});
  const cfg = await (await pg.request.get(url.split('#')[0] + 'data/trades/config.txt')).text();
  const blk = await (await pg.request.get(url.split('#')[0] + 'data/equity/blocks/run-config.json')).json();
  const all = blk.text.split('\n'), brief = all.filter(l => /!\s*$/.test(l) || /^#/.test(l));
  ok('config.txt == текст блока без меток «!»', blk.text.split('\n').map(l => l.replace(/\s*!\s*$/, '')).join('\n') + '\n' === cfg);
  const ids = await pg.$$eval('#eq-blocks .eqb', a => a.map(x => x.dataset.block));
  const preLines = () => pg.$eval('.eqb[data-block="run-config"] pre', p => p.textContent.split('\n').length);
  ok('блок под графиком эквити', await pg.evaluate(() => { const v = document.getElementById('eq-view'), k = document.getElementById('eq-blocks'); return !!(v.compareDocumentPosition(k) & Node.DOCUMENT_POSITION_FOLLOWING); }));
  ok('«Варианты» эквити на месте (график + таблица)', await pg.evaluate(() => !!document.querySelector('#eq-view svg') && !!document.querySelector('#eq-view table')));
  const monoFont = await pg.$eval('.eqb[data-block="run-config"] pre', p => getComputedStyle(p).fontFamily);
  ok('моноширинный шрифт', /mono|Consolas|Menlo/i.test(monoFont), monoFont);
  if (phase === 'with') {
    { const want = ['run-config', 'test-table', 'test-chart'], pos = want.map(b => ids.indexOf(b));      // TK-764: ожидаемые блоки ⊆ живых (на странице могут быть и другие), в том же порядке
    ok('блоки по порядку', pos.every(x => x >= 0) && pos.every((x, k) => k === 0 || x > pos[k - 1]), ids); }
    ok('свёрнут: строк = заголовок + главные', await preLines() === brief.length, {seen: await preLines(), want: brief.length});
    ok('в свёрнутом нет «!»', !(await pg.$eval('.eqb[data-block="run-config"] pre', p => /!\s*$/m.test(p.textContent))));
    await pg.screenshot({path: `${out}/w${W}-collapsed.png`, fullPage: true});
    await pg.click('.eqb[data-block="run-config"] button[data-act="toggle"]');
    ok('«показать всё»: строк = config.txt', await preLines() === all.length, {seen: await preLines(), want: all.length});
    ok('кнопка → «свернуть»', (await pg.textContent('.eqb[data-block="run-config"] button[data-act="toggle"]')) === 'свернуть');
    await pg.screenshot({path: `${out}/w${W}-expanded.png`, fullPage: true});
    await pg.click('.eqb[data-block="run-config"] button[data-act="toggle"]');
    ok('«свернуть» → снова главные', await preLines() === brief.length);
    await pg.click('.eqb[data-block="run-config"] button[data-act="copy"]');
    const copied = await pg.evaluate(() => window.__copied);
    ok('«копировать» → весь config.txt', copied === cfg, {len: copied && copied.length, want: cfg.length});
    ok('подпись «скопировано»', (await pg.textContent('.eqb[data-block="run-config"] button[data-act="copy"]')) === 'скопировано');
    const t = await pg.$$eval('.eqb[data-block="test-table"] tbody td', a => a.map(td => ({t: td.textContent, al: getComputedStyle(td).textAlign, c: td.className})));
    ok('таблица: числа вправо', t.filter(x => /^[−+\d]/.test(x.t)).every(x => x.al === 'right'), t);
    ok('таблица: $ по знаку', t.some(x => /pos/.test(x.c)) && t.some(x => /neg/.test(x.c)));
    const ch = await pg.$$eval('.eqb[data-block="test-chart"] svg path', a => a.map(p => p.getAttribute('stroke-dasharray')));
    ok('график: два ряда, база пунктиром', ch.length === 2 && ch.filter(Boolean).length === 1, ch);
    await pg.click('.eqb[data-block="test-chart"] button[data-act="toggle"]');
    ok('график сворачивается', await pg.$eval('.eqb[data-block="test-chart"] .card-b', x => x.hidden));
    await pg.click('.eqb[data-block="test-chart"] button[data-act="toggle"]');
  } else {
    ok('после rm: test-* нет, run-config на месте', ids.includes('run-config') && !ids.some(b => /^test-/.test(b)), ids);      // TK-764: прочие блоки живой страницы не мешают
  }
  ok('нет перелива страницы вправо', await pg.evaluate(() => document.documentElement.scrollWidth <= innerWidth + 1), await pg.evaluate(() => [document.documentElement.scrollWidth, innerWidth]));
  ok('нет ошибок консоли', errs.length === 0, errs.slice(0, 3));
  await pg.screenshot({path: `${out}/w${W}-${phase}.png`, fullPage: true});
  await b.close();
  fs.writeFileSync(`${out}/w${W}-${phase}.json`, JSON.stringify(res, null, 1));
  console.log(`ИТОГ ${phase} ${W}: ${res.filter(r => r.ok).length}/${res.length}`);
  process.exit(res.every(r => r.ok) ? 0 : 1);
})().catch(e => { console.error(e); process.exit(2); });
