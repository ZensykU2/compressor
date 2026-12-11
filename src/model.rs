use crate::hash_table::{COUNTERS_PER_LINE, HASH_MULTIPLIER, HashTable};
use crate::history_map::HistoryMap;
use crate::options::Profile;

const LINES_PER_BYTE_CONTEXT: usize = 17;

pub const NODES: usize = 1 << u8::BITS;

/// History and node share one u64 key. The node needs 8 bits,
/// so the history holds at most 7 bytes.
pub const MAX_ORDER: u32 = 7;

/// A mask that keeps the last `order` bytes, e.g. 2 -> 0xFFFF.
pub const fn last_bytes(order: u32) -> u64 {
    (1 << (u8::BITS * order)) - 1
}

/// What a context model looks at.
#[derive(Clone, Copy)]
enum Context {
    /// The last bytes that the mask keeps.
    Bytes(u64),
    /// The current word, as a hash. 0 outside of words.
    Word,
}

/// Adds one byte to the hash of the current word. Letters count without case,
/// bytes >= 128 count as letters too (for example ä in UTF-8).
/// Every other byte ends the word.
fn next_word_hash(word: u64, byte: u8) -> u64 {
    let letter = byte.to_ascii_lowercase();
    if letter.is_ascii_lowercase() || byte >= 128 {
        // Same size as a history, so the key still fits into a u64
        (word + letter as u64).wrapping_mul(HASH_MULTIPLIER) & last_bytes(MAX_ORDER)
    } else {
        0
    }
}

/// All models observe the same prefix. Advance the two bit trees only once.
pub struct ContextState {
    history: u64,
    word: u64,
    pub node: usize,
    pub slot: usize,
}

impl ContextState {
    pub fn new() -> Self {
        Self {
            history: 0,
            word: 0,
            node: 1,
            slot: 1,
        }
    }

    pub fn last_byte(&self) -> usize {
        self.history as u8 as usize
    }

    /// True when the next bit needs a new hash line.
    pub fn advance(&mut self, bit: bool) -> bool {
        self.node = self.node * 2 + bit as usize;
        self.slot = self.slot * 2 + bit as usize;
        if self.slot <= COUNTERS_PER_LINE {
            return false;
        }
        self.slot = 1;
        if self.node >= NODES {
            let byte = (self.node - NODES) as u8;
            self.history = ((self.history << u8::BITS) | byte as u64) & last_bytes(MAX_ORDER);
            self.word = next_word_hash(self.word, byte);
            self.node = 1;
        }
        true
    }
}

pub struct ContextModel {
    table: HashTable,
    context: Context,
    line: usize,
    map: HistoryMap,
}

impl ContextModel {
    /// Uses the last `order` bytes as context.
    pub fn new(order: u32, sparse: bool, profile: Profile) -> Self {
        assert!(order <= MAX_ORDER, "order too large");
        Self::with_context(Context::Bytes(last_bytes(order)), sparse, profile)
    }

    /// Uses the bytes that `mask` keeps, e.g. 0xFF_0000 = only the third last byte.
    pub fn with_mask(mask: u64, sparse: bool, profile: Profile) -> Self {
        assert!(mask <= last_bytes(MAX_ORDER), "mask reaches too far back");
        Self::with_context(Context::Bytes(mask), sparse, profile)
    }

    /// Uses the current word as context, no matter how long it is.
    pub fn word(sparse: bool, profile: Profile) -> Self {
        Self::with_context(Context::Word, sparse, profile)
    }

    fn with_context(context: Context, sparse: bool, profile: Profile) -> Self {
        let mut model = ContextModel {
            table: HashTable::new(
                match context {
                    Context::Bytes(0) => LINES_PER_BYTE_CONTEXT,
                    Context::Bytes(255) => 256 * LINES_PER_BYTE_CONTEXT,
                    _ => 1 << profile.line_bits(),
                },
                sparse && !matches!(context, Context::Bytes(0 | 255)),
            ),
            context,
            line: 0,
            map: HistoryMap::new(),
        };
        model.find_line(&ContextState::new());
        model
    }

    fn context_value(&self, state: &ContextState) -> u64 {
        match self.context {
            Context::Bytes(mask) => state.history & mask,
            Context::Word => state.word,
        }
    }

    #[cfg(all(feature = "prefetch", target_arch = "x86_64"))]
    pub fn prefetch(&self, state: &ContextState) {
        if !matches!(self.context, Context::Bytes(0 | 255)) {
            self.table
                .prefetch((self.context_value(state) << u8::BITS) | state.node as u64);
        }
    }

    /// Select the next nibble using the full byte prefix.
    pub fn find_line(&mut self, state: &ContextState) {
        let context = self.context_value(state);
        let key = (context << u8::BITS) | state.node as u64;
        self.line = match self.context {
            // One first nibble and 16 possible second nibbles per context.
            // All these keys fit their original four-way groups without eviction.
            Context::Bytes(0 | 255) => {
                let nibble = if state.node == 1 { 0 } else { state.node - 15 };
                context as usize * LINES_PER_BYTE_CONTEXT + nibble
            }
            _ => self.table.find(key),
        };
    }

    /// Two opinions that the next bit is 1, in the coder's units: the counter itself,
    /// and what usually came after the same last bits. Both read the same counter.
    pub fn predict(&self, slot: usize) -> [u32; 2] {
        let counter = self.table.counter(self.line, slot - 1);
        [counter.predict(), self.map.predict(counter.history())]
    }

