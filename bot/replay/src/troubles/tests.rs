use super::*;

fn file(name: &str, text: &str) -> File {
    (name.to_string(), text.to_string())
}

#[test]
fn a_coin_by_its_index_is_named_by_the_days_ticks() {
    let files = [
        file("ticks-2027-01-01.tsv", "AAAUSDT\t1\nBULLAUSDT\t100\n"),
        file(
            "events-2027-01-01.log",
            "1\talarm\tMode(Coin(1))\n2\talarm\tMode(Coin(1))\n3\talarm\tFired\n",
        ),
        file(
            "dummies-2027-01-01.tsv",
            "coin\tstatus\tcode\nAAAUSDT\texpired\t0\nAAAUSDT\trefused\t-2021\nAAAUSDT\tunanswered\t0\n",
        ),
        file(
            "own-stops-2027-01-01.tsv",
            "coin\tcode\tstatus\nAAAUSDT\t0\tfilled\nBBBUSDT\t-4131\trefused\n",
        ),
    ];
    let t = table(
        &files,
        "wire: NOT TRADED, 1 of 2 contracts, a name: 龙虾USDT\n",
    )
    .unwrap();
    let lines: Vec<&str> = t.lines().skip(1).collect();
    assert_eq!(lines.len(), 4, "{t}");
    assert!(
        t.contains("BULLAUSDT\trefused for its margin or leverage: no entry\t2\t"),
        "{t}"
    );
    assert!(
        t.contains("AAAUSDT\ta dummy order unanswered, code 0\t1\t"),
        "{t}"
    );
    assert!(t.contains("BBBUSDT\tits own stop not taken"), "{t}");
    assert!(t.contains("龙虾USDT\tnot traded"), "{t}");
}
