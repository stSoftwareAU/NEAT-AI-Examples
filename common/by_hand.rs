//! Networks made by hand.

use std::error::Error;

use neat_ai::neat_core::Creature;

/// A neuron: its name, such as `hidden-0` or `output-0`, its squash and its bias.
pub type Neuron<'a> = (&'a str, &'a str, f64);

/// A synapse: the names of the neurons that it goes from and to, and its weight. The
/// inputs are `input-0`, `input-1` and so on.
pub type Synapse<'a> = (&'a str, &'a str, f64);

/// The network of `neurons` and `synapses`. The outputs come last among the neurons.
///
/// The examples use one as the teacher that makes their data.
pub fn network(
    inputs: usize,
    neurons: &[Neuron],
    synapses: &[Synapse],
) -> Result<Creature, Box<dyn Error>> {
    let mut outputs = 0;
    let neurons = neurons.iter().map(|(uuid, squash, bias)| {
        let kind = uuid.split('-').next().unwrap_or_default();
        outputs += usize::from(kind == "output");
        format!(r#"{{"type":"{kind}","uuid":"{uuid}","squash":"{squash}","bias":{bias}}}"#)
    });
    let neurons = neurons.collect::<Vec<_>>().join(",");
    let synapses = synapses.iter().map(|(from, to, weight)| {
        format!(r#"{{"fromUUID":"{from}","toUUID":"{to}","weight":{weight}}}"#)
    });
    let synapses = synapses.collect::<Vec<_>>().join(",");
    let json = format!(
        r#"{{"input":{inputs},"output":{outputs},"neurons":[{neurons}],"synapses":[{synapses}]}}"#
    );
    Ok(Creature::from_json(&json)?)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_answers_as_its_numbers_say() {
        let neurons = [("hidden-0", "TANH", 0.5), ("output-0", "IDENTITY", 1.0)];
        let synapses = [
            ("input-0", "hidden-0", 2.0),
            ("input-1", "output-0", -1.0),
            ("hidden-0", "output-0", 3.0),
        ];
        let made = network(2, &neurons, &synapses).expect("a creature");
        let answer = made.activate(&[0.25, 0.75]).expect("an answer");
        let right = 1.0 - 0.75 + 3.0 * f32::tanh(0.5 + 2.0 * 0.25);
        assert!((answer[0] - right).abs() < 1e-6, "{answer:?} {right}");
    }

    #[test]
    fn a_synapse_from_nowhere_is_refused() {
        let neurons = [("output-0", "IDENTITY", 0.0)];
        assert!(network(1, &neurons, &[("input-7", "output-0", 1.0)]).is_err());
    }
}
