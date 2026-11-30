#!/bin/bash
# TK-789: факты по каждой сделке R2 живого движка (tk797_facts.py с журналом /data/p42-tk789/orders), окна 01.01–24.09, ≤ 6 процессов. Только srv.
cd /data/p42-tk789
mkdir -p facts; : > facts/run.txt
export TK797_ORD=/data/p42-tk789/orders
printf "%s\n" wa wb m02 m06 m05 m01 m04 m03 | xargs -P 6 -I{} sh -c "python3 -I code/tk797_facts.py {} facts/{}.jsonl facts/{}-raw.json.gz > facts/{}.log 2>&1; echo {} rc=\$? >> facts/run.txt"
touch facts/DONE
