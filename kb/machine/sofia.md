---
id: sofia
type: machine
status: running
title: "VPS София 13.140.29.171 — сборки и проверки по умолчанию"
date: 2026-11-20
links: [srv, sofia-build-sweep, storage-box, TK-628, AGENTS.md, tools/vps-check.sh]
supersedes: []
---
## Что это

4 ядра, 7,9 ГБ ОЗУ. Сборки и проверки по умолчанию (`vps-check.sh`, TK-614, приказ владельца 19.11 «нагрузим под 90 % софию»); счёт — нет (кроме В-101). Сторож места режет сборки при свободном < 23 ГБ; `vps-check.sh` отказывает с rc 76 при свободном < `VPS_MIN_GB`=28 ([[tools/vps-check.sh]]; на 20.11 TK-628 получил отказ при 26 ГБ и гонял гейт на [[srv]]).

## Команды

```bash
bash tools/vps-check.sh <рабочее дерево> all           # test + clippy -D warnings + fmt на Софии (CHECK_HOST=srv — на srv; build — srv)
bash tools/vps-check.sh <рабочее дерево> test <фильтр>
```

A binary for a run (`tools/p42/build-srv.sh <BIN_OUT on srv> build`) is built here first since 23.12 ([[В-374]], owner: «собирать можно в софии»); lock taken or little disk = srv. `vps-check.sh … build` still asks srv first. Диск и очистка — [[sofia-build-sweep]].

## Грабли

- Сервисы Solta и docker на этой машине принадлежат владельцу — не трогать ([[В-154]]).
- Binance и другие биржи через Софию не подключаем, коллекторы — на srv ([[В-153]]).
- Sofia is for click tests and spare builds only: no collectors, probes or A/B runs (owner 16.11: «зачем коллектор запущен в софии? из софии убирай лишнее»); put this ban into every brief that touches Sofia.
- Click tests (Playwright) run here, never on the owner's PC (hook: local browsers). Sofia has Chrome 157 (`/usr/bin/google-chrome`) and node 18; Playwright ≥ 1.49 refuses node 18, so `/root/arb-settings-test` has `playwright-core@1.48.2`. The tests in `tools/collector_health/perf/*.js` read `PW` (module path) and `CHROME` (adds `--no-sandbox`); without them they fall back to the PC's Edge. Run: scp the test + mockup html to `/root/arb-settings-test/`, then `systemd-run --wait --pipe --nice=19 -p WorkingDirectory=/root/arb-settings-test -E PW=… -E CHROME=/usr/bin/google-chrome node <test>.js file:///root/arb-settings-test/<mock>.html <width>` (absolute paths in ExecStart); PNGs via `shot.js` on Sofia, scp back.
