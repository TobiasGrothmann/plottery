use super::*;

/// Splitting what `with_file_header` built gives back the version and the payload.
#[kani::proof]
#[kani::unwind(12)]
fn split_undoes_with_file_header() {
    let (magic, version): ([u8; 4], u16) = (kani::any(), kani::any());
    // a short payload: the header code never looks into it
    let (payload, len): ([u8; 3], usize) = (kani::any(), kani::any());
    kani::assume(len <= payload.len());
    let payload = &payload[..len];

    let file = with_file_header(&magic, version, payload);
    let (found, rest) = split_file_header(&magic, &file).unwrap();
    assert_eq!(found, version);
    assert!(rest == payload);
}

/// Any bytes are split without a panic: into the version and the rest if they start with the magic and two more bytes, else into `None`.
#[kani::proof]
#[kani::unwind(12)]
fn split_reads_any_bytes() {
    let magic: [u8; 4] = kani::any();
    let (bytes, len): ([u8; 8], usize) = (kani::any(), kani::any());
    kani::assume(len <= bytes.len());
    let bytes = &bytes[..len];

    let has_header = len >= 6 && bytes[..4] == magic;
    match split_file_header(&magic, bytes) {
        Some((version, payload)) => {
            assert!(has_header);
            assert_eq!(version, u16::from_le_bytes([bytes[4], bytes[5]]));
            assert!(payload == &bytes[6..]);
        }
        None => {
            assert!(!has_header);
        }
    }
}
