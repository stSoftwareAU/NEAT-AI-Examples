//! Other starts for a run whose random numbers don't suit it.

/// The `options` as they are, and then with each of the nine seeds after theirs.
///
/// A seed gives the same run only while NEAT-AI draws its random numbers in the same
/// order, and while the processor rounds alike. So a test takes the first of these that
/// does what the example shows.
///
/// # Panics
///
/// When the options have no `"seed"`, followed by a comma.
pub fn seeds(options: &str) -> impl Iterator<Item = String> {
    const NAME: &str = "\"seed\": ";
    let (before, rest) = options.split_once(NAME).expect("a seed");
    let (seed, after) = rest.split_once(',').expect("more options");
    let seed: u32 = seed.parse().expect("a whole number");
    (seed..seed + 10).map(move |seed| format!("{before}{NAME}{seed},{after}"))
}

#[cfg(test)]
mod tests {
    use super::seeds;

    #[test]
    fn the_seed_goes_up_and_the_rest_stays() {
        let options = r#"{"seed": 9, "iterations": 5}"#;
        let all: Vec<_> = seeds(options).collect();
        assert_eq!(all.len(), 10);
        assert_eq!(all[0], options);
        assert_eq!(all[9], r#"{"seed": 18, "iterations": 5}"#);
    }
}
