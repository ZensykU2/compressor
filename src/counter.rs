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

/// A bit history keeps at most this many bits.
const HISTORY_BITS: u32 = 7;

/// A leading 1 marks where the history starts. Only the marker: nothing seen yet.
const HISTORY_EMPTY: u8 = 1;

/// Where the marker sits once the history is full.
const HISTORY_FULL: u32 = 1 << HISTORY_BITS;

// Exact integer division by count + 2 for the counter and history map.
// Rounding the reciprocal up adds less than numerator / 2^32 to the
// quotient. For a numerator <= 2^22 this is less than 1/257, the smallest
// possible gap to the next integer, so shifting still gives floor(n/d).
const RECIPROCALS: [u64; 256] = {
    let mut factors = [0; 256];
    let mut count = 0;
    while count < factors.len() {
        factors[count] = (1u64 << 32).div_ceil(count as u64 + 2);
        count += 1;
    }
    factors
};

pub fn learning_step(numerator: u32, count: u8) -> u32 {
    debug_assert!(numerator <= 1 << 22);
    ((u64::from(numerator) * RECIPROCALS[count as usize]) >> 32) as u32
}

/// One adaptive probability. It learns fast at first, then settles.
/// It also remembers the last bits it has seen. 4 bytes in total.
#[derive(Clone, Copy)]
pub struct Counter {
    prob: u16,
    count: u8,   // how many bits it has seen, at most COUNT_LIMIT
    history: u8, // the last bits it has seen, behind a leading 1
}

impl Counter {
    pub const NEW: Counter = Counter {
        prob: (STATE_SCALE / 2) as u16,
        count: 0,
        history: HISTORY_EMPTY,
    };

    /// How many bits this counter has seen (at most COUNT_LIMIT).
    pub fn count(&self) -> u8 {
        self.count
    }

    /// The last up to HISTORY_BITS bits, e.g. 0b1_011 = first 0, then 1, then 1.
    pub fn history(&self) -> u8 {
        self.history
    }

    /// Probability that the next bit is 1, in the coder's units.
    pub fn predict(&self) -> u32 {
        let p = self.prob as u32 >> (STATE_BITS - PROB_BITS);
        p.clamp(PROB_MIN, PROB_MAX)
    }

    /// Learns from the bit that really came.
    pub fn update(&mut self, bit: bool) {
        let p = self.prob as u32;
        let new = if bit {
            p + learning_step(STATE_SCALE - p, self.count)
        } else {
            p - learning_step(p, self.count)
        };
        self.prob = new as u16;
        if self.count < COUNT_LIMIT {
            self.count += 1;
        }

        let h = ((self.history as u32) << 1) | bit as u32;
        // When the marker moves past HISTORY_FULL, forget the oldest bit
        let h = if h >= HISTORY_FULL << 1 {
            (h & (HISTORY_FULL - 1)) | HISTORY_FULL
        } else {
            h
        };
        self.history = h as u8;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn learning_step_matches_division_at_rounding_boundaries() {
        for count in 0..=u8::MAX {
            let d = u32::from(count) + 2;
            for limit in [STATE_SCALE, 1 << 22] {
                let last = limit / d * d;
                for n in [0, 1, d - 1, d, d + 1, last - 1, last, limit] {
                    assert_eq!(learning_step(n, count), n / d);
                }
            }
        }
    }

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

    #[test]
    fn history_keeps_the_last_7_bits() {
        let mut counter = Counter::NEW;
        assert_eq!(counter.history(), HISTORY_EMPTY);
        counter.update(false);
        counter.update(true);
        assert_eq!(counter.history(), 0b1_01);
        for bit in [false, true, false, true, false, true, true, false] {
            counter.update(bit);
        }
        // 10 bits seen: 0 1 0 1 0 1 0 1 1 0, only the last 7 are kept
        assert_eq!(counter.history(), 0b1_1010110);
    }
}
