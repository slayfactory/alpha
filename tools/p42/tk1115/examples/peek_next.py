"""A NEGATIVE example (TK-1115 part L): the flow of the NEXT signal in time. It reads a later row, so the prefix probe must refuse it: `idea.sh examples/peek_next.py` exits 2 and names the row."""
import numpy as np


def feature(w):
    f = w.cols["pre_flow15_kusd"]
    return {"peek_next_flow": np.append(f[1:], np.nan)}
