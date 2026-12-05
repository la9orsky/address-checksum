use eip55_checksum::{checksum, AddressError};

#[test]
fn checksums_known_vectors() {
    let cases = [
        (
            "0xfb6916095ca1df60bb79ce92ce3ea74c37c5d359",
            "0xfB6916095ca1df60bB79Ce92cE3Ea74c37c5d359",
        ),
        (
            "0x5aaeb6053f3e94c9b9a09f33669435e7ef1beaed",
            "0x5aAeb6053F3E94C9b9A09f33669435E7Ef1BeAed",
        ),
        (
            "0xdbf03b407c01e7cd3cbea99509d93f8dddc8c6fb",
            "0xdbF03B407c01E7cD3CBea99509d93f8DDDC8C6FB",
        ),
        (
            "0xd1220a0cf47c7b9be7a2e6ba89f429762e7b9adb",
            "0xD1220A0cf47c7B9Be7A2E6BA89F429762e7b9aDb",
        ),
    ];

    for (input, expected) in cases {
        assert_eq!(checksum(input).unwrap(), expected);
    }
}

#[test]
fn accepts_uppercase_and_missing_prefix() {
    assert_eq!(
        checksum("FB6916095CA1DF60BB79CE92CE3EA74C37C5D359").unwrap(),
        "0xfB6916095ca1df60bB79Ce92cE3Ea74c37c5d359"
    );
}

#[test]
fn rejects_bad_length() {
    match checksum("0x1234") {
        Err(AddressError::InvalidLength { found }) => assert_eq!(found, 4),
        other => panic!("unexpected result: {other:?}"),
    }
}

#[test]
fn rejects_non_hex_character() {
    let input = format!("0x{}", "z".repeat(40));
    match checksum(&input) {
        Err(AddressError::InvalidHex { index, byte }) => {
            assert_eq!(index, 0);
            assert_eq!(byte, b'z');
        }
        other => panic!("unexpected result: {other:?}"),
    }
}
