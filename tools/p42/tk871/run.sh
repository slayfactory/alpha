#!/bin/bash
# TK-871: on srv, one core each. Needs /data/tk865/dissect.py, /data/tk856/code, engine rows /data/tk861/b25, the TK-866 trades_table.csv copy in /data/tk871/in.
#   systemd-run --unit=tk871-tape   -p MemoryMax=12G -p CPUQuota=100% /data/tk592/venv/bin/python /data/tk871/code/tk871_tape.py /data/tk871/out
#   systemd-run --unit=tk871-serial -p MemoryMax=10G -p CPUQuota=100% /data/tk592/venv/bin/python /data/tk871/code/tk871_serial.py /data/tk871/in/trades_table.csv /data/tk871/outB
#   /data/tk592/venv/bin/python /data/tk871/code/tk871_an.py /data/tk871/out/tape_trades.csv /data/tk871/in/trades_table.csv /data/tk871/outA
#   /data/tk592/venv/bin/python /data/tk871/code/tk871_md.py /data/tk871/outA /data/tk871/outB /data/tk871/tables.md
