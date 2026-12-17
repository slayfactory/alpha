#!/usr/bin/env python3
"""TK-1125 (srv): the wick layers in the format of the main page «Сделки» (:8090, the trades-app of TK-741 / TK-776). One fill = one trade of the tab:
`data/runs/wk-<layer>/trades/index.json` + `<i>.json` per fill (minute bars, the entry order e1 and the exit order, NATR30), the same files as `tk741_pagedata.py` writes for a run of the «Конструктор»,
and one tick file per fill `data/book/<COIN>-<entry ms>.json` (format v2 of tk753_book.py: the 1 s / 10 s / tick timeframes of the tab). No page of its own, no UI of its own: the tab opens `#trades/wk-<layer>/0`.

Layers (24): base = kb/task/TK-1125/data/levers/casebook-fills.csv; v1, v2a, v2c2, v3rung, v3exit, v3trig, h2, h3, h1, h2b, h1b, h4, h5, h6, h6c, h7, h8, h9, k1, k23, k8, a9, n1 = the headline setting of a wick-only run (wick_page_layers.json, wick_page_runs.run_fills).
Period for all: entries 14.09.2026 00:00 UTC .. 13.11.2026 23:59 UTC (the period of the runs' per-coin-last-2-months.csv; the base takes the same entry window, its column is `usd_base` of the v1 csv).
BEFORE the tape is read the per-coin $ of every layer is reconciled to its csv column to the cent; one coin off by 0.005 $ = exit 3, nothing is written (neither a layer nor a tick file). After the files are built the index rows are summed per coin again.
The $ of a fill is the stored one (`usd`, 500 $ position, engine nominal 500 $ -> index lev 1: the page shows the $ as they are). The page sums a fill from its `ord` rows and the fees carried in `be_px`
(fees = gross - usd; be_px = entry (1 - fees / 500)); `be` is the true breakeven (long: above the entry). The exporter repeats the page's sum for every fill and counts the fills that do not return the stored $ to the cent.
Side: column `lg` (1 = long, 0 = short; the page of the short base has none and reads every row as a short).
TK-1125 (owner «а че калмана нет на гарфиках»): every trade file also carries `ctr` = the live Kalman centre per second over the tick window of the fill (5 min before the entry .. 2 min after the exit), computed by coin_fit.grid_filter from the
SAME grid start the run used (w0 = the window start D of the fill - WARM, floored to a second; the prints of [D - WARM, ..] from the tick store), one filter per (coin, D). `ctr` = dict(t0 ms of the first second, u price step, c = first value in steps, then differences);
the chart draws the level decided at second s from u_s to u_s+1 s. Check: the centre of the grid at the fill's decision second (t_in - 4 ms) against the stored `centre` of the fill, and against any second of the 60 s before it (a virtual entry stores the centre of the touch second); both counted per layer in check.json, not gated (the base layer stores the window-start centre c0: not comparable).
One pass over the tape for all layers of a coin (a coin-day is decoded once). Usage (srv, nice):
  PYTHONPATH=/data/tk1125/code-wick python wick_trades_export.py --page /data/pages/ml [--layers base,v1,...] [--procs 8] [--limit N] [--run-root /data/tk1125/wick-layers/src]
`--limit N` = a smoke on the first N fills of each layer (written to <page>/data/runs/wk-<layer>-smoke, the book into <stage>, never to the page's data/book)."""
import argparse
import datetime as dt
import json
import multiprocessing as mp
import os
import shutil
import struct
import sys
import time
from math import gcd

import numpy as np

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)

POS = 500.0                      # $ a position (coin_fit.POS; main() asserts it)
MK, TK = 1.4, 3.5                # bps a leg (coin_fit.MK, TK)
DAY_MS = 86_400_000
MIN_MS = 60_000
PRE_MIN, POST_MIN, WARM_MIN = 1440, 60, 45      # the file holds a day of minute bars before the entry minute and an hour after the exit minute; 45 more minutes before it warm up NATR30 (cut off)
BK_PRE_MS, BK_POST_MS = 5 * MIN_MS, 2 * MIN_MS   # the tick file of a fill: 5 min before the entry .. 2 min after the exit (the wick comes seconds before the fill; the smoke's 15 + 5 min gave 1.9 MB a file)
STAKE_E6 = int(POS * 1e6)
CTR_WARM_MS = 7_200_000          # coin_fit.WARM: the kernel starts each window's filter this long before the window start D
CTR_STEP_MS = 1000               # coin_fit.STEP
CTR_LAT_MS = 4                   # coin_fit.LAT: the level decided at second u rests from u + 4 ms; a fill at t_in uses the second of t_in - 4 ms
CTR_Q = 32                       # the centre is stored in 1/32 of the minute-bar price step (quantisation <= tick / 64)
PER = "C5N"                      # the period code the tab shows in a run (the tab reads `per` of the rows through TR_PER[c5n])
COLS = ["i", "per", "sym", "entry_ms", "exit_ms", "entry_px", "exit_px", "lvl", "kind", "pnl", "cluster", "f", "c_t0", "c_n", "be_px", "be", "mfe", "mae", "live", "lots", "lg"]

