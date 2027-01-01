//! What a network answers everywhere between the four rows of XOR, as a picture.

use std::error::Error;
use std::fmt::Write;

use neat_ai::neat_core::Creature;

/// Where the square of answers is in the picture.
const LEFT: f64 = 70.0;
const TOP: f64 = 50.0;
const SIDE: f64 = 360.0;

/// How many cells the square is wide and high.
const CELLS: usize = 40;

/// The picture, as the text of an SVG file. Blue is an answer near 0, red is one near 1,
/// and white is in between. The circles are the `rows`, in the colour of the right
/// answer.
pub fn svg(creature: &Creature, rows: &[([f32; 2], f32)]) -> Result<String, Box<dyn Error>> {
    let mut out = String::from(
        r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 480 480" width="480" height="480" role="img" aria-label="XOR decision boundary with four samples">
  <title>XOR Decision Boundary</title>
  <rect width="480" height="480" fill="#fafafa"/>
  <text x="240" y="28" text-anchor="middle" font-family="sans-serif" font-size="16" font-weight="bold" fill="#222">XOR Decision Boundary</text>
  <g class="grid">
"##,
    );
    let cell = SIDE / CELLS as f64;
    let middle = |place: usize| (place as f64 + 0.5) / CELLS as f64;
    for row in 0..CELLS {
        for column in 0..CELLS {
            // Up is down in an SVG.
            let inputs = [middle(column) as f32, (1.0 - middle(row)) as f32];
            let colour = colour(creature.activate(&inputs)?[0]);
            let (x, y) = (LEFT + column as f64 * cell, TOP + row as f64 * cell);
            // Half a pixel more than it needs, so that no gap shows between two cells.
            let size = cell + 0.5;
            writeln!(
                out,
                r#"    <rect x="{x:.2}" y="{y:.2}" width="{size:.2}" height="{size:.2}" fill="{colour}"/>"#
            )?;
        }
    }
    out.push_str(AXES);
    for (place, &([a, b], answer)) in rows.iter().enumerate() {
        let (x, y) = (LEFT + f64::from(a) * SIDE, TOP + f64::from(1.0 - b) * SIDE);
        let colour = colour(answer);
        // They pulse one after another.
        writeln!(
            out,
            r##"    <g class="sample" data-index="{place}" data-target="{answer}">
      <circle class="pulse" cx="{x:.2}" cy="{y:.2}" r="8" fill="none" stroke="{colour}" stroke-width="2" opacity="0">
        <animate attributeName="r" values="8;22" dur="4s" begin="{place}.000s" repeatCount="indefinite"/>
        <animate attributeName="opacity" values="0.85;0" dur="4s" begin="{place}.000s" repeatCount="indefinite"/>
      </circle>
      <circle cx="{x:.2}" cy="{y:.2}" r="8" fill="{colour}" stroke="#222222" stroke-width="2">
        <animate attributeName="r" values="8;10;8" dur="4s" begin="{place}.000s" repeatCount="indefinite"/>
      </circle>
      <text x="{:.2}" y="{:.2}" font-family="monospace" font-size="12" fill="#222222">({a},{b})→{answer}</text>
    </g>"##,
            x + 12.0,
            y - 10.0,
        )?;
    }
    out.push_str(
        r##"  </g>
  <g class="legend" font-family="sans-serif" font-size="11" fill="#333333">
    <defs>
      <linearGradient id="xor-legend" x1="0%" y1="0%" x2="100%" y2="0%">
"##,
    );
    for stop in 0..=10_u8 {
        writeln!(
            out,
            r#"        <stop offset="{}%" stop-color="{}"/>"#,
            stop * 10,
            colour(f32::from(stop) / 10.0)
        )?;
    }
    out.push_str(LEGEND);
    Ok(out)
}

const AXES: &str = r##"  </g>
  <rect x="70" y="50" width="360" height="360" fill="none" stroke="#333333" stroke-width="1.5"/>
  <g class="axes" font-family="sans-serif" font-size="11" fill="#333333">
    <text x="70" y="428" text-anchor="middle">0</text>
    <text x="430" y="428" text-anchor="middle">1</text>
    <text x="250" y="446" text-anchor="middle">input a</text>
    <text x="58" y="410" text-anchor="end" dominant-baseline="middle">0</text>
    <text x="58" y="50" text-anchor="end" dominant-baseline="middle">1</text>
    <text x="34" y="230" text-anchor="middle" dominant-baseline="middle" transform="rotate(-90 34 230)">input b</text>
  </g>
  <g class="samples">
"##;

const LEGEND: &str = r##"      </linearGradient>
    </defs>
    <rect x="70" y="460" width="200" height="12" fill="url(#xor-legend)" stroke="#333333" stroke-width="0.5"/>
    <text x="70" y="486" text-anchor="start">0 (class 0)</text>
    <text x="270" y="486" text-anchor="end">1 (class 1)</text>
    <text x="294" y="470" text-anchor="start">network output</text>
  </g>
</svg>
"##;

/// From blue at 0 through nearly white at 0.5 to red at 1.
fn colour(answer: f32) -> String {
    const BLUE: [u8; 3] = [0x4a, 0x90, 0xd9];
    const WHITE: [u8; 3] = [0xf7, 0xf7, 0xf7];
    const RED: [u8; 3] = [0xe7, 0x4c, 0x3c];
    let answer = f64::from(answer.clamp(0.0, 1.0));
    let (from, to, share) = if answer < 0.5 {
        (BLUE, WHITE, answer / 0.5)
    } else {
        (WHITE, RED, (answer - 0.5) / 0.5)
    };
    let mut out = String::from("#");
    for (from, to) in from.into_iter().zip(to) {
        let (from, to) = (f64::from(from), f64::from(to));
        let part = (from + (to - from) * share).round() as u8;
        out.push_str(&format!("{part:02x}"));
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use neat_ai_examples::by_hand;

    #[test]
    fn the_colours_go_from_blue_to_red() {
        assert_eq!(colour(0.0), "#4a90d9");
        assert_eq!(colour(0.5), "#f7f7f7");
        assert_eq!(colour(1.0), "#e74c3c");
        // What is outside counts as the nearest end.
        assert_eq!((colour(-3.0), colour(9.0)), (colour(0.0), colour(1.0)));
    }

    #[test]
    fn the_picture_shows_what_the_network_answers() {
        // Its answer is its first input, whatever the second one is.
        let neurons = [("output-0", "IDENTITY", 0.0)];
        let synapses = [("input-0", "output-0", 1.0)];
        let creature = by_hand::network(2, &neurons, &synapses).expect("a creature");
        let rows = [([0.0, 1.0], 1.0), ([1.0, 1.0], 0.0)];
        let svg = svg(&creature, &rows).expect("a picture");

        let grid = svg.split("class=\"axes\"").next().expect("the grid");
        let cells: Vec<&str> = grid.lines().filter(|line| line.contains("9.50")).collect();
        assert_eq!(cells.len(), CELLS * CELLS);
        for row in cells.chunks(CELLS) {
            assert!(row[0].ends_with("fill=\"#4e93da\"/>"), "{}", row[0]);
            assert!(row[39].ends_with("fill=\"#e75041\"/>"), "{}", row[39]);
        }
        assert!(svg.contains("(0,1)→1</text>") && svg.contains("(1,1)→0</text>"));
        assert_eq!(svg.matches("class=\"sample\"").count(), 2);
    }
}
