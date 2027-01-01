//! Training data that a creature made, and a first network for it.

use std::error::Error;
use std::fs;
use std::path::Path;

use neat_ai::neat_core::training_data::read_dir;
use neat_ai::neat_core::{Creature, ProblemHints, TrainingDataConfig};
use neat_ai::random::Numbers;

/// Writes `count` records to `file`: random inputs from -1 to 1, and what `teacher`
/// answers to them. The same `seed` gives the same file.
///
/// This is the format that every NEAT-AI tool reads. A record is its inputs and then its
/// outputs, each a 32-bit number, and nothing separates the records.
pub fn write(
    teacher: &Creature,
    count: usize,
    seed: u32,
    file: &Path,
) -> Result<(), Box<dyn Error>> {
    let numbers = Numbers::new(Some(seed));
    let mut bytes = Vec::new();
    for _ in 0..count {
        let inputs = (0..teacher.structure().input).map(|_| (numbers.next() * 2.0 - 1.0) as f32);
        let inputs: Vec<f32> = inputs.collect();
        let answers = teacher.activate(&inputs)?;
        bytes.extend(inputs.iter().chain(&answers).flat_map(|n| n.to_le_bytes()));
    }
    if let Some(folder) = file.parent() {
        fs::create_dir_all(folder)?;
    }
    fs::write(file, bytes)?;
    Ok(())
}

/// A network for the records in the folder `data`: random weights, in a shape that
/// suits them. The same `seed` gives the same weights.
///
/// `cost` is how the answers are judged, such as `MSE`, the mean squared error. It
/// decides the squash of the outputs: with `MSE` they are plain sums, and with
/// `BINARY_CROSS_ENTROPY` they are from 0 to 1.
pub fn first_network(
    data: &Path,
    inputs: usize,
    outputs: usize,
    cost: &str,
    seed: u32,
) -> Result<Creature, Box<dyn Error>> {
    let records = read_dir(data, &TrainingDataConfig::new(inputs, outputs))?;
    let hints = ProblemHints {
        cost: Some(cost.into()),
        ..ProblemHints::default()
    };
    let numbers = Numbers::new(Some(seed));
    let mut random = || numbers.next();
    Ok(Creature::for_dataset(&records, &hints, &mut random)?)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn temp(name: &str) -> std::path::PathBuf {
        let folder = format!("training-data-{name}-{}", std::process::id());
        std::env::temp_dir().join(folder)
    }

    fn written(seed: u32) -> Vec<f32> {
        let teacher = Creature::new(2, 1, &mut || 0.25).expect("a creature");
        let folder = temp(&format!("written-{seed}"));
        let file = folder.join("training.bin");
        write(&teacher, 3, seed, &file).expect("a file");
        let bytes = fs::read(&file).expect("its bytes");
        fs::remove_dir_all(folder).expect("the folder goes");
        let (numbers, rest) = bytes.as_chunks::<4>();
        assert!(rest.is_empty());
        numbers.iter().map(|&n| f32::from_le_bytes(n)).collect()
    }

    #[test]
    fn a_record_is_its_inputs_and_the_teachers_answer() {
        let teacher = Creature::new(2, 1, &mut || 0.25).expect("a creature");
        let numbers = written(1);
        let (records, rest) = numbers.as_chunks::<3>();
        assert_eq!((records.len(), rest.len()), (3, 0));
        for [a, b, answer] in records {
            assert!((-1.0..1.0).contains(a) && (-1.0..1.0).contains(b));
            assert_eq!(teacher.activate(&[*a, *b]).unwrap(), [*answer]);
        }
    }

    #[test]
    fn a_seed_says_what_the_inputs_are() {
        assert_eq!(written(2), written(2));
        assert_ne!(written(2), written(3));
    }

    #[test]
    fn the_first_network_suits_the_data() {
        let data = temp("first");
        let teacher = Creature::new(4, 1, &mut || 0.25).expect("a creature");
        write(&teacher, 96, 1, &data.join("training.bin")).expect("a file");
        let first = |cost| first_network(&data, 4, 1, cost, 7).expect("a creature");
        let (sum, share) = (first("MSE"), first("BINARY_CROSS_ENTROPY"));
        fs::remove_dir_all(&data).expect("the folder goes");
        for (creature, squash) in [(sum, "IDENTITY"), (share, "LOGISTIC")] {
            let (output, hidden) = creature.structure().neurons.split_last().expect("neurons");
            assert_eq!(hidden.len(), 4);
            assert_eq!(output.squash.as_deref(), Some(squash));
        }
    }

    #[test]
    fn no_records_make_no_first_network() {
        let data = temp("none");
        fs::create_dir_all(&data).expect("a folder");
        let refused = first_network(&data, 4, 1, "MSE", 7);
        fs::remove_dir_all(data).expect("the folder goes");
        assert!(refused.is_err());
    }
}
