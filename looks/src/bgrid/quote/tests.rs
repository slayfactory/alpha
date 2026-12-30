//! The flights of a crossed list, on a made-up `cells.tsv`.

use super::flights_of;

#[test]
fn the_list_takes_its_flights_from_the_cells_that_sent_so_live_s_copy_need_not_be_in_the_run() {
    let dir = std::env::temp_dir().join(format!("tk1125-flights-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(
        dir.join("cells.tsv"),
        "cell\tbase\n2504\ta;bf=4;bx=4\n9108\ta;bo=-0.05;bf=8;bx=4\n",
    )
    .unwrap();
    // `--cell` puts live's 3404 first: no sends, and no row in the run
    let got = flights_of(&dir, &[(3404, false), (2504, true), (9108, true)]);
    assert_eq!(got.unwrap().into_iter().collect::<Vec<_>>(), [4, 8]);
    assert!(flights_of(&dir, &[(3404, true)]).is_err());
    std::fs::remove_dir_all(&dir).unwrap();
}
