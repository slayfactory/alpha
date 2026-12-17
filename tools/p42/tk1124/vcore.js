// TK-1124: the model math of the page, no DOM. The page inlines this file; check_js.js runs it in node against vmodel.py.
// A history = 17 periods (16 full months + 10 days of 2026-12), trades in time order. Result unit: % of the deposit.
// One path computes every figure: Acc takes trades one by one (a simulated history or the measured 639), result() gives the 21 figures.
var VM = (function () {
  var NPER = 17, LENS = [], QB = [[0, 3], [3, 6], [6, 9], [9, 12], [12, 15]], TEND = 16 + 10 / 31;
  for (var i = 0; i < 16; i++) LENS.push(1);
  LENS.push(10 / 31);
  // key, kind: 'fit' = the figure follows from the fitted means and shares (not a check), 'test' = not fitted (a check)
  var KEYS = ['expect', 'avgWin', 'avgLoss', 'rr', 'pf', 'maxWin', 'maxLoss', 'lossRun', 'sharpe', 'total', 'maxDD', 'wait',
              'plusM', 'ge3', 'plusQ', 'worstM', 'worstQ', 'q05', 'sd', 'runNeg', 'stopsQ'];
  var FIT = { expect: 1, avgWin: 1, avgLoss: 1, rr: 1, pf: 1, total: 1 };

  function rng(seed) { // mulberry32
    var a = seed >>> 0;
    return function () {
      a = (a + 0x6D2B79F5) >>> 0;
      var t = a;
      t = Math.imul(t ^ (t >>> 15), t | 1);
      t ^= t + Math.imul(t ^ (t >>> 7), t | 61);
      return ((t ^ (t >>> 14)) >>> 0) / 4294967296;
    };
  }
  function normal(rnd) {
    var u = 1 - rnd(), v = rnd();
    return Math.sqrt(-2 * Math.log(u)) * Math.cos(2 * Math.PI * v);
  }
  function gamma(rnd, a) { // shape a, scale 1 (Marsaglia-Tsang)
    if (a < 1) return gamma(rnd, a + 1) * Math.pow(1 - rnd(), 1 / a);
    var d = a - 1 / 3, c = 1 / Math.sqrt(9 * d);
    for (;;) {
      var x = normal(rnd), v = 1 + c * x;
      if (v <= 0) continue;
      v = v * v * v;
      var u = 1 - rnd();
      if (Math.log(u) < 0.5 * x * x + d - d * v + d * Math.log(v)) return d * v;
    }
  }
  function poisson(rnd, lam) { // Knuth, lam < 700
    var L = Math.exp(-lam), k = 0, p = 1;
    do { k++; p *= rnd(); } while (p > L);
    return k - 1;
  }
  function goodStop(p) {
    return p.q <= 0 ? p.stop : Math.max(0, (p.stop - p.q * p.sBad) / (1 - p.q));
  }

  // ---- the accumulator: trades in time order -> the figures
  function Acc() {
    this.eq = 0; this.peak = 0; this.lastPeak = 0; this.maxDD = 0; this.maxWait = 0;
    this.nW = 0; this.sumW = 0; this.nL = 0; this.sumL = 0; this.maxW = 0; this.maxL = 0; this.run = 0; this.maxRun = 0; this.n = 0;
    this.R = new Float64Array(NPER); this.S = new Int16Array(NPER);
  }
  Acc.prototype.add = function (x, t, m, isStop) {
    this.n++; this.R[m] += x; if (isStop) this.S[m]++;
    if (x > 0) { this.nW++; this.sumW += x; if (x > this.maxW) this.maxW = x; this.run = 0; }
    else if (x < 0) { this.nL++; this.sumL -= x; if (x < this.maxL) this.maxL = x; this.run++; if (this.run > this.maxRun) this.maxRun = this.run; }
    else this.run = 0;
    this.eq += x;
    if (this.eq > this.peak) {
      var w = t - this.lastPeak; if (w > this.maxWait) this.maxWait = w;
      this.peak = this.eq; this.lastPeak = t;
    } else { var dd = this.peak - this.eq; if (dd > this.maxDD) this.maxDD = dd; }
  };
  Acc.prototype.result = function () {
    var R = this.R, o = {}, j, k;
    var wend = TEND - this.lastPeak; if (wend > this.maxWait) this.maxWait = wend;
    o.expect = this.n ? this.eq / this.n : 0;
    o.avgWin = this.nW ? this.sumW / this.nW : 0;
    o.avgLoss = this.nL ? -this.sumL / this.nL : 0;
    o.rr = this.nL && this.nW ? (this.sumW / this.nW) / (this.sumL / this.nL) : 0;
    o.pf = this.sumL > 0 ? this.sumW / this.sumL : 0;
    o.maxWin = this.maxW; o.maxLoss = this.maxL; o.lossRun = this.maxRun;
    o.maxDD = this.maxDD; o.wait = this.maxWait;
    var m16 = 0, s16 = 0, tot = 0, mn = Infinity, neg = 0, plus = 0, g3 = 0, rr = 0, best = 0;
    for (j = 0; j < NPER; j++) {
      var x = R[j]; tot += x;
      if (x < mn) mn = x;
      if (x > 0) plus++;
      if (x >= 3) g3++;
      if (x < 0) { rr++; if (rr > best) best = rr; } else rr = 0;
      if (j < 16) m16 += x;
    }
    m16 /= 16;
    for (j = 0; j < 16; j++) s16 += (R[j] - m16) * (R[j] - m16);
    var sd16 = Math.sqrt(s16 / 15), mean17 = tot / NPER, s17 = 0;
    for (j = 0; j < NPER; j++) s17 += (R[j] - mean17) * (R[j] - mean17);
    o.sharpe = sd16 > 0 ? m16 / sd16 * Math.sqrt(12) : 0;
    o.total = tot; o.plusM = plus; o.ge3 = g3; o.worstM = mn; o.sd = Math.sqrt(s17 / (NPER - 1)); o.runNeg = best;
    var wq = Infinity, sq = 0, pq = 0;
    for (k = 0; k < QB.length; k++) {
      var s = 0, c = 0;
      for (j = QB[k][0]; j < QB[k][1]; j++) { s += R[j]; c += this.S[j]; }
      if (s < wq) wq = s;
      if (s > 0) pq++;
      if (c > sq) sq = c;
    }
    o.worstQ = wq; o.plusQ = pq; o.stopsQ = sq;
    var srt = Array.prototype.slice.call(R, 0, 16).sort(function (a, b) { return a - b; });
    o.q05 = srt[0] + 0.75 * (srt[1] - srt[0]); // 5th percentile of 16 months, linear
    return o;
  };

  // ---- the simulation. p: n0, sdN, stop, small (shares 0..1), W, S, L (%), cvW, cvS, cvL, q, sBad, bps, lev
  function simulate(p, H, seed) {
    var rnd = rng(seed), R = new Float64Array(H * NPER), M = {}, i, k;
    KEYS.forEach(function (key) { M[key] = new Float64Array(H); });
    var extra = p.sdN * p.sdN - p.n0, r = extra > 0 ? p.n0 * p.n0 / extra : 0, good = goodStop(p);
    var cost = p.bps / 100;
    var kW = p.cvW > 1e-9 ? 1 / (p.cvW * p.cvW) : 0, kS = p.cvS > 1e-9 ? 1 / (p.cvS * p.cvS) : 0, kL = p.cvL > 1e-9 ? 1 / (p.cvL * p.cvL) : 0;
    for (var h = 0; h < H; h++) {
      var acc = new Acc();
      for (var j = 0; j < NPER; j++) {
        var lam = p.n0 * LENS[j];
        if (r > 0) lam *= gamma(rnd, r) / r;
        var n = poisson(rnd, lam), sShare = p.stop;
        if (p.q > 0) sShare = rnd() < p.q ? p.sBad : good;
        for (var t = 0; t < n; t++) {
          var u = rnd(), x, isStop = false;
          if (u < sShare) { x = -(kL ? gamma(rnd, kL) * p.L / kL : p.L); isStop = true; }
          else if (u < sShare + p.small) x = -(kS ? gamma(rnd, kS) * p.S / kS : p.S);
          else x = kW ? gamma(rnd, kW) * p.W / kW : p.W;
          acc.add((x - cost) * p.lev, j + (t + 0.5) / n * LENS[j], j, isStop);
        }
      }
      var o = acc.result();
      for (i = 0; i < KEYS.length; i++) M[KEYS[i]][h] = o[KEYS[i]];
      R.set(acc.R, h * NPER);
    }
    return { R: R, M: M, H: H };
  }

  // measured: trades [day index, class, pct] in file order; monthStart / monthDays from the data
  function measured(trades, monthStart, monthDays, p) {
    var acc = new Acc(), cost = p.bps / 100;
    trades.forEach(function (tr) {
      var m = NPER - 1; while (monthStart[m] > tr[0]) m--;
      acc.add((tr[2] - cost) * p.lev, m + (tr[0] - monthStart[m] + 0.5) / monthDays[m], m, tr[1] === 2);
    });
    return { M: acc.result(), R: acc.R, S: acc.S, n: acc.n };
  }

  // band 5-95 %: values with both tails >= 5 %; ok = measured inside
  function band(xs, obs) {
    var x = Float64Array.from(xs).sort(), H = x.length, k = Math.ceil(0.05 * H), le = 0, ge = 0, sum = 0;
    for (var i = 0; i < H; i++) { if (x[i] <= obs + 1e-9) le++; if (x[i] >= obs - 1e-9) ge++; sum += x[i]; }
    var pLe = le / H, pGe = ge / H;
    return { lo: x[k - 1], hi: x[H - k], mean: sum / H, pLe: pLe, pGe: pGe, ok: pLe >= 0.05 && pGe >= 0.05 };
  }
  function calibrate(sim, obsM) {
    var out = {};
    KEYS.forEach(function (k) { out[k] = Object.assign({ obs: obsM[k] }, band(sim.M[k], obsM[k])); });
    return out;
  }

  // samples of a horizon from the simulated histories: month (16 full months), quarter (5 full), total (17 periods)
  function horizonSamples(sim, hor) {
    var H = sim.H, R = sim.R, out = [];
    for (var h = 0; h < H; h++) {
      var b = h * NPER;
      if (hor === 'month') for (var j = 0; j < 16; j++) out.push(R[b + j]);
      else if (hor === 'quarter') for (var k = 0; k < 5; k++) out.push(R[b + 3 * k] + R[b + 3 * k + 1] + R[b + 3 * k + 2]);
      else { var s = 0; for (j = 0; j < NPER; j++) s += R[b + j]; out.push(s); }
    }
    return out;
  }
  function moments(xs) {
    var n = xs.length, m = 0, i;
    for (i = 0; i < n; i++) m += xs[i];
    m /= n;
    var s2 = 0, s3 = 0, s4 = 0;
    for (i = 0; i < n; i++) { var d = xs[i] - m; s2 += d * d; s3 += d * d * d; s4 += d * d * d * d; }
    s2 /= n;
    var sd = Math.sqrt(s2);
    return { n: n, mean: m, sd: sd, skew: s3 / n / (sd * sd * sd), kurt: s4 / n / (s2 * s2) - 3 };
  }
  function quantile(sorted, q) { return sorted[Math.min(sorted.length - 1, Math.max(0, Math.floor(q * sorted.length)))]; }
  // normal tail beyond 2 sd: 0.02275
  function tails(xs, mom) {
    var lo = 0, hi = 0, n = xs.length;
    for (var i = 0; i < n; i++) { if (xs[i] <= mom.mean - 2 * mom.sd) lo++; if (xs[i] >= mom.mean + 2 * mom.sd) hi++; }
    return { left: lo / n / 0.02275, right: hi / n / 0.02275 };
  }

  return { NPER: NPER, LENS: LENS, KEYS: KEYS, FIT: FIT, TEND: TEND, simulate: simulate, measured: measured, band: band, calibrate: calibrate,
           horizonSamples: horizonSamples, moments: moments, quantile: quantile, tails: tails, rng: rng, Acc: Acc };
})();
if (typeof module !== 'undefined') module.exports = VM;
