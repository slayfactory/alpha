// TK-775: переключатели правил входа «Сделок» — отбор сигналов и портфель движка в браузере по data/trades/sw.json (tk775_pack.py).
// Сигнал (строка окна, порядок движка: время, расстояние, монета, уровень) несёт значения переключателей и исход сделки без ограничений портфеля;
// портфель — как `run_tick_xb` движка при pr = pw = 0, без ek / xb / mk: занятость монеты, пауза после выхода (cool), пауза монеты после m стопов подряд,
// общая пауза после s стопов за w минут, потолок открытых p, один вход на уровень (reentry 0), попытки по уровню после стопа (zn, TK-773). Значения ключей прогона → ровно сделки движка (гейт tk775_pack.py / tk775_core_check.mjs).

export type Sw = {fw: number; fx: number; ra: number; raw: number; fq: number};
const MIN = 60000;

export const liveOf = (S: any): Sw => ({fw: S.live.fw, fx: S.live.fx, ra: S.live.ra, raw: S.live.raw || 15, fq: S.live.fq});
export const same = (a: Sw, b: Sw) => a.fw === b.fw && a.fx === b.fx && a.ra === b.ra && (a.ra === 0 || a.raw === b.raw) && a.fq === b.fq;

/** Номера сделок страницы (`S.trades`), которые дал бы движок при значениях `s`. */
export function select(S: any, s: Sw): number[] {
  const c: Record<string, number> = {};
  S.cols.forEach((k: string, i: number) => { c[k] = i; });
  const raK = c['ra' + s.raw], raT = Math.round(s.ra * 1000), pc = S.port, out: number[] = [];
  const pass = (r: any[]) => {
    const w = r[c.wait];
    if (w === -1) return true;
    if (w < s.fw || (s.fx > 0 && w > s.fx)) return false;
    if (s.fq > 0 && (r[c.fqd] || r[c.fq] < s.fq)) return false;
    if (s.ra && raK != null && r[raK] != null && r[raK] >= raT) return false;
    return true;
  };
  for (const rows of Object.values(S.wins) as any[][][]) {
    const busy = new Map<number, boolean>(), cool = new Map<number, number>(), cpause = new Map<number, number>(), streak = new Map<number, number>();
    let gstops: number[] = [], gpause = 0;
    const consumed = new Set<string>(), open: [number, number, string, number][] = [], att = new Map<string, number>(), zn = pc.zn || 0;
    for (const r of rows) {
      if (!pass(r)) continue;
      const t = r[c.ms];
      while (open.length && open[0][0] <= t) {
        const [ex, si, key, hard] = open.shift()!;
        busy.set(si, false);
        cool.set(si, ex + pc.cool_min * MIN);
        if (hard) {
          if (pc.reentry === 1) consumed.add(key);
          if (zn > 0 && (att.get(key) || 0) > 0 && att.get(key)! <= zn) consumed.delete(key);      // TK-773 (`zn`): стоп оставляет уровень живым, пока попыток ≤ zn
          const n = (streak.get(si) || 0) + 1;
          streak.set(si, n);
          if (n >= pc.m_stops) { cpause.set(si, ex + pc.mm_min * MIN); streak.set(si, 0); }
          gstops.push(ex);
          while (gstops.length && ex >= gstops[0] + pc.w_min * MIN) gstops.shift();
          if (gstops.length >= pc.s_glob) { if (pc.ww_min > 0) gpause = ex + pc.ww_min * MIN; gstops = []; }
        } else streak.set(si, 0);
      }
      const si = r[c.si], key = si + ':' + r[c.level];
      if (consumed.has(key) || (pc.busy && busy.get(si)) || t < (cool.get(si) || 0) || t < (cpause.get(si) || 0) || t < gpause || open.length >= pc.p) continue;
      if (pc.reentry === 0) consumed.add(key);
      if (zn > 0) att.set(key, (att.get(key) || 0) + 1);
      busy.set(si, true);
      open.push([r[c.exit_ms], si, key, r[c.hard]]);
      open.sort((a, b) => a[0] - b[0]);      // устойчивая, как sort_by_key движка
      if (r[c.tr] >= 0) out.push(r[c.tr]);
    }
  }
  return out;
}
