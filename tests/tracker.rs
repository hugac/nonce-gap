use nonce_tracker::{collect_for_address, find_gaps, parse_line, TrackerError};

#[test]
fn parses_a_transaction_line() {
    let tx = parse_line(r#"{"address":"0xabc","nonce":7}"#).unwrap();
    assert_eq!(tx.address, "0xabc");
    assert_eq!(tx.nonce, 7);
}

#[test]
fn filters_by_address_and_sorts() {
    let log = r#"{"address":"0xabc","nonce":3}
{"address":"0xdef","nonce":1}
{"address":"0xabc","nonce":1}"#;
    let nonces = collect_for_address(log, "0xABC").unwrap();
    assert_eq!(nonces, vec![1, 3]);
}

#[test]
fn reports_gap_ranges() {
    let gaps = find_gaps(&[4, 5, 8, 10]);
    assert_eq!(gaps.len(), 2);
    assert_eq!(gaps[0].start, 6);
    assert_eq!(gaps[0].end, 7);
    assert_eq!(gaps[0].count, 2);
    assert_eq!(gaps[1].start, 9);
    assert_eq!(gaps[1].end, 9);
}

#[test]
fn adjacent_nonces_have_no_gaps() {
    assert!(find_gaps(&[1, 2, 3]).is_empty());
    assert!(find_gaps(&[]).is_empty());
}

#[test]
fn missing_nonce_field_is_an_error() {
    let err = parse_line(r#"{"address":"0xabc"}"#).unwrap_err();
    assert!(matches!(err, TrackerError::MissingField("nonce")));
}