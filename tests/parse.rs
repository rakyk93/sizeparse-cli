use sizeparse::{parse, ParseError};

#[test]
fn parses_binary_suffixes() {
    assert_eq!(parse("10MiB").unwrap().bytes(), 10 * 1024 * 1024);
    assert_eq!(parse("1GiB").unwrap().bytes(), 1024 * 1024 * 1024);
    assert_eq!(parse("3 TiB").unwrap().bytes(), 3 * 1024u128.pow(4));
}

#[test]
fn parses_decimal_suffixes() {
    assert_eq!(parse("1.5 GB").unwrap().bytes(), 1_500_000_000);
    assert_eq!(parse("2MB").unwrap().bytes(), 2_000_000);
    assert_eq!(parse("500").unwrap().bytes(), 500);
}

#[test]
fn accepts_underscores_and_letter_case() {
    assert_eq!(parse("1_024").unwrap().bytes(), 1024);
    assert_eq!(parse("10mib").unwrap().bytes(), 10 * 1024 * 1024);
    assert_eq!(parse("4kib").unwrap().bytes(), 4096);
}

#[test]
fn rejects_malformed_literals() {
    assert_eq!(parse(""), Err(ParseError::Empty));
    assert_eq!(parse("-1MiB"), Err(ParseError::Negative));
    assert!(matches!(parse("10XB"), Err(ParseError::UnknownUnit(_))));
    assert!(matches!(parse("MiB"), Err(ParseError::InvalidNumber(_))));
}

#[test]
fn converts_back_to_units() {
    let size = parse("10485760").unwrap();
    assert_eq!(size.as_unit("MiB").unwrap(), 10.0);
    assert_eq!(size.as_unit("MB").unwrap(), 10.48576);
    assert_eq!(
        size.as_unit("bytes"),
        Err(ParseError::UnknownUnit("bytes".to_string()))
    );
}
