//! Training data that a creature made.

use std::error::Error;
use std::fs;
use std::path::Path;

use neat_ai::neat_core::Creature;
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

#[cfg(test)]
mod tests {
    use super::*;

    fn written(seed: u32) -> Vec<f32> {
        let teacher = Creature::new(2, 1, &mut || 0.25).expect("a creature");
        let folder = format!("training-data-{}-{seed}", std::process::id());
        let folder = std::env::temp_dir().join(folder);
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
}
