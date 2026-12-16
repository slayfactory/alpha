#!/usr/bin/env python3
"""TK-1116: pure helpers of the full screen pass (no engine, no box I/O): the axes of a run, the cell lists, the blocks, the build key -> (level set id, cell) map.

Used by `screen_pass.py` (the driver) and `screen_coverage.py` (the coverage table); tested by `test_screen_lib.py`.

Three invocations of `screen_pass.py` per half (the engine takes ONE e axis, one side and one axes set a run):
  main  short side, `--e-axis 0.05,0.1,0.2,0.25,0.3`, the threshold axes below: 526 level sets (grid384 / tf15 / values blocks), the `base` cell of each, the `axes` cells for the two base lines of the 398.
  evar  short side, `--e-axis 0.25,0.5` (MAXE = 5 values a run; the key `e = 0.5` needs a second list): the two base lines, `axes` cells.
  long  long side (`--side long`), `--e-axis 0.05,0.1,0.15,0.2,0.25`: the TK-493 long lines (1 base + 13 exit-key values), `axes` cells for the base line.
The threshold axes hold exactly the values the 105 build keys name plus the lane base: natr_min 0.2 0.3 0.4 0.6 0.8 1.0 · t1h 0.1 0.25 0.6 1 2 5 10 · t24 20 100 200 500 1000 2000.
"""
import os
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
import grid_gate as gg  # noqa: E402

E2 = [0.0, 0.03, 0.05, 0.1]
# natr_min / t1h / t24: the defaults of `breakout grid` (`NATR / T1H / T24` of src/breakout/grid.rs, a test compares them). e: the grid's own default `E` = 0.05 0.1 0.15 0.2 0.3 does NOT hold the lane base 0.25,
# so every run passes `--e-axis` explicitly; the default here is `grid_gate.E_AXIS` (what every earlier pass and gate passed).
DEFAULT = dict(e=[0.05, 0.1, 0.15, 0.25, 0.3], natr_min=[0.1, 0.2, 0.3, 0.4], t1h=[0.3, 0.4, 0.5, 0.6, 0.7], t24=[20.0, 50.0, 100.0])
BASE = dict(e=0.25, e2=0.05, natr_min=0.4, t1h=0.6, t24=20.0)   # the lane base cell, fw 30 fx 240 (window variant 1)
BASE_WIN = 1
NAMES = ("e", "e2", "natr_min", "t1h", "t24")
CA_IX = {n: i for i, n in enumerate(NAMES)}
NATR_AX = [0.2, 0.3, 0.4, 0.6, 0.8, 1.0]
T1H_AX = [0.1, 0.25, 0.6, 1.0, 2.0, 5.0, 10.0]
T24_AX = [20.0, 100.0, 200.0, 500.0, 1000.0, 2000.0]
E_MAIN = [0.05, 0.1, 0.2, 0.25, 0.3]
E_B = [0.25, 0.5]
E_LONG = [0.05, 0.1, 0.15, 0.2, 0.25]
WINDOWS = list(gg.OWN)
BLOCKS = ("grid384", "tf15", "values", "long")
BLOCK_WEIGHT = {"grid384": 1.0, "tf15": 10.0, "values": 5.0, "long": 3.0}   # relative cost of a level set (heavy first ordering; measured means 1.25 / 12.3 / 6.9 s a set on wb)


class Axes:
    """The axes of one `breakout grid` run: e, e2 (fixed), natr_min, t1h, t24; natr_min / t1h / t24 not given stay at the grid's default (no CLI flag), e is always explicit."""

    def __init__(self, e=None, natr_min=None, t1h=None, t24=None):
        self.given = dict(e=list(e or DEFAULT["e"]), natr_min=natr_min, t1h=t1h, t24=t24)   # e is always passed (see DEFAULT)
        self.v = [list(e or DEFAULT["e"]), list(E2), list(natr_min or DEFAULT["natr_min"]), list(t1h or DEFAULT["t1h"]), list(t24 or DEFAULT["t24"])]

    def index(self, name, value):
        vals = self.v[CA_IX[name]]
        for i, x in enumerate(vals):
            if abs(float(x) - float(value)) < 1e-9:
                return i
        raise ValueError(f"{name} = {value} is not on the axis {vals}")

    def base_cell(self, fresh=False):
        return tuple(self.index(n, BASE[n]) for n in NAMES) + (0 if fresh else BASE_WIN,)

    def values(self, ix):
        """The five axis values of a cell index (the window variant is not a value)."""
        return tuple(float(self.v[i][ix[i]]) for i in range(5))

    def cli(self):
        s = ""
        for flag, k in (("--e-axis", "e"), ("--natr-axis", "natr_min"), ("--t1h-axis", "t1h"), ("--t24-axis", "t24")):
            if self.given[k] is not None:
                s += f" {flag} {','.join(_fmt(x) for x in self.given[k])}"
        return s.strip()

    def as_json(self):
        return dict(e=self.v[0], e2=self.v[1], natr_min=self.v[2], t1h=self.v[3], t24=self.v[4])


