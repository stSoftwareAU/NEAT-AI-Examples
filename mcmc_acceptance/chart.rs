//! The chart of a walk: the share of steps taken, and the temperature.

use std::error::Error;
use std::fmt::Write;

use super::{TARGET, Walk};

/// How many of the latest steps count for the share at a step.
const LATEST: usize = 200;

const WIDTH: f64 = 880.0;
const HEIGHT: f64 = 440.0;

/// Where the plot is.
const LEFT: f64 = 70.0;
const TOP: f64 = 56.0;
const PLOT_WIDTH: f64 = 730.0;
const PLOT_HEIGHT: f64 = 320.0;
const RIGHT: f64 = LEFT + PLOT_WIDTH;
const BOTTOM: f64 = TOP + PLOT_HEIGHT;

/// The chart of `walk`, as the text of an SVG file. Blue, on the left axis, is the share
/// of steps taken. Orange, on the right axis, is the temperature, on a log scale.
pub fn svg(walk: &Walk) -> Result<String, Box<dyn Error>> {
    let temperatures = &walk.temperatures;
    if temperatures.is_empty() || walk.taken.len() != temperatures.len() {
        return Err("a walk without steps has no chart".into());
    }
    let steps = 1..=temperatures.len();
    let shares = steps.map(|end| walk.share(end.saturating_sub(LATEST)..end));
    let shares: Vec<f64> = shares.collect();
    let last = shares.len() - 1;
    let across = |step: usize| LEFT + step as f64 / last.max(1) as f64 * PLOT_WIDTH;
    let share_at = |share: f64| TOP + (1.0 - share) * PLOT_HEIGHT;
    let lowest = temperatures.iter().copied().fold(f64::INFINITY, f64::min);
    let highest = temperatures.iter().copied().fold(0.0, f64::max);
    let (bottom, top) = (lowest.ln(), highest.ln());
    let span = if top > bottom { top - bottom } else { 1.0 };
    let heat_at = |heat: f64| TOP + (1.0 - (heat.ln() - bottom) / span) * PLOT_HEIGHT;

    let mut out = format!(
        r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 {WIDTH} {HEIGHT}" width="{WIDTH}" height="{HEIGHT}" role="img" aria-label="MCMC acceptance rate cooling toward 23.4% target">
  <title>MCMC Mutation Acceptance — Cooling Toward 23.4%</title>
  <rect width="{WIDTH}" height="{HEIGHT}" fill="#fafafa"/>
  <text x="440" y="28" text-anchor="middle" font-family="sans-serif" font-size="16" font-weight="bold" fill="#222">MCMC Mutation Acceptance — Cooling Toward 23.4%</text>
  <g class="plot-frame" font-family="sans-serif">
    <rect x="{LEFT}" y="{TOP}" width="{PLOT_WIDTH}" height="{PLOT_HEIGHT}" fill="#ffffff" stroke="#333" stroke-width="1"/>
  </g>
  <g class="ticks-left" font-family="sans-serif">
"##
    );
    for (share, label) in [
        (0.0, "0%"),
        (TARGET, "23.4%"),
        (0.5, "50%"),
        (0.75, "75%"),
        (1.0, "100%"),
    ] {
        let y = share_at(share);
        tick(&mut out, [LEFT, y, LEFT - 5.0, y], "#4a90d9")?;
        let at = [LEFT - 8.0, y + 4.0];
        text(&mut out, at, "end", "#4a90d9", label)?;
    }
    out.push_str("  </g>\n  <g class=\"ticks-right\" font-family=\"sans-serif\">\n");
    for heat in [lowest, f64::midpoint(bottom, top).exp(), highest] {
        let y = heat_at(heat);
        tick(&mut out, [RIGHT, y, RIGHT + 5.0, y], "#e67e22")?;
        let label = if heat < 0.01 {
            format!("{heat:.1e}")
        } else {
            format!("{heat:.3}")
        };
        text(&mut out, [RIGHT + 8.0, y + 4.0], "start", "#e67e22", &label)?;
    }
    out.push_str("  </g>\n  <g class=\"ticks-x\" font-family=\"sans-serif\">\n");
    for quarter in 0..=4 {
        let step = (f64::from(quarter) / 4.0 * last as f64).round() as usize;
        let x = across(step);
        tick(&mut out, [x, BOTTOM, x, BOTTOM + 5.0], "#333")?;
        let at = [x, BOTTOM + 20.0];
        text(&mut out, at, "middle", "#333", &step.to_string())?;
    }
    let y = share_at(TARGET);
    write!(
        out,
        r##"  </g>
  <line class="target-line" x1="{LEFT:.2}" y1="{y:.2}" x2="{RIGHT:.2}" y2="{y:.2}" stroke="#16a085" stroke-width="1.5" stroke-dasharray="6 4"/>
  <text x="{:.2}" y="{:.2}" text-anchor="end" font-size="11" font-family="sans-serif" fill="#16a085">target = 23.4%</text>
"##,
        RIGHT - 6.0,
        y - 6.0,
    )?;
    line(
        &mut out,
        r##"class="temperature" fill="none" stroke="#e67e22" stroke-width="1.4""##,
        temperatures,
        across,
        heat_at,
    )?;
    line(
        &mut out,
        r##"class="acceptance" fill="none" stroke="#4a90d9" stroke-width="2""##,
        &shares,
        across,
        share_at,
    )?;
    out.push_str(LABELS);
    Ok(out)
}

