use crate::arithmetic::{Decoder, Encoder};
use crate::options::Profile;
use crate::predictor::Predictor;

pub const LENGTH_SIZE: usize = size_of::<u64>();
pub const RAW: u64 = 1 << 63;
/// Even if one input byte settles four output bytes per bit, this reserve
/// covers the last iteration, length prefix and arithmetic termination.
pub const SLACK: usize = LENGTH_SIZE + 32 + 4;

pub fn encode(data: &[u8], profile: Profile, mut output: Vec<u8>) -> Vec<u8> {
    debug_assert!(output.is_empty());
    output.extend_from_slice(&(data.len() as u64).to_le_bytes());

    let mut predictor = Predictor::new(data.len(), profile);
    let mut encoder = Encoder::new(output);
    for (index, &byte) in data.iter().enumerate() {
        for i in (0..u8::BITS).rev() {
            let bit = (byte >> i) & 1 == 1;
            encoder.encode(bit, predictor.predict());
            predictor.update(bit);
        }
        if encoder.bytes_emitted() + 4 >= LENGTH_SIZE + data.len() {
            // Once emitted, bytes cannot disappear. Store incompressible data verbatim.
            let mut raw = encoder.finish();
            raw.clear();
            raw.extend_from_slice(&(RAW | data.len() as u64).to_le_bytes());
            raw.extend_from_slice(data);
            return raw;
        }
        predictor.finish_byte(&data[..=index]);
    }
    encoder.finish()
}

pub fn decode(input: &[u8], profile: Profile, mut output: Vec<u8>) -> Option<Vec<u8>> {
    debug_assert!(output.is_empty());
    let (length, payload) = input.split_first_chunk::<LENGTH_SIZE>()?;
    let length = u64::from_le_bytes(*length);
    let original_len = usize::try_from(length & !RAW).ok()?;
    if length & RAW != 0 {
        if payload.len() != original_len {
            return None;
        }
        output.extend_from_slice(payload);
        return Some(output);
    }
    if payload.len() < 4 {
        return None;
    }

    let mut predictor = Predictor::new(original_len, profile);
    let mut decoder = Decoder::new(&input[LENGTH_SIZE..]);
    for _ in 0..original_len {
        let mut byte = 0u8;
        for _ in 0..u8::BITS {
            let bit = decoder.decode(predictor.predict());
            predictor.update(bit);
            byte = (byte << 1) | bit as u8;
        }
        output.push(byte);
        predictor.finish_byte(&output);

        if decoder.is_past_end() {
            return None;
        }
    }
    decoder.consumed_all().then_some(output)
}

#[cfg(test)]
mod tests {
    use super::*;
    fn encode(data: &[u8]) -> Vec<u8> {
        super::encode(data, Profile::Standard, Vec::new())
    }
    fn decode(data: &[u8]) -> Option<Vec<u8>> {
        super::decode(data, Profile::Standard, Vec::new())
    }

    fn roundtrip(data: &[u8]) -> usize {
        let compressed = encode(data);
        assert_eq!(decode(&compressed), Some(data.to_vec()));
        compressed.len()
    }

    #[test]
    fn roundtrip_special_cases() {
        roundtrip(b"");
        roundtrip(b"x");
        roundtrip(b"zzzz");
        roundtrip(b"the quick brown fox jumps over the lazy dog");
        let all_bytes: Vec<u8> = (0..=255).collect();
        roundtrip(&all_bytes);
    }

    #[test]
    fn pseudo_random_data() {
        let mut x: u32 = 12345;
        let data: Vec<u8> = (0..10_000)
            .map(|_| {
                x = x.wrapping_mul(1103515245).wrapping_add(12345);
                (x >> 16) as u8
            })
            .collect();
        let size = roundtrip(&data);
        println!("10000 random bytes -> {size} bytes");
    }

    #[test]
    fn incompressible_block_is_stored_verbatim() {
        let data = [7, 12, 23];
        let block = encode(&data);
        assert_eq!(block.len(), LENGTH_SIZE + data.len());
        assert_ne!(block[7] & 0x80, 0);
        assert_eq!(decode(&block).unwrap(), data);
    }

    #[test]
    fn predictable_data_gets_tiny() {
        let size = roundtrip(&vec![0u8; 10_000]);
        println!("10000 zero bytes -> {size} bytes");
        assert!(size < 200, "got {size} bytes");
    }

    #[test]
    fn too_short_input_is_rejected() {
        assert_eq!(decode(&[1, 2, 3]), None);
    }

    #[test]
    fn truncated_input_is_rejected() {
        let text = b"the quick brown fox jumps over the lazy dog".repeat(20);
        let compressed = encode(&text);
        let cut = &compressed[..compressed.len() - 2];
        assert_eq!(decode(cut), None);
    }

    #[test]
    fn impossible_length_is_rejected() {
        // Claims 50 MB, but the body has only 3 bytes
        let mut fake = 50_000_000u64.to_le_bytes().to_vec();
        fake.extend([1, 2, 3]);
        assert_eq!(decode(&fake), None);
    }
}
