#!/bin/bash
# TK-1000: window roots of the extended forward window — the stored `fwd` (the bot's collector tree, data to 09.12 13:34 UTC) is replaced by `fwd` of the Binance archive (T0 05.11, D = 10.12.2026), built by
# tk794_n2_prep.sh (R=/data/tk1000/w); every other window stays as in the TK-999 batch. Sourced.
. /data/tk957/code/windows.sh
P42_FW=/data/tk1000/w
P42_CACHE[fwd]=$P42_FW/n2/cache
P42_TRADES[fwd]=$P42_FW/n2/tree/aggtrades
P42_SYMS[fwd]=$P42_FW/universe/symbols-crypto.txt
p42_fwd_syms() { echo $P42_FW/universe/symbols-crypto.txt; }
