//! Three markets, month by month, and the questions that a network gets about them.

use std::error::Error;

use neat_ai::neat_core::TrainingRecord;
use neat_ai::random::Numbers;

/// The network sees how the price changed in each of the last ten months.
pub const INPUTS: usize = 10;

/// What is usual for a month is how the price changed in the one in the middle, when so
/// many months before it are sorted.
const USUAL: usize = 60;

/// The days in a month on which a stock market is open.
pub const DAYS: usize = 21;

/// The prices of a real market, the S&P 500 index, for each month since January 1871.
/// Each is the average of the prices at the end of each day of that month.
pub fn real() -> Result<Vec<f64>, Box<dyn Error>> {
    let lines = include_str!("prices.csv").lines().skip(1);
    lines
        .map(|line| {
            let (_, price) = line.split_once(',').ok_or("a line has no price")?;
            Ok(price.parse()?)
        })
        .collect()
}

/// The prices of a market where nothing can be known in advance, for each day of so many
/// `months`. Chance alone moves the price each day, by up to 2% up or down.
pub fn by_chance(months: usize, seed: u32) -> Vec<f64> {
    let numbers = Numbers::new(Some(seed));
    let mut price: f64 = 100.0;
    let days = (0..months * DAYS).map(|_| {
        price *= (0.04 * numbers.next() - 0.02).exp();
        price
    });
    days.collect()
}

/// For each month, the average of its `days`.
pub fn averages(days: &[f64]) -> Vec<f64> {
    let months = days.chunks(DAYS);
    Vec::from_iter(months.map(|month| month.iter().sum::<f64>() / month.len() as f64))
}

/// For each month, the last of its `days`.
pub fn ends(days: &[f64]) -> Vec<f64> {
    Vec::from_iter(days.chunks(DAYS).filter_map(|month| month.last().copied()))
}

/// The questions about a market, in the order of their months.
pub struct Questions {
    /// About the first 70% of the months.
    pub learned: Vec<TrainingRecord>,
    /// About the months after them, which the network never learns from.
    pub later: Vec<TrainingRecord>,
}

impl Questions {
    /// A question is how good each of ten months was, the last month last. The answer is 1
    /// if the next month was better than usual, and 0 if not.
    pub fn about(prices: &[f64]) -> Self {
        let changes = prices.windows(2).map(|pair| (pair[1] / pair[0]).ln());
        let changes = Vec::from_iter(changes);
        // What is usual comes from the five years before a month, and never from a later
        // one. Else the answers would be in the questions.
        let months = changes.windows(USUAL + 1).map(|months| {
            let (month, before) = months.split_last().expect("more than a month");
            month - median(before.iter().copied())
        });
        let months = Vec::from_iter(months);
        let count = months.len() * 7 / 10;
        // 1 is a month that is better than usual by as much as half of them differ from it.
        let size = median(months[..count].iter().map(|month| month.abs()));
        let months = months.iter().map(|month| (month / size).clamp(-4.0, 4.0));
        let months = Vec::from_iter(months.map(|month| month as f32));
        let mut learned = Vec::from_iter(months.windows(INPUTS + 1).map(|months| {
            let (next, last) = months.split_last().expect("eleven months");
            TrainingRecord {
                inputs: last.to_vec(),
                outputs: vec![f32::from(*next > 0.0)],
            }
        }));
        let later = learned.split_off(count - INPUTS);
        Self { learned, later }
    }
}

/// The one in the middle.
fn median(numbers: impl Iterator<Item = f64>) -> f64 {
    let mut numbers = Vec::from_iter(numbers);
    numbers.sort_by(f64::total_cmp);
    numbers[numbers.len() / 2]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_real_market_is_there() {
        let prices = real().expect("prices");
        assert_eq!(prices.len(), (2026 - 1871) * 12 + 5);
        assert_eq!(prices[0], 4.44);
        assert!(prices.iter().all(|price| *price > 0.0));
    }

    #[test]
    fn a_month_has_an_average_and_an_end() {
        let days = Vec::from_iter((1..=2 * DAYS).map(|day| day as f64));
        assert_eq!(averages(&days), [11.0, 32.0]);
        assert_eq!(ends(&days), [21.0, 42.0]);
    }

    #[test]
    fn a_seed_makes_a_market() {
        let days = by_chance(3, 1);
        assert_eq!(days.len(), 3 * DAYS);
        assert_eq!(days, by_chance(3, 1));
        assert_ne!(days, by_chance(3, 2));
        let steps = days.windows(2).map(|pair| (pair[1] / pair[0]).ln().abs());
        assert!(steps.fold(0.0, f64::max) <= 0.02 + 1e-12);
    }

    #[test]
    fn a_question_holds_nothing_of_the_future() {
        let days = by_chance(300, 1);
        let prices = ends(&days);
        let Questions { learned, later } = Questions::about(&prices);
        // 300 months have 299 changes. What is usual is known for 239 of them, and the
        // first ten of those have no question.
        assert_eq!((learned.len(), later.len()), (167 - 10, 72));

        // Other prices from month 260 on change no question before them.
        let mut other = prices.clone();
        other[260..].iter_mut().for_each(|price| *price *= 2.0);
        let of_other = Questions::about(&other);
        let same =
            |a: &TrainingRecord, b: &TrainingRecord| a.inputs == b.inputs && a.outputs == b.outputs;
        assert!(
            learned
                .iter()
                .zip(&of_other.learned)
                .all(|(a, b)| same(a, b))
        );
        assert!(
            later[..32]
                .iter()
                .zip(&of_other.later)
                .all(|(a, b)| same(a, b))
        );
        assert!(!same(&later[32], &of_other.later[32]));
    }

    #[test]
    fn the_answer_is_how_the_next_month_was() {
        let prices = by_chance(300, 2);
        let learned = Questions::about(&averages(&prices)).learned;
        for pair in learned.windows(2) {
            let next = pair[1].inputs[INPUTS - 1];
            assert_eq!(pair[0].outputs[0] > 0.5, next > 0.0);
            assert_eq!(pair[0].inputs[1..], pair[1].inputs[..INPUTS - 1]);
        }
        // Half of the months are better than the usual one.
        let yes = learned.iter().filter(|q| q.outputs[0] > 0.5).count();
        assert!(yes.abs_diff(learned.len() / 2) < 15, "{yes}");
    }
}
