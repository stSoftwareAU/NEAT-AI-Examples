//! A chart of lines, such as how the error falls in a search.

use std::error::Error;
use std::fmt::Write;

use crate::run_chart::{escape, round};

/// Where the plot is, in a picture that is 800 wide and 400 high.
const LEFT: f64 = 70.0;
const RIGHT: f64 = 760.0;
const TOP: f64 = 50.0;
const BOTTOM: f64 = 340.0;

/// A chart of lines. Across are whole numbers from 0, and up is a log scale.
#[derive(Debug, Clone, Copy)]
pub struct LineChart<'a> {
    /// What the chart is called.
    pub title: &'a str,
    /// What the numbers across are.
    pub across: &'a str,
    /// What the numbers up are.
    pub up: &'a str,
    /// The lines.
    pub lines: &'a [Line<'a>],
}

/// A line of a chart.
#[derive(Debug, Clone, Copy)]
pub struct Line<'a> {
    /// What it is called in the legend.
    pub name: &'a str,
    /// Its colour, such as `#1f77b4`.
    pub colour: &'a str,
    /// Its points, from left to right. The second number is above 0.
    pub points: &'a [(usize, f64)],
}

impl LineChart<'_> {
    /// The chart, as the text of an SVG file.
    ///
    /// # Errors
    /// There is no point, or one that a log scale has no place for.
    pub fn svg(&self) -> Result<String, Box<dyn Error>> {
        let points = || self.lines.iter().flat_map(|line| line.points);
        let heights = || points().map(|&(_, up)| up);
        if points().next().is_none() || !heights().all(|up| up > 0.0 && up.is_finite()) {
            return Err(format!("{}: a log scale needs numbers above 0", self.title).into());
        }
        let most = points()
            .map(|&(across, _)| across)
            .max()
            .unwrap_or(0)
            .max(1);
        // Whole powers of ten, at least one apart.
        let bottom = heights().fold(f64::INFINITY, f64::min).log10().floor();
        let top = heights().fold(0.0, f64::max).log10().ceil();
        let top = top.max(bottom + 1.0);
        let x = |across: usize| LEFT + across as f64 / most as f64 * (RIGHT - LEFT);
        let y = |up: f64| BOTTOM - (up.log10() - bottom) / (top - bottom) * (BOTTOM - TOP);

        let title = escape(self.title);
        let mut out = format!(
            r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 800 400" width="800" height="400" role="img" aria-label="{} chart">
  <title>{title}</title>
  <rect width="800" height="400" fill="#fafafa"/>
  <text x="400" y="24" text-anchor="middle" font-family="sans-serif" font-size="16" font-weight="bold" fill="#222">{title}</text>
  <rect x="{LEFT}" y="{TOP}" width="{}" height="{}" fill="#ffffff" stroke="#333333" stroke-width="1"/>
  <g class="x-axis" font-family="sans-serif" font-size="11" fill="#333333">
"##,
            title.replace('"', "&quot;"),
            RIGHT - LEFT,
            BOTTOM - TOP,
        );
        let step = step(most);
        for across in (0..=most).step_by(step) {
            let x = round(x(across), 100.0);
            writeln!(
                out,
                r##"    <line x1="{x}" y1="340" x2="{x}" y2="344" stroke="#333333" stroke-width="1"/>
    <text x="{x}" y="358" text-anchor="middle">{across}</text>"##
            )?;
        }
        writeln!(
            out,
            r##"    <text x="415" y="376" text-anchor="middle" font-weight="bold">{}</text>
  </g>
  <g class="y-axis" font-family="sans-serif" font-size="11" fill="#333333">"##,
            escape(self.across)
        )?;
        for power in bottom as i32..=top as i32 {
            let up = 10_f64.powi(power);
            let y = round(y(up), 100.0);
            let label = round(up, 1e12);
            writeln!(
                out,
                r##"    <line x1="66" y1="{y}" x2="70" y2="{y}" stroke="#333333" stroke-width="1"/>
    <text x="62" y="{y}" text-anchor="end" dominant-baseline="middle">{label}</text>"##
            )?;
        }
        writeln!(
            out,
            r#"    <text x="22" y="195" text-anchor="middle" dominant-baseline="middle" font-weight="bold" transform="rotate(-90 22 195)">{} (log scale)</text>
  </g>"#,
            escape(self.up)
        )?;
        for line in self.lines {
            write!(
                out,
                r#"  <polyline fill="none" stroke="{}" stroke-width="2" points=""#,
                line.colour
            )?;
            for (place, &(across, up)) in line.points.iter().enumerate() {
                let gap = if place == 0 { "" } else { " " };
                let (x, y) = (round(x(across), 100.0), round(y(up), 100.0));
                write!(out, "{gap}{x},{y}")?;
            }
            out.push_str("\"/>\n");
        }
        out.push_str(
            "  <g class=\"legend\" font-family=\"sans-serif\" font-size=\"12\" fill=\"#333333\">\n",
        );
        for (place, line) in self.lines.iter().enumerate() {
            let y = 68 + 18 * place;
            writeln!(
                out,
                r#"    <line x1="560" y1="{y}" x2="582" y2="{y}" stroke="{}" stroke-width="2"/>
    <text x="590" y="{y}" dominant-baseline="middle">{}</text>"#,
                line.colour,
                escape(line.name)
            )?;
        }
        out.push_str("  </g>\n</svg>\n");
        Ok(out)
    }
}

