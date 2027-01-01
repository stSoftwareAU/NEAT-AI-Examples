//! A film of what a network did, as an SVG picture that moves.
//!
//! An `<animate>` inside a shape changes one of its attributes, again and again, without
//! any program. What cannot show that shows the first moment.

use crate::run_chart::{escape, round};

/// What is around the shapes of a film.
#[derive(Debug, Clone, Copy)]
pub struct Film<'a> {
    /// What the film is called.
    pub title: &'a str,
    /// What there is to see, for people who cannot see it.
    pub about: &'a str,
    /// A few words in the top left corner.
    pub note: &'a str,
    /// How wide it is.
    pub width: u32,
    /// How high it is.
    pub height: u32,
    /// How long it takes. Then it starts again.
    pub seconds: u32,
}

impl Film<'_> {
    /// The film, as the text of an SVG file, with `shapes` in it. A bar at the bottom
    /// shows how far it is.
    pub fn svg(&self, shapes: &str) -> String {
        let (width, height, seconds) = (self.width, self.height, self.seconds);
        let [title, about, note] = [self.title, self.about, self.note].map(escape);
        let (bar, right, up) = (width - 60, width - 12, height - 18);
        let grows = self.glide("width", [0.0, f64::from(bar)]);
        format!(
            r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 {width} {height}" width="{width}" height="{height}" role="img">
  <title>{title}</title>
  <desc>{about}</desc>
  <rect width="{width}" height="{height}" fill="#fafafa" stroke="#cccccc"/>
{shapes}  <text x="12" y="22" font-family="sans-serif" font-size="13" fill="#444">{note}</text>
  <text x="{right}" y="22" text-anchor="end" font-family="sans-serif" font-size="11" fill="#666">starts again every {seconds} seconds</text>
  <rect x="30" y="{up}" width="{bar}" height="4" rx="2" fill="#e0e0e0"/>
  <rect x="30" y="{up}" width="0" height="4" rx="2" fill="#4a90d9">{grows}</rect>
</svg>
"##
        )
    }

    /// Lets `attribute` of the shape around it glide through `values` in the time of the
    /// film.
    pub fn glide(&self, attribute: &str, values: impl IntoIterator<Item = f64>) -> String {
        let values = values.into_iter();
        self.animate(
            attribute,
            "linear",
            values.map(|value| round(value, 100.0).to_string()),
        )
    }

    /// Lets `attribute` of the shape around it jump from one of `values` to the next.
    pub fn jump(&self, attribute: &str, values: impl IntoIterator<Item = String>) -> String {
        self.animate(attribute, "discrete", values)
    }

    fn animate(
        &self,
        attribute: &str,
        mode: &str,
        values: impl IntoIterator<Item = String>,
    ) -> String {
        let values: Vec<_> = values.into_iter().collect();
        format!(
            r#"<animate attributeName="{attribute}" values="{}" dur="{}s" calcMode="{mode}" repeatCount="indefinite"/>"#,
            values.join(";"),
            self.seconds
        )
    }
}

/// At most `most` moments of `all`, evenly apart. The first and the last are always there.
pub fn moments<T: Copy>(all: &[T], most: usize) -> Vec<T> {
    let count = all.len().min(most.max(2));
    let last = all.len().saturating_sub(1);
    let at = |moment| moment * last / (count - 1).max(1);
    (0..count).map(|moment| all[at(moment)]).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_film_has_its_shapes_and_repeats() {
        let film = Film {
            title: "A & B",
            about: "A goes to B",
            note: "3 steps",
            width: 200,
            height: 100,
            seconds: 6,
        };
        let moves = film.glide("cx", [1.0, 2.345, 3.0]);
        let svg = film.svg(&format!("  <circle r=\"5\">{moves}</circle>\n"));
        assert!(svg.starts_with("<svg ") && svg.ends_with("</svg>\n"));
        assert!(svg.contains("<title>A &amp; B</title>"));
        assert!(
            svg.contains(
                r#"values="1;2.35;3" dur="6s" calcMode="linear" repeatCount="indefinite""#
            )
        );
        assert!(svg.contains(r#"values="0;140""#), "{svg}");
        assert_eq!(
            svg,
            film.svg(&format!("  <circle r=\"5\">{moves}</circle>\n"))
        );
        let jumps = film.jump("points", ["1,2".to_owned(), "3,4".to_owned()]);
        assert!(
            jumps.contains(r#"values="1,2;3,4" dur="6s" calcMode="discrete""#),
            "{jumps}"
        );
    }

    #[test]
    fn moments_are_evenly_apart() {
        let all: Vec<u32> = (0..=100).collect();
        assert_eq!(moments(&all, 5), [0, 25, 50, 75, 100]);
        assert_eq!(moments(&all[..3], 60), [0, 1, 2]);
        assert_eq!(moments(&all[..1], 60), [0]);
        assert!(moments(&all[..0], 60).is_empty());
    }
}
