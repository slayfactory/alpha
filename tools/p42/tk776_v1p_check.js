// П-42 TK-776 V1-P: клик-тест «NATR → любой» и графа «по умолчанию» (arch-776v3 §5, §6 G-D без прогона). VPS София (node18, playwright-core), НЕ на ПК владельца.
// Запуск: PW=/root/arb-settings-test/node_modules/playwright-core CHROME=/usr/bin/google-chrome node tk776_v1p_check.js <url :8090> <каталог выхода> <ширина> <каталог сборки ветки с ctor.js, ctor.css>
// Сборка ветки подменяет trades-app/ctor.js и ctor.css; данные страницы — только чтение; POST /api/ctor/run перехвачен тестом (до сервера не доходит, тело проверяется).
// 1 гнёзда «← NATR 30» · 2 удалить NATR → красные гнёзда, «не подключено: N», ▶ закрыт · 3 палитра: поиск atr / боллинджер / диапазон, + ATR Wilder ·
// 4 «подключить вместо NATR» → гнёзда ← ATR Wilder 30, ▶ открыт, подписи «ATR» · 5 ▶ → тело: natr.p.ug = ue = atrw30, вида atrw нет · 6 правый клик → «заменить на…» ·
// 7 «Восстановить по умолчанию» → чип, NATR; Ctrl+Z → ATR · 8 «Пустой холст» → «собрать: …», ▶ закрыт, «по умолчанию» не тронут · нет перелива, нет ошибок консоли.
const {chromium} = require(process.env.PW || 'playwright-core');
const fs = require('fs');
const path = require('path');
const [url, out, widthArg, dist] = process.argv.slice(2);
const W = +(widthArg || 1280), H = 1000;
fs.mkdirSync(out, {recursive: true});
const res = [];
const ok = (name, cond, info) => { res.push({name, ok: !!cond, info}); console.log((cond ? 'PASS ' : 'FAIL ') + name + (info != null ? ' — ' + JSON.stringify(info).slice(0, 300) : '')); };
(async () => {
  const b = await chromium.launch(process.env.CHROME ? {executablePath: process.env.CHROME, args: ['--no-sandbox']} : {});
  const ctx = await b.newContext({viewport: {width: W, height: H}});
  for (const f of ['ctor.js', 'ctor.css']) await ctx.route('**/trades-app/' + f, r => r.fulfill({body: fs.readFileSync(path.join(dist, f)), contentType: f.endsWith('.js') ? 'application/javascript' : 'text/css'}));
  const posted = [];
  await ctx.route('**/api/ctor/run**', r => {
    if (r.request().method() === 'POST') posted.push(JSON.parse(r.request().postData() || '{}'));
    return r.fulfill({status: 200, contentType: 'application/json', body: JSON.stringify({state: 'error', msg: 'клик-тест: прогон перехвачен'})});
  });
  await ctx.route('**/api/ctor/promote**', r => r.fulfill({status: 403, body: '{}'}));
  const pg = await ctx.newPage();
  const errs = [];
  pg.on('pageerror', e => errs.push(String(e)));
  pg.on('console', m => { if (m.type() === 'error') errs.push(m.text()); });
  const base = url.split('#')[0];
  await pg.goto(base + '#ctor', {waitUntil: 'networkidle'});
  await pg.evaluate(() => { document.documentElement.classList.add('dark'); localStorage.removeItem('p42ctor.layout'); });
  await pg.reload({waitUntil: 'networkidle'});
  await pg.waitForSelector('#ctor-root .blk', {timeout: 20000});
  await pg.waitForTimeout(400);
  const R = '#ctor-root ';
  const shot = n => pg.screenshot({path: `${out}/v1p-${W}-${n}.png`});
  const socks = () => pg.$$eval(R + '.sock', xs => Object.fromEntries(xs.map(x => [x.dataset.sock, {st: x.dataset.st, red: x.classList.contains('red'), t: x.textContent.trim()}])));
  const st = () => pg.evaluate(() => { const q = s => document.querySelector('#ctor-root ' + s); return {run: q('.runb').disabled, nsock: q('[data-nsock]')?.dataset.nsock || '0', preset: q('[data-preset]')?.dataset.preset, blk: [...document.querySelectorAll('#ctor-root .blk')].map(e => e.dataset.b)}; });
  const flat = () => pg.evaluate(() => document.documentElement.scrollWidth === document.documentElement.clientWidth);

  // 0 → начать с «по умолчанию»
  await pg.locator(R + '[data-act="restore-default"]').click({timeout: 2000}).catch(() => {});
  await pg.waitForTimeout(200);
  const s0 = await st();
  ok('0 «Восстановить по умолчанию» → чип «по умолчанию», ▶ открыт', s0.preset === 'default' && !s0.run, s0);
  // 1
  const k1 = await socks();
  ok('1 гнёзда единицы ← NATR 30 (живость, стоп, лестница, трейл, выход, вход; «Убийцы уровня» выключен — свёрнут)', !k1.kill_level && ['live', 'stop', 'ladder', 'trail', 'exit', 'entry'].every(id => k1[id]?.st === 'ok' && /NATR 30/.test(k1[id].t)), k1);
  ok('1 нет перелива вправо', await flat());
  await shot('1-default');
  // 2
  await pg.locator(R + '[data-del="natr"]').click();
  await pg.waitForTimeout(200);
  const k2 = await socks(), s2 = await st();
  const red2 = Object.entries(k2).filter(([, v]) => v.red).map(([k]) => k).sort();
  ok('2 удалить NATR → красные: живость, лестница, трейл; «было: NATR»', red2.join() === 'ladder,live,trail' && /было: NATR/.test(k2.ladder.t), {red2, k2});
  ok('2 остальные гнёзда не красные (единица не нужна)', ['stop', 'exit', 'entry'].every(id => k2[id] && !k2[id].red && k2[id].st === 'lost'));
  ok('2 «не подключено: 3», ▶ закрыт, NATR нет на холсте', s2.nsock === '3' && s2.run && !s2.blk.includes('natr'), s2);
  ok('2 «+ источник» у красных гнёзд', (await pg.$$(R + '[data-ghost]')).length === 3);
  await shot('2-natr-deleted');
  // 3
  await pg.locator(R + '[data-act="palette"]').click();
  const q = pg.locator(R + '[data-pal-q]');
  const items = () => pg.$$eval('#ctor-root [data-pal-add]', xs => xs.map(x => x.dataset.palAdd));
  await q.fill('atr');
  const i1 = await items();
  await q.fill('боллинджер');
  const i2 = await items();
  await q.fill('диапазон');
  const i3 = await items();
  ok('3 поиск: atr → ATR Wilder (и NATR), боллинджер → Ширина Боллинджера, диапазон → Диапазон N', i1.includes('atrw') && i1.includes('natr') && i2.join() === 'bbw' && i3.join() === 'rng', {i1, i2, i3});
  await q.fill('');
  const g3 = await pg.$$eval('#ctor-root [data-pg]', xs => xs.map(x => x.dataset.pg));
  ok('3 группы палитры: Источники · Волатильность · Уровни · Сенсоры · Входы · Позиция · Портфель', g3.join(' · ') === 'Источники · Волатильность · Уровни · Сенсоры · Входы · Позиция · Портфель', g3);
  await shot('3-palette');
  await pg.locator(R + '[data-pal-add="atrw"]').click();
  await pg.waitForTimeout(200);
  const rew = pg.locator(R + '.blk[data-b="atrw"] [data-rewire="natr"]');
  ok('3 ATR Wilder на холсте с кнопкой «подключить вместо NATR»', (await rew.count()) === 1 && /подключить вместо NATR/.test(await rew.textContent()));
  await shot('3-atr-added');
  // 4
  await rew.click();
  await pg.waitForTimeout(200);
  const k4 = await socks(), s4 = await st();
  ok('4 все 6 гнёзд ← ATR Wilder 30, красных нет', Object.values(k4).length === 6 && Object.values(k4).every(v => v.st === 'ok' && /ATR Wilder 30/.test(v.t)), k4);
  ok('4 ▶ открыт, «не подключено» нет, чип «свой граф»', !s4.run && s4.nsock === '0' && s4.preset === '', s4);
  const u4 = await pg.evaluate(() => { const t = k => document.querySelector(`#ctor-root .blk[data-b="${k}"]`)?.innerText || ''; return {lad: t('ladder'), tr: t('trail'), live: t('live')}; });
  ok('4 подписи в единице источника: «ATR», без «NATR» (лестница, трейл, живость)', /ATR/.test(u4.lad) && /ATR/.test(u4.tr) && /ATR ≥/.test(u4.live) && !/NATR/.test(u4.lad + u4.tr + u4.live), u4);
  await shot('4-rewired');
  // 5
  await pg.locator(R + '.runb').click();
  await pg.waitForTimeout(400);
  const body = posted[posted.length - 1] || {}, gg = body.graph || {}, all = ['ind', 'sens', 'act'].flatMap(c => gg[c] || []);
  const nat = all.find(x => x.id === 'natr');
  ok('5 ▶ → граф: natr.p.ug = atrw30, ue = atrw30', nat && nat.p.ug === 'atrw30' && nat.p.ue === 'atrw30', nat);
  ok('5 вида atrw и проводов к нему в графе нет; строка ключей с ug/ue', !all.some(x => x.kind === 'atrw' || (x.in || []).includes('atrw')) && /ug=atrw30/.test(gg.src?.keys || '') && /ue=atrw30/.test(gg.src?.keys || ''), gg.src);
  // 6
  await pg.locator(R + '[data-act="palette"]').click();
  await pg.locator(R + '[data-pal-add="rng"]').click();
  await pg.waitForTimeout(150);
  await pg.locator(R + '.blk[data-b="atrw"]').click({button: 'right'});
  await pg.waitForTimeout(150);
  ok('6 правый клик по ATR Wilder → меню «заменить на…» с «диапазон 60»', (await pg.$$(R + '[data-menu="src"] [data-menu-to="rng"]')).length === 1);
  await shot('6-replace-menu');
  await pg.locator(R + '[data-menu-to="rng"]').click();
  await pg.waitForTimeout(150);
  const k6 = await socks();
  ok('6 «заменить» → все гнёзда ← диапазон 60', Object.values(k6).every(v => /диапазон 60/.test(v.t)), k6);
  await pg.keyboard.press('Control+z');
  await pg.keyboard.press('Control+z');
  await pg.waitForTimeout(150);
  ok('6 Ctrl+Z ×2 → снова ATR, диапазона нет', Object.values(await socks()).every(v => /ATR Wilder 30/.test(v.t)) && !(await st()).blk.includes('rng'));
  // 7
  await pg.locator(R + '[data-act="restore-default"]').click();
  await pg.waitForTimeout(200);
  const s7 = await st(), k7 = await socks();
  ok('7 «Восстановить по умолчанию» → чип, NATR на холсте, ATR нет, гнёзда ← NATR 30', s7.preset === 'default' && s7.blk.includes('natr') && !s7.blk.includes('atrw') && Object.values(k7).every(v => /NATR 30/.test(v.t)), s7);
  await pg.keyboard.press('Control+z');
  await pg.waitForTimeout(150);
  ok('7 Ctrl+Z → прежний черновик (ATR)', (await st()).blk.includes('atrw'));
  // 8
  await pg.locator(R + '[data-act="empty"]').click();
  await pg.waitForTimeout(200);
  const s8 = await st(), need = await pg.$$eval(R + '[data-need-add]', xs => xs.map(x => x.dataset.needAdd));
  ok('8 «Пустой холст» → только «Исполнение», «собрать:» 6 блоков, ▶ закрыт', s8.blk.join() === 'exec' && need.length === 6 && s8.run, {s8, need});
  await shot('8-empty');
  await pg.locator(R + '[data-need-add="levels"]').click();
  await pg.waitForTimeout(150);
  ok('8 «собрать: Уровни пивотов» → блок на холсте', (await st()).blk.includes('levels'));
  await pg.locator(R + '[data-act="restore-default"]').click();
  await pg.waitForTimeout(200);
  ok('8 «по умолчанию» не тронут пустым холстом: восстановлен целиком', (await st()).preset === 'default' && Object.values(await socks()).every(v => /NATR 30/.test(v.t)));
  // светлая тема, перелив, консоль
  await pg.evaluate(() => document.documentElement.classList.remove('dark'));
  await pg.locator(R + '[data-del="natr"]').click();
  await pg.waitForTimeout(250);
  await shot('9-light-deleted');
  ok('нет перелива вправо (после правок)', await flat());
  ok('нет ошибок консоли', !errs.length, errs.slice(0, 5));
  fs.writeFileSync(`${out}/v1p-${W}.json`, JSON.stringify(res, null, 1));
  console.log(`итого ${res.filter(x => x.ok).length} / ${res.length}`);
  await b.close();
  process.exit(res.every(x => x.ok) ? 0 : 1);
})().catch(e => { console.error(e); process.exit(2); });
