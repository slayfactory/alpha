// TK-776 V1-P: проверка модели гнёзд единицы кодом страницы — `src/ctor/graph.ts` + `default.ts` (собраны esbuild в один .mjs). София (node18), не ПК владельца.
//   npx esbuild src/ctor/v1p_entry.ts --bundle --format=esm --outfile=/tmp/v1p.mjs && node tk776_v1p_core_check.mjs /tmp/v1p.mjs
// 1 «по умолчанию» опускается в ключи fx300rk (выгрузка движка) · 2 удалить NATR → красные гнёзда (живость, лестница, трейл), ▶ закрыт ·
// 3 + ATR Wilder 30, «подключить вместо NATR» → замечаний нет, ключи = fx300rk без natr_* + ug=atrw30 ue=atrw30 · 4 разные единицы у выходов — отказ V1 ·
// 5 граф движка с natr.ug=bbw20k2 → блок «Ширина Боллинджера» и гнёзда допуска · 6 пустой холст: нет обязательных блоков, выключаемые опускаются выключенными.
const [, , lib] = process.argv;
const X = await import(lib);
let bad = 0;
const ok = (n, c, info) => { console.log((c ? 'PASS ' : 'FAIL ') + n + (info !== undefined ? ' — ' + JSON.stringify(info).slice(0, 400) : '')); if (!c) bad++; };
const keys = g => X.keysLine(g).split(' ').filter(x => x && !/=$/.test(x)).sort();
const raw = X.defaultGraph(), def = X.normalize(raw);
const k0 = keys(raw), k1 = keys(X.lower(def));
ok('1 по умолчанию → ключи fx300rk', k0.join(' ') === k1.join(' '), {only_raw: k0.filter(x => !k1.includes(x)), only_low: k1.filter(x => !k0.includes(x))});
ok('1 по умолчанию: замечаний нет', X.problems(def).length === 0, X.problems(def));
ok('1 гнёзда по умолчанию → NATR', ['live', 'stop', 'ladder', 'trail', 'exit', 'entry', 'kill_level'].every(id => X.sockOf(def, X.findBlock(def, id)).ref === 'natr'));
const del = id => { const o = X.clone(def); for (const c of X.COLS) o[c] = o[c].filter(b => b.id !== id); return o; };
const g2 = del('natr'), p2 = X.problems(g2);
ok('2 без NATR: живость, лестница, трейл не подключены', ['Живость · мера', 'Лестница тейков · единица', 'Трейл · единица'].every(t => p2.includes('не подключено: ' + t)), p2);
ok('2 без NATR: ненужные гнёзда не красные (стоп, выход, вход, убийцы)', !p2.some(x => /Стоп|Выход|Вход ·|Убийцы/.test(x)), p2);
ok('2 гнездо помнит удалённый источник', X.sockOf(g2, X.findBlock(g2, 'ladder')).st === 'lost');
const g3a = X.clone(g2);
g3a.ind.push({id: 'atrw', kind: 'atrw', in: [], p: {atrw_p: 30}});
const g3 = X.rewire(g3a, 'natr', 'atrw'), low3 = X.lower(g3), nat3 = X.findBlock(low3, 'natr');
ok('3 подключить вместо NATR: замечаний нет', X.problems(g3).length === 0, X.problems(g3));
ok('3 ключи: ug=atrw30 ue=atrw30', nat3 && nat3.p.ug === 'atrw30' && nat3.p.ue === 'atrw30', nat3 && nat3.p);
ok('3 в движок не уходит вид atrw и провода к нему', !X.findBlock(low3, 'atrw') && !X.COLS.flatMap(c => low3[c]).some(b => (b.in || []).includes('atrw')));
const k3 = keys(low3), exp3 = [...k0.filter(x => !/^(natr_p|natr_exit_p|ns)=/.test(x)), 'ug=atrw30', 'ue=atrw30'].sort();
ok('3 прочие ключи = fx300rk', k3.join(' ') === exp3.join(' '), {only_exp: exp3.filter(x => !k3.includes(x)), only_low: k3.filter(x => !exp3.includes(x))});
ok('3 единица в подписях — ATR', X.unitName(g3, 'e') === 'ATR' && X.uSub('через × NATR', g3, X.findBlock(g3, 'trail')) === 'через × ATR Wilder 30');
ok('3b подписи: живость «NATR 30 ≥», лестница «× NATR 30»', X.uSub('NATR ≥', def, X.findBlock(def, 'live')) === 'NATR 30 ≥' && X.uSub('× NATR', def, X.findBlock(def, 'ladder')) === '× NATR 30');
const g4a = X.clone(def);
g4a.ind.push({id: 'rng', kind: 'rng', in: [], p: {rng_n: 60}});
const g4 = X.wireOne(g4a, 'ladder', 'rng');
ok('4 разные единицы у выходов — замечание V1', X.problems(g4).includes('разные единицы у выходов — будет в V3'), X.problems(g4));
const g5r = X.clone(raw);
X.findBlock(g5r, 'natr').p.ug = 'bbw20k2';
const g5 = X.normalize(g5r);
ok('5 natr.ug=bbw20k2 → блок Боллинджера, живость ← bbw, лестница ← natr', X.findBlock(g5, 'bbw')?.p.bbw_n === 20 && X.sockOf(g5, X.findBlock(g5, 'live')).ref === 'bbw' && X.sockOf(g5, X.findBlock(g5, 'ladder')).ref === 'natr' && X.findBlock(g5, 'natr').p.ug === undefined);
ok('5 и обратно: ключ ug=bbw20k2', X.findBlock(X.lower(g5), 'natr').p.ug === 'bbw20k2');
const e = {...X.clone(def), ind: [], sens: [], act: X.clone(def).act.filter(b => b.kind === 'exec')}, pe = X.problems(e);
ok('6 пустой холст: 6 обязательных блоков не хватает', ['Уровни пивотов', 'Зона входа', 'Вход', 'Стоп', 'Лестница тейков', 'Портфель'].every(t => pe.includes('нет блока: ' + t)), pe);
const le = X.lower(e);
ok('6 пустой холст: выключаемые опущены выключенными', X.findBlock(le, 'trail')?.p.a === 0 && X.findBlock(le, 'hours')?.p.hw === 0 && X.findBlock(le, 'breakeven')?.p.be === 0);
console.log(bad ? `FAIL ${bad}` : 'ALL PASS');
process.exit(bad ? 1 : 0);
