// TK-1125: диапазоны (ступени-лимиты) слоёв wk-* — из файла сделки `bd`: целые в единицах tick / 1024 по секундам окна сделки (то же окно, что у центра `ctr`: bd.t0 = ctr.t0, bd.n = число секунд центра).
// Формулы — как в ядре слоя (wick_burst_kernel.machines4 / wick_kernel.machines3) и в экспортёре (wick_trades_export.rung_series): ступень стороны sd (+1 покупка — ниже, −1 продажа — выше) с множителем m:
//   sg — центр − sd·m·σ;  V — (мин. / макс. цена последних 10 с) − sd·m·V₁₀;  E — центр − sd·m·(отход крайней цены за 60 с от центра);
// округление к тику от центра; ступени нет вне вооружённых секунд, без единицы (σ / V / отход ≤ 0) и ближе к центру, чем граница монеты `fl` σ.
import type {Centre} from './bars';

export type BandRaw = {k: 'sg' | 'V' | 'E' | 'P'; t0: number; n: number; u: number; tk: number; fl: number; m: number[]; a: number[]; sg: number[]; nr?: number; lat?: number; hd?: number; fp?: number; pt?: number[]; lv?: number[]; lo?: number[]; hi?: number[]; vv?: number[]; eb?: number[]; es?: number[]; fm?: number; fs?: number; lab: string};
export type Band = {kind: 'sg' | 'V' | 'E' | 'P'; pt?: Float64Array; lv?: Float64Array; nr?: number; lat?: number; hd?: number; fp?: number; t0: number; n: number; tick: number; fl: number; m: number[]; fm: number | null; fs: number | null; act: Uint8Array; armed: number; sg: Float64Array; lo?: Float64Array; hi?: Float64Array; vv?: Float64Array; eb?: Float64Array; es?: Float64Array; lab: string};

function undelta(a: number[] | undefined, n: number, u: number): Float64Array | undefined {
  if (!a) return undefined;
  const v = new Float64Array(n); let s = 0;
  for (let k = 0; k < n; k++) { s += a[k] || 0; v[k] = s * u; }
  return v;
}

/** `bd` файла сделки → массивы по секундам; null — файла без диапазонов или он не стыкуется с центром */
export function decodeBand(j: BandRaw | undefined, ctr: Centre | null): Band | null {
  if (j && j.k === 'P') return decodePlacements(j);
  if (!j || !ctr || j.t0 !== ctr.t0 || j.n !== ctr.v.length) return null;
  const act = new Uint8Array(j.n); let armed = 0;
  for (let i = 0; i + 1 < j.a.length; i += 2) for (let k = j.a[i]; k < j.a[i] + j.a[i + 1] && k < j.n; k++) { act[k] = 1; armed++; }
  return {kind: j.k, t0: j.t0, n: j.n, tick: j.tk, fl: j.fl, m: j.m, fm: j.fm ?? null, fs: j.fs ?? null, act, armed, sg: undelta(j.sg, j.n, j.u)!, lo: undelta(j.lo, j.n, j.u), hi: undelta(j.hi, j.n, j.u), vv: undelta(j.vv, j.n, j.u), eb: undelta(j.eb, j.n, j.u), es: undelta(j.es, j.n, j.u), lab: j.lab};
}

/** слой на событиях (kind P, wk-r1): размещения лестницы — по одному на печать, открывшую ворота: pt — время печати (мс), lv — цены уровней (n × 2·nr: nr покупок, затем nr продаж; NaN — уровня нет);
 *  каждый уровень держится от pt + lat до pt + lat + hd. Не зависит от секундной сетки и от центра `ctr`. */
export function decodePlacements(j: BandRaw): Band | null {
  const nr = j.nr || 0;
  if (!j.pt || !j.lv || !nr || j.pt.length !== j.n || j.lv.length !== j.n * 2 * nr) return null;
  const pt = new Float64Array(j.n); let s = j.t0;
  for (let k = 0; k < j.n; k++) { s += j.pt[k]; pt[k] = s; }
  const lv = new Float64Array(j.lv.length);
  for (let k = 0; k < lv.length; k++) lv[k] = j.lv[k] >= 0 ? j.lv[k] * j.tk : NaN;
  return {kind: 'P', t0: j.t0, n: j.n, tick: j.tk, fl: j.fl, m: j.m, fm: j.fm ?? null, fs: j.fs ?? null, act: new Uint8Array(0), armed: j.n, sg: new Float64Array(0), lab: j.lab, pt, lv, nr, lat: j.lat ?? 4, hd: j.hd ?? 8000, fp: j.fp ?? -1};
}

/** цена ступени (сторона sd, множитель m) на секундах [k0, k1) — в out[k]; NaN — слой ступени не ставит. c — центр по секундам окна (ctr.v) */
export function rungSeries(b: Band, c: Float64Array, sd: number, m: number, k0: number, k1: number, out: Float64Array): void {
  const tk = b.tick;
  for (let k = k0; k < k1; k++) {
    out[k] = NaN;
    if (!b.act[k]) continue;
    const sg = b.sg[k]; if (!(sg > 0)) continue;
    const ck = c[k], un = b.kind === 'V' ? b.vv![k] : b.kind === 'E' ? (sd > 0 ? b.eb![k] : b.es![k]) : sg;
    if (!(un > 0)) continue;
    const base = b.kind === 'V' ? (sd > 0 ? b.lo![k] : b.hi![k]) : ck, raw = base - sd * m * un;
    const L = sd > 0 ? Math.floor(raw / tk + 1e-9) * tk : Math.ceil(raw / tk - 1e-9) * tk;
    if (b.fl > 0 && sd * (ck - L) < b.fl * sg) continue;
    out[k] = L;
  }
}
