use super::*;
use crate::fixture::compound;

#[test]
fn a_small_stream_is_read_from_the_mini_stream() {
    let data: Vec<u8> = (0..200u8).collect();
    let file = compound("Equation Native", &data);
    assert!(is_compound(&file));
    assert_eq!(stream(&file, "Equation Native", 1 << 20), Some(data));
}

#[test]
fn a_large_stream_is_read_from_regular_sectors() {
    let data: Vec<u8> = (0..5000u32).map(|value| (value % 251) as u8).collect();
    let file = compound("Contents", &data);
    assert_eq!(stream(&file, "Contents", 1 << 20), Some(data));
}

#[test]
fn names_match_without_case() {
    let file = compound("Equation Native", b"abc");
    assert_eq!(stream(&file, "equation native", 16), Some(b"abc".to_vec()));
}

#[test]
fn a_missing_or_oversized_stream_reads_as_nothing() {
    let file = compound("Equation Native", b"abc");
    assert_eq!(stream(&file, "Other", 16), None);
    assert_eq!(stream(&file, "Equation Native", 2), None);
    assert!(!is_compound(b"PK\x03\x04"));
    assert_eq!(stream(b"PK\x03\x04", "Equation Native", 16), None);
}

#[test]
fn a_cut_file_reads_as_nothing() {
    let data: Vec<u8> = vec![7; 5000];
    let file = compound("Contents", &data);
    for cut in [10, 0x200, 0x600, file.len() - 1] {
        assert_eq!(
            stream(&file[..cut], "Contents", 1 << 20),
            None,
            "cut at {cut}"
        );
    }
}

#[test]
fn a_chain_that_loops_ends() {
    let data: Vec<u8> = vec![7; 5000];
    let mut file = compound("Contents", &data);
    file[0x200 + 3 * 4..0x200 + 4 * 4].copy_from_slice(&3u32.to_le_bytes());
    assert_eq!(stream(&file, "Contents", usize::MAX), None);
    let mut file = compound("Contents", &data);
    file[0x400 + 128 + 0x78..0x400 + 128 + 0x7C].copy_from_slice(&u32::MAX.to_le_bytes());
    file[0x200 + 3 * 4..0x200 + 4 * 4].copy_from_slice(&3u32.to_le_bytes());
    assert_eq!(stream(&file, "Contents", usize::MAX), None);
}