# layer id -> (run label of the tab, tab text, one-line description for the header of the tab)
LAYERS = {
    "base": ("wk-base", "Фитили · база", "База: top-20, вооружено 24 ч, выдержка 600 с"),
    "v1": ("wk-v1", "Фитили · v1 · выход 600 с", "v1: живая лесенка A (40 / 55 / 80 σ от живого центра), вооружено при диапазоне за 1 с ≥ 1,5 σ, выход тейкером через 600 с"),
    "v2a": ("wk-v2a", "Фитили · v2 · цель a", "v2, правило a: те же входы, выход лимитом по живому центру Калмана, без тайм-аута"),
    "v2c2": ("wk-v2c2", "Фитили · v2 · затухание c2", "v2, правило c2: выход по живому центру, но тейкером, когда всплеск затух"),
    "v3rung": ("wk-v3rung", "Фитили · v3 · ступени всплеска", "v3: ступени входа от размаха всплеска (burst), выход по живому центру"),
    "v3exit": ("wk-v3exit", "Фитили · v3 · выход на возврате", "v3: выход тейкером, когда цена вернулась и реакция на возврат погасла"),
    "v3trig": ("wk-v3trig", "Фитили · v3 · вход по триггеру", "v3: вход только когда сработал триггер (диапазон за 1 с / 10 с против собственной медианы)"),
    "h2": ("wk-h2", "Фитили · H2 · продажи первыми", "H2: продажи как в v2, покупки только пока медленный центр (экспонента 1/600 с) не падает за последние 300 с; выход по живому центру"),
    "h3": ("wk-h3", "Фитили · H3 · профиль монеты", "H3: вход (касание или виртуальный после паузы), цель на доле возврата и ступени выбираются по собственным прошлым сделкам монеты (walk-forward); напечатано через лимит ≥ 500 $"),
    "h1": ("wk-h1", "Фитили · H1 · жизнь всплеска", "H1: нет повторного входа, пока лента всплеска не затухла; цель позиции, у которой всплеск жив дольше собственного времени затухания монеты, переносится на ближайший отскок (лимит, не стоп)"),
    "h2b": ("wk-h2b", "Фитили · H2b · переключатель по монете", "H2b: покупки как в v2, пока ни одна из прежних (виртуальных) покупок монеты в этом режиме не под водой; иначе только пока медленный центр (экспонента 1/600 с) не падает за последние 300 с; продажи и выход как в v2"),
    "h1b": ("wk-h1b", "Фитили · H1b · блок под водой", "H1b: стопка той же стороны не пополняется, пока она под водой и лента всплеска жива; цель позиции, у которой всплеск жив дольше собственного медианного времени удержания монеты, переносится на ближайший отскок"),
    "h4": ("wk-h4", "Фитили · H4 · вход после паузы", "H4: вход тейкером через 4 мс после первой секунды (1 или 3 с) без нового экстремума после касания лесенки; режим входа выбирается по собственным прошлым сделкам монеты (walk-forward); выход как в v2; напечатано через цену входа ≥ 500 $"),
    "h5": ("wk-h5", "Фитили · H5 · быстрый центр", "H5: ступени на быстром центре (3 или 10 с) или виртуальный лимит после рывка последней секунды выше собственного квантиля монеты (0,90 / 0,99); вариант выбирается по собственным прошлым сделкам монеты (walk-forward); выход по живому центру"),
    "h6": ("wk-h6", "Фитили · H6 · глубина от хода всплеска", "H6: ступени лимитов от скорости идущего всплеска (j × самая быстрая секунда за 10 с за крайней ценой), нижняя граница и набор ступеней свои у каждой монеты (walk-forward); выход по живому центру"),
    "h6c": ("wk-h6c", "Фитили · H6c · своя граница, без правила ступеней", "H6c: ступени лимитов от скорости идущего всплеска (как H6), нижняя граница своя у каждой монеты (walk-forward), все ступени включены — без правила отключения ступеней; выход по живому центру"),
    "h7": ("wk-h7", "Фитили · H7 · размер по печати", "H7: те же входы и выходы, что v2, но размер заявки и засчитанная часть — доля напечатанного через уровень (10 %, до 2 000 $), размер монеты из её прошлых печатей"),
    "h8": ("wk-h8", "Фитили · H8 · глубина H6 + блок H1", "H8: ступени лимитов как в H6 (j × самая быстрая секунда за 10 с за крайней ценой, нижняя граница и набор ступеней свои у каждой монеты) и нет повторного входа той же стороны, пока лента всплеска не затухла (блок H1); выход по живому центру"),
    "h9": ("wk-h9", "Фитили · H9 · потолок стопки", "H9: ступени H6c (от скорости идущего всплеска, нижняя граница своя у каждой монеты, все ступени включены, выход по живому центру) и потолок стопки: заявка стороны не берётся, пока у монеты уже открыто 3 позиции этой стороны (решение в момент входа по открытым позициям; заявки внутри 4 мс стоят)"),
    "k1": ("wk-k1", "Фитили · K1 · свой счёт монеты", "K1: ступени H6c (от скорости идущего всплеска, нижняя граница своя у каждой монеты, все ступени включены, выход по живому центру) на всех вооружённых окнах; монета пропускает окно, когда её собственные закрытые до начала окна сделки H6c (не меньше 10) в сумме в минусе (счёт монеты считается и по пропущенным окнам)"),
    "k23": ("wk-k23", "Фитили · K2+K3 · граница и вход по монете", "K2+K3: ступени H6c; на каждой монете в момент окна по её прежним закрытым сделкам выбираются масштаб нижней границы (× 0,5 / × 1 / × 2) и режим входа (лимит в покое или реакция на возврат); пока у монеты меньше 10 прежних сделок H6c, берётся H6c; выход по живому центру"),
    "k8": ("wk-k8", "Фитили · K8 · тейк и стоп по монете", "K8: ступени H6c (от скорости идущего всплеска, нижняя граница своя у каждой монеты, все ступени включены) и выход, который выбирается по монете в момент заявки: по живому центру, лимитный тейк на 1 или 2 скорости ноги (V₁₀) выше входа, стоп тейкером на 2 расстояния от входа до центра, или тейк со стопом; выбор — по сумме результатов прежних сделок этой монеты (20 последних, закрытых при любом из правил к моменту решения), по живому центру, пока таких сделок меньше 10; освободившаяся ступень заново ставится в следующую секунду после тейка или стопа"),
    "a9": ("wk-a9", "Фитили · A9 · шаг перестановки, один ордер на цену", "A9: ступени H6c; лимит переставляется, только когда его цель сдвинулась не меньше чем на 20 % своего расстояния до цены (дальние ступени стоят, ближние следуют), не меньше одного тика; выход по живому центру; ступени, схлопнувшиеся в одну цену, — один ордер и одна сделка (не задвоено)"),
    "n1": ("wk-n1", "Фитили · N1 · без глупостей", "N1: ступени H6c с четырьмя механическими защитами от глупостей: не больше двух позиций одной стороны по монете (ступени не набирают стопку против идущего всплеска); не входить, когда цель уже пройдена, и ставить ступень заново только в следующую секунду; одна позиция на цену (слипшиеся ступени — один ордер); стоп на 2 расстояния от входа до центра, а стоп одной позиции закрывает всю стопку стороны и выключает сторону до конца окна"),
}
# the exit kinds of the layers -> (kind code, the label of the «Тип выхода» column, the role / label of the exit order, its type)
KIND = {
    "maker at the target": ("tgt", "лимит на цели", "take1", "limit"),
    "taker at arming": ("arm", "тейкер: цель уже пройдена", "цель пройдена (тейкер)", "market"),
    "time-out taker": ("tmo", "тейкер: тайм-аут", "тайм-аут (тейкер)", "market"),
    "end of tape": ("end", "конец ленты", "exit", "market"),
    "cancel-and-exit taker": ("cx", "отмена и выход тейкером", "отмена и выход (тейкер)", "market"),
    "hard stop taker": ("stop", "жёсткий стоп, тейкер", "stop", "stop"),
    "fade exit taker": ("fade", "тейкер: всплеск затух", "затухание всплеска (тейкер)", "market"),
    "return-reaction cut taker": ("rcut", "тейкер: реакция на возврат", "реакция на возврат (тейкер)", "market"),
    "stall / trail cut taker": ("scut", "тейкер: застой или трейл", "застой или трейл (тейкер)", "market"),
    "maker at the pulled target": ("pull", "лимит на ближайшем отскоке", "take1", "limit"),
}


