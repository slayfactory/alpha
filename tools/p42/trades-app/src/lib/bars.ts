// Минутки сделки: data/trades/<№>.json (tk741_pagedata.py, pack_bars) → свечи любого таймфрейма (сбор на клиенте из минут).
// Время на графике — секунды UTC + 4 ч, чтобы оси lightweight-charts (они показывают UTC) показывали GMT+4.
import {decodeDiag, decodeLevels, decodeOrders, type Dg, type Lv, type Ord} from './orders';
import {decodeBand, type Band, type BandRaw} from './bands';
export const GMT4 = 4 * 3600;

export type Raw = {v: number; n: number; tick: number; o: number[]; h: number[]; l: number[]; c: number[]; q: number[]; g: number[]; t0: number; nat: number[]; sg: number; ord?: any[]; lv?: any[]; dg?: any[]; ctr?: CentreRaw; bd?: BandRaw; kalman?: [number, number][]; signals?: SignalRaw[]; limits?: LimitRaw[]; macd?: MacdRaw};
// TK-1125 (trades tab UX): per-trade overlays of the wk-rh export, times in UTC ms; a key that is absent draws nothing
export type SignalRaw = {t_ms: number; side?: string; kind: string};      // kind: arm | disarm
export type LimitRaw = {t_from_ms: number; t_to_ms: number; price: number; side: string; rung?: number; filled_t_ms?: number | null};
// TK-1125 (MACD combo trades, owner: «также на сайте надо чтоб был график гистограммы»): the engine's 0.25-s MACD series of the lot, from 60 s before the entry to 60 s after the exit (`--dump-bars`); h / m / s — histogram, macd, signal as integers in units of sc (the sign of a bar is exact);
// t0 — the start of the first bar, UTC ms; per — fast / slow / signal periods; gr — the ends of the stop's grace windows inside the lot's life, UTC ms (grace — its length, ms; 0 = the cell has no stop)
export type MacdRaw = {t0: number; n: number; sc: number; per: number[]; off: number; grace: number; gr: number[]; h: number[]; m: number[]; s: number[]};
export type Macd = {t0: number; n: number; sc: number; per: number[]; off: number; grace: number; gr: number[]; h: Int32Array; m: Int32Array; s: Int32Array};
export const MACD_BAR_MS = 250;
export const MACD_GAP = -2147483648;      // a bar of a merged episode that no lot's slice covers (a gap between the lots): nothing is drawn, no numbers
export function decodeMacd(j?: MacdRaw): Macd | null {
  if (!j || !(j.n > 0) || j.h.length !== j.n || j.m.length !== j.n || j.s.length !== j.n) return null;
  return {t0: j.t0, n: j.n, sc: j.sc, per: j.per, off: j.off, grace: j.grace, gr: j.gr || [], h: Int32Array.from(j.h), m: Int32Array.from(j.m), s: Int32Array.from(j.s)};
}
/** The series of an episode (a position with several lots): the lots' slices of one engine series laid on one 0.25-s grid. One scale for all (the largest `sc`: a smaller slice is rescaled, the sign of a bar is kept, never 0), the first slice wins where they overlap, a bar that no slice covers is MACD_GAP. */
export function mergeMacd(ms: Minutes[]): Macd | null {
  const a = ms.map(m => m.macd).filter((m): m is Macd => !!m);
  if (!a.length) return null;
  if (a.length === 1) return a[0];
  const t0 = Math.min(...a.map(m => m.t0)), end = Math.max(...a.map(m => m.t0 + m.n * MACD_BAR_MS)), n = Math.round((end - t0) / MACD_BAR_MS), sc = Math.max(...a.map(m => m.sc));
  const h = new Int32Array(n).fill(MACD_GAP), mm = new Int32Array(n).fill(MACD_GAP), s = new Int32Array(n).fill(MACD_GAP);
  const q = (v: number, k: number) => k === 1 || v === 0 ? v : Math.sign(v) * Math.max(1, Math.round(Math.abs(v) * k));
  for (const m of a) {
    const o = Math.round((m.t0 - t0) / MACD_BAR_MS), k = m.sc / sc;
    for (let i = 0; i < m.n; i++) if (h[o + i] === MACD_GAP) { h[o + i] = q(m.h[i], k); mm[o + i] = q(m.m[i], k); s[o + i] = q(m.s[i], k); }
  }
  const f = a[0];
  return {t0, n, sc, per: f.per, off: f.off, grace: f.grace, gr: [...new Set(a.flatMap(m => m.gr))].sort((x, y) => x - y), h, m: mm, s};
}
export type Bar = {time: number; open: number; high: number; low: number; close: number; q: number};          // q — оборот, $
// nat[k] — NATR30, %, известный на минуте k (NATR30 закрытой минуты k − 1, как у движка), null — нет значения; sig — время минуты сигнала (сек, GMT+4-ось)
// ctr — живой центр Калмана движка по секундам (TK-1125, слои wk-*): t0 — мс начала первой секунды, v[k] — центр, решённый на секунде t0 + k·1000 (действует до следующей); у остальных прогонов null
// событийный центр (слой wk-r1, без секундной сетки): t — разности времён узлов в мс (первая 0, t0 — время первого узла), v[k] — центр в узле tt[k] = t0 + Σt; линия идёт через узлы, lab — подпись кнопки
export type CentreRaw = {t0: number; u: number; c: number[]; t?: number[]; lab?: string};
export type Centre = {t0: number; v: Float64Array; tt?: Float64Array; lab?: string};
export type Minutes = {t0: number; step: number; bars: (Bar | null)[]; nat: (number | null)[]; sig: number; ords: Ord[]; lvs: Lv[]; dg: Dg[]; ctr?: Centre | null; bd?: Band | null; kal?: [number, number][] | null; sigs?: SignalRaw[] | null; lims?: LimitRaw[] | null; macd?: Macd | null};      // ords / lvs — заявки и уровни сетапа (TK-745)

