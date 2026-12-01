// В-238: позиция 1 500 $ (маржа 500 $ × плечо 3) — числа из tools/p42/position.py, страница вшивает их как window.P42_POS (tk593_page.py); своей копии здесь нет.
// $ движка (номинал 500 $) × POS.scale = $ на позицию; проценты, просадка % и компаундинг — от POS.margin (стартовый депозит 500 $).
export type Pos = {pos: number; margin: number; lev: number; engine: number; scale: number; label: string};
const P = (globalThis as any).P42_POS as Pos | undefined;
if (!P || !(P.scale > 0) || !(P.margin > 0)) throw new Error('нет window.P42_POS (страница собрана без tk593_page.py / position.py)');
export const POS: Pos = Object.freeze({...P});
/** $ движка → $ на позицию. */
export const usd = (x: number) => x * POS.scale;
