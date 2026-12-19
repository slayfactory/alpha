// TK-805: «Разбор» сделок и фильтры «Сделок» — review.json рядом с index.json набора (tools/p42/tk805/tk805_review.py build):
// {v, months: {7: 'июль', …}, xk: {stop: 'стоп', …}, cls: {S1: '…', …}, trades: {<№ сделки>: {fid, m, xk, cls, t}}}.
// Без review.json фильтры месяца / итога / выхода / монеты работают по описи (месяц — по времени входа GMT+4, как время в таблице; выход — вид выхода; тейки без разбора не различимы), класса и текста нет.
export type Rv = {fid: string; m: number; xk: string; cls: string | null; t: string};
export type ReviewSet = {v: number; months: Record<string, string>; xk: Record<string, string>; cls: Record<string, string>; trades: Record<string, Rv>};
// В-341: + coin multi-select, side, exit kind of a wick layer, forced close, date range of the entry (GMT+4, as the time in the table)
export type Flt = {m: number; s: '' | '+' | '-'; x: string; c: string; q: string; coins: string[]; side: '' | 'l' | 's'; k: string; fc: '' | 'y' | 'n'; from: string; to: string};
export const FLT0: Flt = {m: 0, s: '', x: '', c: '', q: '', coins: [], side: '', k: '', fc: '', from: '', to: ''};
export const dayOf = (x: Row) => new Date(x.entry_ms + 4 * 3600000).toISOString().slice(0, 10);
/** a forced close (the taker at the end of the tape): a fill of that kind, or an episode that holds one */
export const isForced = (x: Row) => x.kind === 'forced' || (x.nforced || 0) > 0;

type Row = Record<string, any>;
const MONTH_RU = ['', 'январь', 'февраль', 'март', 'апрель', 'май', 'июнь', 'июль', 'август', 'сентябрь', 'октябрь', 'ноябрь', 'декабрь'];
export const XK_RU: Record<string, string> = {stop: 'стоп', rt: 'возврат к уровню', trail: 'трейл', take: 'тейки', other: 'прочее'};
// TK-1000: без разбора ключ месяца — год × 100 + месяц (202608), кнопка «август 2026»: «август» 2025 и 2026 — разные кнопки; из разбора (набор «30 дней») — номер месяца, как был
export const monthName = (m: number) => m > 12 ? `${MONTH_RU[m % 100] || m % 100} ${Math.floor(m / 100)}` : MONTH_RU[m] || String(m);

/** месяц сделки — из разбора или по времени входа GMT+4 (как время в таблице) */
export const monthOf = (x: Row, rv?: Rv) => { if (rv) return rv.m; const d = new Date(x.entry_ms + 4 * 3600000); return d.getUTCFullYear() * 100 + d.getUTCMonth() + 1; };
/** вид выхода для фильтра — из разбора (тейки отдельно) или по описи */
export const xkOf = (x: Row, rv?: Rv) => rv ? rv.xk : x.kind === 'stop' || x.kind === 'trail' || x.kind === 'rt' ? x.kind : 'other';

/** сделка проходит фильтр; skip — измерение, которое не проверяется (счётчики у кнопок этого измерения) */
export function pass(f: Flt, x: Row, rv: Rv | undefined, skip?: keyof Flt): boolean {
  if (skip !== 'm' && f.m && monthOf(x, rv) !== f.m) return false;
  if (skip !== 's' && f.s && (f.s === '+' ? x.pnl < 0 : x.pnl >= 0)) return false;
  if (skip !== 'x' && f.x && xkOf(x, rv) !== f.x) return false;
  if (skip !== 'c' && f.c && (rv ? rv.cls || '+' : '') !== f.c) return false;
  if (skip !== 'q' && f.q && !x.sym.toUpperCase().includes(f.q.trim().toUpperCase())) return false;
  if (skip !== 'coins' && f.coins.length && !f.coins.includes(x.sym)) return false;
  if (skip !== 'side' && f.side && (x.lg ? 'l' : 's') !== f.side) return false;
  if (skip !== 'k' && f.k && x.kind !== f.k) return false;
  if (skip !== 'fc' && f.fc && isForced(x) !== (f.fc === 'y')) return false;
  if (skip !== 'from' && f.from && dayOf(x) < f.from) return false;
  if (skip !== 'to' && f.to && dayOf(x) > f.to) return false;
  return true;
}

/** review.json годится к набору: ровно те же № сделок */
export function reviewFits(r: any, rows: Row[]): r is ReviewSet {
  if (!r || typeof r !== 'object' || !r.trades) return false;
  const ks = Object.keys(r.trades);
  return ks.length === rows.length && rows.every(x => r.trades[String(x.i)] && typeof r.trades[String(x.i)].t === 'string');
}
