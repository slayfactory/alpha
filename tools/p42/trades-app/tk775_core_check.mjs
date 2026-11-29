// TK-775: гейт переключателей кодом страницы — `src/lib/switches.ts` (собран esbuild) на sw.json против сделок движка (res/trades.json прогонов review_loop.sh).
//   node tk775_core_check.mjs <sw.json> <собранный switches.mjs> <значения fw,fx,ra,raw,fq>=<res/trades.json> …
//   значения «live» — ключи прогона sw.json; иначе, например, «60,300,0,15,0».
import fs from 'node:fs';
const [, , spath, lib, ...cases] = process.argv;
const X = await import(lib);
const S = JSON.parse(fs.readFileSync(spath, 'utf8'));
let bad = 0;
for (const cs of cases) {
  const [v, tp] = cs.split('=');
  const s = v === 'live' ? X.liveOf(S) : (([fw, fx, ra, raw, fq]) => ({fw, fx, ra, raw, fq}))(v.split(',').map(Number));
  const eng = JSON.parse(fs.readFileSync(tp, 'utf8')).map(x => `${x.sym} ${x.entry_ms} ${x.pnl.toFixed(6)}`).sort();
  const mine = X.select(S, s).map(k => S.trades[k]).map(a => `${a[2]} ${a[3]} ${a[9].toFixed(6)}`).sort();
  const sum = a => a.reduce((z, x) => z + Number(x.split(' ')[2]), 0);
  const ok = eng.length === mine.length && eng.every((x, i) => x === mine[i]);
  if (!ok) bad++;
  console.log(`${v}: страница ${mine.length} сд. ${sum(mine).toFixed(2)} $; движок ${eng.length} сд. ${sum(eng).toFixed(2)} $ ${ok ? 'OK' : 'РАСХОЖДЕНИЕ'}`);
  if (!ok) {
    console.log('  только движок:', eng.filter(x => !mine.includes(x)).slice(0, 8));
    console.log('  только страница:', mine.filter(x => !eng.includes(x)).slice(0, 8));
  }
}
console.log(`ГЕЙТ переключателей (код страницы): ${bad ? 'FAIL' : 'PASS'}`);
process.exit(bad ? 1 : 0);
