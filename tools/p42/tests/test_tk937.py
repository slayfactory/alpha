"""TK-937: CryptoHFTData zero-price / zero-size trade rows are not prints — not an «arrival at L», not the lowest trade of a touch,
dropped at the source (extract.py) and at load (report.py, for windows kept before the fix)."""
import os
import sys

import numpy as np

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.join(HERE, "..", "tk930"))
import extract  # noqa: E402
import report  # noqa: E402

T = 1_760_000_000_000
L, TICK = 1.0, 0.001


def window(tr):
    """a window centred at T: bids 0.995 … 1.005, asks above; trades = [(ms from T, px, qty, buyer_maker)]."""
    bp = np.round(np.arange(0.990, 1.0051, TICK), 6)
    ap = np.round(np.arange(1.006, 1.020, TICK), 6)
    z = dict(init_b_px=bp, init_b_q=np.full(len(bp), 100.0), init_a_px=ap, init_a_q=np.full(len(ap), 100.0))
    for k, dt in (("t", np.int64), ("snap", bool), ("u", np.int64), ("bid", bool), ("px", float), ("qty", float)):
        z[f"u_{k}"] = np.zeros(0, dt)
    z["tr_t"] = np.array([T + a for a, _, _, _ in tr], np.int64)
    z["tr_px"] = np.array([p for _, p, _, _ in tr], float)
    z["tr_qty"] = np.array([q for _, _, q, _ in tr], float)
    z["tr_bm"] = np.array([b for _, _, _, b in tr], bool)
    return z


def meta(ev="trade", t=T, t_in=T):
    return dict(sym="XUSDT", ev=ev, src="tk927", t=t, t_in=t_in, L=L, out="win" if ev == "trade" else "touch", pnl=1.0 if ev == "trade" else "",
                day="2025-10-09", tick=TICK, D=12, n_norm=0, exact=False)


ZERO = (-30_000, 0.0, 0.0, True)  # the provider's artefact row, 30 s before the event


def test_good_trades_mask():
    assert report.good_trades([1.0, 0.0, 1.0, 0.0], [1.0, 0.0, 0.0, 2.0]).tolist() == [True, False, False, False]


def test_zero_row_is_not_an_arrival(tmp_path):
    tr = [(-50_000, 1.004, 5, True), ZERO, (5_000, 1.0, 5, True), (6_000, 0.999, 5, True)]
    os.makedirs(tmp_path / "w")
    np.savez(tmp_path / "w" / f"XUSDT-{T}.npz", **window(tr))
    report.RUN = str(tmp_path)
    f, _ = report.one(meta())
    assert f["arrival"] == "yes" and f["A_rel_s"] == 5.0  # the real print at L, not the zero row at −30 s
    raw, _ = report.features(meta(), window(tr))  # the pre-fix behaviour, kept as the reason for the filter
    assert raw["A_rel_s"] == -30.0


def test_no_arrival_tau_ignores_zero_row(tmp_path):
    tr = [(-50_000, 1.004, 5, True), ZERO, (10_000, 1.003, 5, True)]
    os.makedirs(tmp_path / "w")
    np.savez(tmp_path / "w" / f"XUSDT-{T}.npz", **window(tr))
    report.RUN = str(tmp_path)
    f, _ = report.one(meta())
    assert f["arrival"] == "no" and f["A_rel_s"] == 10.0  # τ = the lowest real trade


def test_touch_centre_from_clean_trades(tmp_path):
    """a touch file saved at the zero row's ms (pre-fix extract): the event moment moves to the lowest real print; frames
    before the kept window are not invented (one-minute-before = no data)."""
    t_in = T - 40_000
    tr = [(-45_000, 1.004, 5, True), (-30_000, 0.0, 0.0, True), (-35_000, 1.0005, 5, True), (-10_000, 1.002, 5, False)]
    z = window(tr)
    zc = report.clean_trades(dict(z))
    assert report.centre(meta("touch", t=T, t_in=t_in), zc) == T - 35_000
    assert report.centre(meta("touch", t=T, t_in=t_in), dict(z)) == T - 30_000  # what extract.py picked before the fix
    os.makedirs(tmp_path / "w")
    np.savez(tmp_path / "w" / f"XUSDT-{T}.npz", **z)
    report.RUN = str(tmp_path)
    f, _ = report.one(meta("touch", t=T, t_in=t_in))
    assert f["t"] == T - 35_000 and f["t_win"] == T and f["win_cut_s"] == -35.0
    assert f["R_L_t60"] is None


def test_extract_drops_zero_rows_at_the_source(monkeypatch):
    class Col:
        def __init__(self, v):
            self.v = np.array(v)

        def to_numpy(self, zero_copy_only=True):
            return self.v

    class Tab:  # the two pyarrow calls extract.py uses: table.column(name).to_numpy()
        cols = dict(trade_time=[1, 2, 3], price=[1.0, 0.0, 0.99], quantity=[2.0, 0.0, 3.0], is_buyer_maker=[True, True, False])

        def column(self, k):
            return Col(self.cols[k])

    tab = Tab()
    F = extract.Files("XUSDT")
    monkeypatch.setattr(F, "get", lambda h, kind: "x.pq")
    monkeypatch.setattr(extract.chft, "read", lambda p, columns=None: tab)
    x = F.trades(0)
    assert x["t"].tolist() == [1, 3] and x["px"].tolist() == [1.0, 0.99] and x["bm"].tolist() == [True, False]