def usd_parts(sd, p_in, p_out, kind, pos=POS):
    """gross $ and the two $ the stored value may equal (entry leg maker / taker; the exit leg maker only for the target) -> (gross, usd with a maker entry, usd with a taker entry). pos = the $ of the position (500; H7 sizes a fill)."""
    gross = sd * (p_out - p_in) / p_in * pos
    fo = MK if kind in ("maker at the target", "maker at the pulled target") else TK
    return gross, gross - (MK + fo) * pos / 1e4, gross - (TK + fo) * pos / 1e4


# ------------------------------------------------------------------ minute bars
def day_minutes(t, p, notional, day):
    """The prints of one UTC day -> (o, h, l, c int64 e8, qv $ float, pres bool), 1440 minutes."""
    o = np.zeros(1440, np.int64)
    h, l, c = o.copy(), o.copy(), o.copy()
    qv = np.zeros(1440)
    pres = np.zeros(1440, bool)
    if len(t):
        mi = (t - day * DAY_MS) // MIN_MS
        st = np.flatnonzero(np.concatenate([[True], mi[1:] != mi[:-1]]))
        en = np.concatenate([st[1:], [len(mi)]])
        mm = mi[st]
        o[mm], c[mm] = p[st], p[en - 1]
        h[mm], l[mm] = np.maximum.reduceat(p, st), np.minimum.reduceat(p, st)
        qv[mm] = np.add.reduceat(notional, st)
        pres[mm] = True
    return o, h, l, c, qv, pres


