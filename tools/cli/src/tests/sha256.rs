use super::*;

#[test]
fn fips_180_4_vectors() {
    assert_eq!(
        hex_digest(b"abc"),
        "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
    );
    assert_eq!(
        hex_digest(b"abcdbcdecdefdefgefghfghighijhijkijkljklmklmnlmnomnopnopq"),
        "248d6a61d20638b8e5c026930c3e6039a33ce45964ff2167f6ecedd419db06c1"
    );
    assert_eq!(
        hex_digest(&vec![b'a'; 1_000_000]),
        "cdc76e5c9914fb9281a1c7e284d73e67f1809a48a497200e046d39ccc7112cd0"
    );
    assert_eq!(
        hex_digest(b""),
        "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855"
    );
}

#[test]
fn padding_edges_and_pieces() {
    // 55, 56 and 64 bytes: one block of padding, two, and a full block.
    for (n, digest) in [
        (
            55,
            "d5e285683cd4efc02d021a5c62014694958901005d6f71e89e0989fac77e4072",
        ),
        (
            56,
            "04c26261370ee7541549d16dee320c723e3fd14671e66a099afe0a377c16888e",
        ),
        (
            64,
            "7ce100971f64e7001e8fe5a51973ecdfe1ced42befe7ee8d5fd6219506b5393c",
        ),
    ] {
        assert_eq!(hex_digest(&vec![b'x'; n]), digest, "{n}");
    }
    // A file's bytes, as Python's hashlib.sha256 gives them, in pieces.
    let bytes: Vec<u8> = (0..1000_u32).map(|i| ((i * 7 + 3) % 256) as u8).collect();
    let constant = "1e9bc38cbf860b9ec31918b065f9b52476c549a782e0e7990bed8ce3868d2371";
    assert_eq!(hex_digest(&bytes), constant);
    let mut hash = Sha256::new();
    for piece in bytes.chunks(37) {
        hash.update(piece);
    }
    assert_eq!(hex(&hash.finish()), constant);
    // Framing tells `a`, `bc` from `ab`, `c`.
    let framed = |parts: &[&[u8]]| {
        let mut hash = Sha256::new();
        for part in parts {
            hash.framed(part);
        }
        hash.finish()
    };
    assert_ne!(framed(&[b"a", b"bc"]), framed(&[b"ab", b"c"]));
}
