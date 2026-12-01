// TK-754: ядро интерактивной «Воронки» — выбор минуты входа сетапа по набору порогов на сетке и итоги набора. Без DOM: то же считает гейт точности 2.4 (tk754_gate.mjs).
// Данные — data/universe.json (tk754_pack.py): сетапы S и строки R (граница Парето по сетапу и ступени зоны, у каждой строки готовый независимый исход сделки).
import {presets} from '../ctor/catalog.json';

export type Axis = {key: string; name: string; unit: string; steps: number[]};
export type Uni = {
  v: number; label: string; day0: number; days: number; stake: number; margin: number; axes: Axis[]; zones: number[]; kinds: string[]; syms: string[];
  S: {w: number[]; s: number[]; l: number[]; f: number[]; q: number[]; r0: number[]};
  R: {t: number[]; z: number[]; q: number[]; d: number[]; n: number[]; x: number[]; m: number[]; e: number[]};
};
/** Набор правил: `q[ось]` — сколько ступеней сетки оси должна сдать минута (0 — правило выключено); `zone` — ступень зоны входа (ленточное правило: ≤ расстояния до уровня). */
export type Theta = {q: number[]; zone: number};
export type Summary = {
  setups: number; trades: number; sum: number; mean: number | null; wins: number; rr: number | null; stops: number; stopLoss: number | null; stopMean: number | null;
  dd: number; gap: number; sharpe: number | null; daily: number[]; halves: [number, number]; rows: number[];
};

/** Осей во вселенной (TK-756: +r24, r72, rlife): вектор осей — по 5 бит на ось, 50 бит в одном числе (< 2^53), поэтому разбор делением на половины, не `>>` по всему числу. */
export const NAX = 10;
const LO_AX = 6, LO_BASE = 2 ** (5 * LO_AX);
/** Ступень оси `a` из упакованного вектора `q` (точно для 50 бит). */
export const unq = (q: number, a: number) => { const lo = q % LO_BASE; return a < LO_AX ? (lo >> (5 * a)) & 31 : (((q - lo) / LO_BASE) >> (5 * (a - LO_AX))) & 31; };
/** Базовый набор v1-own: NATR 0,4 %, оборот час 500k, сутки 12M, ожидание 30 мин, зона 0,15 %; доля / касание / закрытие / сжатие NATR выключены. */
export const BASE_Q: Theta = presets['v1-own'].theta;      // TK-804 (D5): набор v1-own — src/breakout/presets.json (через catalog.json движка), не копией
export const emptyTheta = (zone = 2): Theta => ({q: new Array(NAX).fill(0), zone});
export const cloneTheta = (t: Theta): Theta => ({q: t.q.slice(), zone: t.zone});

/** Строка входа каждого сетапа (−1 — входа в периоде нет): первая строка с битом ступени зоны и всеми осями не меньше порога; `relax` — ось, правило которой снято. Вход до периода расходует уровень (строка `d < 0`). */
export function entries(U: Uni, th: Theta, relax = -1): Int32Array {
  const {S, R} = U, n = S.w.length, out = new Int32Array(n).fill(-1);
  const need = th.q.slice(), na = Math.min(NAX, U.axes.length);    // оси набора, которых нет во вселенной (набор «раньше» — 7 осей), правилом не считаются
  if (relax >= 0) need[relax] = 0;
  const zb = 1 << th.zone;
  for (let i = 0; i < n; i++) {
    for (let r = S.r0[i], e = S.r0[i + 1]; r < e; r++) {
      if (!(R.z[r] & zb)) continue;
      const q = R.q[r], lo = q % LO_BASE, hi = (q - lo) / LO_BASE;
      let ok = true;
      for (let a = 0; a < na; a++) if ((a < LO_AX ? (lo >> (5 * a)) & 31 : (hi >> (5 * (a - LO_AX))) & 31) < need[a]) { ok = false; break; }
      if (ok) { if (R.d[r] >= 0) out[i] = r; break; }
    }
  }
  return out;
}

const sd = (x: number[]) => { const m = x.reduce((s, v) => s + v, 0) / x.length; return Math.sqrt(x.reduce((s, v) => s + (v - m) ** 2, 0) / (x.length - 1)); };

/** Итоги набора по строкам входа (метрики В-169: Σ $ на номинал движка 500 $ (В-238: на странице % — от маржи 500 $ позиции 1 500 $), Шарп по суткам × √365, просадка и перехай суточного ряда, R:R = средний выигрыш ÷ |средний проигрыш|). */
export function summarize(U: Uni, ent: Int32Array, nSetups: number): Summary {
  const {R} = U, days = U.days, daily = new Array(days).fill(0) as number[], rows: number[] = [];
  let sum = 0, wins = 0, w = 0, l = 0, nl = 0, nw = 0, stops = 0, stopSum = 0;
  for (let i = 0; i < ent.length; i++) {
    const r = ent[i];
    if (r < 0) continue;
    rows.push(r);
    const v = R.n[r] / 10000;
    sum += v; daily[R.d[r]] += v;
    if (v > 0) { wins++; w += v; nw++; } else if (v < 0) { l += v; nl++; }
    if (U.kinds[R.x[r]] === 'stop') { stops++; stopSum += v; }
  }
  const trades = rows.length;
  let cum = 0, peak = 0, dd = 0, last = -1, gap = 0;
  for (let d = 0; d < days; d++) {
    cum += daily[d];
    if (cum > peak + 1e-9) { gap = Math.max(gap, d - last); last = d; peak = cum; }
    dd = Math.max(dd, peak - cum);
  }
  gap = Math.max(gap, days - 1 - last);
  const s = days > 1 ? sd(daily) : 0, m = sum / days;
  const half = (a: number, b: number) => daily.slice(a, b).reduce((x, y) => x + y, 0);
  return {
    setups: nSetups, trades, sum, mean: trades ? sum / trades : null, wins, rr: nw && nl ? (w / nw) / Math.abs(l / nl) : null, stops, stopLoss: stops ? stopSum : null, stopMean: stops ? stopSum / stops : null,
    dd, gap,      // В-238: % от маржи 500 $ — в Builder.tsx (lib/position.ts), здесь только $ движка (номинал 500 $; ядро без window)
    sharpe: s > 0 ? (m / s) * Math.sqrt(365) : null, daily, halves: [half(0, days >> 1), half(days >> 1, days)], rows,
  };
}

