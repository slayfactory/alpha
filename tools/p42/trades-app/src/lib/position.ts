// В-238: позиция 1 500 $ (маржа 500 $ × плечо 3) — числа из tools/p42/position.py, страница вшивает их как window.P42_POS (tk593_page.py); своей копии здесь нет.
// $ движка (номинал 500 $) × POS.scale = $ на позицию; проценты, просадка % и компаундинг — от POS.margin (стартовый депозит 500 $).
export type Pos = {pos: number; margin: number; lev: number; engine: number; scale: number; label: string};
const P = (globalThis as any).P42_POS as Pos | undefined;
if (!P || !(P.scale > 0) || !(P.margin > 0)) throw new Error('нет window.P42_POS (страница собрана без tk593_page.py / position.py)');
// TK-861 (В-255): у прогона «Сделок» может быть своё плечо (index.json `lev`, «База 2,5 % · плечо 5»): setLev меняет POS на время показа этого прогона;
// прогоны без `lev` — числа страницы как были. Маржа (500 $) и номинал движка не меняются: pos = маржа × плечо, scale = pos / номинал.
export const POS: Pos = {...P};
const P0: Pos = Object.freeze({...P});
const grp = (v: number) => String(Math.round(v)).replace(/\B(?=(\d{3})+(?!\d))/g, ' ');
export function setLev(lev?: number | null) {
  if (!lev || !(lev > 0) || lev === P0.lev) { Object.assign(POS, P0); return; }
  const pos = POS.margin * lev;
  Object.assign(POS, {lev, pos, scale: pos / POS.engine, label: `позиция ${grp(pos)} $ (маржа ${grp(POS.margin)} $ × плечо ${lev})`});
}
/** $ движка → $ на позицию. */
export const usd = (x: number) => x * POS.scale;