    /// Update the map from the old history before shifting in the new bit.
    pub fn update(&mut self, bit: bool, slot: usize) {
        let counter = self.table.counter_mut(self.line, slot - 1);
        self.map.update(counter.history(), bit);
        counter.update(bit);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::arithmetic::{PROB_MAX, PROB_MIN, PROB_SCALE};

    struct TestModel(ContextModel, ContextState);

    impl TestModel {
        fn new(order: u32, sparse: bool) -> Self {
            Self(
                ContextModel::new(order, sparse, Profile::Standard),
                ContextState::new(),
            )
        }
        fn predict(&self) -> [u32; 2] {
            self.0.predict(self.1.slot)
        }
        fn update(&mut self, bit: bool) {
            self.0.update(bit, self.1.slot);
            if self.1.advance(bit) {
                self.0.find_line(&self.1);
            }
        }
    }

    /// Feeds one byte into the model and returns how many bits it would cost.
    fn cost_in_bits(model: &mut TestModel, byte: u8) -> f64 {
        let mut bits = 0.0;
        for i in (0..u8::BITS).rev() {
            let bit = (byte >> i) & 1 == 1;
            let p1 = model.predict()[0] as f64 / PROB_SCALE as f64;
            let p = if bit { p1 } else { 1.0 - p1 };
            bits -= p.log2();
            model.update(bit);
        }
        bits
    }

    #[test]
    fn starts_at_fifty_percent() {
        for order in 0..=MAX_ORDER {
            assert_eq!(TestModel::new(order, true).predict()[0], PROB_SCALE / 2);
        }
    }

    #[test]
    fn order1_learns_what_follows_what() {
        let mut order0 = TestModel::new(0, true);
        let mut order1 = TestModel::new(1, true);
        // Train both on "abababab..."
        for _ in 0..1000 {
            for &byte in b"ab" {
                cost_in_bits(&mut order0, byte);
                cost_in_bits(&mut order1, byte);
            }
        }
        // How much does a 'b' cost right after an 'a'?
        cost_in_bits(&mut order0, b'a');
        cost_in_bits(&mut order1, b'a');
        let cost0 = cost_in_bits(&mut order0, b'b');
        let cost1 = cost_in_bits(&mut order1, b'b');
        println!("'b' after 'a': order-0 {cost0:.3} bits, order-1 {cost1:.3} bits");
        assert!(cost0 > 0.5);
        assert!(cost1 < 0.1);
    }

    #[test]
    fn first_observation_counts_a_lot() {
        let mut model = TestModel::new(0, true);
        cost_in_bits(&mut model, 0xFF); // the first bit of a byte was a 1 once
        // One 1 seen: 50 % -> 75 %, not just 50 % -> 53 % as with a fixed rate
        assert_eq!(model.predict()[0], PROB_SCALE * 3 / 4);
    }

    #[test]
    fn order3_sees_further_back() {
        let mut order2 = TestModel::new(2, true);
        let mut order3 = TestModel::new(3, true);
        // After "ab" comes '1' or '2'. Only the byte BEFORE "ab" tells which one.
        for _ in 0..1000 {
            for &byte in b"xab1yab2" {
                cost_in_bits(&mut order2, byte);
                cost_in_bits(&mut order3, byte);
            }
        }
        for &byte in b"xab" {
            cost_in_bits(&mut order2, byte);
            cost_in_bits(&mut order3, byte);
        }
        let cost2 = cost_in_bits(&mut order2, b'1');
        let cost3 = cost_in_bits(&mut order3, b'1');
        println!("'1' after \"xab\": order-2 {cost2:.3} bits, order-3 {cost3:.3} bits");
        assert!(cost2 > 0.5);
        assert!(cost3 < 0.1);
    }

    #[test]
    fn prediction_stays_in_valid_range() {
        for order in 0..=MAX_ORDER {
            let mut model = TestModel::new(order, true);
            for i in 0..10_000 {
                model.update(i % 3 == 0);
                assert!((PROB_MIN..=PROB_MAX).contains(&model.predict()[0]));
            }
            let mut model = TestModel::new(order, true);
            for _ in 0..10_000 {
                model.update(false);
                assert!((PROB_MIN..=PROB_MAX).contains(&model.predict()[0]));
            }
        }
    }

    #[test]
    fn sparse_context_skips_the_last_byte() {
        let mut sparse = TestModel(
            ContextModel::with_mask(0xFF_FF00, true, Profile::Standard),
            ContextState::new(),
        );
        let mut order2 = TestModel::new(2, true);
        // After "_x" and any one byte comes '1'
        for _ in 0..1000 {
            for &byte in b"_xy1" {
                cost_in_bits(&mut sparse, byte);
                cost_in_bits(&mut order2, byte);
            }
        }
        for &byte in b"_xz" {
            cost_in_bits(&mut sparse, byte);
            cost_in_bits(&mut order2, byte);
        }
        let cost_sparse = cost_in_bits(&mut sparse, b'1');
        let cost2 = cost_in_bits(&mut order2, b'1');
        println!("'1' after \"_xz\": sparse {cost_sparse:.3} bits, order-2 {cost2:.3} bits");
        assert!(cost_sparse < 0.1);
        assert!(cost2 > 0.5);
    }

    /// Hash of a whole text, byte by byte, like the model does it.
    fn word_hash_of(text: &[u8]) -> u64 {
        text.iter()
            .fold(0, |word, &byte| next_word_hash(word, byte))
    }

    #[test]
    fn word_hash_ignores_case_and_what_came_before() {
        assert_eq!(word_hash_of(b"Hello"), word_hash_of(b"hELLO"));
        assert_eq!(word_hash_of(b"Hello"), word_hash_of(b"say: hello"));
        assert_ne!(word_hash_of(b"Hello"), word_hash_of(b"Hallo"));
        assert_eq!(word_hash_of(b"Hello "), 0); // a space ends the word
    }
}
