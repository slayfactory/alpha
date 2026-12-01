// TK-805: «Разбор» сделок и фильтры «Сделок» — review.json рядом с index.json набора (tools/p42/tk805/tk805_review.py build):
// {v, months: {7: 'июль', …}, xk: {stop: 'стоп', …}, cls: {S1: '…', …}, trades: {<№ сделки>: {fid, m, xk, cls, t}}}.
// Без review.json фильтры месяца / итога / выхода / монеты работают по описи (месяц — по времени входа GMT+4, как время в таблице; выход — вид выхода; тейки без разбора не различимы), класса и текста нет.
export type Rv = {fid: string; m: number; xk: string; cls: string | null; t: string};
export type ReviewSet = {v: number; months: Record<string, string>; xk: Record<string, string>; cls: Record<string, string>; trades: Record<string, Rv>};
export type Flt = {m: number; s: '' | '+' | '-'; x: string; c: string; q: string};
export const FLT0: Flt = {m: 0, s: '', x: '', c: '', q: ''};

type Row = Record<string, any>;
const MONTH_RU = ['', 'январь', 'февраль', 'март', 'апрель', 'май', 'июнь', 'июль', 'август', 'сентябрь', 'октябрь', 'ноябрь', 'декабрь'];
export const XK_RU: Record<string, string> = {stop: 'стоп', rt: 'возврат к уровню', trail: 'трейл', take: 'тейки', other: 'прочее'};
export const monthName = (m: number) => MONTH_RU[m] || String(m);

/** месяц сделки — из разбора или по времени входа GMT+4 (как время в таблице) */
export const monthOf = (x: Row, rv?: Rv) => rv ? rv.m : new Date(x.entry_ms + 4 * 3600000).getUTCMonth() + 1;
/** вид выхода для фильтра — из разбора (тейки отдельно) или по описи */
export const xkOf = (x: Row, rv?: Rv) => rv ? rv.xk : x.kind === 'stop' || x.kind === 'trail' || x.kind === 'rt' ? x.kind : 'other';

/** сделка проходит фильтр; skip — измерение, которое не проверяется (счётчики у кнопок этого измерения) */
export function pass(f: Flt, x: Row, rv: Rv | undefined, skip?: keyof Flt): boolean {
  if (skip !== 'm' && f.m && monthOf(x, rv) !== f.m) return false;
  if (skip !== 's' && f.s && (f.s === '+' ? x.pnl < 0 : x.pnl >= 0)) return false;
  if (skip !== 'x' && f.x && xkOf(x, rv) !== f.x) return false;
  if (skip !== 'c' && f.c && (rv ? rv.cls || '+' : '') !== f.c) return false;
  if (skip !== 'q' && f.q && !x.sym.toUpperCase().includes(f.q.trim().toUpperCase())) return false;
  return true;
}

/** review.json годится к набору: ровно те же № сделок */
export function reviewFits(r: any, rows: Row[]): r is ReviewSet {
  if (!r || typeof r !== 'object' || !r.trades) return false;
  const ks = Object.keys(r.trades);
  return ks.length === rows.length && rows.every(x => r.trades[String(x.i)] && typeof r.trades[String(x.i)].t === 'string');
}
