// TK-748: метрики одной сделки из файла сделки — заявки движка (`ord`: исполнения с ценой и размером) и минутки. Шорт, цены простые (1 − выход / вход), ставка — позиция 1 500 $ (две части по 750 $).
//   МПП / МПУ — максимальная плавающая прибыль / убыток: кривая сделки = реализованное (закрытые части) + плавающее открытых частей, до комиссий; экстремумы — по минутному пути:
//   на каждой минуте целиком внутри неизменной позиции — минимум и максимум минуты, на минуте с частью — открытие / закрытие, где они внутри интервала; в точках исполнений — по цене исполнения.
//   Неполные минуты не берут минимум / максимум (до входа и после выхода цены другие), поэтому МПП и МПУ — оценка по минутам, не по тикам (склад тиков с 14.11 закрыт изоляцией).
//   Окно — от первого исполнения входа до последнего выхода; размер — фактически открытый в каждый момент (e1, затем e2, частичные тейки уменьшают его); комиссии не входят.
//   R:R план = средняя дистанция тейков лестницы (веса — доли заявок) / дистанция начального стопа (веса — размеры частей); R:R факт = P&L / убыток на стопе (убыток частей на начальных стопах + комиссии).
import type {Minutes} from './bars';
import {POS} from './position';

// В-238: ставка сделки = позиция 1 500 $ (размеры исполнений `fsz` — уже на позицию: orders.ts × POS.scale); комиссии из безубытка — от неё же
export const stake = () => POS.pos;      // TK-861: функция — плечо прогона (setLev) меняет позицию
export type TradeMetrics = {gross: number; fees: number; risk: number | null; rr: number | null; rrPlan: number | null; mpp: number; mpu: number};
type Ev = {t: number; lot: number; px: number; size: number; inn: boolean};

export function tradeMetrics(m: Minutes, pnl: number, fees: number, lg = false): TradeMetrics | null {      // TK-1125: lg — лонг: d = −1 переворачивает знак «вход − цена» (у шорта d = 1)
  const d = lg ? -1 : 1, evs: Ev[] = [];
  for (const o of m.ords) if (o.kind === 'f' && o.fsz > 0) evs.push({t: o.end, lot: o.lot, px: o.endPx, size: o.fsz, inn: o.grp === 'e1' || o.grp === 'e2'});
  if (!evs.some(e => e.inn)) return null;
  evs.sort((a, b) => a.t - b.t || (a.inn === b.inn ? 0 : a.inn ? -1 : 1));
  const open = new Map<number, {px: number; size: number}>();
  let real = 0, mpp = 0, mpu = 0;
  const eq = (p: number) => { let e = real; for (const l of open.values()) e += l.size * d * (l.px - p) / l.px; return e; };
  const upd = (p: number) => { const e = eq(p); if (e > mpp) mpp = e; if (e < mpu) mpu = e; };
  const entry = new Map<number, {px: number; size: number}>();
  for (let i = 0; i < evs.length; i++) {
    const e = evs[i];
    if (e.inn) { open.set(e.lot, {px: e.px, size: e.size}); entry.set(e.lot, {px: e.px, size: e.size}); }
    else { const l = open.get(e.lot); if (!l) continue; const s = Math.min(e.size, l.size); real += s * d * (l.px - e.px) / l.px; l.size -= s; if (l.size <= 1e-9) open.delete(e.lot); }
    upd(e.px);
    const next = evs[i + 1];
    if (!next || !open.size) continue;
    for (let k = Math.floor((e.t - m.t0) / 60000); k <= Math.floor((next.t - m.t0) / 60000); k++) {      // минуты интервала [e.t, next.t) с неизменной позицией
      const b = m.bars[k]; if (!b) continue;
      const a0 = m.t0 + k * 60000, a1 = a0 + 60000;
      if (e.t <= a0 && a1 <= next.t) { upd(b.low); upd(b.high); }
      else { if (e.t <= a0 && a0 < next.t) upd(b.open); if (e.t < a1 && a1 <= next.t) upd(b.close); }
    }
  }
  let risk: number | null = 0, sz = 0;
  for (const [lot, l] of entry) {
    const st = m.ords.find(o => o.role === 'stop' && o.lot === lot);
    if (!st) { risk = null; break; }
    risk += l.size * -d * (l.px - st.segs[0].px) / l.px;
    sz += l.size;
  }
  const stopDist = sz > 0 && risk != null ? risk / sz : null;      // средняя дистанция начального стопа, доля цены
  let tw = 0, td = 0;
  for (const o of m.ords) { const l = entry.get(o.lot); if (o.grp === 'take' && l && o.pm > 0) { tw += o.pm; td += o.pm * d * (l.px - o.segs[0].px) / l.px; } }      // лестница: дистанция каждого тейка от входа своей части
  if (risk != null) risk += fees;
  return {gross: real, fees, risk, rr: risk != null && risk > 0 ? pnl / risk : null, rrPlan: tw > 0 && stopDist != null && stopDist > 0 ? (td / tw) / stopDist : null, mpp, mpu};
}