/// How far apart the numbers across are for about six of them up to `most`: 1, 2 or 5,
/// with zeros after it.
fn step(most: usize) -> usize {
    let wanted = most.div_ceil(6).max(1);
    let zeros = 10_usize.pow(wanted.ilog10());
    let step = [1, 2, 5, 10].map(|digit| digit * zeros);
    step.into_iter()
        .find(|&step| step >= wanted)
        .unwrap_or(wanted)
}

#[cfg(test)]
mod tests {
    use super::*;

    const CHART: LineChart = LineChart {
        title: "Up & \"down\"",
        across: "steps",
        up: "error",
        lines: &[
            Line {
                name: "<one>",
                colour: "#1f77b4",
                points: &[(0, 0.1), (10, 0.01), (20, 0.001)],
            },
            Line {
                name: "two",
                colour: "#d62728",
                points: &[(0, 0.01)],
            },
        ],
    };

    #[test]
    fn a_point_is_where_its_numbers_say() {
        let svg = CHART.svg().expect("a chart");
        assert!(svg.contains(r#"points="70,50 415,195 760,340""#), "{svg}");
        assert!(svg.contains(r#"points="70,195""#), "{svg}");
        // The axes say the same.
        assert!(svg.contains(r#"<text x="760" y="358" text-anchor="middle">20</text>"#));
        for (y, label) in [(50, "0.1"), (195, "0.01"), (340, "0.001")] {
            let tick = format!(
                r#"<text x="62" y="{y}" text-anchor="end" dominant-baseline="middle">{label}</text>"#
            );
            assert!(svg.contains(&tick), "{tick} {svg}");
        }
    }

    #[test]
    fn names_are_text_and_not_tags() {
        let svg = CHART.svg().expect("a chart");
        assert!(svg.contains(r#"aria-label="Up &amp; &quot;down&quot; chart""#));
        assert!(svg.contains("&lt;one&gt;") && !svg.contains("<one>"));
    }

    #[test]
    fn a_log_scale_has_no_place_for_nothing() {
        let bad: [&[(usize, f64)]; 4] = [
            &[],
            &[(0, 0.0)],
            &[(0, -1.0)],
            &[(0, 1.0), (1, f64::INFINITY)],
        ];
        for points in bad {
            let lines = [Line {
                points,
                ..CHART.lines[0]
            }];
            let chart = LineChart {
                lines: &lines,
                ..CHART
            };
            assert!(chart.svg().is_err(), "{points:?}");
        }
    }

    #[test]
    fn steps_are_easy_to_read() {
        for (most, wanted) in [(1, 1), (6, 1), (7, 2), (20, 5), (350, 100), (1200, 200)] {
            assert_eq!(step(most), wanted, "{most}");
        }
    }
}
