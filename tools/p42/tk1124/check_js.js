// TK-1124: run the page's math (vcore.js) in node on the stored trades and print the 21 figures against the model band (compare with report.txt § 7).
// node tools/p42/tk1124/check_js.js [H]
const fs = require('fs'), path = require('path');
const VM = require('./vcore.js');
const root = path.join(__dirname, '..', '..', '..');
const P = JSON.parse(fs.readFileSync(path.join(root, 'kb', 'task', 'TK-1124', 'params.json'), 'utf8'));
const H = +(process.argv[2] || 20000);
const f = P.fit, v = k => f[k].value;
const FIT = { n0: v('n0'), sdN: v('sd_n'), stop: v('stop'), small: v('small'), W: v('W'), S: v('S'), L: v('L'), cvW: v('cvW'), cvS: v('cvS'), cvL: v('cvL'), q: 0, sBad: 0, bps: 0, lev: 1 };
const OWN = { n0: 32, sdN: 0, stop: 0.053, small: 0.38, W: 0.42, S: 0.12, L: 1.6, cvW: 0, cvS: 0, cvL: 0, q: 0, sBad: 0, bps: 0, lev: 1 };
const EDGE = Object.assign({}, FIT, { q: P.regime.q_edge, sBad: P.regime.s_bad_edge });
// the trades, file order, as the page embeds them
const lines = fs.readFileSync(path.join(root, 'kb', 'task', 'TK-1001', 'data', 'trade_btc.csv'), 'utf8').trim().split(/\r?\n/).slice(1);
const t0d = Date.UTC(2025, 7, 1), cls = { win: 0, small: 1, stop: 2 };
const trades = lines.map(l => { const c = l.split(','); return [Math.round((Date.parse(c[0]) - t0d) / 864e5), cls[c[2]], +c[3]]; });
const mon = []; for (let y = 2025, m = 7, i = 0; i < 17; i++) { mon.push(Math.round((Date.UTC(y, m, 1) - t0d) / 864e5)); if (++m === 12) { m = 0; y++; } }
const mdays = mon.map((s, i) => i < 16 ? mon[i + 1] - s : 31);
const names = { expect: 'expectancy a trade', avgWin: 'average win', avgLoss: 'average loss', rr: 'risk/reward', pf: 'profit factor', maxWin: 'largest win', maxLoss: 'largest loss', lossRun: 'losing trades in a row', sharpe: 'Sharpe', total: 'total', maxDD: 'max drawdown', wait: 'wait for new high', plusM: 'months in plus', ge3: 'months >= 3', plusQ: 'quarters in plus', worstM: 'worst month', worstQ: 'worst quarter', q05: '1-in-20 month', sd: 'spread of months', runNeg: 'run of minus months', stopsQ: 'stops in a quarter' };
for (const [name, p] of [['DEFAULT', FIT], ['owner page', OWN], ['regime edge', EDGE]]) {
  const m = VM.measured(trades, mon, mdays, p), t0 = Date.now(), sim = VM.simulate(p, H, 1124), c = VM.calibrate(sim, m.M);
  const tst = VM.KEYS.filter(k => !VM.FIT[k]);
  console.log(`[${name}] ${Date.now() - t0} ms, checks matching ${tst.filter(k => c[k].ok).length} of ${tst.length}; failing: ${tst.filter(k => !c[k].ok).map(k => names[k]).join(', ') || 'none'}`);
  if (name === 'DEFAULT') for (const k of VM.KEYS) { const r = c[k]; console.log(`  ${names[k].padEnd(24)} ${VM.FIT[k] ? 'fit ' : 'test'} ${r.obs.toFixed(3).padStart(8)}  ${r.lo.toFixed(3).padStart(8)} .. ${r.hi.toFixed(3).padStart(8)}  mean ${r.mean.toFixed(3).padStart(8)}  ${r.pLe.toFixed(3)} / ${r.pGe.toFixed(3)} ${r.ok ? 'matches' : 'FAILS'}`); }
}
const sim = VM.simulate(FIT, H, 1124), xs = VM.horizonSamples(sim, 'month'), m = VM.moments(xs), s = Float64Array.from(xs).sort(), t = VM.tails(xs, m);
console.log(`month: mean ${m.mean.toFixed(2)} sd ${m.sd.toFixed(2)} skew ${m.skew.toFixed(2)} kurt ${m.kurt.toFixed(2)} q05 ${VM.quantile(s, .05).toFixed(2)} normal ${(m.mean - 1.645 * m.sd).toFixed(2)} tails L ${t.left.toFixed(2)} R ${t.right.toFixed(2)}`);