def pack_bars(o, h, l, c, qv, pres):
    """Minute bars m0..m1 -> the integer columns of the page (tk741_pagedata.pack_bars): prices in steps of the gcd of all prices, open vs the previous close, high vs max(open, close), low vs min(open, close),
    close vs open; q in cents; g = the minutes without a print (their columns are 0, the price is the last close)."""
    vals = np.concatenate([o[pres], h[pres], l[pres], c[pres]])
    tick = max(int(np.gcd.reduce(vals)) if len(vals) else 1, 1)
    o, h, l, c = (np.where(pres, a, 0) // tick for a in (o, h, l, c))
    idx = np.where(pres, np.arange(len(c)), 0)
    np.maximum.accumulate(idx, out=idx)
    ff = np.where(np.cumsum(pres) > 0, np.where(pres, c, 0)[idx], 0)
    prev = np.empty_like(c)
    prev[0], prev[1:] = 0, ff[:-1]
    do = np.where(pres, o - prev, 0)
    dh = np.where(pres, h - np.maximum(o, c), 0)
    dl = np.where(pres, np.minimum(o, c) - l, 0)
    dc = np.where(pres, c - o, 0)
    assert (dh >= 0).all() and (dl >= 0).all(), "a minute with max / min inside the body"
    q = np.where(pres, np.rint(qv * 100.0), 0).astype(np.int64)
    return dict(v=1, n=int(len(c)), tick=tick, o=do.tolist(), h=dh.tolist(), l=dl.tolist(), c=dc.tolist(), q=q.tolist(), g=np.nonzero(~pres)[0].tolist())


def natr30(h, l, c, pres):
    """NATR30 as the engine (tk727_lib.natr), known at minute k = the value of the closed minute k - 1 -> int array in 1e-5 of the price fraction, -1 = none."""
    import tk727_lib as L727
    nv = L727.natr(dict(h=h.astype(np.float64), l=l.astype(np.float64), c=c.astype(np.float64), pres=pres), 30)
    known = np.concatenate([[np.nan], nv[:-1]])
    return np.where(np.isfinite(known), np.rint(known * 1e5), -1).astype(np.int64)


# ------------------------------------------------------------------ ticks
def pack_ticks(t, p, q, s, qd, lo):
    """tk753_book.pack_ticks: t = ms from `lo` (differences), p = steps g of the price differences (first price px0 e8), q = quantity x 10^-qd, s = '0' / '1' of the aggressor."""
    g = 0
    for i in range(1, len(p)):
        g = gcd(g, abs(p[i] - p[i - 1]))
    g = g or 1
    out = dict(n=len(t), px0=p[0] if p else 0, g=g, qd=qd, t=[], p=[], q=q, s="".join(map(str, s)))
    pt = lo
    for x in t:
        out["t"].append(x - pt)
        pt = x
    pp = p[0] if p else 0
    for x in p:
        out["p"].append((x - pp) // g)
        pp = x
    return out


def unpack_ticks(tr, lo):
    """The decoder of lib/book.ts decodeBook, in python (the tests and the checks)."""
    tt, pp, g = lo, tr["px0"], tr["g"]
    t, p = [], []
    for i in range(tr["n"]):
        tt += tr["t"][i]
        pp += tr["p"][i] * g
        t.append(tt)
        p.append(pp)
    return t, p


def read_day_full(path, day):
    """One `.tk` day of the tick store -> (t ms, price e8, quantity int in 10^-qd, bm 0/1, qd) or None. ev_tape.read_day_file with the integer quantity and the aggressor kept."""
    import pyarrow as pa
    import ev_tape as E
    try:
        with open(path, "rb") as f:
            head = f.read(E.HEAD_LEN)
            if len(head) < E.HEAD_LEN or head[:4] != b"TK42":
                return None
            ver, _size, _ms, _mn, n = struct.unpack_from("<IQqII", head, 4)
            if ver != 2:
                return None
            raw_a, comp_a, flags, qty_dec = struct.unpack_from("<IIII", head, 64)
            qty_step, raw_q, comp_q = struct.unpack_from("<QII", head, 80)
            if flags & (E.F_PX_INEXACT | E.F_QTY_BAD | E.F_QTY_F64) or qty_dec > 18:
                return None
            body, qbody = f.read(comp_a), f.read(comp_q)
        if len(body) != comp_a or len(qbody) != comp_q:
            return None
        t, p, bm, ok = E._decode_a(np.frombuffer(pa.decompress(body, decompressed_size=raw_a, codec="zstd"), dtype=np.uint8), n, day * DAY_MS)
        if not ok:
            return None
        q, ok = E._decode_q(np.frombuffer(pa.decompress(qbody, decompressed_size=raw_q, codec="zstd"), dtype=np.uint8), n, qty_step)
        if not ok:
            return None
    except (OSError, pa.ArrowInvalid):
        return None
    return t, p, q.astype(np.int64), bm, int(qty_dec)


class CoinDays:
    """The days of one coin from the tick store, decoded once (the last 4 kept): the raw prints and the minute bars of a day."""

    def __init__(self, sym):
        import coin_fit as cf
        self.cf, self.sym, self.raw, self.mn = cf, sym, {}, {}

    def day(self, d):
        if d not in self.raw:
            r = None
            if self.cf.DAY0 <= d <= self.cf.DAY1:
                date = (self.cf.EPOCH + dt.timedelta(days=d)).isoformat()
                path = f"{self.cf.ROOT}/{self.sym}/{self.sym}-{date}.tk"
                r = read_day_full(path, d) if os.path.exists(path) else None
            self.raw[d] = r
            for old in [x for x in self.raw if x < d - 3]:
                self.raw.pop(old, None)
                self.mn.pop(old, None)
        return self.raw[d]

    def minutes(self, d):
        if d not in self.mn:
            r = self.day(d)
            if r is None:
                self.mn[d] = (np.zeros(1440, np.int64),) * 4 + (np.zeros(1440), np.zeros(1440, bool))
            else:
                t, p, q, _bm, qd = r
                self.mn[d] = day_minutes(t, p, p.astype(np.float64) / 1e8 * q.astype(np.float64) / 10.0 ** qd, d)
        return self.mn[d]

    def bars(self, a_min, b_min):
        """Minutes [a_min, b_min) (minute numbers since the epoch) -> (o, h, l, c, qv, pres) over the days they touch."""
        parts = [self.minutes(d) for d in range(a_min * MIN_MS // DAY_MS, (b_min * MIN_MS - 1) // DAY_MS + 1)]
        cat = [np.concatenate([x[k] for x in parts]) for k in range(6)]
        s = a_min - (a_min * MIN_MS // DAY_MS) * 1440
        return [x[s:s + (b_min - a_min)] for x in cat]

    def prints(self, lo, hi):
        """The prints of [lo, hi] ms -> (t, p, q, bm, qd, missing days)."""
        ts, ps, qs, bs, qds, miss = [], [], [], [], [], []
        for d in range(lo // DAY_MS, hi // DAY_MS + 1):
            r = self.day(d)
            if r is None:
                miss.append((self.cf.EPOCH + dt.timedelta(days=d)).isoformat())
                continue
            t, p, q, bm, qd = r
            i, j = np.searchsorted(t, [lo, hi], side="left")[0], np.searchsorted(t, hi, side="right")
            ts.append(t[i:j]), ps.append(p[i:j]), qs.append(q[i:j]), bs.append(bm[i:j]), qds.append(qd)
        if not ts:
            return np.zeros(0, np.int64), np.zeros(0, np.int64), np.zeros(0, np.int64), np.zeros(0, np.uint8), 0, miss
        qd = max(qds)
        qs = [q * 10 ** (qd - k) for q, k in zip(qs, qds)]
        return np.concatenate(ts), np.concatenate(ps), np.concatenate(qs), np.concatenate(bs), qd, miss


# ------------------------------------------------------------------ the page's own arithmetic, repeated
def fill_sum(ords, fees, lg):
    """lib/orders.ts fillRows (with the side): per exit fill  size * dir * (e - px) / e - fees * size / sum(size of the exits), dir = +1 short, -1 long. ords = the `ord` rows of the trade file."""
    d = -1.0 if lg else 1.0
    f = [o for o in ords if o[4] == "f" and o[11] > 0]
    entry = {o[1]: o[6] / 1e8 for o in f if o[0] in ("e1", "e2")}
    ex = [o for o in f if o[0] not in ("e1", "e2")]
    tot = sum(o[11] / 1e6 for o in ex)
    s = 0.0
    for o in ex:
        e, sz = entry.get(o[1]), o[11] / 1e6
        s += (sz * d * (e - o[6] / 1e8) / e if e else 0.0) - (fees * sz / tot if tot > 0 else 0.0)
    return s


def ords_of(f, off, entry_market):
    """The orders of one fill: the entry e1 (a resting limit at the rung, or a market order of a virtual rung), the exit in the role of its kind."""
    code, _lab, role, typ = KIND[f["kind"]]
    ti, to = int(f["t_in"]) - off, int(f["t_out"]) - off
    pin, pout = int(round(f["pin"] * 1e8)), int(round(f["pout"] * 1e8))
    stake = int(round(f.get("pos", POS) * 1e6))                  # the size of the position in $ x 1e6 (500 $ unless H7 sized the order)
    e1 = ["e1", 0, "market" if entry_market else "limit", 1000, "f", ti, pin, "", 0, [ti, pin, 0], 1000, stake]
    start = ti if role == "take1" or role == "stop" else to      # the target / the stop rests from the entry; a taker exit exists at its own ms
    ex = [role, 0, typ, 1000, "f", to, pout, "stop" if role == "stop" else "", 0, [start, pout, 0], 1000, stake]
    return [e1, ex]


def centre_grid(cd, cache, D, hi_ms):
    """The Kalman grid of one window of one coin: (w0, c per second from w0) or None (no prints). Cached per D; hi_ms = the latest ms any fill of the window needs."""
    if D in cache:
        return cache[D]
    import coin_fit as cf
    w0 = ((int(D) - CTR_WARM_MS) // CTR_STEP_MS) * CTR_STEP_MS
    t, p, _q, _bm, _qd, _miss = cd.prints(w0, int(hi_ms))
    res = None
    if len(t) >= 10:
        ns = (int(hi_ms) - w0) // CTR_STEP_MS + 1
        _y, c, _sg = cf.grid_filter(np.ascontiguousarray(t, dtype=np.int64), np.ascontiguousarray(p, dtype=np.float64) / 1e8, w0, ns)
        res = (w0, c)
    cache[D] = res
    return res


def centre_of_fill(grid, f, tick_e8):
    """-> (ctr dict or None, ok: 1 when the centre of the grid at the decision second of the fill equals the stored centre to 1e-9 relative, number of seconds)."""
    if grid is None:
        return None, 0, 0
    w0, c = grid
    s_lo = max(0, (int(f["t_in"]) - BK_PRE_MS - w0) // CTR_STEP_MS)
    s_hi = min(len(c), (int(f["t_out"]) + BK_POST_MS - w0) // CTR_STEP_MS + 2)
    if s_hi <= s_lo:
        return None, 0, 0
    u = max(tick_e8, 1) / 1e8 / CTR_Q
    q = np.rint(c[s_lo:s_hi] / u).astype(np.int64)
    d = np.concatenate([q[:1], np.diff(q)])
    s_in = (int(f["t_in"]) - CTR_LAT_MS - w0) // CTR_STEP_MS
    tol = 1e-9 * abs(f["centre"])
    ok = int(0 <= s_in < len(c) and abs(float(c[s_in]) - f["centre"]) <= tol)
    a = max(0, s_in - 60)
    if 0 <= s_in < len(c) and bool((np.abs(c[a:s_in + 1] - f["centre"]) <= tol).any()):
        ok |= 2
    return dict(t0=int(w0 + s_lo * CTR_STEP_MS), u=u, c=d.tolist()), ok, int(s_hi - s_lo)


def build_fill(cd, f, with_book, cache=None, dhi=None):
    """One fill -> (the trade file dict, the row extras, the tick window or None). f = dict(layer, i, sym, sd, pin, pout, t_in, t_out, usd, kind, centre)."""
    t_in, t_out = int(f["t_in"]), int(f["t_out"])
    em, xm = t_in // MIN_MS, t_out // MIN_MS
    a, b = em - PRE_MIN - WARM_MIN, xm + POST_MIN + 1
    o, h, l, c, qv, pres = cd.bars(a, b)
    nat = natr30(h, l, c, pres)
    first = int(np.argmax(pres)) if pres.any() else 0
    m0 = max(first, WARM_MIN)
    m1 = len(c) - 1
    pk = pack_bars(o[m0:m1 + 1], h[m0:m1 + 1], l[m0:m1 + 1], c[m0:m1 + 1], qv[m0:m1 + 1], pres[m0:m1 + 1])
    t0 = (a + m0) * MIN_MS
    pk["t0"] = t0
    pk["nat"] = nat[m0:m1 + 1].tolist()
    pk["sg"] = int(em - a - m0)
    pos = f.get("pos", POS)
    gross, ua, ub = usd_parts(f["sd"], f["pin"], f["pout"], f["kind"], pos)
    market = abs(ub - f["usd"]) < abs(ua - f["usd"])
    pk["ord"] = ords_of(f, t0, market)
    pk["lv"] = []
    ctr, ok_ctr, n_ctr = None, 0, 0
    if cache is not None and f.get("D") == f.get("D"):
        ctr, ok_ctr, n_ctr = centre_of_fill(centre_grid(cd, cache, f["D"], dhi[f["D"]]), f, pk["tick"])
        if ctr is not None:
            pk["ctr"] = ctr
    fees = gross - f["usd"]
    # the page's sum from the stored rows
    ok_sum = int(abs(fill_sum(pk["ord"], fees, f["sd"] > 0) - f["usd"]) <= 0.005)
    # the best / worst P&L of the position between the entry and the exit, after the fees of the trade
    t, p, _q, _bm, _qd, miss = cd.prints(t_in, t_out)
    if len(p):
        pr = p.astype(np.float64) / 1e8
        best, worst = (pr.max(), pr.min()) if f["sd"] > 0 else (pr.min(), pr.max())
        mfe = f["sd"] * (best - f["pin"]) / f["pin"] * pos - fees
        mae = f["sd"] * (worst - f["pin"]) / f["pin"] * pos - fees
        ok_t = int(bool((t == t_in).any())) + 2 * int(bool((t == t_out).any()))
    else:
        mfe = mae = None
        ok_t = 0
    pin = f["pin"]
    lg = 1 if f["sd"] > 0 else 0
    be_px = pin * (1.0 - fees / pos)                  # the fees carrier of the page: (1 - be_px / entry) * stake = fees
    be = pin * (1.0 + fees / pos) if lg else be_px    # the true breakeven line
    ex = dict(c_t0=t0, c_n=len(pk["c"]), be_px=be_px, be=be, mfe=None if mfe is None else round(mfe, 6), mae=None if mae is None else round(mae, 6), lg=lg, ok_sum=ok_sum, ok_t=ok_t,
              ok_usd=int(min(abs(ua - f["usd"]), abs(ub - f["usd"])) < 0.005 + 1e-9), n_ord=len(pk["ord"]), ok_ctr=ok_ctr, n_ctr=n_ctr)
    win = (t_in - BK_PRE_MS, t_out + BK_POST_MS) if with_book else None
    return pk, ex, win


def book_doc(cd, sym, entry_ms, fid, lo, hi, last_ms):
    t, p, q, bm, qd, miss = cd.prints(lo, hi)
    return {"v": 2, "sym": sym, "id": fid, "entry_ms": entry_ms, "signal_ms": entry_ms, "exit_ms": last_ms, "lo": lo, "hi": hi, "src_tr": "Binance USD-M aggTrades — склад тиков движка", "miss_tr": miss, "flags": 0,
            "tr": pack_ticks(t.tolist(), p.tolist(), q.tolist(), bm.tolist(), qd, lo), "bk": None}


def coin_job(job):
    """All fills of one coin (all layers) -> [(layer, i, extras)], the trade files and the tick files go to the stage."""
    os.nice(19)
    sym, fills, stage, smoke = job
    t_job = time.time()
    cd = CoinDays(sym)
    out, books = [], {}
    cache, dhi = {}, {}
    for f in fills:                                                         # the latest second any fill of a window needs: one filter per (coin, D)
        dhi[f["D"]] = max(dhi.get(f["D"], 0), int(f["t_out"]) + BK_POST_MS + 2 * CTR_STEP_MS)
    for f in sorted(fills, key=lambda x: x["t_in"]):
        pk, ex, win = build_fill(cd, f, True, cache, dhi)
        d = os.path.join(stage, LAYERS[f["layer"]][0], "trades")
        os.makedirs(d, exist_ok=True)
        with open(os.path.join(d, f"{f['i']}.json"), "w") as fh:
            json.dump(pk, fh, separators=(",", ":"))
        out.append((f["layer"], f["i"], ex))
        k = (sym, int(f["t_in"]))
        lo, hi = win
        cur = books.get(k)
        books[k] = (min(lo, cur[0]), max(hi, cur[1]), max(int(f["t_out"]), cur[2]), cur[3]) if cur else (lo, hi, int(f["t_out"]), f["i"])
    nb = 0
    os.makedirs(os.path.join(stage, "book"), exist_ok=True)
    for (s, em), (lo, hi, last, fid) in books.items():
        doc = book_doc(cd, s, em, fid, lo, hi, last)
        with open(os.path.join(stage, "book", f"{s}-{em}.json"), "w") as fh:
            json.dump(doc, fh, separators=(",", ":"), ensure_ascii=False)
        nb += doc["tr"]["n"]
    return sym, out, len(books), nb, time.time() - t_job


# ------------------------------------------------------------------ the layers
def load_layer(layer, run_root, base_fills):
    """-> (DataFrame of fills of the layer in the vocabulary coin, sd, rung, price_in, price_out, t_in_ms, t_out_ms, usd, exit_kind, centre; the spec of its per-coin reconcile)."""
    import pandas as pd
    import wick_page_runs as runs
    specs = runs.load_specs()
    if layer == "base":
        F = pd.read_csv(base_fills, float_precision="round_trip")
        F = F[(F["t_in_ms"] >= runs.ENTRY_FROM_MS) & (F["t_in_ms"] < runs.ENTRY_TO_MS)].copy()
        F["centre"] = F["c0"]
        spec = dict(dir=specs["v1"]["dir"], recon=dict(file="per-coin-last-2-months.csv", col="usd_base"))
    else:
        spec = specs[layer]
        F = runs.run_fills(spec, run_root)
    return F.reset_index(drop=True), spec


def kind_check(F, layer):
    bad = sorted(set(F["exit_kind"]) - set(KIND))
    if bad:
        raise SystemExit(f"{layer}: exit kinds without a label: {bad}")


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--page", default="/data/pages/ml")
    ap.add_argument("--layers", default=",".join(LAYERS))
    ap.add_argument("--base-fills", default="/data/tk1125/levers/rep/casebook-fills.csv")
    ap.add_argument("--run-root", default="/data/tk1125/wick-layers/src")
    ap.add_argument("--stage", default="/data/tk1125/wick-trades/stage")
    ap.add_argument("--procs", type=int, default=8)
    ap.add_argument("--limit", type=int, default=0, help="a smoke: the first N fills of each layer; the result goes to wk-<layer>-smoke, nothing to the page's data/book")
    a = ap.parse_args()
    t_all = time.time()
    import pandas as pd
    import coin_fit as cf
    import wick_page_runs as runs
    assert (cf.POS, cf.MK, cf.TK) == (POS, MK, TK), "the constants of the exporter differ from coin_fit"
    layers = a.layers.split(",")
    # 1. the fills of every layer and the per-coin reconcile BEFORE any tape is read
    fills, spec_of = {}, {}
    for L in layers:
        F, spec = load_layer(L, a.run_root, a.base_fills)
        kind_check(F, L)
        ok, rows, worst = runs.reconcile(spec, a.run_root, F)
        print(f"{L}: {len(F)} fills, Σ ${F['usd'].sum():.2f}, {len(rows)} coins, reconcile {spec['recon']['col']}: max |page $ - csv $| = {worst:.9f}", flush=True)
        if not ok and not a.limit:
            for c_, pg_, cs_ in rows:
                if abs(pg_ - cs_) >= 0.005:
                    print(f"  {c_}: page {pg_:.4f} csv {cs_:.4f}", flush=True)
            print("FAIL: the per-coin $ do not reconcile with the run's csv: nothing written", flush=True)
            sys.exit(3)
        F = F.sort_values(["t_in_ms", "coin"], kind="stable").reset_index(drop=True)
        if a.limit:
            F = F.iloc[:a.limit]
        F["i"] = np.arange(1, len(F) + 1)
        fills[L], spec_of[L] = F, spec
    # 2. the tape, one pass per coin for all layers
    by_coin = {}
    for L, F in fills.items():
        for r in F.itertuples():
            by_coin.setdefault(r.coin, []).append(dict(layer=L, i=int(r.i), sym=r.coin, sd=float(r.sd), pin=float(r.price_in), pout=float(r.price_out), t_in=float(r.t_in_ms), t_out=float(r.t_out_ms),
                                                       usd=float(r.usd), kind=r.exit_kind, centre=float(r.centre), pos=float(getattr(r, "pos", POS)), D=float(r.window_ms)))
    run_id = time.strftime("%Y%m%d-%H%M%S")
    stage = os.path.join(a.stage, run_id)
    os.makedirs(stage, exist_ok=True)
    jobs = sorted(((s, fl, stage, bool(a.limit)) for s, fl in by_coin.items()), key=lambda j: -len(j[1]))
    extras = {L: {} for L in layers}
    nbook = nticks = 0
    with mp.Pool(a.procs) as pool:
        for sym, out, nb, nt, sec in pool.imap_unordered(coin_job, jobs):
            for L, i, ex in out:
                extras[L][i] = ex
            nbook += nb
            nticks += nt
            print(f"  {sym}: {len(out)} fills, {nb} tick files, {sec:.0f} s", flush=True)
    # 3. the indexes; the per-coin $ of the rows against the csv once more
    ver = int(time.time())
    summary = {}
    for L in layers:
        label, tab, note = LAYERS[L]
        F = fills[L]
        rows, kinds_used = [], {}
        for r in F.itertuples():
            ex = extras[L][int(r.i)]
            code, lab, _role, _t = KIND[r.exit_kind]
            kinds_used[code] = lab
            rows.append([int(r.i), PER, r.coin, int(r.t_in_ms), int(r.t_out_ms), float(r.price_in), float(r.price_out), float(r.centre), code, float(r.usd), 0, [], ex["c_t0"], ex["c_n"], ex["be_px"], ex["be"],
                         ex["mfe"], ex["mae"], 0, 1, ex["lg"]])
        page_by_coin = {}
        for x in rows:
            page_by_coin[x[2]] = page_by_coin.get(x[2], 0.0) + x[9]
        ok2, _rr, worst2 = runs.reconcile(spec_of[L], a.run_root, pd.DataFrame(dict(coin=list(page_by_coin), usd=list(page_by_coin.values())))) if not a.limit else (True, [], 0.0)
        if not ok2:
            print(f"FAIL {L}: the rows of the index do not reconcile with the csv (max {worst2:.9f}): nothing moved to the page", flush=True)
            sys.exit(3)
        ck = [extras[L][int(i)] for i in F["i"]]
        n_long = sum(e["lg"] for e in ck)
        checks = dict(fills=len(rows), long=n_long, short=len(rows) - n_long, usd_sum=round(sum(x[9] for x in rows), 6), reconcile=dict(file=spec_of[L]["recon"]["file"], col=spec_of[L]["recon"]["col"], max_abs_usd=round(worst2, 9)),
                      usd_to_the_cent=int(sum(e["ok_usd"] for e in ck)), page_sum_equals_usd=int(sum(e["ok_sum"] for e in ck)), tape_print_at_entry_ms=int(sum(e["ok_t"] & 1 for e in ck)),
                      tape_print_at_exit_ms=int(sum((e["ok_t"] >> 1) & 1 for e in ck)), centre_series=int(sum(e["n_ctr"] > 0 for e in ck)), centre_at_fill_equals_stored=int(sum(e["ok_ctr"] & 1 for e in ck)), centre_in_60s_before_fill_equals_stored=int(sum((e["ok_ctr"] >> 1) & 1 for e in ck)))
        idx = dict(v=ver, feats=[], kinds=kinds_used, periods={PER: tab}, k=0, silhouette=None, clusters=[], lo="2026-09-14", hi="2026-11-13", live_hi=None, live_ms=None, note=note,
                   sub=f"фитили · {note} · лонг и шорт · время GMT+4", cols=COLS, trades=rows, margin=500, lev=1,
                   layer=dict(id=L, title=tab, source=os.path.basename(spec_of[L]["dir"]) if L != "base" else os.path.basename(a.base_fills), period="входы 14.09.2026 00:00 UTC – 13.11.2026 23:59 UTC"), checks=checks)
        d = os.path.join(stage, label, "trades")
        with open(os.path.join(d, "index.json"), "w", encoding="utf-8") as fh:
            json.dump(idx, fh, ensure_ascii=False, separators=(",", ":"))
        with open(os.path.join(d, "check.json"), "w", encoding="utf-8") as fh:
            json.dump(checks, fh, ensure_ascii=False, separators=(",", ":"))
        summary[L] = checks
        print(f"{L}: {json.dumps(checks, ensure_ascii=False)}", flush=True)
    # 4. into the page: the layer directories (swap), the tick files (keep a wider existing window)
    suffix = "-smoke" if a.limit else ""
    for L in layers:
        label = LAYERS[L][0] + suffix
        dst = os.path.join(a.page, "data", "runs", label, "trades")
        os.makedirs(os.path.dirname(dst), exist_ok=True)
        shutil.rmtree(dst + ".old", ignore_errors=True)
        if os.path.isdir(dst):
            os.rename(dst, dst + ".old")
        shutil.move(os.path.join(stage, LAYERS[L][0], "trades"), dst)
        shutil.rmtree(dst + ".old", ignore_errors=True)
    nmoved = nkept = 0
    if not a.limit:
        bdir = os.path.join(a.page, "data", "book")
        os.makedirs(bdir, exist_ok=True)
        for fn in os.listdir(os.path.join(stage, "book")):
            dst = os.path.join(bdir, fn)
            if os.path.exists(dst):
                w = head_win(dst)
                n = head_win(os.path.join(stage, "book", fn))
                if w and n and w[0] <= n[0] and w[1] >= n[1]:
                    nkept += 1
                    continue
            os.replace(os.path.join(stage, "book", fn), dst)
            nmoved += 1
    if not a.limit:
        shutil.rmtree(stage, ignore_errors=True)
    print(f"book: {nbook} tick files built ({nticks} prints), {nmoved} moved to data/book, {nkept} kept (an existing file covers the window)", flush=True)
    print(f"WALL {time.time() - t_all:.0f} s, stage {stage}", flush=True)


def head_win(path):
    """(lo, hi) of a tick file from its first bytes (tk753_book.file_win)."""
    import re
    head = open(path, "rb").read(400).decode("utf-8", "replace")
    m_lo, m_hi = re.search(r'"lo":(\d+)', head), re.search(r'"hi":(\d+)', head)
    return (int(m_lo.group(1)), int(m_hi.group(1))) if m_lo and m_hi else None


if __name__ == "__main__":
    main()
