use sizeparse::parse;

#[test]
fn folds_mixed_case_suffixes() {
    assert_eq!(parse("10mib").unwrap().bytes(), 10 * 1024 * 1024);
    assert_eq!(parse("2Gb").unwrap().bytes(), 2_000_000_000);
    assert_eq!(parse("1pib").unwrap().bytes(), 1024u128.pow(5));
}

#[test]
fn folds_shorthand_suffixes() {
    assert_eq!(parse("8k").unwrap().bytes(), 8_000);
    assert_eq!(parse("3M").unwrap().bytes(), 3_000_000);
}
