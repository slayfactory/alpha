cd /data/pages/ml
( O=/data/tk1125/risk-set-ls/site/after.md5; head -1 $O; wc -l < $O; md5sum -c --quiet $O 2>&1 | head -8; echo "old list checked" ) &
( cd data/book; ls | grep -c "json$"; echo "plain tick files changed since 26.12 23:00 UTC: $(find . -name "*.json" -newermt "2026-12-26 23:00" | wc -l)"; echo "gz files: $(ls | grep -c gz$), broken: $(ls *.gz | xargs -P2 -I{} sh -c "gzip -t \"{}\" 2>/dev/null || echo {}" | wc -l), both forms of one name: $(ls | sed -E "s/\.json(\.gz)?$//" | sort | uniq -d | wc -l), MB $(du -cm *.gz | tail -1 | cut -f1)" ) &
wait
echo "changed in data/runs since 26.12 23:00: $(find data/runs -type f -newermt "2026-12-26 23:00" | cut -d/ -f3 | sort | uniq -c | tr "\n" ";")"
ls -la --time-style=+%F_%H:%M | awk "{print \$6,\$7}" | sort | tail -5
