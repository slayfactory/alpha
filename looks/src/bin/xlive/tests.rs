//! A made-up tape: one stick whose dummy waits 6 ms, three prints before it, one of them heard twice.

use super::*;

const T: i64 = 1_798_848_000_000;

fn made(dir: &Path) -> Result<()> {
    let live = dir.join("live");
    std::fs::create_dir_all(&live)?;
    let (heard, sent) = ((T + 2) * 1_000_000, (T + 3) * 1_000_000);
    std::fs::write(
        live.join("dummies-2027-01-02.tsv"),
        format!(
            "coin\tside\tmoment\twhy\tsig_ms\tsent_ns\toffset_ns\tack_ms\tstream_ms\tanswer_ns\tconn\tstatus\tcode\n\
             XUSDT\tSHORT\tstick\t-\t{T}\t{sent}\t0\t{}\t0\t1\t1\texpired\t0\n\
             XUSDT\tSHORT\tbounce\tcoin pace\t{T}\t0\t0\t0\t0\t0\t-\t\t0\n",
            T + 6,
        ),
    )?;
    let mut prints =
        "kind\torder\tcoin\tt_ms\theard_ns\tconn\tpx_e8\tqty_e8\ttrade_id\ttaker_buy\n".to_owned();
    for (t, id, h) in [
        (T - 10, 1, heard),
        (T - 9, 2, heard),
        (T, 3, heard + 5),
        (T, 3, heard),
        (T + 1, 4, heard),
    ] {
        let _ = writeln!(prints, "p\t0\tXUSDT\t{t}\t{h}\t0\t1\t1\t{id}\t1");
    }
    std::fs::write(live.join("dummy-prints-2027-01-02.tsv"), prints)?;
    let sec = (T % DAY_MS) / 1_000;
    let clock = format!("{:02}:{:02}:{:02}", sec / 3600, sec / 60 % 60, sec % 60);
    std::fs::write(
        live.join("lines-2027-01-02.tsv"),
        format!("time_utc\tline\tlisten\tprints\n{clock}\t0\tfull\t4000\n{clock}\t1\tours\t99\n"),
    )?;
    let agg = dir.join("out/agg");
    std::fs::create_dir_all(&agg)?;
    std::fs::write(
        agg.join(format!("XUSDT-{T}.json")),
        format!("[{{\"a\":7,\"T\":{}}},{{\"a\":8,\"T\":{T}}}]", T - 9),
    )?;
    Ok(())
}

#[test]
fn a_dummy_of_a_made_tape_reads_its_door_and_its_crowd() -> Result<()> {
    let dir = std::env::temp_dir().join(format!("xlive-{}", std::process::id()));
    made(&dir)?;
    read(&dir, &dir.join("out"))?;
    let orders = Tsv::of(&std::fs::read_to_string(dir.join("out/orders.tsv"))?);
    assert_eq!(orders.rows.len(), 1);
    let Some(r) = orders.rows.first() else {
        bail!("no row");
    };
    for (name, want) in [
        ("E_ms", "6"),
        ("news_ms", "2.0"),
        ("inside_ms", "1.0"),
        ("send_to_stamp_ms", "3.0"),
        ("coin10_raw", "2"),
        ("coin1_raw", "1"),
        ("coin10", "2"),
        ("coin1", "1"),
        ("market_s_raw", "4000"),
    ] {
        assert_eq!(orders.word(r, name), want, "{name}");
    }
    let door = std::fs::read_to_string(dir.join("out/door.tsv"))?;
    assert!(
        door.contains("entry\t0-10\t<10k\t1\t6\t6\t6\t6\n"),
        "{door}"
    );
    assert!(door.contains("entry\t>294\tall\t0\t-\t-\t-\t-\n"), "{door}");
    let units = std::fs::read_to_string(dir.join("out/units.txt"))?;
    assert!(units.contains("raw 2 aggregate 2"), "{units}");
    std::fs::remove_dir_all(&dir)?;
    Ok(())
}

/// The record with `crowd_dummies` has a column more; its moment is a kind of its own and still an entry's door.
#[test]
fn a_crowd_dummy_is_not_a_sticks() -> Result<()> {
    let dir = std::env::temp_dir().join(format!("xlive-crowd-{}", std::process::id()));
    made(&dir)?;
    std::fs::write(
        dir.join("live/dummies-2027-01-02.tsv"),
        format!(
            "coin\tside\tmoment\twhy\tsig_ms\tsent_ns\toffset_ns\tack_ms\tstream_ms\tanswer_ns\tconn\tstatus\tcode\taggs_10ms\n\
             XUSDT\tSHORT\tcrowd\t-\t{T}\t{}\t0\t{}\t0\t1\t1\texpired\t0\t300\n",
            (T + 3) * 1_000_000,
            T + 6,
        ),
    )?;
    read(&dir, &dir.join("out"))?;
    let orders = Tsv::of(&std::fs::read_to_string(dir.join("out/orders.tsv"))?);
    let kinds: Vec<&str> = orders.rows.iter().map(|r| orders.word(r, "kind")).collect();
    assert_eq!(kinds, ["dummy-crowd"]);
    let door = std::fs::read_to_string(dir.join("out/door.tsv"))?;
    assert!(
        door.contains("entry\t0-10\t<10k\t1\t6\t6\t6\t6\n"),
        "{door}"
    );
    std::fs::remove_dir_all(&dir)?;
    Ok(())
}

#[test]
fn the_worst_third_and_the_years_units() {
    assert_eq!(spread(vec![9, 1, 2, 3, 4, 5]), "6\t4\t9\t9\t9");
    assert_eq!(counted(&[5, 990, 999, 1_000, 1_500, 2_000], 1_000), (2, 2));
    // 500 store prints a 1 000 raw: 10 000 raw become 5 000
    assert_eq!(group_of(&scaled(500), Some(4_999)), "<10k");
    assert_eq!(group_of(&scaled(500), Some(5_000)), "10k-30k");
    let text = "coin\tt\tread\tcoin10\tmarket_s\nA\t1\t1\t300\t6000\nA\t2\t0\t0\t0\n";
    assert!(
        shares(text, 500).contains("signals 1, not read 1"),
        "{}",
        shares(text, 500)
    );
    assert!(shares(text, 500).contains(">294\t10k-30k\t1\t100.0"));
}