fn tick(out: &mut String, [x1, y1, x2, y2]: [f64; 4], colour: &str) -> std::fmt::Result {
    writeln!(
        out,
        r#"    <line x1="{x1:.2}" y1="{y1:.2}" x2="{x2:.2}" y2="{y2:.2}" stroke="{colour}" stroke-width="1"/>"#
    )
}

fn text(
    out: &mut String,
    [x, y]: [f64; 2],
    anchor: &str,
    colour: &str,
    text: &str,
) -> std::fmt::Result {
    writeln!(
        out,
        r#"    <text x="{x:.2}" y="{y:.2}" text-anchor="{anchor}" font-size="11" fill="{colour}">{text}</text>"#
    )
}

/// A line through `values`.
fn line(
    out: &mut String,
    style: &str,
    values: &[f64],
    across: impl Fn(usize) -> f64,
    height: impl Fn(f64) -> f64,
) -> std::fmt::Result {
    write!(out, "  <polyline {style} points=\"")?;
    for (step, &value) in values.iter().enumerate() {
        let gap = if step == 0 { "" } else { " " };
        write!(out, "{gap}{:.2},{:.2}", across(step), height(value))?;
    }
    out.push_str("\"/>\n");
    Ok(())
}

/// The names of the axes and the legend, which are the same on every chart.
const LABELS: &str = r##"  <g class="axis-labels" font-family="sans-serif" font-size="12" fill="#333">
    <text x="435" y="420" text-anchor="middle">proposal iteration</text>
    <text x="26" y="216" text-anchor="middle" dominant-baseline="middle" fill="#4a90d9" transform="rotate(-90 26 216)">moving-average acceptance rate</text>
    <text x="852" y="216" text-anchor="middle" dominant-baseline="middle" fill="#e67e22" transform="rotate(90 852 216)">temperature (log scale)</text>
  </g>
  <g class="legend" font-family="sans-serif" font-size="11" fill="#333">
    <rect x="76" y="56" width="240" height="60" fill="#ffffff" fill-opacity="0.9" stroke="#cccccc" stroke-width="0.5"/>
    <line x1="82" y1="68" x2="104" y2="68" stroke="#4a90d9" stroke-width="2"/>
    <text x="110" y="72">acceptance rate (left)</text>
    <line x1="82" y1="84" x2="104" y2="84" stroke="#e67e22" stroke-width="1.4"/>
    <text x="110" y="88">temperature (right)</text>
    <line x1="82" y1="100" x2="104" y2="100" stroke="#16a085" stroke-width="1.5" stroke-dasharray="6 4"/>
    <text x="110" y="104">23.4% target</text>
  </g>
</svg>
"##;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_walk_has_a_chart() {
        let walk = Walk {
            taken: vec![true, false],
            temperatures: vec![0.5, 2.0],
        };
        let svg = svg(&walk).expect("a chart");
        // All of its steps and the lowest temperature, then half and the highest.
        assert!(
            svg.contains("points=\"70.00,56.00 800.00,216.00\""),
            "{svg}"
        );
        assert!(
            svg.contains("points=\"70.00,376.00 800.00,56.00\""),
            "{svg}"
        );
        assert!(svg.contains(">0.500</text>") && svg.contains(">2.000</text>"));
        assert!(svg.contains("target = 23.4%"));
        assert!(svg.starts_with("<svg ") && svg.ends_with("</svg>\n"));
    }

    #[test]
    fn no_step_no_chart() {
        let walk = Walk {
            taken: Vec::new(),
            temperatures: Vec::new(),
        };
        assert!(svg(&walk).is_err());
    }
}