def _fmt(x):
    return repr(float(x)).rstrip("0").rstrip(".") if float(x) != int(x) else str(int(x))


INVOCATIONS = {
    "main": dict(side="short", axes=Axes(e=E_MAIN, natr_min=NATR_AX, t1h=T1H_AX, t24=T24_AX)),
    "evar": dict(side="short", axes=Axes(e=E_B, natr_min=NATR_AX, t1h=T1H_AX, t24=T24_AX)),
    "long": dict(side="long", axes=Axes(e=E_LONG, natr_min=NATR_AX, t1h=T1H_AX, t24=T24_AX)),
}


def cell_list(mode, axes, fresh=False):
    """The cells of one level set (index tuples e e2 natr t1h t24 win). `base` = the lane base cell; `neigh` = base + every other e and e2 value of the run's axes;
    `axes` = neigh + every value of natr_min / t1h / t24 one at a time. A set with the fresh-level keys takes window variant 0."""
    base = axes.base_cell(fresh)
    if mode == "base":
        return [base]
    cells = [base]
    cells += [(e,) + base[1:] for e in range(len(axes.v[0])) if e != base[0]]
    cells += [base[:1] + (e2,) + base[2:] for e2 in range(len(axes.v[1])) if e2 != base[1]]
    if mode == "axes":
        for ax in (2, 3, 4):
            cells += [base[:ax] + (v,) + base[ax + 1:] for v in range(len(axes.v[ax])) if v != base[ax]]
    return cells


def block_of(line, item, side="short"):
    """grid384 / tf15 / values (short) or long, from the level line and its item (`screen_levels.py`: item `grid480` = the TK-790 / TK-792 sets)."""
    if side == "long":
        return "long"
    if item == "grid480":
        return "tf15" if "tf=15" in line.split() else "grid384"
    return "values"


def key_cell(keys, axes):
    """The cell of a B1-CA build key (`natr_min=0.6`, `e=0.5`, ...): the base cell with the key's value(s) put on their axes. Raises ValueError for a value not on the axes."""
    ix = list(axes.base_cell())
    for kv in keys.split():
        k, v = kv.split("=")
        ix[CA_IX[k]] = axes.index(k, float(v))
    return tuple(ix)


def inv_of_key(side, keys, cls):
    """Which invocation answers a build key: long side -> long; short / both -> main, except a B1-CA key with e not on the main e axis -> evar."""
    if side == "L":
        return "long"
    if cls == "B1-CA":
        for kv in keys.split():
            k, v = kv.split("=")
            if k == "e":
                try:
                    INVOCATIONS["main"]["axes"].index("e", float(v))
                except ValueError:
                    return "evar"
    return "main"


def expected_cells(sets, axes_ids, axes, mode_default="base"):
    """{set id: [cells]} a run lists: `axes` cells for the ids in `axes_ids`, `base` for the rest (a set with `fh=` takes window 0)."""
    out = {}
    for sid, ln in sets:
        out[sid] = cell_list("axes" if sid in axes_ids else mode_default, axes, "fh=" in ln)
    return out


def cells_text(sets, axes_ids, axes, mode):
    """The `--cells` file of one task: `<set id> e e2 natr t1h t24 win` per cell (the `--dump` format of `breakout grid`)."""
    exp = expected_cells(sets, axes_ids, axes, mode)
    return "".join(f"{sid} " + " ".join(map(str, c)) + "\n" for sid, _ in sets for c in exp[sid])


def plan_of(inv=None, side=None, e_axis=None, natr_axis=None, t1h_axis=None, t24_axis=None, axes_ids=None, sets=()):
    """The run's side and axes: the `--inv` preset, overridden by the explicit values (comma lists); `axes_ids` must name level sets of the list."""
    preset = INVOCATIONS.get(inv) if inv else None
    side = side or (preset["side"] if preset else "short")

    def pick(v, k):
        return [float(x) for x in v.split(",")] if v else (preset["axes"].given[k] if preset else None)
    axes = Axes(e=pick(e_axis, "e"), natr_min=pick(natr_axis, "natr_min"), t1h=pick(t1h_axis, "t1h"), t24=pick(t24_axis, "t24"))
    ids = set(x for x in (axes_ids or "").split(",") if x)
    missing = ids - {sid for sid, _ in sets}
    if missing:
        raise ValueError(f"--axes-ids names level sets that are not in the list: {sorted(missing)}")
    return dict(side=side, axes_obj=axes, axes_cli=axes.cli(), axes_ids=ids)


def order_tasks(tasks, days):
    """Heavy first (days of the window x sets x the block's relative cost), so the pool ends together; tasks are (window, block, sets)."""
    return sorted(tasks, key=lambda t: -days[t[0]] * len(t[2]) * BLOCK_WEIGHT.get(t[1], 1.0))
