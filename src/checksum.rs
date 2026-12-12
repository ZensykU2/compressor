// CRC-32/ISO-HDLC. Cover both representations so damaged trailing bytes
// and a decoder producing different model predictions are detectable.
const TABLE: [u32; 256] = {
    let mut table = [0; 256];
    let mut i = 0;
    while i < 256 {
        let mut crc = i as u32;
        let mut bit = 0;
        while bit < 8 {
            crc = (crc >> 1) ^ if crc & 1 != 0 { 0xedb88320 } else { 0 };
            bit += 1;
        }
        table[i] = crc;
        i += 1;
    }
    table
};

pub fn checksum(index: u64, encoded: &[u8], original: &[u8]) -> u32 {
    let mut crc = u32::MAX;
    for &byte in index.to_le_bytes().iter().chain(encoded).chain(original) {
        crc = (crc >> 8) ^ TABLE[(crc as u8 ^ byte) as usize];
    }
    !crc
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn identical_raw_blocks_have_position_specific_checksums() {
        // Reference CRCs from zlib for a one-byte raw block at indices 0 and 1.
        let packed = b"\x01\0\0\0\0\0\0\x80x";
        assert_eq!(checksum(0, packed, b"x"), 0xd0d4_b503);
        assert_eq!(checksum(1, packed, b"x"), 0x3f86_03e2);
    }

    #[test]
    fn standard_check_value() {
        let index = u64::from_le_bytes(*b"12345678");
        assert_eq!(checksum(index, b"9", b""), 0xcbf43926);
    }
}
