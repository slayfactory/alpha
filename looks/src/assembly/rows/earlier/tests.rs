//! A `--variants` word and the guard that its cell was run at the bounce and the road it says.

use super::Variant;

#[test]
fn a_variant_that_is_not_its_cells_bounce_and_flight_is_an_error() {
    assert!(Variant::parse("8104:4").is_err());
    let path = std::env::temp_dir().join(format!("h623-cells-{}.tsv", std::process::id()));
    std::fs::write(
        &path,
        "cell\tgroup\tbase\n8306\twait\tr2:1;bo=-0.05;bb=1;bf=6;ml=6\n",
    )
    .unwrap();
    let check = |s: &str| Variant::parse(s).unwrap().check_cells(&path);
    assert!(check("8306:6:1").is_ok());
    let said = check("8306:6:2").unwrap_err().to_string();
    assert!(said.contains("bb=1 bf=6"), "{said}");
    assert!(check("8306:4:1").is_err());
    assert!(check("8308:6:1").is_err());
    std::fs::remove_file(&path).unwrap();
}
