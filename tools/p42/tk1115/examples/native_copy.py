"""The identity feature of the idea lane (TK-1115 part L): hands back two native columns of the table unchanged, under their own names. The proof (`prove.sh`) compares the imported bytes with the engine
producer's own: the lane may add nothing and lose nothing between a Python value and the `i32` of the column (the text of a float, the scale, the rounding, the keys)."""
SCALE = {"pre_flow15_kusd": 1, "pre_atr1m_bps": 1000}


def feature(w):
    return {"pre_flow15_kusd": w.cols["pre_flow15_kusd"], "pre_atr1m_bps": w.cols["pre_atr1m_bps"]}