/** Сетапов, у которых есть хотя бы одна минута в периоде (числитель «сетапов дошло до входа / сделок»). */
export function liveSetups(U: Uni): number {
  const {S, R} = U; let n = 0;
  for (let i = 0; i < S.w.length; i++) { for (let r = S.r0[i]; r < S.r0[i + 1]; r++) if (R.d[r] >= 0) { n++; break; } }
  return n;
}

export const calc = (U: Uni, th: Theta, live: number, relax = -1): Summary => summarize(U, entries(U, th, relax), live);

/** Лесенка по оси: итоги при каждой ступени сетки этой оси (0 — правило выключено), остальные правила — как в наборе. */
export function ladder(U: Uni, th: Theta, a: number, live: number): Summary[] {
  const n = U.axes[a].steps.length + 1, out: Summary[] = [];
  for (let s = 0; s < n; s++) { const t = cloneTheta(th); t.q[a] = s; out.push(calc(U, t, live)); }
  return out;
}

/** Лесенка по зоне входа: ступени зоны. */
export function zoneLadder(U: Uni, th: Theta, live: number): Summary[] {
  return U.zones.map((_, k) => { const t = cloneTheta(th); t.zone = k; return calc(U, t, live); });
}

/** Гистограмма оси `a`: сетапов по значению на первой минуте в зоне (ступень сетки, `bins[0]` — ниже первой ступени) и Σ $ / сделок по ступени значения на минуте входа при остальных правилах набора (`entRelax` — входы без правила оси). */
export function histogram(U: Uni, entRelax: Int32Array, a: number): {bins: number[]; sum: number[]; cnt: number[]} {
  const nb = U.axes[a].steps.length + 1, bins = new Array(nb).fill(0), sum = new Array(nb).fill(0), cnt = new Array(nb).fill(0);
  for (let i = 0; i < U.S.w.length; i++) bins[unq(U.S.q[i], a)]++;
  for (let i = 0; i < entRelax.length; i++) { const r = entRelax[i]; if (r < 0) continue; const b = unq(U.R.q[r], a); sum[b] += U.R.n[r] / 1000000; cnt[b]++; }
  return {bins, sum, cnt};
}

/** Срез: сетапы, не прошедшие правило оси `a` при сданных остальных (вход есть без этого правила и нет с ним), и что дало бы его снятие. */
export function cutBy(entRelax: Int32Array, base: Int32Array): number[] {
  const idx: number[] = [];
  for (let i = 0; i < entRelax.length; i++) if (entRelax[i] >= 0 && base[i] < 0) idx.push(i);
  return idx;
}

// ── подписи и ссылка ──
export const stepLabel = (U: Uni, a: number, q: number) => {
  const ax = U.axes[a];
  if (q <= 0) return 'выкл.';
  if (ax.steps.length === 1 && ax.unit === '') return 'да';
  const v = ax.steps[q - 1];
  if (ax.unit === 'R') return `${v}`;
  return ax.unit === 'k$' ? (v >= 1000 ? `${v / 1000} M$` : `${v} k$`) : ax.unit === 'M$' ? `${v} M$` : `${v} ${ax.unit}`;
};
export const zoneLabel = (U: Uni, k: number) => `${U.zones[k]} %`;
/** Знак правила оси: оси сжатия NATR (единица `R`) — «не больше» (r ≤ R), остальные — «не меньше»; сданные ступени всегда префикс. */
export const axSign = (U: Uni, a: number) => (U.axes[a].unit === 'R' ? '≤' : '≥');
/** Подпись корзины гистограммы: 0 — не сдана ни одна ступень. */
export const binLabel = (U: Uni, a: number, i: number) => (i === 0 ? (axSign(U, a) === '≤' ? `выше ${U.axes[a].steps[0]}` : `ниже ${stepLabel(U, a, 1)}`) : stepLabel(U, a, i));

/** Набор → строка адреса (`natr=8&t1h=4&…&zone=2`); выключенные оси опускаются. */
export function thetaToHash(U: Uni, t: Theta): string {
  const p: string[] = [];
  U.axes.forEach((ax, a) => { if (t.q[a] > 0) p.push(`${ax.key}=${t.q[a]}`); });
  p.push(`zone=${t.zone}`);
  return p.join('&');
}
export function thetaFromHash(U: Uni, s: string): Theta | null {
  if (!s) return null;
  const t = emptyTheta(), kv = new URLSearchParams(s);
  let any = false;
  U.axes.forEach((ax, a) => { const v = kv.get(ax.key); if (v != null) { const n = Math.round(Number(v)); if (n >= 0 && n <= ax.steps.length) { t.q[a] = n; any = true; } } });
  const z = kv.get('zone');
  if (z != null && Number(z) >= 0 && Number(z) < U.zones.length) { t.zone = Math.round(Number(z)); any = true; }
  return any ? t : null;
}
export const thetaKey = (t: Theta) => t.q.join('.') + 'z' + t.zone;