// TK-753: 1с, 10с и «тики» (тот же шаг 1 с, свечи скрыты, точки по сделкам) — из сделок ленты Binance (data/book), не из минуток
export const TFS: [string, string, number][] = [['1s', '1с', 1], ['10s', '10с', 10], ['tk', 'тики', 1], ['1m', '1м', 60], ['5m', '5м', 300], ['15m', '15м', 900], ['30m', '30м', 1800], ['1h', '1ч', 3600], ['4h', '4ч', 14400]];

/** Центр Калмана по секундам: первое значение — целое в шагах u, дальше разности (целые); null — файл без центра. */
export function decodeCentre(j?: CentreRaw): Centre | null {
  if (!j || !j.c.length) return null;
  const v = new Float64Array(j.c.length); let a = 0;
  for (let k = 0; k < v.length; k++) { a += j.c[k]; v[k] = a * j.u; }
  if (!j.t) return {t0: j.t0, v};
  if (j.t.length !== v.length) return null;
  const tt = new Float64Array(v.length); let s = 0;
  for (let k = 0; k < v.length; k++) { s += j.t[k]; tt[k] = j.t0 + s; }
  return {t0: j.t0, v, tt, lab: j.lab};
}

/** Целые столбцы → минутные свечи (null — минута без сделок). Цена = шаги × tick / 1e8, оборот = центы / 100. */
export function decode(j: Raw, scale?: number): Minutes {
  const gap = new Set(j.g), step = j.tick / 1e8, bars: (Bar | null)[] = new Array(j.n);
  let prev = 0;
  for (let k = 0; k < j.n; k++) {
    if (gap.has(k)) { bars[k] = null; continue; }
    const o = prev + j.o[k], c = o + j.c[k], hi = Math.max(o, c) + j.h[k], lo = Math.min(o, c) - j.l[k];
    prev = c;
    bars[k] = {time: j.t0 / 1000 + k * 60 + GMT4, open: o * step, high: hi * step, low: lo * step, close: c * step, q: j.q[k] / 100};
  }
  const ctr = decodeCentre(j.ctr);
  return {t0: j.t0, step, bars, nat: j.nat.map(v => v < 0 ? null : v / 1000), sig: j.t0 / 1000 + j.sg * 60 + GMT4, ords: decodeOrders(j.ord, j.t0, scale), lvs: decodeLevels(j.lv, j.t0), dg: decodeDiag(j.dg, j.t0), ctr, bd: decodeBand(j.bd, ctr), kal: j.kalman && j.kalman.length ? j.kalman : null, sigs: j.signals && j.signals.length ? j.signals : null, lims: j.limits && j.limits.length ? j.limits : null, macd: decodeMacd(j.macd)};
}

