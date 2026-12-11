use crate::apm::Apm;
use crate::arithmetic::{PROB_MAX, PROB_MIN};
use crate::match_model::{LENGTH_GROUPS, MatchModel};
use crate::mixer::{Inputs, MAX_INPUTS, Mixer, squash, stretch};
use crate::model::{ContextModel, ContextState, NODES};
use crate::options::Profile;

/// The context models that run side by side.
const ORDERS: [u32; 6] = [0, 1, 2, 3, 4, 6];

/// A context with a gap: the second and third last byte, without the last one.
const SPARSE_MASK: u64 = 0xFF_FF00;

/// The orders plus the sparse and the word model
const CONTEXT_MODELS: usize = ORDERS.len() + 2;

/// Every context model gives two predictions, the match model one.
const INPUTS: usize = CONTEXT_MODELS * 2 + 1;

/// One weight set per position in the bit tree.
const WEIGHT_SETS: usize = NODES;

/// Asks every model for its prediction and lets the mixer combine them.
pub struct Predictor {
    models: Vec<ContextModel>,
    inputs: Inputs, // stretched predictions of all models for the current bit
    match_model: MatchModel,
    mixer: Mixer,       // chooses its weights by the position in the bit tree
    match_mixer: Mixer, // chooses its weights by the match length
    state: ContextState,
    apm: Apm,
}

impl Predictor {
    pub fn new(block_len: usize, profile: Profile) -> Self {
        // Only the backing store changes. Hash keys and eviction order are format invariants.
        let sparse = block_len <= 32 * 1024;
        let mut models: Vec<ContextModel> = ORDERS
            .iter()
            .map(|&order| ContextModel::new(order, sparse, profile))
            .collect();
        models.push(ContextModel::with_mask(SPARSE_MASK, sparse, profile));
        models.push(ContextModel::word(sparse, profile));
        Predictor {
            models,
            inputs: [0; MAX_INPUTS],
            match_model: MatchModel::new(sparse, profile.match_bits()),
            mixer: Mixer::new(INPUTS, WEIGHT_SETS),
            match_mixer: Mixer::new(INPUTS, LENGTH_GROUPS),
            state: ContextState::new(),
            apm: Apm::new(NODES * NODES, sparse),
        }
    }

    /// Probability that the next bit is 1.
    pub fn predict(&mut self) -> u32 {
        for (i, model) in self.models.iter().enumerate() {
            let [direct, history] = model.predict(self.state.slot);
            self.inputs[2 * i] = stretch(direct);
            self.inputs[2 * i + 1] = stretch(history);
        }
        self.inputs[INPUTS - 1] = stretch(self.match_model.predict());

        let by_node = self.mixer.mix(&self.inputs, self.state.node);
        let group = self.match_model.length_group();
        let by_length = self.match_mixer.mix(&self.inputs, group);
        // Average both mixers in the stretched domain, then turn it into a probability
        let p = squash((by_node + by_length) / 2).clamp(PROB_MIN, PROB_MAX);
        let refined = self
            .apm
            .refine(p, self.state.last_byte() * NODES + self.state.node);
        // Trust the correction 3/4, keep the 1/4 of the original
        (p + 3 * refined) / 4
    }

    pub fn finish_byte(&mut self, history: &[u8]) {
        self.match_model.finish_byte(history);
    }

    /// Everybody learns from the bit that really came.
    pub fn update(&mut self, bit: bool) {
        self.mixer.update(bit, &self.inputs);
        self.match_mixer.update(bit, &self.inputs);
        self.apm.update(bit);
        for model in &mut self.models {
            model.update(bit, self.state.slot);
        }
        self.match_model.update(bit);
        if self.state.advance(bit) {
            #[cfg(all(feature = "prefetch", target_arch = "x86_64"))]
            for model in &self.models {
                model.prefetch(&self.state);
            }
            for model in &mut self.models {
                model.find_line(&self.state);
            }
        }
    }
}
