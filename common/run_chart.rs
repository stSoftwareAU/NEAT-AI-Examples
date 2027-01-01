//! The chart that sums up one evolution.

use std::error::Error;
use std::fmt::Write;
use std::time::Duration;

use neat_ai::neat_core::Creature;

/// What an evolution started with, what it came to, and what would have ended it.
#[derive(Debug, Clone, Copy)]
pub struct RunChart<'a> {
    /// What the chart is called.
    pub title: &'a str,
    /// The error of the champion.
    pub error: f64,
    /// The score of the champion.
    pub score: f64,
    /// How many generations there were.
    pub generations: u32,
    /// How long it took.
    pub time: Duration,
    /// The size of the creature that it started with.
    pub first: Size,
    /// The size of the champion.
    pub champion: Size,
    /// The error that it was to reach.
    pub target_error: f64,
    /// How many minutes it had.
    pub timeout_minutes: u64,
}

/// How large a creature is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Size {
    /// Its neurons. Inputs and outputs count too.
    pub neurons: usize,
    /// Its synapses.
    pub synapses: usize,
}

impl Size {
    /// The size of `creature`.
    pub fn of(creature: &Creature) -> Self {
        let structure = creature.structure();
        Self {
            neurons: structure.input + structure.neurons.len(),
            synapses: structure.synapses.len(),
        }
    }
}

impl RunChart<'_> {
    /// The chart, as the text of an SVG file. The same run always gives the same text.
    ///
    /// An error or a score that is not a number is refused: it means that the evolution
    /// came to nothing, and a chart would hide that.
    pub fn svg(&self) -> Result<String, Box<dyn Error>> {
        let (error, score) = (self.error, self.score);
        if !error.is_finite() || !score.is_finite() {
            return Err(format!("{}: error {error}, score {score}", self.title).into());
        }
        let title = escape(self.title);
        let mut out = format!(
            r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 720 360" width="720" height="360" role="img" aria-label="{} summary chart">
  <title>{title}</title>
  <rect width="720" height="360" fill="#fafafa"/>
  <text x="360" y="24" text-anchor="middle" font-family="sans-serif" font-size="16" font-weight="bold" fill="#222">{title}</text>
  <g class="topology" font-family="sans-serif" font-size="11" fill="#333">
    <rect x="24" y="48" width="369" height="256" fill="#ffffff" stroke="#333" stroke-width="1"/>
    <text x="34" y="64" font-weight="bold">topology</text>
"##,
            title.replace('"', "&quot;"),
        );
        let (first, champion) = (self.first, self.champion);
        bars(&mut out, 24.0, "neurons", first.neurons, champion.neurons);
        bars(
            &mut out,
            208.5,
            "synapses",
            first.synapses,
            champion.synapses,
        );
        out.push_str(
            r##"  </g>
  <g class="callouts" font-family="sans-serif" font-size="11" fill="#333">
    <rect x="409" y="48" width="287" height="256" fill="#ffffff" stroke="#333" stroke-width="1"/>
    <text x="419" y="64" font-weight="bold">summary</text>
"##,
        );
        let rows = [
            ("final error", error_text(self.error)),
            ("final score", round(self.score, 1000.0).to_string()),
            ("generations", self.generations.to_string()),
            ("wall clock", duration(self.time)),
        ];
        for (row, (label, value)) in rows.into_iter().enumerate() {
            let y = 103.5 + 55.0 * row as f64;
            add(
                &mut out,
                format_args!(
                    r##"    <text class="callout-label" x="421" y="{y}" dominant-baseline="middle">{label}</text>
    <text class="callout-value" x="684" y="{y}" text-anchor="end" dominant-baseline="middle" font-weight="bold" fill="#2ca02c">{value}</text>
"##
                ),
            );
        }
        add(
            &mut out,
            format_args!(
                r##"  </g>
  <g class="caption" font-family="sans-serif" font-size="12" fill="#555">
    <text x="360" y="348" text-anchor="middle">stop conditions: target error {} · timeout {} min</text>
  </g>
</svg>
"##,
                error_text(self.target_error),
                self.timeout_minutes,
            ),
        );
        Ok(out)
    }
}

/// How high the tallest bar may get, and where the bars stand.
const HIGHEST: f64 = 198.0;
const GROUND: f64 = 270.0;

