#!/bin/sh
# Glue, SRV ONLY: TK-1125 / H-548, the reference lots of the open half from the critic's own reader (`kb/task/TK-1125/mark-anatomy/critic/`,
# its `ext.bin` did not live through the restart of 24.12). $D/critic = a copy of that folder; a dump of the lots of its `against` is
# added to the copy (nothing else changed): kind, coin, stamp, lot by the first print, lot by 500 $, before fees.
# systemd-run --unit=tk1125-fade-ref --collect --wait -p MemoryMax=24G -p CPUQuota=600% sh /data/tk1125/mark-fade/mark-fade-ref.sh
set -eu
D=/data/tk1125/mark-fade
[ -d /data/p42-tk599/tick-store ] || { echo "srv only"; exit 1; }
cd $D/critic
cat > dump.py <<'EOF'
p = "src/against.rs"; s = open(p).read()
a = '    println!("\\n## 2.'
d = '''    { let coins: Vec<String> = fs::read_to_string("coins.txt").unwrap().lines().map(String::from).collect(); let mut w = String::new(); for (k, b) in [(6usize, 10_000i64), (1, 5000)] { for r in one(&*cuts[k].1, b as f64) { let s = -way(r); w += &format!("{}\\t{}\\t{}\\t{:.9}\\t{:.9}\\n", k, coins[r[0] as usize], r[1] as i64, lot(r, 250, b, s, false), lot(r, 250, b, s, true)); } } fs::write("lots.tsv", w).unwrap(); }
'''
if d not in s and a in s:
    open(p, "w").write(s.replace(a, d + a, 1))
EOF
cp src/against.rs.orig src/against.rs 2>/dev/null || cp src/against.rs src/against.rs.orig
python3 -I dump.py
CARGO_TARGET_DIR=$D/critic/target /root/.cargo/bin/cargo build --release --bin ext --bin against > build.log 2>&1 || { tail -20 build.log; exit 1; }
s=$(date +%s)
./target/release/ext > ext.log 2>&1 || { tail -5 ext.log; exit 1; }
./target/release/against > against.new.txt 2>&1 || { tail -5 against.new.txt; exit 1; }
cat ext.log; wc -l < lots.tsv; cut -f1 lots.tsv | sort | uniq -c; echo "wall $(( $(date +%s) - s )) s"
