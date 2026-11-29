// TK-753: тики Binance и лучшие bid/ask в окне сделки. Файл data/book/<МОНЕТА>-<вход_мс>.json делает tools/p42/tk753_book.py (формат — его шапка).
// Времена в модели — мс эпохи; на график идут как сек + GMT4 (ось GMT+4).
import {GMT4, type Bar} from './bars';

export type Book = {
  sym: string; lo: number; hi: number; signal_ms: number; exit_ms: number; flags: number; missTr: string[];
  /** сделки ленты: время мс, цена, количество, сторона-агрессор (1 — продавец бьёт bid, 0 — покупатель берёт ask) */
  tr: {n: number; t: Float64Array; p: Float64Array; q: Float64Array; s: Uint8Array};
  /** лучшие bid/ask (живой коллектор Binance, записи с 28.11.2026); null — за окно записей нет */
  bk: null | {n: number; t: Float64Array; b: Float64Array; bs: Float64Array; a: Float64Array; as: Float64Array};
};

export const TICK_TFS = ['1s', '10s', 'tk'];
export const isTick = (tf: string) => TICK_TFS.includes(tf);
export const bookUrl = (sym: string, entryMs: number, v: number) => `data/book/${encodeURIComponent(sym)}-${entryMs}.json?v=${v}`;

export function decodeBook(j: any): Book {
  const n = j.tr.n as number, t = new Float64Array(n), p = new Float64Array(n), q = new Float64Array(n), s = new Uint8Array(n);
  const g = j.tr.g as number, qk = Math.pow(10, j.tr.qd as number);
  let tt = j.lo as number, pp = j.tr.px0 as number;
  for (let i = 0; i < n; i++) {
    tt += j.tr.t[i]; pp += j.tr.p[i] * g;
    t[i] = tt; p[i] = pp / 1e8; q[i] = j.tr.q[i] / qk; s[i] = j.tr.s.charCodeAt(i) - 48;
  }
  let bk: Book['bk'] = null;
  if (j.bk && j.bk.t.length) {
    const m = j.bk.t.length, bt = new Float64Array(m);
    for (let i = 0; i < m; i++) bt[i] = j.lo + j.bk.t[i];
    bk = {n: m, t: bt, b: Float64Array.from(j.bk.b), bs: Float64Array.from(j.bk.bs), a: Float64Array.from(j.bk.a), as: Float64Array.from(j.bk.as)};
  }
  return {sym: j.sym, lo: j.lo, hi: j.hi, signal_ms: j.signal_ms, exit_ms: j.exit_ms, flags: j.flags || 0, missTr: j.miss_tr || [], tr: {n, t, p, q, s}, bk};
}

/** Свечи секундного таймфрейма (tf = 1 или 10 с) из сделок ленты; оборот q — Σ цена × количество, $. Бакеты — как у минуток (сек GMT+4), пустые — null. */
export function tickBars(b: Book, tf: number): (Bar | null)[] {
  const T = b.tr; if (!T.n) return [];
  const bk = (ms: number) => Math.floor((ms / 1000 + GMT4) / tf) * tf;
  const b0 = bk(T.t[0]), bN = bk(T.t[T.n - 1]), out: (Bar | null)[] = new Array((bN - b0) / tf + 1).fill(null);
  for (let i = 0; i < T.n; i++) {
    const k = (bk(T.t[i]) - b0) / tf, a = out[k], px = T.p[i], q = px * T.q[i];
    if (!a) out[k] = {time: b0 + k * tf, open: px, high: px, low: px, close: px, q};
    else { if (px > a.high) a.high = px; if (px < a.low) a.low = px; a.close = px; a.q += q; }
  }
  return out;
}

/** Первый индекс t[i] ≥ x (t по возрастанию). */
export function lowerBound(t: Float64Array, x: number): number {
  let lo = 0, hi = t.length;
  while (lo < hi) { const m = (lo + hi) >> 1; if (t[m] < x) lo = m + 1; else hi = m; }
  return lo;
}