/// Two bars side by side, `first` and `champion`, in the 184.5 wide space that starts at `x`.
fn bars(out: &mut String, x: f64, label: &str, first: usize, champion: usize) {
    let most = first.max(champion).max(1) as f64 * 1.1;
    let pair = [
        ("seed", "#9ecae1", first, x),
        ("final", "#1f77b4", champion, x + 92.25),
    ];
    for (name, colour, count, x) in pair {
        let height = count as f64 / most * HIGHEST;
        let left = x + 23.0625;
        let middle = round(left + 23.0625, 100.0);
        let top = GROUND - height;
        add(
            out,
            format_args!(
                r#"    <rect class="topo-bar topo-bar-{name}-{label}" x="{}" y="{}" width="46.13" height="{}" fill="{colour}"/>
    <text x="{middle}" y="{}" text-anchor="middle" font-weight="bold">{count}</text>
    <text x="{middle}" y="282" text-anchor="middle">{name}</text>
"#,
                round(left, 100.0),
                round(top, 100.0),
                round(height, 100.0),
                round(top - 4.0, 100.0),
            ),
        );
    }
    add(
        out,
        format_args!(
            "    <text x=\"{}\" y=\"292\" text-anchor=\"middle\" font-weight=\"bold\">{label}</text>\n",
            round(x + 92.25, 100.0),
        ),
    );
}

fn add(out: &mut String, text: std::fmt::Arguments) {
    out.write_fmt(text).expect("text takes more text");
}

/// `value` to the nearest of `steps` parts of one. Halves go up, and there is no -0.
pub(crate) fn round(value: f64, steps: f64) -> f64 {
    let scaled = value * steps;
    let below = scaled.floor();
    let nearest = if scaled - below < 0.5 {
        below
    } else {
        below + 1.0
    };
    nearest / steps + 0.0
}

/// An error with three decimals, or with two digits that say something if it is smaller
/// than that.
fn error_text(error: f64) -> String {
    let error = if error < 0.001 {
        format!("{error:.1e}").parse().expect("a number")
    } else {
        round(error, 1000.0)
    };
    error.to_string()
}

/// `time` in its two largest units, short.
fn duration(time: Duration) -> String {
    let (seconds, minutes) = (time.as_secs(), time.as_secs() / 60);
    match (seconds, minutes) {
        (0, _) => format!("{}ms", time.as_millis()),
        (..60, _) => format!("{seconds}s"),
        (_, ..60) => format!("{minutes}m {}s", seconds % 60),
        _ => format!("{}h {}m", minutes / 60, minutes % 60),
    }
}

/// `text` as it has to stand between two tags.
pub(crate) fn escape(text: &str) -> String {
    text.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
}

#[cfg(test)]
mod tests {
    use super::*;

    const RUN: RunChart = RunChart {
        title: "Bits & \"bobs\"",
        error: 0.0125,
        score: 0.98749,
        generations: 321,
        time: Duration::from_millis(62_999),
        first: Size {
            neurons: 5,
            synapses: 4,
        },
        champion: Size {
            neurons: 16,
            synapses: 34,
        },
        target_error: 0.05,
        timeout_minutes: 3,
    };

    #[test]
    fn the_chart_is_the_one_that_it_always_was() {
        let chart = RUN.svg().expect("a chart");
        assert_eq!(chart, include_str!("run_chart.svg"));
    }

    #[test]
    fn a_run_that_came_to_nothing_has_no_chart() {
        for error in [f64::NAN, f64::INFINITY] {
            let refused = RunChart { error, ..RUN }.svg().expect_err("no chart");
            assert!(refused.to_string().starts_with(RUN.title), "{refused}");
        }
        assert!(
            RunChart {
                score: f64::NEG_INFINITY,
                ..RUN
            }
            .svg()
            .is_err()
        );
    }

    #[test]
    fn a_small_error_is_not_nothing() {
        let errors = [
            (0.0, "0"),
            (0.000_001, "0.000001"),
            (0.000_084_8, "0.000085"),
        ];
        let larger = [(0.001, "0.001"), (0.0125, "0.013"), (2.0, "2")];
        for (error, text) in errors.into_iter().chain(larger) {
            assert_eq!(error_text(error), text);
        }
    }

    #[test]
    fn a_time_is_short_to_read() {
        let times = [(0, "0ms"), (999, "999ms"), (1000, "1s"), (59_999, "59s")];
        let longer = [
            (60_000, "1m 0s"),
            (3_599_000, "59m 59s"),
            (7_380_000, "2h 3m"),
        ];
        for (time, text) in times.into_iter().chain(longer) {
            assert_eq!(duration(Duration::from_millis(time)), text);
        }
    }

    #[test]
    fn inputs_and_outputs_count_as_neurons() {
        let creature = Creature::new(4, 1, &mut || 0.25).expect("a creature");
        assert_eq!(
            Size::of(&creature),
            Size {
                neurons: 5,
                synapses: 4
            }
        );
    }
}
