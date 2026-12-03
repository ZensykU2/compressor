use crate::arithmetic::{PROB_BITS, PROB_MAX, PROB_MIN};

/// A bit history fits into a u8.
const HISTORIES: usize = 1 << u8::BITS;

/// The map learns slowly and long, so it needs finer steps than Counter.
const MAP_BITS: u32 = 22;
const MAP_SCALE: u32 = 1 << MAP_BITS;

/// Learns with weight 1/(count + 2), until count reaches MAP_LIMIT.
const MAP_LIMIT: u32 = 255;

/// Learns which probability belongs to each bit history.
/// All contexts of one model share it.
pub struct HistoryMap {
    probs: [u32; HISTORIES],
    counts: [u32; HISTORIES],
}

impl HistoryMap {
    pub fn new() -> Self {
        HistoryMap {
            probs: [MAP_SCALE / 2; HISTORIES],
            counts: [0; HISTORIES],
        }
    }

    /// Probability that the next bit is 1 after this history, in the coder's units.
    pub fn predict(&self, history: u8) -> u32 {
        let p = self.probs[history as usize] >> (MAP_BITS - PROB_BITS);
        p.clamp(PROB_MIN, PROB_MAX)
    }

    /// Learns which bit really care after this history.
    pub fn update(&mut self, history: u8, bit: bool) {
        let i = history as usize;
        let divisor = self.counts[i] + 2;
        let p = self.probs[i];
        self.probs[i] = if bit {
            p + (MAP_SCALE - p) / divisor
        } else {
            p - p / divisor
        };
        if self.counts[i] < MAP_LIMIT {
            self.counts[i] += 1;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::arithmetic::PROB_SCALE;

    #[test]
    fn learns_each_history_on_its_own() {
        let mut map = HistoryMap::new();
        let ones = 0b1111_1111; // the last 7 bits were all 1
        let zeros = 0b1000_0000; // the last 7 bits were all 0
        for _ in 0..1000 {
            map.update(ones, true);
            map.update(zeros, false);
        }
        assert!(map.predict(ones) > PROB_SCALE * 99 / 100);
        assert!(map.predict(zeros) < PROB_SCALE / 100);
        assert_eq!(map.predict(0b101), PROB_SCALE / 2); // never seen: still 50 %
    }
}
