#[path = "../src/keccak.rs"]
mod keccak;
#[path = "../src/eip55.rs"]
mod eip55;

use eip55::checksum;

#[test]
fn matches_eip55_vectors() {
    let cases = [
        (
            "0x5aAeb6053F3E94C9b9A09f33669435E7Ef1BeAed",
            "0x5aAeb6053F3E94C9b9A09f33669435E7Ef1BeAed",
        ),
        (
            "0xfb6916095ca1df60bb79ce92ce3ea74c37c5d359",
            "0xfB6916095ca1df60bB79Ce92cE3Ea74c37c5d359",
        ),
        (
            "0xdbf03b407c01e7cd3cbea99509d93f8dddc8c6fb",
            "0xdbF03B407c01E7cD3CBea99509d93f8DDDC8C6FB",
        ),
        (
            "0xD1220A0cf47c7B9Be7A2E6BA89F429762e7b9aDb",
            "0xD1220A0cf47c7B9Be7A2E6BA89F429762e7b9aDb",
        ),
    ];
    for (input, expected) in cases {
        assert_eq!(checksum(input).unwrap(), expected);
    }
}

#[test]
fn rejects_bad_input() {
    assert!(checksum("0x1234").is_err());
    assert!(checksum("0xzz6916095ca1df60bb79ce92ce3ea74c37c5d359").is_err());
}
