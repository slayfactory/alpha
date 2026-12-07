#!/usr/bin/env python3
"""TK-947: the 2026 windows m01…m06 on the honest universe — tk904/win25.py unchanged (no --within c539), zip sources + the m06 sources (TK-686 download, p42-past06, the m06 tree wj).
  python3 win.py <listing files.tsv> <root> <name>:<T0>:<lo>:<hi> …      (srv; win25.py next to this file or in ../tk904)
"""
import os, sys
sys.path[:0] = [os.path.dirname(os.path.abspath(__file__)), os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "tk904")]
import win25 as W

W.ZIPS += ["/data/p42-tk686/dl/aggtrades", "/data/p42-past06/aggtrades", "/data/p42-tk686/wj/aggtrades"]
W.main(sys.argv[1], sys.argv[2], sys.argv[3:])
