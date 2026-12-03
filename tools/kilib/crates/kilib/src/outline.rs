//! Where KiCad's outline-font renderer puts a text in IBM Plex Mono ([`FACE`]), the face of the designators and
//! values on the fab layers ([`crate::fab`]).
//!
//! The face's own glyph outlines are bundled (`fonts/IBMPlexMono-Regular.ttf`, the SIL Open Font License beside
//! it, as Arch's ttf-ibm-plex 6.4.0 installs it), so every PC measures the same, whether or not the face is
//! installed. KiCad 10 lays a line out as `common/font/outline_font.cpp` and `common/font/font.cpp` do: the em is
//! [`EM`] times the text size (its outline-font size compensation), each glyph advances the cursor by its own
//! advance, the line is centred on the anchor by the sum of the advances, and the baseline sits [`BASELINE`] times
//! the height below the anchor. The glyphs are filled: the stroke thickness adds nothing. The tests pin the result
//! against `kicad-cli pcb export svg` plots of test texts (KiCad 10.0.8).
//!
//! The fab layers fit a text by its [`cell`], not its [`ink`]: one advance per character across, the face's cap
//! height above the baseline to its descender below, so texts of one length take the same box, the same size and
//! the same spot whatever their characters.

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

/// The cell box of one line of `text` at size `w` x `h`, laid out as [`ink`]: the sum of the advances across, from
/// the face's cap height above the baseline to its descender below; None for text without ink (empty, or spaces
/// only). Capitals and digits reach 0.012 em above the cap height, lowercase ascenders 0.05 em, brackets and slashes
/// 0.062 em: the gaps kept round the box take most of it.
pub fn cell(text: &str, w: f64, h: f64) -> Option<Ink> {
    if text.chars().all(char::is_whitespace) {
        return None;
    }
    let f = face();
    let sy = EM * h / f64::from(f.units_per_em());
    let cap = f.capital_height().expect("the bundled IBM Plex Mono has a cap height");
    let half = advance(text, w) / 2.0;
    let baseline = BASELINE * h;
    Some(Ink { x0: -half, x1: half, y0: baseline - f64::from(cap) * sy, y1: baseline - f64::from(f.descender()) * sy })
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
    fn texts_of_one_length_take_one_cell_that_holds_their_ink() {
        let r101 = cell("R101", 0.3, 0.3).unwrap();
        assert_eq!(cell("R303", 0.3, 0.3), Some(r101));
        assert_eq!(cell("C999", 0.3, 0.3), Some(r101));
        assert_eq!(cell("10µH", 1.0, 1.0), cell("TP52", 1.0, 1.0));
        assert!(cell(" ", 1.0, 1.0).is_none() && cell("", 1.0, 1.0).is_none());
        // 698 units of cap height and 275 of descender, at KiCad's 1.4 em per unit of size, round the baseline.
        let c = cell("H", 1.0, 1.0).unwrap();
        assert!(
            (c.y0 - (BASELINE - 0.698 * EM)).abs() < 1e-9 && (c.y1 - (BASELINE + 0.275 * EM)).abs() < 1e-9,
            "{c:?}"
        );
        // Every character stays inside, but for what reaches above the cap height.
        let chars = ('A'..='Z').chain('0'..='9').map(|c| (c, 0.012)).chain(('a'..='z').map(|c| (c, 0.05)));
        for (ch, over) in chars.chain(['µ', '.', ',', '-', '+', '%', '/', '('].map(|c| (c, 0.062))) {
            let (i, c) = (ink(&ch.to_string(), 1.0, 1.0).unwrap(), cell(&ch.to_string(), 1.0, 1.0).unwrap());
            let over = over * EM + 1e-9;
            assert!(i.x0 >= c.x0 && i.x1 <= c.x1 && i.y0 >= c.y0 - over && i.y1 <= c.y1, "{ch}: {i:?} in {c:?}");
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
