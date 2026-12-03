#!/usr/bin/env python3
"""TK-846: the single-feature controls of PS-1142 item 4 (best training-fold Spearman feature with y for (a'), best AUC feature with y_stop for (b)); needs no fit. -> featctl.npz / featctl.json"""
import sys
sys.argv = [sys.argv[0]]
import stage1 as S
S.feature_controls(None)
print("featctl done")
