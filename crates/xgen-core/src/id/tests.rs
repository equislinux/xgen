use super::*;

#[test]
fn accepts_four_or_more_digits() {
    assert_eq!(GenerationId::parse("0001").unwrap().as_str(), "0001");
    assert_eq!(GenerationId::parse("10000").unwrap().number(), 10_000);
}

#[test]
fn rejects_non_numeric_and_short_ids() {
    assert!(GenerationId::parse("abc").is_err());
    assert!(GenerationId::parse("123").is_err());
    assert!(GenerationId::parse("0001/../evil").is_err());
    assert!(GenerationId::parse("").is_err());
    assert!(GenerationId::parse("999999999999999999999999999999999999999999999").is_err());
}

#[test]
fn orders_numerically() {
    let a = GenerationId::parse("0009").unwrap();
    let b = GenerationId::parse("0010").unwrap();
    let c = GenerationId::parse("10000").unwrap();
    assert!(a < b);
    assert!(b < c);
}

#[test]
fn formats_with_four_digit_minimum() {
    assert_eq!(GenerationId::from_number(1).as_str(), "0001");
    assert_eq!(GenerationId::from_number(12345).as_str(), "12345");
}
