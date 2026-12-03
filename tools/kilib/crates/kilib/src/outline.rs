//! Where KiCad's outline-font renderer puts the ink of a text in IBM Plex Mono ([`FACE`]), the face of the
//! designators and values on the fab layers ([`crate::fab`]).
//!
//! The face's own glyph outlines are bundled (`fonts/IBMPlexMono-Regular.ttf`, the SIL Open Font License beside
//! it, as Arch's ttf-ibm-plex 6.4.0 installs it), so every PC measures the same, whether or not the face is
//! installed. KiCad 10 lays a line out as `common/font/outline_font.cpp` and `common/font/font.cpp` do: the em is
//! [`EM`] times the text size (its outline-font size compensation), each glyph advances the cursor by its own
//! advance, the line is centred on the anchor by the sum of the advances, and the baseline sits [`BASELINE`] times
//! the height below the anchor. The glyphs are filled: the stroke thickness adds nothing. The tests pin the result
//! against `kicad-cli pcb export svg` plots of test texts (KiCad 10.0.8).

use std::sync::OnceLock;

use ttf_parser::{Face, GlyphId};

pub use crate::stroke::Ink;

/// The family name KiCad looks the face up by: `(font (face "IBM Plex Mono") ...)`.
pub const FACE: &str = "IBM Plex Mono";
/// The em of a text of size 1: KiCad's outline-font size compensation (1.4).
pub const EM: f64 = 1.4;
/// The baseline below the anchor of a text of height 1, centre-justified: 1 less half of KiCad's 1.17 line.
pub const BASELINE: f64 = 0.415;

static FONT: &[u8] = include_bytes!("../fonts/IBMPlexMono-Regular.ttf");

/// The bundled face, parsed once: the only owner of the parsed tables, read-only after.
fn face() -> &'static Face<'static> {
    static PARSED: OnceLock<Face<'static>> = OnceLock::new();
    PARSED.get_or_init(|| Face::parse(FONT, 0).expect("the bundled IBM Plex Mono parses"))
}

/// The glyph of `c`; a character the face lacks is measured as its missing-glyph box (glyph 0).
fn glyph(f: &Face, c: char) -> GlyphId {
    f.glyph_index(c).unwrap_or(GlyphId(0))
}

/// The sum of the advances of `text` at text width `w`: what KiCad centres a line by.
pub fn advance(text: &str, w: f64) -> f64 {
    let f = face();
    let scale = EM * w / f64::from(f.units_per_em());
    text.chars().map(|c| f64::from(f.glyph_hor_advance(glyph(f, c)).unwrap_or(0)) * scale).sum()
}

/// The ink box of one line of `text` at size `w` x `h`, centred on its anchor both ways (KiCad's default
/// justification), unturned and unmirrored; None for text without ink (empty, or spaces only).
pub fn ink(text: &str, w: f64, h: f64) -> Option<Ink> {
    let f = face();
    let upm = f64::from(f.units_per_em());
    let (sx, sy) = (EM * w / upm, EM * h / upm);
    let baseline = BASELINE * h;
    let mut cursor = -advance(text, w) / 2.0;
    let mut out: Option<Ink> = None;
    for c in text.chars() {
        let g = glyph(f, c);
        if let Some(b) = f.glyph_bounding_box(g) {
            // Font units run up from the baseline; the board's y runs down.
            let r = Ink {
                x0: cursor + f64::from(b.x_min) * sx,
                x1: cursor + f64::from(b.x_max) * sx,
                y0: baseline - f64::from(b.y_max) * sy,
                y1: baseline - f64::from(b.y_min) * sy,
            };
            out = Some(out.map_or(r, |o| o.union(&r)));
        }
        cursor += f64::from(f.glyph_hor_advance(g).unwrap_or(0)) * sx;
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The ink boxes KiCad 10.0.8 plots (`kicad-cli pcb export svg` of `gr_text`s in IBM Plex Mono, the polygon
    /// points measured from each anchor): x0, y0, x1, y1.
    #[test]
    fn matches_what_kicad_draws() {
        let cases: [(&str, f64, f64, [f64; 4]); 11] = [
            ("H", 1.0, 1.0, [-0.3077, -0.5620, 0.3079, 0.4150]),
            ("R101", 1.0, 1.0, [-1.5525, -0.5776, 1.6129, 0.4306]),
            ("R108", 1.0, 1.0, [-1.5525, -0.5776, 1.6017, 0.4306]),
            ("0", 1.0, 1.0, [-0.3413, -0.5776, 0.3415, 0.4306]),
            ("10µH", 1.0, 1.0, [-1.6043, -0.5776, 1.5667, 0.6964]),
            ("g", 1.0, 1.0, [-0.3259, -0.4057, 0.3653, 0.7120]),
            ("Wj|", 1.0, 1.0, [-1.2099, -0.6479, 0.8883, 0.6964]),
            ("H", 2.0, 2.0, [-0.6154, -1.1239, 0.6157, 0.8300]),
            ("R101", 0.3, 0.3, [-0.4658, -0.1733, 0.4839, 0.1292]),
            ("H", 2.0, 1.0, [-0.6154, -0.5620, 0.6157, 0.4150]),
            ("TP526", 0.25, 0.25, [-0.5158, -0.1444, 0.5022, 0.1077]),
        ];
        for (text, w, h, [x0, y0, x1, y1]) in cases {
            let i = ink(text, w, h).unwrap();
            // The glyph boxes hold the curves' control points: a hair larger than the flattened curves KiCad plots.
            for (got, want) in [(i.x0, x0), (i.y0, y0), (i.x1, x1), (i.y1, y1)] {
                assert!((got - want).abs() < 3e-3, "{text} {w}x{h}: {i:?}");
            }
        }
    }

    #[test]
    fn every_character_advances_the_same() {
        assert!((advance("R101", 1.0) - 4.0 * 0.84).abs() < 1e-9);
        assert_eq!(advance("R101", 1.0), advance("C999", 1.0));
        assert_eq!(advance("TP526", 0.3), advance("U1004", 0.3));
        assert!(ink(" ", 1.0, 1.0).is_none());
        assert!(ink("", 1.0, 1.0).is_none());
        // A character the face lacks still takes a cell.
        assert!((advance("✓", 1.0) - 0.84).abs() < 1e-9);
    }
}
