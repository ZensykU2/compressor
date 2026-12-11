use crate::counter::Counter;

/// Golden ratio * 2^64. Multiplying by it mixes all input bits into the top bits.
pub const HASH_MULTIPLIER: u64 = 0x9E37_79B9_7F4A_7C15;

/// Half a byte has 15 positions in its bit tree.
pub const COUNTERS_PER_LINE: usize = 15;

/// The table has 2^LINE_BITS lines of 64 bytes: 16 MiB.
const LINE_BITS: u32 = 18;
pub const HASH_LINES: usize = 1 << LINE_BITS;

/// How many neighbouring lines a context may use. Must be a power of two.
const WAYS: usize = 4;

const _: () = assert!(WAYS.is_power_of_two(), "WAYS must be a power of two");

/// Counters for half a byte in one context. Exactly one cache line.
#[derive(Clone, Copy)]
#[repr(align(64))]
struct Line {
    check: u16, // recognizes which context the line belongs to
    counters: [Counter; COUNTERS_PER_LINE],
}

const _: () = assert!(size_of::<Line>() == 64, "a line must fill one cache line");

/// Remembers the counters of the contexts that really appear.
pub struct HashTable {
    lines: Vec<Line>,
}

/// Spreads similar keys all over the 64 bits.
fn hash(key: u64) -> u64 {
    let h = key.wrapping_mul(HASH_MULTIPLIER);
    (h ^ (h >> 32)).wrapping_mul(HASH_MULTIPLIER)
}

impl HashTable {
    pub fn new(lines: usize) -> Self {
        let empty = Line {
            check: 0,
            counters: [Counter::NEW; COUNTERS_PER_LINE],
        };
        HashTable {
            lines: vec![empty; lines],
        }
    }

    /// Finds the line that belongs to `key`.
    /// If there is none, the least used of the WAYS lines is cleared and reused.
    pub fn find(&mut self, key: u64) -> usize {
        let h = hash(key);
        // The top bits choose the line, the 16 bits below them are the check
        let first = (h >> (u64::BITS - LINE_BITS)) as usize;
        let check = (h >> (u64::BITS - LINE_BITS - u16::BITS)) as u16;

        let mut weakest = first;
        for way in 0..WAYS {
            let i = first ^ way;
            if self.lines[i].check == check {
                return i;
            }
            if self.usage(i) < self.usage(weakest) {
                weakest = i;
            }
        }
        self.lines[weakest] = Line {
            check,
            counters: [Counter::NEW; COUNTERS_PER_LINE],
        };
        weakest
    }

    /// Every visit of a line updates its first counter, so the count
    /// of that counter says how often the line was used.
    fn usage(&self, line: usize) -> u8 {
        self.lines[line].counters[0].count()
    }

    pub fn counter(&self, line: usize, slot: usize) -> &Counter {
        &self.lines[line].counters[slot]
    }

    pub fn counter_mut(&mut self, line: usize, slot: usize) -> &mut Counter {
        &mut self.lines[line].counters[slot]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn same_key_finds_the_same_line() {
        let mut table = HashTable::new(HASH_LINES);
        let line = table.find(12345);
        table.counter_mut(line, 0).update(true);
        assert_eq!(table.find(12345), line);
        assert_eq!(table.counter(line, 0).count(), 1); // still there, not cleared
    }

    #[test]
    fn the_least_used_line_is_replaced() {
        let mut table = HashTable::new(HASH_LINES);
        // Look for WAYS + 1 keys that share the same group of lines
        let group = |key: u64| (hash(key) >> (u64::BITS - LINE_BITS)) as usize / WAYS;
        let keys: Vec<u64> = (1..)
            .filter(|&key| group(key) == group(1))
            .take(WAYS + 1)
            .collect();

        // Fill all ways. The second key is used only once, all others 5 times.
        for (i, &key) in keys[..WAYS].iter().enumerate() {
            let line = table.find(key);
            let visits = if i == 1 { 1 } else { 5 };
            for _ in 0..visits {
                table.counter_mut(line, 0).update(true);
            }
        }
        let rare = table.find(keys[1]);
        let new = table.find(keys[WAYS]);
        assert_eq!(new, rare); // the new key took the place of the rare one
        assert_eq!(table.counter(new, 0).count(), 0); // and starts empty
    }
}
