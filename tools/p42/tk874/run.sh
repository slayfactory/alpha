#!/bin/bash
# TK-874: on srv. Needs /data/tk871/in/trades_table.csv (TK-866 copy), /data/tk863/pivots.json, /data/tk864/code/tape.py, /data/tk866/rest, /data/tk869/out/features_all.csv, /data/p42-coinwin/daily.csv.
#   systemd-run --unit=tk874-feat -p MemoryMax=12G -p CPUQuota=300% -E TK874_JOBS=3 /data/tk592/venv/bin/python /data/tk874/code/tk874_feat.py /data/tk874/out      # ~1.7 min
#   /data/tk592/venv/bin/python /data/tk874/code/tk874_an.py  /data/tk874/out/feat436.csv /data/tk869/out/features_all.csv /data/p42-coinwin/daily.csv /data/tk874/out/an
#   /data/tk592/venv/bin/python /data/tk874/code/tk874_an2.py /data/tk874/out /data/tk869/out/features_all.csv
#   /data/tk592/venv/bin/python /data/tk874/code/tk874_md.py  /data/tk874/out /data/tk874/tables.md
