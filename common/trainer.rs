//! NEAT-AI's trainer, for the examples that train one network without evolution.

use std::error::Error;
use std::fs;
use std::path::Path;

use neat_ai::neat_core::{Creature, JsonValue};
use neat_ai::training::finish::Finish;
use neat_ai::training::request::{Config, Plan};
use neat_ai::training::run::train_and_finish;
use neat_ai::training::settings::Settings;

/// How to train.
#[derive(Debug, Clone, Copy)]
pub struct Training<'a> {
    /// The folder with the records, in NEAT-AI's binary format.
    pub data: &'a Path,
    /// How many records are in it.
    pub records: usize,
    /// Which share of them to train on. 1 is all.
    pub share: f64,
    /// How many times the trainer goes through them.
    pub epochs: f64,
    /// Whether it first adds every synapse that is missing between two neighbouring
    /// layers, with weight 0. Those that are still 0 after the training go again.
    pub try_missing: bool,
}

impl Training<'_> {
    /// Trains `network`, which has the mean squared error `before`, if that is known.
    /// There is no answer when the training didn't help.
    ///
    /// `seed` decides which records it takes, and which kind of trainer. `random` gives
    /// numbers from 0 to 1.
    pub fn train(
        &self,
        network: &Creature,
        before: Option<f64>,
        seed: u32,
        random: &mut dyn FnMut() -> f64,
    ) -> Result<Option<Creature>, Box<dyn Error>> {
        let JsonValue::Object(json) = JsonValue::parse(&network.to_json()?)? else {
            return Err("a network is a JSON object".into());
        };
        let data = fs::canonicalize(self.data)?;
        let plan = Plan {
            records: self.records as f64,
            settings: Settings {
                iterations: self.epochs,
                target_error: 1e-7,
                training_sample_rate: self.share,
                timeout_ts: 0.0, // never
            },
            // What NEAT-AI takes when nobody says anything else.
            config: Config {
                disable_random_samples: false,
                learning_rate: 0.01,
                learning_rate_strategy: "fixed",
                learning_rate_decay: 0.95,
                normalise_gradients: false,
                maximum_bias_adjustment_scale: 1.0,
                maximum_weight_adjustment_scale: 1.0,
            },
            training_data: &data.to_string_lossy(),
            trace_store: None,
            cost: "MSE",
            // `None` lets NEAT-AI choose, by the seed.
            trainer: None,
            output_weights: None,
            drawn_seed: f64::from(seed),
            seed_override: None,
            step_scale_override: None,
        };
        let how = Finish {
            try_connections: self.try_missing,
            plank_constant: 1e-7,
            feedback_loop: false,
        };
        let done = train_and_finish(&json, plan, before, &how, random, &|| 0.0)?;
        Ok(done.finished.map(|finished| finished.creature))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use neat_ai::neat_core::first_creature::Layers;

    #[test]
    fn it_learns_what_the_records_say() {
        // One synapse, which gets the weight from `random`.
        let network = |random: f64| {
            let layers = Layers {
                hidden: Vec::new(),
                output_squash: Some("IDENTITY".into()),
            };
            Creature::with_layers(1, 1, &layers, &mut || random).expect("a network")
        };
        let (teacher, network) = (network(0.9), network(0.6));
        let data = std::env::temp_dir().join(format!("trainer-{}", std::process::id()));
        crate::training_data::write(&teacher, 64, 1, &data.join("all.bin")).expect("records");
        let training = Training {
            data: &data,
            records: 64,
            share: 1.0,
            epochs: 100.0,
            try_missing: false,
        };
        let trained = training.train(&network, None, 1, &mut || 0.5);
        fs::remove_dir_all(&data).expect("the folder goes");
        let trained = trained.expect("a training").expect("a better network");
        let weight = |network: &Creature| network.structure().synapses[0].weight;
        let wrong = |network| (weight(network) - weight(&teacher)).abs();
        let (before, after) = (wrong(&network), wrong(&trained));
        assert!(after < before / 2.0, "{before} {after}");
    }
}