/** Сбор минут в свечи таймфрейма tf (сек): бакеты по часам GMT+4 (сдвиг кратен 4 ч, поэтому границы 5м…4ч те же, что по UTC). Пустые бакеты — null. */
export function aggregate(m: Minutes, tf: number): (Bar | null)[] {
  const first = m.bars.find(b => b) as Bar | undefined;
  if (!first) return [];
  const t0 = m.t0 / 1000 + GMT4, b0 = Math.floor(t0 / tf) * tf, bN = Math.floor((t0 + (m.bars.length - 1) * 60) / tf) * tf;
  const out: (Bar | null)[] = new Array((bN - b0) / tf + 1).fill(null);
  for (const b of m.bars) {
    if (!b) continue;
    const k = (Math.floor(b.time / tf) * tf - b0) / tf, a = out[k];
    if (!a) out[k] = {time: b0 + k * tf, open: b.open, high: b.high, low: b.low, close: b.close, q: b.q};
    else { a.high = Math.max(a.high, b.high); a.low = Math.min(a.low, b.low); a.close = b.close; a.q += b.q; }
  }
  return out;
}

/** NATR по свечам таймфрейма tf — значение последней минуты свечи, у которой оно есть (выровнено с aggregate: те же b0 и длина). */
export function aggregateNat(m: Minutes, tf: number, b0: number, len: number): (number | null)[] {
  const out: (number | null)[] = new Array(len).fill(null);
  for (let k = 0; k < m.nat.length; k++) {
    const v = m.nat[k]; if (v == null) continue;
    const i = (Math.floor((m.t0 / 1000 + GMT4 + k * 60) / tf) * tf - b0) / tf;
    if (i >= 0 && i < len) out[i] = v;
  }
  return out;
}

/** NATR для свечей короче минуты: значение минуты держится на всех её секундных свечах (выровнено с tickBars: те же b0 и длина). */
export function natFill(m: Minutes, tf: number, b0: number, len: number): (number | null)[] {
  const out: (number | null)[] = new Array(len).fill(null), t0 = m.t0 / 1000 + GMT4;
  for (let i = 0; i < len; i++) { const v = m.nat[Math.floor((b0 + i * tf - t0) / 60)]; out[i] = v == null ? null : v; }
  return out;
}

export const bucket = (ms: number, tf: number) => Math.floor((ms / 1000 + GMT4) / tf) * tf;

/** В-341: ONE chart for a position of several fills — the minutes of every fill on one 1-minute grid, the orders of every fill on it (lots renumbered per fill); the setup levels and the centre are the first fill's */
export function mergeMinutes(ms: Minutes[]): Minutes {
  if (ms.length === 1) return ms[0];
  const t0 = Math.min(...ms.map(m => m.t0)), end = Math.max(...ms.map(m => m.t0 + (m.bars.length - 1) * 60000)), n = Math.round((end - t0) / 60000) + 1;
  const bars: (Bar | null)[] = new Array(n).fill(null), nat: (number | null)[] = new Array(n).fill(null);
  for (const m of ms) {
    const o = Math.round((m.t0 - t0) / 60000);
    m.bars.forEach((b, k) => { if (b && !bars[o + k]) bars[o + k] = b; });
    m.nat.forEach((v, k) => { if (v != null && nat[o + k] == null) nat[o + k] = v; });
  }
  const f = ms[0];
  return {t0, step: f.step, bars, nat, sig: f.sig, ords: ms.flatMap((m, j) => m.ords.map(o => ({...o, lot: o.lot + 100 * j}))), lvs: f.lvs, dg: [], ctr: f.ctr, bd: f.bd, macd: mergeMacd(ms), kal: mergeKal(ms), sigs: uniq(ms.flatMap(m => m.sigs || []), q => q.kind + q.t_ms), lims: uniq(ms.flatMap(m => m.lims || []), q => [q.side, q.price, q.t_from_ms, q.t_to_ms].join())};
}

const uniq = <T,>(a: T[], key: (x: T) => string): T[] | null => { const seen = new Set<string>(), out: T[] = []; for (const x of a) { const k = key(x); if (!seen.has(k)) { seen.add(k); out.push(x); } } return out.length ? out : null; };
const mergeKal = (ms: Minutes[]): [number, number][] | null => { const all = ms.flatMap(m => m.kal || []); if (!all.length) return null; all.sort((a, b) => a[0] - b[0]); return all.filter((p, k) => !k || p[0] !== all[k - 1][0]); };
