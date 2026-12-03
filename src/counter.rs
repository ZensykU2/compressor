use crate::arithmetic::{PROB_BITS, PROB_MAX, PROB_MIN};

const STATE_BITS: u32 = 16;
const STATE_SCALE: u32 = 1 << STATE_BITS;

const _: () = assert!(
    STATE_BITS >= PROB_BITS && STATE_BITS <= u16::BITS,
    "STATE_BITS must be at least PROB_BITS and fit into a u16"
);

/// In the long run a counter moves 1/2^LEARNING_RATE towards each new bit.
const LEARNING_RATE: u32 = 4;

/// A counter learns with weight 1/(count + 2). Once count reaches COUNT_LIMIT,
/// the weight stays at 1/(COUNT_LIMIT + 2) = 1/2^LEARNING_RATE.
const COUNT_LIMIT: u8 = ((1u32 << LEARNING_RATE) - 2) as u8;

const _: () = assert!(
    (1u32 << LEARNING_RATE) - 2 <= u8::MAX as u32,
    "COUNT_LIMIT must fit into a u8"
);

/// One adaptive probability. It learns fast at first, then settles.
/// Probability and count lie next to each other, 4 bytes in total.
#[derive(Clone, Copy)]
pub struct Counter {
    prob: u16,
    count: u8, // how many bits it has seen, at most COUNT_LIMIT
}

impl Counter {
    pub const NEW: Counter = Counter {
        prob: (STATE_SCALE / 2) as u16,
        count: 0,
    };

    /// How many bits this counter has seen (at most COUNT_LIMIT).
    pub fn count(&self) -> u8 {
        self.count
    }

    /// Probability that the next bit is 1, in the coder's units.
    pub fn predict(&self) -> u32 {
        let p = self.prob as u32 >> (STATE_BITS - PROB_BITS);
        p.clamp(PROB_MIN, PROB_MAX)
    }

    /// Learns from the bit that really came.
    pub fn update(&mut self, bit: bool) {
        let divisor = self.count as u32 + 2;
        let p = self.prob as u32;
        let new = if bit {
            p + (STATE_SCALE - p) / divisor
        } else {
            p - p / divisor
        };
        self.prob = new as u16;
        if self.count < COUNT_LIMIT {
            self.count += 1;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn counter_needs_only_4_bytes() {
        assert_eq!(size_of::<Counter>(), 4);
    }

    #[test]
    fn probability_never_overflows() {
        // An overflow of the u16 would jump from almost 100 % to almost 0 %
        for bit in [false, true] {
            let mut counter = Counter::NEW;
            for _ in 0..10_000 {
                let before = counter.predict();
                counter.update(bit);
                if bit {
                    assert!(counter.predict() >= before);
                } else {
                    assert!(counter.predict() <= before);
                }
            }
        }
    }
}
