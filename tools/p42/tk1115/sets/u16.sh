# The idea lane's table set u16 = the 16 windows (08.2025 – 12.2026) of ONE entry config, x_e25_cn without its engine filter (`fa=s0004 fo=hi fv=0.5 fu=1` taken off, so a mask of the lane is the only filter): one batch
# per window built by `build_set.sh`, the native columns beside each superset table. The base line is sets/u16.base.txt.
SET_WINDOWS="y08 y09 y10 y11 y12 m01 m02 m03 m04 m05 m06 wa wb wc n1 fwd"
SET_BATCH='/data/tk1115/sets/u16/{w}/batch'
SET_BASE_LINE_FILE="$HERE/sets/u16.base.txt"
SET_SPEC="$HERE/sets/spec_e.txt"
SET_GRAPH=/data/p42-review/fx300rk-jw33-0221/graph.json
SET_CUBE=/data/tk1116/cube/u16   # the per-signal cube of these 16 windows (TK-1116, `breakout xcols --table … --cube`): a `.py` feature reads `w.pre`, `w.pre1s`, `w.btc` (and `w.path` with KNOWN_AT = "entry"); `CUBE=` turns it off
