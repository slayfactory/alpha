// TK-754: тот же гейт 2.4, но кодом страницы: `src/lib/universe.ts` (собран esbuild в /tmp/u754.mjs) на `universe.json` против итогов движка из gate24.json (tk754_gate24.py).
//   node tk754_core_check.mjs <universe.json> <gate24.json> <собранный universe.mjs>
import fs from 'node:fs';
const [, , upath, gpath, lib] = process.argv;
const X = await import(lib);
const U = JSON.parse(fs.readFileSync(upath, 'utf8')), G = JSON.parse(fs.readFileSync(gpath, 'utf8'));
let bad = 0;
for (const [id, g] of Object.entries(G)) {
  const th = {q: U.axes.map(a => g.theta[a.key]), zone: g.theta.zone};
  const s = X.summarize(U, X.entries(U, th), 0);
  const ok = s.trades === g.engine.n && Math.abs(s.sum - g.engine.sum) < 0.02;
  if (!ok) bad++;
  console.log(`${id}: страница ${s.trades} сд. ${s.sum.toFixed(2)} $; движок ${g.engine.n} сд. ${g.engine.sum.toFixed(2)} $ ${ok ? 'OK' : 'РАСХОЖДЕНИЕ'}`);
}
console.log(`ГЕЙТ 2.4 (код страницы): ${bad ? 'FAIL' : 'PASS'}`);
process.exit(bad ? 1 : 0);
