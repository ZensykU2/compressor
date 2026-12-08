use crate::apm::Apm;
use crate::match_model::MatchModel;
use crate::mixer::Mixer;
use crate::model::{ContextModel, NODES};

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
    probs: Vec<u32>, // predictions of all models for the current bit
    match_model: MatchModel,
    mixer: Mixer,
    node: usize, // position in the bit tree of the current byte
    apm: Apm,
    last_byte: usize,
}

impl Predictor {
    pub fn new() -> Self {
        let mut models: Vec<ContextModel> = ORDERS
            .iter()
            .map(|&order| ContextModel::new(order))
            .collect();
        models.push(ContextModel::with_mask(SPARSE_MASK));
        models.push(ContextModel::word());
        Predictor {
            models,
            probs: vec![0; INPUTS],
            match_model: MatchModel::new(),
            mixer: Mixer::new(INPUTS, WEIGHT_SETS),
            node: 1,
            apm: Apm::new(NODES * NODES),
            last_byte: 0,
        }
    }

    /// Probability that the next bit is 1.
    pub fn predict(&mut self) -> u32 {
        for (i, model) in self.models.iter().enumerate() {
            let [direct, history] = model.predict();
            self.probs[2 * i] = direct;
            self.probs[2 * i + 1] = history;
        }
        self.probs[INPUTS - 1] = self.match_model.predict();
        let p = self.mixer.mix(&self.probs, self.node);
        let refined = self.apm.refine(p, self.last_byte * NODES + self.node);
        // Trust the correction 3/4, keep the 1/4 of the original
        (p + 3 * refined) / 4
    }

    /// Everybody learns from the bit that really came.
    pub fn update(&mut self, bit: bool) {
        self.mixer.update(bit);
        self.apm.update(bit);
        for model in &mut self.models {
            model.update(bit);
        }
        self.match_model.update(bit);
        self.node = self.node * 2 + bit as usize;
        if self.node >= NODES {
            self.last_byte = self.node - NODES;
            self.node = 1;
        }
    }
}
