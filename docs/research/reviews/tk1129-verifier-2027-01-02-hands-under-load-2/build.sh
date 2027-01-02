#!/bin/bash
# one argument = the build; the trees are made once
export PATH=/root/.cargo/bin:$PATH HOME=/root CARGO_BUILD_JOBS=3; V=/root/tk1129-hlverify; cd $V
if [ ! -d bot-fix ]; then cp -r bot-new bot-fix; python3 /root/tk1129-hlverify/fix.py; fi
for b in ${B:-old mid new fix}; do
  [ -d h-$b ] || { mkdir h-$b; cp -r src/looks src/src src/Cargo.toml src/Cargo.lock src/rust-toolchain.toml src/kb h-$b/; cp -r bot-$b h-$b/bot; }
  cp bot-$b/hands/tests/tapes.rs h-$b/bot/hands/tests/tapes.rs
  T=h-$b/bot/hands/tests/tapes.rs
  python3 silent.py $T
  sed -i 's/Coins::new(vec!\[c(b"BTCUSDT"), c(b"ADAUSDT")\])/Coins::new((0..80).map(|i| c(vsym(i).as_bytes())).collect())/; s/^            if i == 5 { mode } else { "\[\]" }.into()/            let _ = mode; if i == 5 { let v: Vec<String> = (0..80).map(|i| format!(r#"{{"symbol":"{}","marginType":"CROSSED","leverage":10}}"#, vsym(i))).collect(); format!("[{}]", v.join(",")) } else { "[]".into() }/' $T
  grep -q "^fn held_ride" $T || cat shim.rs >> $T
  cat hl5.rs >> $T
  ( cd h-$b && CARGO_TARGET_DIR=$V/tgt-$b nice -n 15 cargo test --release -p alpha-bot-hands --test tapes --no-run > $V/h-$b.log 2>&1 ) || { grep -A9 "^error" $V/h-$b.log | head -70; exit 1; }
  cp $(grep -o "tgt-$b/release/deps/tapes-[0-9a-f]*" h-$b.log | tail -1 | sed "s|^|$V/|") $V/t-$b
done
echo "built $SECONDS s"
