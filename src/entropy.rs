/// Number of different byte values
const SYMBOLS: usize = 1 << u8::BITS;

/// Counts how often each byte value appears.
fn count_frequencies(data: &[u8]) -> [u64; SYMBOLS] {
    let mut freqs = [0u64; SYMBOLS];
    for &byte in data {
        freqs[byte as usize] += 1;
    }
    freqs
}

/// Order-0 entropy in bits per byte: the minimum for a model
/// that only knows how often each byte appears, not in which order.
pub fn order0_entropy(data: &[u8]) -> f64 {
    if data.is_empty() {
        return 0.0;
    }

    let n = data.len() as f64;
    let mut entropy = 0.0;
    for count in count_frequencies(data) {
        if count > 0 {
            let p = count as f64 / n;
            entropy -= p * p.log2();
        }
    }
    entropy
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn single_value_has_zero_entropy() {
        assert_eq!(order0_entropy(&[7, 7, 7, 7]), 0.0)
    }

    #[test]
    fn two_equally_common_values_give_one_bit() {
        assert_eq!(order0_entropy(&[0, 1, 0, 1]), 1.0);
    }

    #[test]
    fn empty_input_has_zero_entropy() {
        assert_eq!(order0_entropy(&[]), 0.0);
    }
}
