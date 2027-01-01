//! 70,000 handwritten digits, as small pictures with the digit that each one is.

use std::error::Error;
use std::fs;
use std::io::Read;
use std::path::Path;
use std::process::Command;

use flate2::read::GzDecoder;
use neat_ai::neat_core::TrainingRecord;
use sha2::{Digest, Sha256};

/// How many digits there are.
pub const DIGITS: usize = 10;

/// The network sees a picture of so many squares across, and as many down.
pub const ACROSS: usize = 7;

/// How many squares that are.
pub const INPUTS: usize = ACROSS * ACROSS;

/// The pictures were scanned with so many squares across.
const SCANNED: usize = 28;

/// Where the files are. Google keeps this copy of them.
const FROM: &str = "https://storage.googleapis.com/cvdf-datasets/mnist";

/// A file, and the SHA-256 that its contents must have.
type File = (&'static str, &'static str);

/// The pictures to learn from, and what they are.
const TO_LEARN: [File; 2] = [
    (
        "train-images-idx3-ubyte.gz",
        "440fcabf73cc546fa21475e81ea370265605f56be210a4024d2ca8f203523609",
    ),
    (
        "train-labels-idx1-ubyte.gz",
        "3552534a0a558bbed6aed32b30c495cca23d567ec52cac8be1a0730e8010255c",
    ),
];

/// The pictures to check with. Other people wrote these.
const TO_CHECK: [File; 2] = [
    (
        "t10k-images-idx3-ubyte.gz",
        "8d422c7b0a1c1c79245a5bcf07fe86e33eeafee792b84584aec276f5a2dbc4e6",
    ),
    (
        "t10k-labels-idx1-ubyte.gz",
        "f7ae60f92e00ec6debd23a6088c31dbd2371eca3ffa0defaefb259924204aec6",
    ),
];

/// All the pictures: 60,000 to learn from and 10,000 to check with.
pub struct Pictures {
    /// The ones to learn from.
    pub learned: Vec<TrainingRecord>,
    /// The ones that the network never learns from.
    pub new: Vec<TrainingRecord>,
}

impl Pictures {
    /// Reads them from `folder`. What isn't there yet is downloaded first.
    pub fn of(folder: &Path) -> Result<Self, Box<dyn Error>> {
        let all = |[images, labels]: [File; 2]| {
            records(&contents(folder, images)?, &contents(folder, labels)?)
        };
        Ok(Self {
            learned: all(TO_LEARN)?,
            new: all(TO_CHECK)?,
        })
    }
}

/// The digit of a picture, or of a network's answer: the output with the highest number.
pub fn digit(outputs: &[f32]) -> usize {
    let highest = |best, next| {
        if outputs[next] > outputs[best] {
            next
        } else {
            best
        }
    };
    (0..outputs.len()).fold(0, highest)
}

/// What a file says, unpacked. It is downloaded only once.
fn contents(folder: &Path, (name, sum): File) -> Result<Vec<u8>, Box<dyn Error>> {
    let path = folder.join(name);
    if !path.exists() {
        println!("Downloading {name}");
        fs::create_dir_all(folder)?;
        let part = folder.join(format!("{name}.part"));
        let curl = Command::new("curl")
            .args([
                "--fail",
                "--silent",
                "--show-error",
                "--location",
                "--retry",
                "3",
                "--output",
            ])
            .arg(&part)
            .arg(format!("{FROM}/{name}"))
            .status()
            .map_err(|cause| format!("this example downloads with curl: {cause}"))?;
        if !curl.success() {
            return Err(format!("{name} could not be downloaded").into());
        }
        fs::rename(part, &path)?;
    }
    unpacked(&fs::read(&path)?, sum)
        .map_err(|cause| format!("{}: {cause}. Delete it and try again", path.display()).into())
}

/// What `packed` holds, if its SHA-256 is `sum`.
fn unpacked(packed: &[u8], sum: &str) -> Result<Vec<u8>, Box<dyn Error>> {
    if hex(packed) != sum {
        return Err("this isn't the file that it should be".into());
    }
    let mut bytes = Vec::new();
    GzDecoder::new(packed).read_to_end(&mut bytes)?;
    Ok(bytes)
}

/// The SHA-256 of `bytes`.
fn hex(bytes: &[u8]) -> String {
    let sum = Sha256::digest(bytes);
    sum.iter().map(|byte| format!("{byte:02x}")).collect()
}

