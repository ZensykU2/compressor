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

pub fn checksum(encoded: &[u8], original: &[u8]) -> u32 {
    let mut crc = u32::MAX;
    for &byte in encoded.iter().chain(original) {
        crc = (crc >> 8) ^ TABLE[(crc as u8 ^ byte) as usize];
    }
    !crc
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn standard_check_value() {
        assert_eq!(checksum(b"1234", b"56789"), 0xcbf43926);
    }
}