/// The pictures in `images`, each with the digit that `labels` gives it.
fn records(images: &[u8], labels: &[u8]) -> Result<Vec<TrainingRecord>, Box<dyn Error>> {
    let (sizes, squares) = read(images).ok_or("the file with the pictures is broken")?;
    let (_, labels) = read(labels).ok_or("the file with the labels is broken")?;
    if sizes != [labels.len(), SCANNED, SCANNED] {
        return Err("the pictures and the labels don't belong together".into());
    }
    let pictures = squares.chunks(SCANNED * SCANNED).zip(labels);
    let records = pictures.map(|(picture, &label)| {
        let mut outputs = vec![0.0; DIGITS];
        let digit = outputs.get_mut(usize::from(label));
        *digit.ok_or("a label isn't a digit")? = 1.0;
        let inputs = smaller(picture);
        Ok(TrainingRecord { inputs, outputs })
    });
    records.collect()
}

/// Reads a file in the format of the MNIST data, which is called IDX. The fourth byte says
/// how many sizes follow, each a number of four bytes. After them comes one byte for each
/// value: how black a square of a picture is, from 0 to 255, or which digit it is.
fn read(file: &[u8]) -> Option<(Vec<usize>, &[u8])> {
    let (sizes, values) = file.get(4..)?.split_at_checked(4 * usize::from(file[3]))?;
    let (sizes, _) = sizes.as_chunks::<4>();
    let sizes = Vec::from_iter(sizes.iter().map(|&size| u32::from_be_bytes(size) as usize));
    (sizes.iter().product::<usize>() == values.len()).then_some((sizes, values))
}

/// A picture with fewer squares, from 0 for white to 1 for black. Each is the average of
/// the squares that it stands for.
fn smaller(picture: &[u8]) -> Vec<f32> {
    let wide = SCANNED / ACROSS;
    let mut sums = vec![0_u32; INPUTS];
    for (at, &black) in picture.iter().enumerate() {
        let (down, across) = (at / SCANNED, at % SCANNED);
        sums[down / wide * ACROSS + across / wide] += u32::from(black);
    }
    let most = (255 * wide * wide) as f32;
    sums.into_iter().map(|sum| sum as f32 / most).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use flate2::Compression;
    use flate2::write::GzEncoder;
    use std::io::Write;

    /// A file in the format of the MNIST data.
    fn idx(sizes: &[u32], values: &[u8]) -> Vec<u8> {
        let mut file = vec![0, 0, 8, sizes.len() as u8];
        file.extend(sizes.iter().flat_map(|size| size.to_be_bytes()));
        file.extend(values);
        file
    }

    #[test]
    fn a_picture_gets_its_digit() {
        // All white, and one that is black in the top right corner.
        let mut squares = vec![0; 2 * SCANNED * SCANNED];
        for down in 0..4 {
            squares[SCANNED * SCANNED + down * SCANNED + 24..][..4].fill(255);
        }
        let images = idx(&[2, 28, 28], &squares);
        let records = records(&images, &idx(&[2], &[3, 9])).expect("two records");
        assert_eq!(records[0].inputs, [0.0; INPUTS]);
        let mut corner = [0.0; INPUTS];
        corner[ACROSS - 1] = 1.0;
        assert_eq!(records[1].inputs, corner);
        let digits = Vec::from_iter(records.iter().map(|record| digit(&record.outputs)));
        assert_eq!(digits, [3, 9]);
    }

    #[test]
    fn broken_files_are_refused() {
        let image = idx(&[1, 28, 28], &[0; SCANNED * SCANNED]);
        let refused = |images: &[u8], labels: &[u8]| records(images, labels).is_err();
        assert!(!refused(&image, &idx(&[1], &[5])));
        assert!(refused(&image[..100], &idx(&[1], &[5])));
        assert!(refused(&image, &idx(&[2], &[5, 5])));
        assert!(refused(&image, &idx(&[1], &[10])));
        assert!(refused(&image, &[]));
    }

    #[test]
    fn only_the_right_file_is_unpacked() {
        let mut packer = GzEncoder::new(Vec::new(), Compression::default());
        packer.write_all(b"digits").expect("packed");
        let packed = packer.finish().expect("packed");
        let sum = hex(&packed);
        assert_eq!(unpacked(&packed, &sum).expect("a file"), b"digits");
        assert!(unpacked(&packed[1..], &sum).is_err());
    }

    #[test]
    fn the_highest_number_is_the_answer() {
        assert_eq!(digit(&[0.1, 0.7, 0.2]), 1);
        assert_eq!(digit(&[0.5, 0.5]), 0);
    }
}
